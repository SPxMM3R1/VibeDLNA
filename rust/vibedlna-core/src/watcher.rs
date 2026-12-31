//! Vigilancia de cambios de las carpetas compartidas para el auto-rescan.
//!
//! WinForms usa un `FileSystemWatcher` por carpeta y llama a `Rescan()` ante
//! altas, bajas, cambios y renombrados. En Windows se usa la notificación
//! nativa (`FindFirstChangeNotificationW`), que despierta a un hilo por raíz.
//! Cada ráfaga se asienta durante 150 ms antes de avisar, de modo que una
//! escritura que genera varios avisos produce un único rescan; el servidor
//! conserva además su throttle de 500 ms para cambios entre raíces.
//!
//! Mejoras de robustez sobre el `FileSystemWatcher` de WinForms:
//! - Un hilo supervisor vigila **todas** las raíces configuradas, también las
//!   que aún no existen (disco USB o recurso de red que aparece más tarde). Al
//!   aparecer una raíz avisa para reescanear y arma su vigilancia; al
//!   desaparecer avisa y la desarma, de modo que al volver se rearma sola.
//! - Las raíces de red (rutas UNC o unidades asignadas a un recurso remoto) y
//!   las que no admiten notificación nativa usan **sondeo periódico** del
//!   árbol (rutas, tamaños y fechas de modificación; nunca abre archivos).
//! - Si un hilo nativo termina mientras la raíz sigue existiendo, se avisa una
//!   vez y se pasa a sondeo para no quedarse sin vigilancia.
//!
//! El reloj interno usa `Instant`; las pruebas pueden acortar los intervalos
//! con [`ChangeWatcher::start_with_options`].

use std::collections::HashSet;
use std::collections::hash_map::DefaultHasher;
use std::fs;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, UNIX_EPOCH};

/// Tiempo de calma tras el último aviso de una ráfaga antes de rescanear.
pub const DEFAULT_CHANGE_SETTLE: Duration = Duration::from_millis(150);
/// Cada cuánto se comprueba que las raíces locales existen (aparición/ausencia).
pub const DEFAULT_ROOT_CHECK_INTERVAL: Duration = Duration::from_millis(500);
/// Cada cuánto se sondean las raíces de red o las que usan sondeo por reserva.
pub const DEFAULT_REMOTE_POLL_INTERVAL: Duration = Duration::from_secs(10);

const WORKER_WAIT_SLICE: Duration = Duration::from_millis(250);
const STOP_SLICE: Duration = Duration::from_millis(25);
const MAX_WORKER_SLEEP_MS: u128 = 250;

#[cfg(windows)]
const DRIVE_REMOTE: u32 = 4;
#[cfg(windows)]
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;

pub type ChangeCallback = Arc<dyn Fn() + Send + Sync>;
pub type WatchErrorCallback = Arc<dyn Fn(String) + Send + Sync>;

/// Tiempos y modo de la vigilancia. `force_polling` existe para pruebas y
/// usos incrustados; en la app se usa [`WatcherOptions::default`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WatcherOptions {
    pub settle: Duration,
    pub root_check_interval: Duration,
    pub remote_poll_interval: Duration,
    pub force_polling: bool,
}

impl Default for WatcherOptions {
    fn default() -> Self {
        Self {
            settle: DEFAULT_CHANGE_SETTLE,
            root_check_interval: DEFAULT_ROOT_CHECK_INTERVAL,
            remote_poll_interval: DEFAULT_REMOTE_POLL_INTERVAL,
            force_polling: false,
        }
    }
}

/// Hilos de vigilancia de una instancia del servidor.
pub struct ChangeWatcher {
    stop: Arc<AtomicBool>,
    threads: Vec<JoinHandle<()>>,
}

impl ChangeWatcher {
    /// Vigilancia vacía, para servidores que no vigilan cambios.
    pub fn none() -> Self {
        Self {
            stop: Arc::new(AtomicBool::new(false)),
            threads: Vec::new(),
        }
    }

    /// Arranca la vigilancia de todas las carpetas configuradas, existan o no.
    /// Un fallo en una carpeta se comunica con `on_error` y no impide vigilar
    /// las demás.
    pub fn start(
        folders: &[PathBuf],
        on_change: ChangeCallback,
        on_error: WatchErrorCallback,
    ) -> Self {
        Self::start_with_options(folders, on_change, on_error, WatcherOptions::default())
    }

