//! Calentamiento de miniaturas en segundo plano.
//!
//! Replica `ThumbnailWarmupService`: recorre las carpetas compartidas, procesa
//! como máximo dos archivos a la vez, omite los tipos no compartidos y los
//! directorios reparse, y reutiliza la caché para no regenerar miniaturas ya
//! listas. Cada pasada es independiente; al reiniciar se cancela y se espera a
//! la anterior antes de empezar (sin generaciones solapadas).

use crate::library::{ShareOptions, is_link_or_reparse_dir};
use crate::media::media_type_for_path;
use crate::thumbnail::ThumbnailCache;
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// Operaciones simultáneas de miniatura/medición, como en WinForms.
pub const MAX_CONCURRENT_WARMUPS: usize = 2;
pub type WarmupFailureCallback = Arc<dyn Fn(String) + Send + Sync>;

/// Una pasada de calentamiento en ejecución.
pub struct ThumbnailWarmup {
    stop: Arc<AtomicBool>,
    finished: Arc<AtomicBool>,
    coordinator: Option<JoinHandle<()>>,
}

impl ThumbnailWarmup {
    /// Arranca la pasada sin bloquear al llamador: la enumeración y el trabajo
    /// pesado corren en hilos propios. `on_failure` recibe una sola vez por
    /// ruta el mensaje equivalente al de WinForms.
    pub fn start(
        cache: Arc<ThumbnailCache>,
        folders: Vec<PathBuf>,
        options: ShareOptions,
        on_failure: Option<WarmupFailureCallback>,
    ) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let finished = Arc::new(AtomicBool::new(false));
        let coordinator_stop = Arc::clone(&stop);
        let coordinator_finished = Arc::clone(&finished);
        let coordinator = thread::Builder::new()
            .name("vibedlna-warmup".to_string())
            .spawn(move || {
                run_pass(cache, folders, options, on_failure, coordinator_stop);
                coordinator_finished.store(true, Ordering::SeqCst);
            })
            .ok();
        Self {
            stop,
            finished,
            coordinator,
        }
    }

    /// `true` cuando la pasada terminó (con éxito, con fallos o cancelada).
    pub fn is_finished(&self) -> bool {
        self.finished.load(Ordering::SeqCst)
    }

    /// Espera a que termine la pasada. Útil en pruebas y para auditorías.
    pub fn wait(&self) {
        while !self.is_finished() {
            thread::sleep(Duration::from_millis(2));
        }
    }

    /// Cancela la pasada y espera a que terminen todos sus hilos.
    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(handle) = self.coordinator.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for ThumbnailWarmup {
    fn drop(&mut self) {
        self.stop();
    }
}

fn run_pass(
    cache: Arc<ThumbnailCache>,
    folders: Vec<PathBuf>,
    options: ShareOptions,
    on_failure: Option<WarmupFailureCallback>,
    stop: Arc<AtomicBool>,
) {
    let files = match enumerate_media_files(&folders, options, &stop) {
        Some(files) if !files.is_empty() && !stop.load(Ordering::SeqCst) => Arc::new(files),
        _ => return,
    };
    let next = Arc::new(AtomicUsize::new(0));
    let reported: Arc<Mutex<HashSet<String>>> = Arc::new(Mutex::new(HashSet::new()));
    let mut workers = Vec::with_capacity(MAX_CONCURRENT_WARMUPS);
    for index in 0..MAX_CONCURRENT_WARMUPS {
        let cache = Arc::clone(&cache);
        let files = Arc::clone(&files);
        let next = Arc::clone(&next);
        let reported = Arc::clone(&reported);
        let stop = Arc::clone(&stop);
        let on_failure = on_failure.clone();
        let worker = thread::Builder::new()
            .name(format!("vibedlna-warmup-{index}"))
            .spawn(move || {
                loop {
                    if stop.load(Ordering::Relaxed) {
                        break;
                    }
                    let position = next.fetch_add(1, Ordering::SeqCst);
                    let Some(path) = files.get(position) else {
                        break;
                    };
                    if cache.get_or_create(path, &stop).is_some() {
                        if let Ok(mut reported) = reported.lock() {
                            reported.remove(&path.to_string_lossy().to_lowercase());
                        }
                    } else if !stop.load(Ordering::Relaxed) {
                        let key = path.to_string_lossy().to_lowercase();
                        let first_failure = reported
                            .lock()
                            .map(|mut reported| reported.insert(key))
                            .unwrap_or(true);
                        if first_failure {
                            if let Some(callback) = &on_failure {
                                callback(format!(
                                    "No se pudo preparar el artwork de Windows para: {}",
                                    path.display()
                                ));
                            }
                        }
                    }
                }
            });
        if let Ok(worker) = worker {
            workers.push(worker);
        }
    }
    for worker in workers {
        let _ = worker.join();
    }
}