    /// Como [`ChangeWatcher::start`], con tiempos y modo de sondeo explícitos.
    pub fn start_with_options(
        folders: &[PathBuf],
        on_change: ChangeCallback,
        on_error: WatchErrorCallback,
        options: WatcherOptions,
    ) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let mut threads = Vec::new();
        if folders.is_empty() {
            return Self { stop, threads };
        }
        // La línea base (qué raíces existen, su huella de sondeo y los hilos
        // nativos) se toma de forma síncrona antes de lanzar el supervisor:
        // así una raíz que cambia nada más arrancar el servidor no puede
        // quedar fuera de la fotografía inicial.
        let mut roots = prepare_roots(folders, &options, &on_change, &on_error, &stop);
        let report = Arc::clone(&on_error);
        let thread_stop = Arc::clone(&stop);
        match thread::Builder::new()
            .name("vibedlna-watch".to_string())
            .spawn(move || supervise(&mut roots, on_change, on_error, options, thread_stop))
        {
            Ok(handle) => threads.push(handle),
            Err(error) => {
                // No hay supervisor que recoja los hilos nativos; `stop`
                // compartido los hace salir en su siguiente espera.
                stop.store(true, Ordering::SeqCst);
                report(format!(
                    "No se pudo iniciar la vigilancia de cambios: {error}"
                ));
            }
        }
        Self { stop, threads }
    }

    /// Detiene y espera a todos los hilos de vigilancia. Es idempotente.
    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        for handle in self.threads.drain(..) {
            let _ = handle.join();
        }
    }
}

impl Drop for ChangeWatcher {
    fn drop(&mut self) {
        self.stop();
    }
}

struct Worker {
    stop: Arc<AtomicBool>,
    handle: JoinHandle<()>,
}

struct RootState {
    path: PathBuf,
    /// La raíz se vigila con sondeo (red, `force_polling` o reserva).
    polling: bool,
    present: bool,
    worker: Option<Worker>,
    snapshot: Option<u64>,
    last_poll: Option<Instant>,
}

/// Construye el estado inicial de cada raíz: presencia, línea base de sondeo
/// e hilo nativo si la raíz existe y admite notificaciones.
fn prepare_roots(
    folders: &[PathBuf],
    options: &WatcherOptions,
    on_change: &ChangeCallback,
    on_error: &WatchErrorCallback,
    stop: &Arc<AtomicBool>,
) -> Vec<RootState> {
    let mut seen = HashSet::new();
    let mut roots: Vec<RootState> = Vec::new();
    for folder in folders {
        let key = folder.to_string_lossy().replace('/', "\\").to_lowercase();
        if !seen.insert(key) {
            continue;
        }
        let remote = is_remote_path(folder);
        let polling = options.force_polling || remote || cfg!(not(windows));
        let mut root = RootState {
            path: folder.clone(),
            polling,
            present: false,
            worker: None,
            snapshot: None,
            last_poll: None,
        };
        if polling {
            // Línea base sin aviso: la biblioteca ya se escaneó al arrancar el
            // servidor. Si la raíz no existe, el primer sondeo que la vea
            // aparecer avisará.
            let present = root.path.is_dir();
            root.present = present;
            root.snapshot = present.then(|| snapshot_tree(&root.path));
            root.last_poll = Some(Instant::now());
        } else if root.path.is_dir() {
            root.present = true;
            arm_native_or_poll(&mut root, options, on_change, stop, on_error);
        }
        roots.push(root);
    }
    roots
}

fn stop_watcher_workers(roots: &mut [RootState]) {
    for root in roots {
        stop_worker(root);
    }
}

fn supervise(
    roots: &mut Vec<RootState>,
    on_change: ChangeCallback,
    on_error: WatchErrorCallback,
    options: WatcherOptions,
    stop: Arc<AtomicBool>,
) {
    while !stop.load(Ordering::SeqCst) {
        let mut changed = false;
        for root in roots.iter_mut() {
            if stop.load(Ordering::SeqCst) {
                break;
            }
            changed |= poll_root(root, &options, &on_change, &stop, &on_error);
        }
        if changed && !stop.load(Ordering::SeqCst) {
            on_change();
        }
        wait_until_stopped(&stop, options.root_check_interval);
    }

    stop_watcher_workers(roots);
}

/// Comprueba una raíz. Devuelve `true` si apareció o desapareció (el
/// llamador avisará una sola vez por pasada).
fn poll_root(
    root: &mut RootState,
    options: &WatcherOptions,
    on_change: &ChangeCallback,
    global_stop: &Arc<AtomicBool>,
    on_error: &WatchErrorCallback,
) -> bool {
    if root.polling {
        return poll_once(root, options);
    }

    let present = root.path.is_dir();
    if present != root.present {
        root.present = present;
        if present {
            // Recién aparecida: armar cuanto antes y avisar para reescanear.
            arm_native_or_poll(root, options, on_change, global_stop, on_error);
        } else {
            stop_worker(root);
            root.snapshot = None;
            root.last_poll = None;
        }
        return true;
    }
    if !present {
        stop_worker(root);
        return false;
    }

    if let Some(worker) = &root.worker {
        if worker.handle.is_finished() {
            stop_worker(root);
            on_error(format!(
                "La vigilancia de {} se detuvo; se usará sondeo periódico.",
                root.path.display()
            ));
            root.polling = true;
            root.snapshot = Some(snapshot_tree(&root.path));
            root.last_poll = Some(Instant::now());
        }
        return false;
    }

    // Presente sin hilo nativo ni modo de sondeo: armar (no debería ocurrir
    // salvo una carrera entre la comprobación de existencia y el arranque).
    arm_native_or_poll(root, options, on_change, global_stop, on_error);
    false
}

fn poll_once(root: &mut RootState, options: &WatcherOptions) -> bool {
    let due = root
        .last_poll
        .is_none_or(|last| last.elapsed() >= options.remote_poll_interval);
    if !due {
        return false;
    }
    root.last_poll = Some(Instant::now());

    if !root.path.is_dir() {
        let disappeared = root.present;
        root.present = false;
        root.snapshot = None;
        return disappeared;
    }

    let snapshot = snapshot_tree(&root.path);
    let appeared = !root.present;
    let changed = root.snapshot != Some(snapshot);
    root.present = true;
    root.snapshot = Some(snapshot);
    appeared || changed
}

fn arm_native_or_poll(
    root: &mut RootState,
    options: &WatcherOptions,
    on_change: &ChangeCallback,
    global_stop: &Arc<AtomicBool>,
    on_error: &WatchErrorCallback,
) {
    match spawn_native_worker(
        &root.path,
        Arc::clone(global_stop),
        Arc::clone(on_change),
        options.settle,
    ) {
        Ok(worker) => {
            root.worker = Some(worker);
            root.polling = false;
            root.snapshot = None;
            root.last_poll = None;
        }
        Err(error) => {
            on_error(format!(
                "No se pudo vigilar {} con notificaciones de Windows: {error}; se usará sondeo periódico.",
                root.path.display()
            ));
            root.polling = true;
            root.snapshot = Some(snapshot_tree(&root.path));
            root.last_poll = Some(Instant::now());
        }
    }
}

fn stop_worker(root: &mut RootState) {
    if let Some(worker) = root.worker.take() {
        worker.stop.store(true, Ordering::SeqCst);
        let _ = worker.handle.join();
    }
}

fn wait_until_stopped(stop: &AtomicBool, total: Duration) {
    let deadline = Instant::now() + total;
    loop {
        if stop.load(Ordering::SeqCst) {
            break;
        }
        let now = Instant::now();
        if now >= deadline {
            break;
        }
        thread::sleep((deadline - now).min(STOP_SLICE));
    }
}