/// Recorre las raíces en profundidad (pila LIFO) y devuelve los archivos de
/// tipos compartidos. Omite directorios reparse y enlaces a directorios; los
/// errores de una carpeta no detienen el resto. Los archivos reparse
/// (marcadores de OneDrive) sí se incluyen, igual que en el escáner.
fn enumerate_media_files(
    roots: &[PathBuf],
    options: ShareOptions,
    stop: &AtomicBool,
) -> Option<Vec<PathBuf>> {
    let mut files = Vec::new();
    let mut pending: Vec<PathBuf> = roots.iter().rev().cloned().collect();
    while let Some(directory) = pending.pop() {
        if stop.load(Ordering::Relaxed) {
            return None;
        }
        let entries = match fs::read_dir(&directory) {
            Ok(entries) => entries,
            Err(_) => continue,
        };
        for entry in entries {
            if stop.load(Ordering::Relaxed) {
                return None;
            }
            let Ok(entry) = entry else { continue };
            let path = entry.path();
            let Ok(metadata) = fs::symlink_metadata(&path) else {
                continue;
            };
            if metadata.file_type().is_symlink() {
                // Los enlaces (a archivo o carpeta) se omiten, como en el escáner.
                continue;
            }
            if metadata.is_dir() {
                // Solo se omiten directorios con reparse (junctions, uniones);
                // los archivos reparse de OneDrive sí se calientan.
                if is_link_or_reparse_dir(&metadata) {
                    continue;
                }
                pending.push(path);
            } else if is_supported_media(&path, options) {
                files.push(path);
            }
        }
    }
    Some(files)
}