/// ¿La ruta apunta a un recurso de red? Las rutas UNC (`\\servidor\recurso`
/// o `//servidor/recurso`) y las unidades asignadas a un recurso remoto
/// (`GetDriveTypeW == DRIVE_REMOTE`) se vigilan por sondeo.
pub fn is_remote_path(path: &Path) -> bool {
    let text = path.to_string_lossy();
    let trimmed = text.trim_start();
    // `\\?\UNC\servidor\recurso` es UNC; `\\?\C:\...` es una ruta local con
    // prefijo de dispositivo y debe seguir usando notificación nativa.
    let is_device_prefix = trimmed.starts_with(r"\\?\") || trimmed.starts_with(r"\\.\");
    if trimmed.starts_with(r"\\?\UNC\")
        || trimmed.starts_with(r"\\?\unc\")
        || trimmed.starts_with("//?/UNC/")
        || trimmed.starts_with("//?/unc/")
    {
        return true;
    }
    if !is_device_prefix && (trimmed.starts_with(r"\\") || trimmed.starts_with("//")) {
        return true;
    }
    #[cfg(windows)]
    {
        use windows::Win32::Storage::FileSystem::GetDriveTypeW;
        use windows::core::PCWSTR;

        if let Some(root) = windows_drive_root(path) {
            let wide: Vec<u16> = root.encode_utf16().chain(std::iter::once(0)).collect();
            // SAFETY: `wide` es un buffer UTF-16 terminado en NUL y
            // `GetDriveTypeW` no retiene el puntero después de volver.
            let kind = unsafe { GetDriveTypeW(PCWSTR::from_raw(wide.as_ptr())) };
            return kind == DRIVE_REMOTE;
        }
    }
    false
}

#[cfg(windows)]
fn windows_drive_root(path: &Path) -> Option<String> {
    use std::path::{Component, Prefix};

    match path.components().next()? {
        Component::Prefix(prefix) => match prefix.kind() {
            Prefix::Disk(letter) | Prefix::VerbatimDisk(letter) => {
                Some(format!("{}:\\", letter as char))
            }
            _ => None,
        },
        _ => None,
    }
}

/// Huella del árbol de una carpeta: rutas, tipo, tamaño y fecha de
/// modificación. No lee el contenido de los archivos. Los enlaces y puntos de
/// unión se omiten para no salir de la raíz ni crear bucles.
fn snapshot_tree(root: &Path) -> u64 {
    let mut entries = Vec::new();
    collect_snapshot(root, &mut entries);
    entries.sort_unstable_by(|left, right| left.0.cmp(&right.0));
    let mut hasher = DefaultHasher::new();
    entries.len().hash(&mut hasher);
    for entry in &entries {
        entry.hash(&mut hasher);
    }
    hasher.finish()
}

type SnapshotEntry = (String, bool, u64, i64);

fn collect_snapshot(directory: &Path, entries: &mut Vec<SnapshotEntry>) {
    let Ok(reader) = fs::read_dir(directory) else {
        return;
    };
    for entry in reader.flatten() {
        let Ok(file_type) = entry.file_type() else {
            continue;
        };
        if file_type.is_symlink() {
            continue;
        }
        let path = entry.path();
        let display = path.to_string_lossy().into_owned();
        if file_type.is_dir() {
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            if is_reparse_point(&metadata) {
                continue;
            }
            entries.push((display, true, 0, 0));
            collect_snapshot(&path, entries);
        } else if file_type.is_file() {
            let Ok(metadata) = entry.metadata() else {
                continue;
            };
            let modified = metadata
                .modified()
                .ok()
                .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
                .map(|age| age.as_nanos() as i64)
                .unwrap_or(0);
            entries.push((display, false, metadata.len(), modified));
        }
    }
}

#[cfg(windows)]
fn is_reparse_point(metadata: &fs::Metadata) -> bool {
    use std::os::windows::fs::MetadataExt;

    metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

#[cfg(not(windows))]
fn is_reparse_point(_metadata: &fs::Metadata) -> bool {
    false
}

#[cfg(windows)]
fn spawn_native_worker(
    folder: &Path,
    global_stop: Arc<AtomicBool>,
    on_change: ChangeCallback,
    settle: Duration,
) -> Result<Worker, String> {
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::Foundation::{HANDLE, WAIT_OBJECT_0, WAIT_TIMEOUT};
    use windows::Win32::Storage::FileSystem::{
        FILE_NOTIFY_CHANGE_DIR_NAME, FILE_NOTIFY_CHANGE_FILE_NAME, FILE_NOTIFY_CHANGE_LAST_WRITE,
        FILE_NOTIFY_CHANGE_SIZE, FindCloseChangeNotification, FindFirstChangeNotificationW,
        FindNextChangeNotification,
    };
    use windows::Win32::System::Threading::WaitForSingleObject;
    use windows::core::PCWSTR;

    let wide: Vec<u16> = folder
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();
    let filter = FILE_NOTIFY_CHANGE_FILE_NAME
        | FILE_NOTIFY_CHANGE_DIR_NAME
        | FILE_NOTIFY_CHANGE_LAST_WRITE
        | FILE_NOTIFY_CHANGE_SIZE;
    // SAFETY: `wide` es un buffer UTF-16 terminado en NUL que vive durante la
    // llamada; el HANDLE devuelto se cierra antes de salir del hilo.
    let handle =
        unsafe { FindFirstChangeNotificationW(PCWSTR::from_raw(wide.as_ptr()), true, filter) }
            .map_err(|error| error.to_string())?;
    let handle_ptr = handle.0 as usize;
    let worker_stop = Arc::new(AtomicBool::new(false));
    let thread_stop = Arc::clone(&worker_stop);
    let spawned = thread::Builder::new()
        .name("vibedlna-watch".to_string())
        .spawn(move || {
            let handle = HANDLE(handle_ptr as *mut core::ffi::c_void);
            let stopped =
                || thread_stop.load(Ordering::SeqCst) || global_stop.load(Ordering::SeqCst);
            loop {
                if stopped() {
                    break;
                }
                // SAFETY: `handle` sigue siendo válido hasta el cierre final.
                let wait =
                    unsafe { WaitForSingleObject(handle, WORKER_WAIT_SLICE.as_millis() as u32) };
                if wait == WAIT_TIMEOUT {
                    continue;
                }
                if wait != WAIT_OBJECT_0 {
                    // El handle dejó de ser válido (p. ej. la raíz desapareció).
                    // El supervisor detectará la ausencia o el hilo terminado.
                    break;
                }
                // Rearmar cuanto antes para no perder avisos de la ráfaga y
                // esperar a que se asiente; varios avisos seguidos se funden.
                // SAFETY: el handle pertenece a este hilo y sigue abierto.
                if unsafe { FindNextChangeNotification(handle) }.is_err() {
                    break;
                }
                let mut deadline = Instant::now() + settle;
                let mut failed = false;
                loop {
                    if stopped() {
                        failed = true;
                        break;
                    }
                    let remaining = deadline.saturating_duration_since(Instant::now());
                    if remaining.is_zero() {
                        break;
                    }
                    let millis = remaining.as_millis().clamp(1, MAX_WORKER_SLEEP_MS) as u32;
                    // SAFETY: el handle pertenece a este hilo y sigue abierto.
                    let extra = unsafe { WaitForSingleObject(handle, millis) };
                    if extra == WAIT_OBJECT_0 {
                        // Otro cambio de la misma ráfaga: rearmar y reiniciar
                        // el tiempo de calma.
                        // SAFETY: el handle pertenece a este hilo y sigue abierto.
                        if unsafe { FindNextChangeNotification(handle) }.is_err() {
                            failed = true;
                            break;
                        }
                        deadline = Instant::now() + settle;
                    } else if extra == WAIT_TIMEOUT {
                        break;
                    } else {
                        failed = true;
                        break;
                    }
                }
                if failed || stopped() {
                    break;
                }
                on_change();
            }
            // SAFETY: el handle se creó para este hilo y no se usa después.
            let _ = unsafe { FindCloseChangeNotification(handle) };
        });
    match spawned {
        Ok(handle) => Ok(Worker {
            stop: worker_stop,
            handle,
        }),
        Err(error) => {
            // SAFETY: aún no hay hilo que use el handle.
            let _ = unsafe { FindCloseChangeNotification(handle) };
            Err(error.to_string())
        }
    }
}

#[cfg(not(windows))]
fn spawn_native_worker(
    _folder: &Path,
    _global_stop: Arc<AtomicBool>,
    _on_change: ChangeCallback,
    _settle: Duration,
) -> Result<Worker, String> {
    Err("esta plataforma no admite notificaciones nativas de cambios".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;
    use std::sync::atomic::AtomicUsize;

    fn wait_until(timeout: Duration, condition: impl Fn() -> bool) -> bool {
        let deadline = Instant::now() + timeout;
        while Instant::now() < deadline {
            if condition() {
                return true;
            }
            thread::sleep(Duration::from_millis(20));
        }
        condition()
    }

    fn fast_options(force_polling: bool) -> WatcherOptions {
        WatcherOptions {
            settle: Duration::from_millis(30),
            root_check_interval: Duration::from_millis(40),
            remote_poll_interval: Duration::from_millis(80),
            force_polling,
        }
    }

    fn counters() -> (Arc<AtomicUsize>, Arc<Mutex<Vec<String>>>) {
        (
            Arc::new(AtomicUsize::new(0)),
            Arc::new(Mutex::new(Vec::new())),
        )
    }

    struct Probe {
        changes: Arc<AtomicUsize>,
        errors: Arc<Mutex<Vec<String>>>,
    }

    impl Probe {
        fn new() -> Self {
            let (changes, errors) = counters();
            Self { changes, errors }
        }

        fn callbacks(&self) -> (ChangeCallback, WatchErrorCallback) {
            let changes = Arc::clone(&self.changes);
            let errors = Arc::clone(&self.errors);
            (
                Arc::new(move || {
                    changes.fetch_add(1, Ordering::SeqCst);
                }),
                Arc::new(move |message| {
                    errors.lock().unwrap().push(message);
                }),
            )
        }

        fn count(&self) -> usize {
            self.changes.load(Ordering::SeqCst)
        }
    }

    #[test]
    fn snapshot_cambia_con_altas_modificaciones_y_carpetas() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path();
        let empty = snapshot_tree(root);
        assert_eq!(empty, snapshot_tree(root));

        fs::write(root.join("uno.mp4"), b"123").unwrap();
        let one = snapshot_tree(root);
        assert_ne!(empty, one);

        fs::write(root.join("uno.mp4"), b"123456789").unwrap();
        let edited = snapshot_tree(root);
        assert_ne!(one, edited);

        fs::create_dir(root.join("sub")).unwrap();
        let with_dir = snapshot_tree(root);
        assert_ne!(edited, with_dir);

        fs::write(root.join("sub").join("dos.mp4"), b"DOS").unwrap();
        let with_nested = snapshot_tree(root);
        assert_ne!(with_dir, with_nested);

        fs::remove_file(root.join("sub").join("dos.mp4")).unwrap();
        assert_eq!(snapshot_tree(root), with_dir);
    }

    #[test]
    fn reconoce_rutas_unc_como_remotas() {
        assert!(is_remote_path(Path::new(r"\\servidor\recurso\Peliculas")));
        assert!(is_remote_path(Path::new("//servidor/recurso")));
        assert!(is_remote_path(Path::new(r"\\?\UNC\servidor\recurso")));
        let temp = tempfile::tempdir().unwrap();
        assert!(!is_remote_path(temp.path()));
        assert!(!is_remote_path(Path::new(r"\\?\C:\Peliculas")));
    }

    #[test]
    fn el_sondeo_detecta_aparicion_altas_bajas_y_raiz_que_vuelve() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("compartida");
        let probe = Probe::new();
        let (on_change, on_error) = probe.callbacks();
        let watcher = ChangeWatcher::start_with_options(
            std::slice::from_ref(&root),
            on_change,
            on_error,
            fast_options(true),
        );

        // La raíz no existe: ni cambios ni errores, y no se avisa de nada.
        thread::sleep(Duration::from_millis(250));
        assert_eq!(probe.count(), 0);
        assert!(probe.errors.lock().unwrap().is_empty());

        fs::create_dir(&root).unwrap();
        assert!(wait_until(Duration::from_secs(4), || probe.count() >= 1));

        let after_create = probe.count();
        fs::write(root.join("uno.mp4"), b"UNO").unwrap();
        assert!(wait_until(Duration::from_secs(4), || probe.count() > after_create));

        let after_file = probe.count();
        fs::write(root.join("uno.mp4"), b"UNO LARGO").unwrap();
        assert!(wait_until(Duration::from_secs(4), || probe.count() > after_file));

        let after_edit = probe.count();
        fs::remove_file(root.join("uno.mp4")).unwrap();
        assert!(wait_until(Duration::from_secs(4), || probe.count() > after_edit));

        let after_remove = probe.count();
        fs::remove_dir_all(&root).unwrap();
        assert!(wait_until(Duration::from_secs(4), || probe.count() > after_remove));

        let after_gone = probe.count();
        fs::create_dir_all(root.join("Sub")).unwrap();
        fs::write(root.join("Sub").join("dos.mp4"), b"DOS").unwrap();
        assert!(wait_until(Duration::from_secs(4), || probe.count() > after_gone));

        drop(watcher);
        assert!(probe.errors.lock().unwrap().is_empty());
    }

    #[test]
    fn el_sondeo_no_avisa_si_no_hay_cambios() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("estable");
        fs::create_dir(&root).unwrap();
        fs::write(root.join("uno.mp4"), b"UNO").unwrap();

        let probe = Probe::new();
        let (on_change, on_error) = probe.callbacks();
        let watcher = ChangeWatcher::start_with_options(
            std::slice::from_ref(&root),
            on_change,
            on_error,
            fast_options(true),
        );
        thread::sleep(Duration::from_millis(350));
        assert_eq!(probe.count(), 0, "la línea base no debe avisar");

        fs::write(root.join("dos.mp4"), b"DOS").unwrap();
        assert!(wait_until(Duration::from_secs(4), || probe.count() >= 1));
        thread::sleep(Duration::from_millis(200));
        assert_eq!(probe.count(), 1, "un solo aviso por cambio estable");
        drop(watcher);
    }

    #[cfg(windows)]
    #[test]
    fn vigilancia_nativa_sigue_cambios_y_raices_que_aparecen_y_desaparecen() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("compartida");
        let probe = Probe::new();
        let (on_change, on_error) = probe.callbacks();
        let watcher = ChangeWatcher::start_with_options(
            std::slice::from_ref(&root),
            on_change,
            on_error,
            fast_options(false),
        );

        // Arranca sin la raíz y no avisa hasta que aparece.
        thread::sleep(Duration::from_millis(250));
        assert_eq!(probe.count(), 0);
        fs::create_dir(&root).unwrap();
        fs::write(root.join("uno.mp4"), b"UNO").unwrap();
        assert!(wait_until(Duration::from_secs(4), || probe.count() >= 1));

        // Con la raíz presente y vigilada por notificación nativa, un archivo
        // nuevo se detecta sin esperar al sondeo.
        let before_file = probe.count();
        fs::write(root.join("dos.mp4"), b"DOS").unwrap();
        assert!(wait_until(Duration::from_secs(4), || probe.count() > before_file));

        // Al borrar la raíz se avisa para que la biblioteca la retire.
        let before_delete = probe.count();
        fs::remove_dir_all(&root).unwrap();
        assert!(wait_until(Duration::from_secs(4), || probe.count() > before_delete));

        // Al volver la raíz se rearma la vigilancia y se avisa del alta.
        let before_return = probe.count();
        fs::create_dir_all(&root).unwrap();
        fs::write(root.join("tres.mp4"), b"TRES").unwrap();
        assert!(wait_until(Duration::from_secs(5), || probe.count() > before_return));

        // Y sigue detectando cambios posteriores (el vigilante se rearmó).
        let before_after_return = probe.count();
        fs::write(root.join("cuatro.mp4"), b"CUATRO").unwrap();
        assert!(wait_until(Duration::from_secs(5), || probe.count()
            > before_after_return));

        drop(watcher);
        assert!(
            probe.errors.lock().unwrap().is_empty(),
            "errores inesperados: {:?}",
            probe.errors.lock().unwrap()
        );
    }

    #[test]
    fn detener_el_vigilante_es_rapido() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("compartida");
        fs::create_dir(&root).unwrap();
        let probe = Probe::new();
        let (on_change, on_error) = probe.callbacks();
        let mut watcher = ChangeWatcher::start_with_options(
            std::slice::from_ref(&root),
            on_change,
            on_error,
            fast_options(false),
        );
        thread::sleep(Duration::from_millis(150));
        let started = Instant::now();
        watcher.stop();
        assert!(
            started.elapsed() < Duration::from_secs(2),
            "la parada tardó {:?}",
            started.elapsed()
        );
        watcher.stop();
    }
}