fn is_supported_media(path: &Path, options: ShareOptions) -> bool {
    media_type_for_path(path).is_some_and(|media| options.allows(media.kind))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::thumbnail::ThumbnailProvider;
    use std::sync::atomic::AtomicUsize;
    use std::time::Instant;

    struct SlowProvider {
        calls: AtomicUsize,
        active: AtomicUsize,
        max_active: AtomicUsize,
        delay: Duration,
        fail: bool,
    }

    impl SlowProvider {
        fn new(delay_ms: u64, fail: bool) -> Arc<Self> {
            Arc::new(Self {
                calls: AtomicUsize::new(0),
                active: AtomicUsize::new(0),
                max_active: AtomicUsize::new(0),
                delay: Duration::from_millis(delay_ms),
                fail,
            })
        }

        fn calls(&self) -> usize {
            self.calls.load(Ordering::SeqCst)
        }

        fn max_active(&self) -> usize {
            self.max_active.load(Ordering::SeqCst)
        }
    }

    impl ThumbnailProvider for SlowProvider {
        fn try_save(&self, _source: &Path, target: &Path) -> bool {
            self.calls.fetch_add(1, Ordering::SeqCst);
            let active = self.active.fetch_add(1, Ordering::SeqCst) + 1;
            self.max_active.fetch_max(active, Ordering::SeqCst);
            thread::sleep(self.delay);
            self.active.fetch_sub(1, Ordering::SeqCst);
            !self.fail && fs::write(target, b"fake-jpeg").is_ok()
        }
    }

    fn setup(count: usize) -> (tempfile::TempDir, PathBuf) {
        let temp = tempfile::tempdir().unwrap();
        let media = temp.path().join("media");
        fs::create_dir_all(&media).unwrap();
        for index in 0..count {
            fs::write(
                media.join(format!("clip-{index}.mp4")),
                format!("datos-{index}"),
            )
            .unwrap();
        }
        (temp, media)
    }

    fn wait(warmup: &ThumbnailWarmup, timeout: Duration) {
        let deadline = Instant::now() + timeout;
        while !warmup.is_finished() {
            assert!(
                Instant::now() < deadline,
                "el calentamiento no terminó a tiempo"
            );
            thread::sleep(Duration::from_millis(5));
        }
    }

    #[test]
    fn limpia_todos_los_medios_con_maximo_dos_a_la_vez() {
        let (_temp, media) = setup(5);
        let temp = tempfile::tempdir().unwrap();
        let provider = SlowProvider::new(20, false);
        let cache = Arc::new(
            ThumbnailCache::new(
                temp.path().join("cache"),
                Arc::clone(&provider) as _,
                Arc::new(crate::media_description::EmptyMediaProbe),
            )
            .unwrap(),
        );
        let warmup = ThumbnailWarmup::start(
            Arc::clone(&cache),
            vec![media.clone()],
            ShareOptions::default(),
            None,
        );
        assert!(
            !warmup.is_finished(),
            "start no debe bloquear la enumeración"
        );
        wait(&warmup, Duration::from_secs(10));
        assert_eq!(provider.calls(), 5);
        assert_eq!(
            provider.max_active(),
            2,
            "como máximo dos operaciones simultáneas"
        );
        let library = crate::catalog::DlnaLibrary::new(&[media], ShareOptions::default());
        let root = &library.get_children("0").unwrap()[0];
        for entry in library.get_children(&root.id).unwrap() {
            assert!(
                cache.try_get_cached(&entry.full_path).is_some(),
                "{} debe tener miniatura",
                entry.title
            );
        }
    }

    #[test]
    fn omite_tipos_no_compartidos_y_archivos_ajenos() {
        let (temp, media) = setup(2);
        fs::write(media.join("foto.jpg"), b"imagen").unwrap();
        fs::write(media.join("notas.txt"), b"texto").unwrap();
        let provider = SlowProvider::new(0, false);
        let cache = Arc::new(
            ThumbnailCache::new(
                temp.path().join("cache"),
                Arc::clone(&provider) as _,
                Arc::new(crate::media_description::EmptyMediaProbe),
            )
            .unwrap(),
        );
        let warmup = ThumbnailWarmup::start(
            Arc::clone(&cache),
            vec![media.clone()],
            ShareOptions {
                videos: true,
                audio: false,
                images: false,
            },
            None,
        );
        wait(&warmup, Duration::from_secs(5));
        assert_eq!(provider.calls(), 2, "solo los dos videos compartidos");
        assert!(cache.try_get_cached(&media.join("foto.jpg")).is_none());
        assert!(cache.try_get_cached(&media.join("notas.txt")).is_none());
    }

    #[test]
    fn una_segunda_pasada_no_regenera_lo_ya_listo() {
        let (temp, media) = setup(3);
        let provider = SlowProvider::new(0, false);
        let cache = Arc::new(
            ThumbnailCache::new(
                temp.path().join("cache"),
                Arc::clone(&provider) as _,
                Arc::new(crate::media_description::EmptyMediaProbe),
            )
            .unwrap(),
        );
        let first = ThumbnailWarmup::start(
            Arc::clone(&cache),
            vec![media.clone()],
            ShareOptions::default(),
            None,
        );
        wait(&first, Duration::from_secs(5));
        assert_eq!(provider.calls(), 3);
        let second = ThumbnailWarmup::start(
            Arc::clone(&cache),
            vec![media.clone()],
            ShareOptions::default(),
            None,
        );
        wait(&second, Duration::from_secs(5));
        assert_eq!(provider.calls(), 3, "las miniaturas listas se conservan");
    }

    #[test]
    fn notifica_fallos_una_vez_por_ruta() {
        let (_temp, media) = setup(2);
        let temp = tempfile::tempdir().unwrap();
        let provider = SlowProvider::new(0, true);
        let cache = Arc::new(
            ThumbnailCache::new(
                temp.path().join("cache"),
                Arc::clone(&provider) as _,
                Arc::new(crate::media_description::EmptyMediaProbe),
            )
            .unwrap(),
        );
        let messages: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        let collector = Arc::clone(&messages);
        let warmup = ThumbnailWarmup::start(
            Arc::clone(&cache),
            vec![media],
            ShareOptions::default(),
            Some(Arc::new(move |message| {
                collector.lock().unwrap().push(message);
            })),
        );
        wait(&warmup, Duration::from_secs(5));
        let messages = messages.lock().unwrap();
        assert_eq!(messages.len(), 2, "un aviso por archivo fallido");
        assert!(messages.iter().all(|message| {
            message.starts_with("No se pudo preparar el artwork de Windows para: ")
        }));
    }

    #[test]
    fn stop_cancela_y_une_los_hilos() {
        let (temp, media) = setup(8);
        let provider = SlowProvider::new(25, false);
        let cache = Arc::new(
            ThumbnailCache::new(
                temp.path().join("cache"),
                Arc::clone(&provider) as _,
                Arc::new(crate::media_description::EmptyMediaProbe),
            )
            .unwrap(),
        );
        let mut warmup = ThumbnailWarmup::start(
            Arc::clone(&cache),
            vec![media],
            ShareOptions::default(),
            None,
        );
        thread::sleep(Duration::from_millis(10));
        let started = Instant::now();
        warmup.stop();
        assert!(started.elapsed() < Duration::from_secs(2));
        assert!(warmup.is_finished());
    }
}
