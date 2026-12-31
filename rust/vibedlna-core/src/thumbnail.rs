//! Caché de miniaturas por contenido (SHA-256) y proveedor inyectable.
//!
//! Réplica del comportamiento de `ThumbnailCache` de WinForms: el JPG es
//! 320×180, se guarda como `<sha256>.jpg` en una carpeta plana y el índice
//! `index.json` relaciona cada ruta de origen con su hash, tamaño y fecha.
//! Browse y `/thumbnail/...` solo leen la caché; nunca abren ni hashean el
//! medio bajo demanda. La generación y el calentamiento viven en `warmup.rs`.

use crate::catalog::DlnaEntry;
use crate::dlna_xml::{DidlExtras, DidlMetadata};
use crate::media::{MediaKind, media_type_for_path};
use crate::media_description::{
    MediaProbe, MediaProbeOutcome, MediaTechnicalInfo, audio_channel_count,
    bitrate_bytes_per_second, describe,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::time::UNIX_EPOCH;

const INDEX_FILE: &str = "index.json";
/// Diferencia entre los ticks de .NET (0001-01-01) y la época Unix.
const DOTNET_EPOCH_OFFSET_TICKS: i64 = 621_355_968_000_000_000;
const HASH_BUFFER_BYTES: usize = 128 * 1024;

/// Proveedor de miniaturas. En Windows usa el Shell; en pruebas se inyecta
/// una implementación falsa para no depender de códecs ni del escritorio.
pub trait ThumbnailProvider: Send + Sync {
    /// Intenta escribir en `target` un JPEG 320×180 del medio `source`.
    /// Devuelve `false` si el Shell no puede obtener una miniatura real.
    fn try_save(&self, source: &Path, target: &Path) -> bool;
}

/// Proveedor que no genera nada (plataformas sin Shell de Windows).
pub struct UnavailableThumbnailProvider;

impl ThumbnailProvider for UnavailableThumbnailProvider {
    fn try_save(&self, _source: &Path, _target: &Path) -> bool {
        false
    }
}

/// Proveedor por defecto para la app: Windows Shell (`IShellItemImageFactory`).
pub fn default_thumbnail_provider() -> Arc<dyn ThumbnailProvider> {
    Arc::new(crate::windows_thumbnail::WindowsThumbnailProvider)
}

/// Entrada del índice. Los nombres PascalCase replican el `index.json` de
/// WinForms (Path, Length, LastWriteUtcTicks, Checksum, DurationTicks,
/// Technical). Un índice de la ronda anterior sin los dos últimos campos se
/// completa en el siguiente calentamiento.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase")]
struct IndexEntry {
    path: String,
    length: u64,
    last_write_utc_ticks: i64,
    checksum: String,
    /// Ticks de 100 ns de `System.Media.Duration`: -1 nunca medido, 0 medido
    /// pero desconocido, >0 duración.
    #[serde(default = "duration_not_probed")]
    duration_ticks: i64,
    /// `None` en índices sin medición; se completa al calentar.
    #[serde(default)]
    technical: Option<MediaTechnicalInfo>,
}

fn duration_not_probed() -> i64 {
    -1
}

/// Caché persistente de miniaturas y metadatos de una carpeta.
pub struct ThumbnailCache {
    directory: PathBuf,
    index_path: PathBuf,
    provider: Arc<dyn ThumbnailProvider>,
    probe: Arc<dyn MediaProbe>,
    known: RwLock<HashMap<String, IndexEntry>>,
    technical_by_checksum: Mutex<HashMap<String, MediaTechnicalInfo>>,
    creation_locks: Mutex<HashMap<String, Arc<Mutex<()>>>>,
    index_lock: Mutex<()>,
}

impl ThumbnailCache {
    /// Crea la carpeta si falta y carga `index.json`. Un índice corrupto o de
    /// otra versión no impide arrancar: se ignora y se reconstruye al calentar.
    pub fn new(
        directory: impl AsRef<Path>,
        provider: Arc<dyn ThumbnailProvider>,
        probe: Arc<dyn MediaProbe>,
    ) -> io::Result<Self> {
        let directory = PathBuf::from(absolute_display(directory.as_ref()));
        fs::create_dir_all(&directory)?;
        let cache = Self {
            index_path: directory.join(INDEX_FILE),
            directory,
            provider,
            probe,
            known: RwLock::new(HashMap::new()),
            technical_by_checksum: Mutex::new(HashMap::new()),
            creation_locks: Mutex::new(HashMap::new()),
            index_lock: Mutex::new(()),
        };
        cache.load_index();
        Ok(cache)
    }

    pub fn directory(&self) -> &Path {
        &self.directory
    }

    pub fn index_path(&self) -> &Path {
        &self.index_path
    }

    /// SHA-256 del contenido completo en hexadecimal minúscula (64 caracteres).
    pub fn compute_checksum(path: &Path) -> io::Result<String> {
        hash_file(path, None)
    }

    /// Devuelve el JPG listo para un checksum válido o `None` si no existe o
    /// está vacío. Acepta mayúsculas en el checksum y normaliza a minúsculas.
    pub fn thumbnail_path(&self, checksum: &str) -> Option<PathBuf> {
        if !is_checksum(checksum) {
            return None;
        }
        let candidate = self.cache_path(&checksum.to_ascii_lowercase());
        is_usable_file(&candidate).then_some(candidate)
    }

    /// Entrada vigente para una ruta: medio admitido, archivo existente y
    /// misma longitud y fecha que el índice. Nunca hashea ni abre el medio.
    fn current_entry(&self, file_path: &Path) -> Option<IndexEntry> {
        let full_path = absolute_display(file_path);
        let path = Path::new(&full_path);
        if media_type_for_path(path).is_none() || !path.is_file() {
            return None;
        }
        let metadata = fs::metadata(path).ok()?;
        let (length, ticks) = file_stamp(&metadata);
        let key = full_path.to_lowercase();
        let known = self
            .known
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let entry = known.get(&key)?;
        (entry.length == length && entry.last_write_utc_ticks == ticks).then(|| entry.clone())
    }

    /// Miniatura ya lista para la ruta de origen, sin hashear ni generar. Es
    /// la única lectura que usa el DIDL para el artwork: exige índice vigente
    /// y JPG usable.
    pub fn try_get_cached(&self, file_path: &Path) -> Option<String> {
        let entry = self.current_entry(file_path)?;
        let target = self.cache_path(&entry.checksum);
        is_usable_file(&target).then_some(entry.checksum)
    }

    /// Duración medida por el calentamiento (ticks de 100 ns), o `None` si no
    /// está medida, es desconocida o la fuente cambió. Nunca mide bajo demanda.
    pub fn try_get_cached_duration_ticks(&self, file_path: &Path) -> Option<u64> {
        let entry = self.current_entry(file_path)?;
        (entry.duration_ticks > 0).then_some(entry.duration_ticks as u64)
    }

    /// Datos técnicos medidos por el calentamiento, o `None` si aún no se
    /// midieron o la fuente cambió. Un `Some` vacío significa «medido,
    /// desconocido» (imágenes o fallo del Shell). Nunca mide bajo demanda.
    pub fn try_get_cached_technical(&self, file_path: &Path) -> Option<MediaTechnicalInfo> {
        self.current_entry(file_path)?.technical
    }

    /// Elimina de índice las entradas cuya fuente desapareció o cambió de
    /// tamaño/fecha. No borra JPGs (son inmutables y se reutilizan por hash).
    pub fn invalidate(&self) {
        let mut changed = false;
        {
            let mut known = self
                .known
                .write()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let stale: Vec<String> = known
                .iter()
                .filter(|(_, entry)| !is_current_source(entry))
                .map(|(key, _)| key.clone())
                .collect();
            for key in stale {
                known.remove(&key);
                changed = true;
            }
        }
        if changed {
            self.persist_index();
        }
    }

    /// Genera la miniatura si no está lista y devuelve su checksum. Es la
    /// operación que usa el calentamiento; nunca se llama desde HTTP ni Browse.
    /// Devuelve `None` si el medio no es admitido, no puede leerse, se cancela
    /// o el proveedor no consigue una miniatura real.
    pub fn get_or_create(&self, file_path: &Path, cancelled: &AtomicBool) -> Option<String> {
        if cancelled.load(Ordering::Relaxed) {
            return None;
        }
        let full_path = absolute_display(file_path);
        let path = Path::new(&full_path);
        let key = full_path.to_lowercase();
        if media_type_for_path(path).is_none() || !path.is_file() {
            self.known
                .write()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .remove(&key);
            return None;
        }
        let metadata = match fs::metadata(path) {
            Ok(metadata) => metadata,
            Err(_) => {
                self.known
                    .write()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .remove(&key);
                return None;
            }
        };
        let (length, ticks) = file_stamp(&metadata);
        let known_entry = self
            .known
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .get(&key)
            .cloned();
        let checksum = match known_entry {
            Some(entry) if entry.length == length && entry.last_write_utc_ticks == ticks => {
                if entry.duration_ticks < 0 || entry.technical.is_none() {
                    // Índice anterior a la medición o entrada introducida sin
                    // técnicos: se completan sin regenerar el JPG existente.
                    let (duration_ticks, technical) =
                        self.measure(path, &entry.checksum, Some(&entry));
                    let updated = IndexEntry {
                        duration_ticks,
                        technical,
                        ..entry
                    };
                    self.known
                        .write()
                        .unwrap_or_else(|poisoned| poisoned.into_inner())
                        .insert(key, updated.clone());
                    self.persist_index();
                    updated.checksum
                } else {
                    entry.checksum
                }
            }
            _ => {
                let checksum = match hash_file(path, Some(cancelled)) {
                    Ok(checksum) => checksum,
                    Err(_) => {
                        if cancelled.load(Ordering::Relaxed) {
                            return None;
                        }
                        self.known
                            .write()
                            .unwrap_or_else(|poisoned| poisoned.into_inner())
                            .remove(&key);
                        return None;
                    }
                };
                let (entry_length, entry_ticks) = fs::metadata(path)
                    .map(|meta| file_stamp(&meta))
                    .unwrap_or((length, ticks));
                let (duration_ticks, technical) = self.measure(path, &checksum, None);
                let entry = IndexEntry {
                    path: full_path.clone(),
                    length: entry_length,
                    last_write_utc_ticks: entry_ticks,
                    checksum: checksum.clone(),
                    duration_ticks,
                    technical,
                };
                self.known
                    .write()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .insert(key, entry);
                // El índice se persiste antes de intentar el JPG: si la
                // miniatura falla, el siguiente calentamiento reintenta el JPG
                // sin rehashear el contenido.
                self.persist_index();
                checksum
            }
        };
        if cancelled.load(Ordering::Relaxed) {
            return None;
        }
        let target = self.cache_path(&checksum);
        if is_usable_file(&target) {
            return Some(checksum);
        }

        let lock = self
            .creation_locks
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .entry(checksum.clone())
            .or_insert_with(|| Arc::new(Mutex::new(())))
            .clone();
        let _guard = lock.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if is_usable_file(&target) {
            return Some(checksum);
        }
        if cancelled.load(Ordering::Relaxed) {
            return None;
        }
        let temporary = self.directory.join(format!(
            "{}.{}.tmp",
            checksum,
            uuid::Uuid::new_v4().simple()
        ));
        let saved = self.provider.try_save(path, &temporary);
        if saved && is_usable_file(&temporary) && fs::rename(&temporary, &target).is_ok() {
            if is_usable_file(&target) {
                return Some(checksum);
            }
        }
        let _ = fs::remove_file(&temporary);
        None
    }

    /// Mide duración y datos técnicos solo cuando faltan. Las imágenes no
    /// llaman al proveedor (duración 0 y técnicos vacíos, como WinForms). El
    /// resultado técnico se comparte por SHA-256 entre rutas con igual
    /// contenido, igual que `_technicalByChecksum` de WinForms.
    fn measure(
        &self,
        path: &Path,
        checksum: &str,
        known: Option<&IndexEntry>,
    ) -> (i64, Option<MediaTechnicalInfo>) {
        let mut duration_ticks = known.map(|entry| entry.duration_ticks).unwrap_or(-1);
        let mut technical = known.and_then(|entry| entry.technical.clone());
        let kind = media_type_for_path(path).map(|media| media.kind);
        if kind == Some(MediaKind::Image) {
            if duration_ticks < 0 {
                duration_ticks = 0;
            }
            if technical.is_none() {
                technical = Some(MediaTechnicalInfo::default());
            }
            return (duration_ticks, technical);
        }
        if duration_ticks >= 0 && technical.is_some() {
            return (duration_ticks, technical);
        }
        let cached_technical = if technical.is_none() {
            self.technical_by_checksum
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .get(checksum)
                .cloned()
        } else {
            None
        };
        if let Some(cached) = cached_technical {
            technical = Some(cached);
            if duration_ticks < 0 {
                let outcome = self.run_probe(path);
                duration_ticks = ticks_to_index(outcome.duration_ticks);
            }
            return (duration_ticks, technical);
        }
        let outcome = self.run_probe(path);
        if duration_ticks < 0 {
            duration_ticks = ticks_to_index(outcome.duration_ticks);
        }
        if technical.is_none() {
            let measured = outcome.technical;
            self.technical_by_checksum
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .insert(checksum.to_owned(), measured.clone());
            technical = Some(measured);
        }
        (duration_ticks, technical)
    }

    fn run_probe(&self, path: &Path) -> MediaProbeOutcome {
        // Un proveedor defectuoso no debe tumbar el calentamiento; WinForms
        // también convierte cualquier excepción en «medido, desconocido».
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| self.probe.probe(path)))
            .unwrap_or_default()
    }

    fn cache_path(&self, checksum: &str) -> PathBuf {
        self.directory.join(format!("{checksum}.jpg"))
    }

    fn load_index(&self) {
        let text = match fs::read_to_string(&self.index_path) {
            Ok(text) => text,
            Err(_) => return,
        };
        let entries: Vec<IndexEntry> = match serde_json::from_str(&text) {
            Ok(entries) => entries,
            Err(_) => {
                // Un índice corrupto no impide arrancar: se reconstruye.
                self.known
                    .write()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .clear();
                self.technical_by_checksum
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .clear();
                return;
            }
        };
        let mut known = self
            .known
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        for entry in entries {
            if entry.path.trim().is_empty()
                || !is_checksum(&entry.checksum)
                || entry.last_write_utc_ticks < 0
            {
                continue;
            }
            let path = absolute_display(Path::new(&entry.path));
            let key = path.to_lowercase();
            let checksum = entry.checksum.to_ascii_lowercase();
            if let Some(technical) = &entry.technical {
                self.technical_by_checksum
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .entry(checksum.clone())
                    .or_insert_with(|| technical.clone());
            }
            known.insert(
                key,
                IndexEntry {
                    path,
                    length: entry.length,
                    last_write_utc_ticks: entry.last_write_utc_ticks,
                    checksum,
                    duration_ticks: if entry.duration_ticks < 0 {
                        -1
                    } else {
                        entry.duration_ticks
                    },
                    technical: entry.technical,
                },
            );
        }
    }

    fn persist_index(&self) {
        let _guard = self
            .index_lock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let mut entries: Vec<IndexEntry> = self
            .known
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .values()
            .cloned()
            .collect();
        entries.sort_by(|left, right| {
            left.path
                .to_lowercase()
                .cmp(&right.path.to_lowercase())
                .then_with(|| left.path.cmp(&right.path))
        });
        let json = match serde_json::to_string_pretty(&entries) {
            Ok(json) => json,
            Err(_) => return,
        };
        let temporary = self.index_path.with_extension("json.tmp");
        let result =
            fs::write(&temporary, json).and_then(|()| fs::rename(&temporary, &self.index_path));
        if result.is_err() {
            let _ = fs::remove_file(&temporary);
        }
    }
}

impl DidlMetadata for ThumbnailCache {
    fn extras(&self, entry: &DlnaEntry) -> DidlExtras {
        if entry.is_directory {
            return DidlExtras::default();
        }
        let Some(cached) = self.current_entry(&entry.full_path) else {
            return DidlExtras::default();
        };
        let thumbnail_key =
            is_usable_file(&self.cache_path(&cached.checksum)).then(|| cached.checksum.clone());
        let duration_millis =
            (cached.duration_ticks > 0).then(|| (cached.duration_ticks as u64) / 10_000);
        let technical = cached.technical.as_ref();
        DidlExtras {
            duration_millis,
            resolution_width: technical.and_then(|info| info.width),
            resolution_height: technical.and_then(|info| info.height),
            bitrate_bytes_per_second: technical.and_then(bitrate_bytes_per_second),
            audio_channels: technical.and_then(audio_channel_count),
            description: technical.and_then(describe),
            thumbnail_key,
        }
    }
}

fn hash_file(path: &Path, cancelled: Option<&AtomicBool>) -> io::Result<String> {
    let mut file = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; HASH_BUFFER_BYTES];
    loop {
        if cancelled.is_some_and(|flag| flag.load(Ordering::Relaxed)) {
            return Err(io::Error::new(io::ErrorKind::Interrupted, "cancelado"));
        }
        let read = file.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    let digest = hasher.finalize();
    let mut hex = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(hex, "{byte:02x}");
    }
    Ok(hex)
}

fn is_checksum(value: &str) -> bool {
    value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// Convierte la duración del proveedor a la representación del índice:
/// `None`/0 o fuera de rango como `long` de .NET → 0 (medido pero
/// desconocido); positivo → ticks.
fn ticks_to_index(ticks: Option<u64>) -> i64 {
    match ticks {
        Some(value) if value > 0 && value <= i64::MAX as u64 => value as i64,
        _ => 0,
    }
}

fn is_usable_file(path: &Path) -> bool {
    fs::metadata(path)
        .map(|metadata| metadata.is_file() && metadata.len() > 0)
        .unwrap_or(false)
}

/// Ticks de .NET (100 ns desde 0001-01-01) y longitud de la fuente, la misma
/// huella que usa WinForms para decidir si el índice sigue vigente.
fn file_stamp(metadata: &fs::Metadata) -> (u64, i64) {
    let ticks = metadata
        .modified()
        .ok()
        .and_then(|modified| modified.duration_since(UNIX_EPOCH).ok())
        .map(|elapsed| {
            DOTNET_EPOCH_OFFSET_TICKS
                + elapsed.as_secs() as i64 * 10_000_000
                + (elapsed.subsec_nanos() / 100) as i64
        })
        .unwrap_or(0);
    (metadata.len(), ticks)
}

fn is_current_source(entry: &IndexEntry) -> bool {
    let path = Path::new(&entry.path);
    if media_type_for_path(path).is_none() {
        return false;
    }
    match fs::metadata(path) {
        Ok(metadata) => {
            let (length, ticks) = file_stamp(&metadata);
            metadata.is_file() && entry.length == length && entry.last_write_utc_ticks == ticks
        }
        Err(_) => false,
    }
}

fn absolute_display(path: &Path) -> String {
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    strip_verbatim_prefix(&absolute.to_string_lossy())
}

fn strip_verbatim_prefix(path: &str) -> String {
    if let Some(rest) = path.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{rest}")
    } else if let Some(rest) = path.strip_prefix(r"\\?\") {
        rest.to_string()
    } else {
        path.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::DlnaLibrary;
    use crate::dlna_xml::DidlMetadata;
    use crate::library::ShareOptions;
    use crate::media_description::{EmptyMediaProbe, MediaProbe, MediaProbeOutcome};
    use std::sync::atomic::AtomicUsize;

    struct FakeProvider {
        calls: AtomicUsize,
        bytes: &'static [u8],
        fail: bool,
    }

    impl FakeProvider {
        fn ok() -> Arc<Self> {
            Arc::new(Self {
                calls: AtomicUsize::new(0),
                bytes: b"fake-jpeg-data",
                fail: false,
            })
        }

        fn failing() -> Arc<Self> {
            Arc::new(Self {
                calls: AtomicUsize::new(0),
                bytes: b"",
                fail: true,
            })
        }

        fn calls(&self) -> usize {
            self.calls.load(Ordering::SeqCst)
        }
    }

    impl ThumbnailProvider for FakeProvider {
        fn try_save(&self, _source: &Path, target: &Path) -> bool {
            self.calls.fetch_add(1, Ordering::SeqCst);
            if self.fail {
                return false;
            }
            fs::write(target, self.bytes).is_ok()
        }
    }

    struct FakeProbe {
        calls: AtomicUsize,
        outcome: MediaProbeOutcome,
    }

    impl FakeProbe {
        fn new(outcome: MediaProbeOutcome) -> Arc<Self> {
            Arc::new(Self {
                calls: AtomicUsize::new(0),
                outcome,
            })
        }

        fn calls(&self) -> usize {
            self.calls.load(Ordering::SeqCst)
        }
    }

    impl MediaProbe for FakeProbe {
        fn probe(&self, _path: &Path) -> MediaProbeOutcome {
            self.calls.fetch_add(1, Ordering::SeqCst);
            self.outcome.clone()
        }
    }

    fn empty_probe() -> Arc<dyn MediaProbe> {
        Arc::new(EmptyMediaProbe)
    }

    fn cache_with(provider: Arc<FakeProvider>) -> (tempfile::TempDir, ThumbnailCache) {
        cache_with_probe(provider, empty_probe())
    }

    fn cache_with_probe(
        provider: Arc<FakeProvider>,
        probe: Arc<dyn MediaProbe>,
    ) -> (tempfile::TempDir, ThumbnailCache) {
        let temp = tempfile::tempdir().unwrap();
        let cache = ThumbnailCache::new(temp.path().join("cache"), provider, probe).unwrap();
        (temp, cache)
    }

    fn hevc_metadata() -> MediaTechnicalInfo {
        MediaTechnicalInfo {
            width: Some(1920),
            height: Some(1080),
            total_bitrate_bits: Some(8_000_000),
            frame_rate_milli: Some(30_000),
            video_four_cc: Some("HEVC".into()),
            video_compression: None,
            audio_format: Some("{A7FB87AF-2D02-42FB-A4D4-05CD93843BDD}".into()),
            audio_channels: Some(6),
        }
    }

    const DURATION_TICKS: u64 = 37_234_500_000; // 1:02:03.450

    fn write_media(dir: &Path, name: &str, bytes: &[u8]) -> PathBuf {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, bytes).unwrap();
        path
    }

    #[test]
    fn checksum_es_sha256_del_contenido_en_minusculas() {
        let temp = tempfile::tempdir().unwrap();
        let empty = temp.path().join("vacio.mp4");
        fs::write(&empty, b"").unwrap();
        assert_eq!(
            ThumbnailCache::compute_checksum(&empty).unwrap(),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        let data = temp.path().join("datos.mp4");
        fs::write(&data, [0x01u8, 0x02, 0x03]).unwrap();
        assert_eq!(
            ThumbnailCache::compute_checksum(&data).unwrap(),
            "039058c6f2c0cb492c533b0a4d14ef77cc0f78abccced5287d84a1a2011cfb81"
        );
    }

    #[test]
    fn crea_indice_y_jpg_por_hash_y_reutiliza_tras_reiniciar() {
        let provider = FakeProvider::ok();
        let (temp, cache) = cache_with(Arc::clone(&provider));
        let source = write_media(temp.path(), "clip.mp4", &[0x0a, 0x14, 0x1e]);
        let stop = AtomicBool::new(false);
        let checksum = cache.get_or_create(&source, &stop).unwrap();
        assert_eq!(provider.calls(), 1);
        assert_eq!(
            checksum,
            "6951bbd9c2178b2a9d01714687307afda1eb6161ff8c398486a76683e7b42925"
        );
        let jpg = cache.directory().join(format!("{checksum}.jpg"));
        assert_eq!(fs::read(&jpg).unwrap(), b"fake-jpeg-data");
        assert_eq!(
            cache.try_get_cached(&source).as_deref(),
            Some(checksum.as_str())
        );
        assert_eq!(cache.thumbnail_path(&checksum), Some(jpg.clone()));
        assert_eq!(
            cache.thumbnail_path(&checksum.to_uppercase()),
            Some(jpg.clone())
        );
        assert_eq!(cache.thumbnail_path(&checksum[..63]), None);
        assert_eq!(cache.thumbnail_path("../../etc/passwd"), None);

        let index_text = fs::read_to_string(cache.index_path()).unwrap();
        assert!(index_text.contains("\"Path\""));
        assert!(index_text.contains("\"LastWriteUtcTicks\""));
        assert!(index_text.contains("\"DurationTicks\""));
        assert!(index_text.contains("\"Technical\""));
        assert!(index_text.contains(&checksum));

        drop(cache);
        let reloaded = ThumbnailCache::new(
            temp.path().join("cache"),
            Arc::clone(&provider) as Arc<dyn ThumbnailProvider>,
            empty_probe(),
        )
        .unwrap();
        assert_eq!(
            reloaded.try_get_cached(&source).as_deref(),
            Some(checksum.as_str())
        );
        assert_eq!(
            reloaded.get_or_create(&source, &stop).as_deref(),
            Some(checksum.as_str())
        );
        assert_eq!(
            provider.calls(),
            1,
            "el índice evita regenerar la miniatura"
        );
        assert_eq!(provider.calls(), 1);
    }

    #[test]
    fn mismo_contenido_en_dos_rutas_comparte_thumbnail() {
        let provider = FakeProvider::ok();
        let (temp, cache) = cache_with(Arc::clone(&provider));
        let first = write_media(temp.path(), "a.mp4", b"mismo-contenido");
        let second = write_media(temp.path(), "sub/b.mp4", b"mismo-contenido");
        let stop = AtomicBool::new(false);
        let hash_a = cache.get_or_create(&first, &stop).unwrap();
        let hash_b = cache.get_or_create(&second, &stop).unwrap();
        assert_eq!(hash_a, hash_b);
        assert_eq!(provider.calls(), 1, "el JPG ya existía para el mismo hash");
        assert_eq!(
            cache.try_get_cached(&first).as_deref(),
            Some(hash_a.as_str())
        );
        assert_eq!(
            cache.try_get_cached(&second).as_deref(),
            Some(hash_a.as_str())
        );
    }

    #[test]
    fn sin_jpg_no_se_anuncia_y_un_fallo_no_rompe_el_indice() {
        let provider = FakeProvider::failing();
        let (temp, cache) = cache_with(Arc::clone(&provider));
        let source = write_media(temp.path(), "clip.mp4", b"datos");
        let stop = AtomicBool::new(false);
        assert_eq!(cache.get_or_create(&source, &stop), None);
        assert_eq!(cache.try_get_cached(&source), None);
        assert_eq!(provider.calls(), 1);
        assert!(
            cache.index_path().exists(),
            "el índice se guarda antes del JPG"
        );
        // Un segundo intento no rehashea ni vuelve a medir, solo reintenta el JPG.
        assert_eq!(cache.get_or_create(&source, &stop), None);
        assert_eq!(provider.calls(), 2);
    }

    #[test]
    fn invalida_entradas_cuando_cambia_la_fuente() {
        let provider = FakeProvider::ok();
        let (temp, cache) = cache_with(Arc::clone(&provider));
        let source = write_media(temp.path(), "clip.mp4", b"version-1");
        let stop = AtomicBool::new(false);
        let first = cache.get_or_create(&source, &stop).unwrap();
        assert!(cache.try_get_cached(&source).is_some());
        // Mismo tamaño pero otro contenido: el mtime cambia y deja de ser válido.
        std::thread::sleep(std::time::Duration::from_millis(20));
        fs::write(&source, b"version-2").unwrap();
        assert_eq!(cache.try_get_cached(&source), None);
        cache.invalidate();
        let index = fs::read_to_string(cache.index_path()).unwrap();
        assert!(
            !index.contains(&first),
            "la entrada obsoleta sale del índice"
        );
        let second = cache.get_or_create(&source, &stop).unwrap();
        assert_ne!(first, second);
        assert_eq!(
            cache.try_get_cached(&source).as_deref(),
            Some(second.as_str())
        );
    }

    #[test]
    fn indice_corrupto_se_ignora_sin_impedir_arrancar() {
        let provider = FakeProvider::ok();
        let temp = tempfile::tempdir().unwrap();
        let cache_dir = temp.path().join("cache");
        fs::create_dir_all(&cache_dir).unwrap();
        fs::write(cache_dir.join("index.json"), "{ esto no es json").unwrap();
        let cache = ThumbnailCache::new(
            &cache_dir,
            provider as Arc<dyn ThumbnailProvider>,
            empty_probe(),
        )
        .unwrap();
        let source = write_media(temp.path(), "clip.mp4", b"datos");
        assert!(cache.try_get_cached(&source).is_none());
    }

    #[test]
    fn extras_solo_anuncia_album_art_si_el_jpg_esta_listo() {
        let provider = FakeProvider::ok();
        let (temp, cache) = cache_with(Arc::clone(&provider));
        let media = temp.path().join("media");
        let source = write_media(&media, "clip.mp4", b"0123456789");
        let library = DlnaLibrary::new(&[media.clone()], ShareOptions::default());
        let root = &library.get_children("0").unwrap()[0];
        let entry = library
            .get_children(&root.id)
            .unwrap()
            .into_iter()
            .find(|entry| entry.title == "clip")
            .unwrap();
        assert_eq!(cache.extras(&entry).thumbnail_key, None);
        let stop = AtomicBool::new(false);
        let checksum = cache.get_or_create(&source, &stop).unwrap();
        assert_eq!(
            cache.extras(&entry).thumbnail_key.as_deref(),
            Some(checksum.as_str())
        );
        let extras = cache.extras(&entry);
        assert_eq!(extras.duration_millis, None);
        assert_eq!(extras.resolution_width, None);
        assert_eq!(extras.description, None);
        assert_eq!(extras.thumbnail_key.as_deref(), Some(checksum.as_str()));
    }

    #[test]
    fn mide_duracion_y_tecnicos_una_vez_y_los_persiste() {
        let provider = FakeProvider::ok();
        let probe = FakeProbe::new(MediaProbeOutcome {
            duration_ticks: Some(DURATION_TICKS),
            technical: hevc_metadata(),
        });
        let (temp, cache) = cache_with_probe(
            Arc::clone(&provider),
            Arc::clone(&probe) as Arc<dyn MediaProbe>,
        );
        let media = temp.path().join("media");
        let source = write_media(&media, "clip.mp4", b"0123456789");
        let library = DlnaLibrary::new(&[media], ShareOptions::default());
        let root = &library.get_children("0").unwrap()[0];
        let entry = library
            .get_children(&root.id)
            .unwrap()
            .into_iter()
            .find(|entry| entry.title == "clip")
            .unwrap();
        let stop = AtomicBool::new(false);
        let checksum = cache.get_or_create(&source, &stop).unwrap();
        assert_eq!(probe.calls(), 1, "una sola medición por archivo");
        assert_eq!(
            cache.try_get_cached_duration_ticks(&source),
            Some(DURATION_TICKS)
        );
        assert_eq!(
            cache.try_get_cached_technical(&source),
            Some(hevc_metadata())
        );

        let extras = cache.extras(&entry);
        assert_eq!(extras.duration_millis, Some(3_723_450));
        assert_eq!(extras.resolution_width, Some(1920));
        assert_eq!(extras.resolution_height, Some(1080));
        assert_eq!(extras.bitrate_bytes_per_second, Some(1_000_000));
        assert_eq!(extras.audio_channels, Some(6));
        assert_eq!(extras.description.as_deref(), Some("HEVC · E-AC3 5.1"));
        assert_eq!(extras.thumbnail_key.as_deref(), Some(checksum.as_str()));

        let index_text = fs::read_to_string(cache.index_path()).unwrap();
        assert!(index_text.contains("\"DurationTicks\": 37234500000"));
        assert!(index_text.contains("\"VideoFourCc\": \"HEVC\""));
        assert!(index_text.contains("\"AudioChannels\": 6"));
        assert!(index_text.contains("\"TotalBitrateBits\": 8000000"));

        drop(cache);
        let silent_probe = FakeProbe::new(MediaProbeOutcome::default());
        let reloaded = ThumbnailCache::new(
            temp.path().join("cache"),
            Arc::clone(&provider) as Arc<dyn ThumbnailProvider>,
            Arc::clone(&silent_probe) as Arc<dyn MediaProbe>,
        )
        .unwrap();
        // Leer extras (como hace Browse) no mide ni llama al proveedor.
        let extras = reloaded.extras(&entry);
        assert_eq!(extras.description.as_deref(), Some("HEVC · E-AC3 5.1"));
        assert_eq!(silent_probe.calls(), 0);
        assert_eq!(
            reloaded.get_or_create(&source, &stop).as_deref(),
            Some(checksum.as_str())
        );
        assert_eq!(silent_probe.calls(), 0, "el índice ya tiene todo medido");
        assert_eq!(provider.calls(), 1, "no se regenera la miniatura");
    }

    #[test]
    fn una_imagen_no_consulta_el_probe_ni_emite_tecnicos() {
        let provider = FakeProvider::ok();
        let probe = FakeProbe::new(MediaProbeOutcome {
            duration_ticks: Some(DURATION_TICKS),
            technical: hevc_metadata(),
        });
        let (temp, cache) = cache_with_probe(
            Arc::clone(&provider),
            Arc::clone(&probe) as Arc<dyn MediaProbe>,
        );
        let media = temp.path().join("media");
        let source = write_media(&media, "foto.jpg", b"imagen");
        let library = DlnaLibrary::new(&[media], ShareOptions::default());
        let root = &library.get_children("0").unwrap()[0];
        let entry = library
            .get_children(&root.id)
            .unwrap()
            .into_iter()
            .find(|entry| entry.title == "foto")
            .unwrap();
        let stop = AtomicBool::new(false);
        let checksum = cache.get_or_create(&source, &stop).unwrap();
        assert_eq!(probe.calls(), 0, "las imágenes no se miden");
        assert_eq!(cache.try_get_cached_duration_ticks(&source), None);
        assert_eq!(
            cache.try_get_cached_technical(&source),
            Some(MediaTechnicalInfo::default())
        );
        let extras = cache.extras(&entry);
        assert_eq!(extras.thumbnail_key.as_deref(), Some(checksum.as_str()));
        assert_eq!(extras.duration_millis, None);
        assert_eq!(extras.resolution_width, None);
        assert_eq!(extras.bitrate_bytes_per_second, None);
        assert_eq!(extras.audio_channels, None);
        assert_eq!(extras.description, None);
    }

    #[test]
    fn indice_antiguo_sin_tecnicos_se_completa_al_calentar() {
        let temp = tempfile::tempdir().unwrap();
        let cache_dir = temp.path().join("cache");
        fs::create_dir_all(&cache_dir).unwrap();
        let source = write_media(temp.path(), "clip.mp4", b"0123456789");
        let checksum = ThumbnailCache::compute_checksum(&source).unwrap();
        let (length, ticks) = file_stamp(&fs::metadata(&source).unwrap());
        // Índice de la ronda anterior: sin DurationTicks ni Technical.
        let old_index = serde_json::json!([{
            "Path": absolute_display(&source),
            "Length": length,
            "LastWriteUtcTicks": ticks,
            "Checksum": checksum,
        }]);
        fs::write(cache_dir.join("index.json"), old_index.to_string()).unwrap();
        fs::write(cache_dir.join(format!("{checksum}.jpg")), b"fake-jpeg").unwrap();
        let provider = FakeProvider::ok();
        let probe = FakeProbe::new(MediaProbeOutcome {
            duration_ticks: Some(DURATION_TICKS),
            technical: hevc_metadata(),
        });
        let cache = ThumbnailCache::new(
            &cache_dir,
            Arc::clone(&provider) as Arc<dyn ThumbnailProvider>,
            Arc::clone(&probe) as Arc<dyn MediaProbe>,
        )
        .unwrap();
        // Antes de medir: el artwork existente se anuncia, los técnicos no.
        let library = DlnaLibrary::new(&[temp.path().to_path_buf()], ShareOptions::default());
        let root = &library.get_children("0").unwrap()[0];
        let entry = library
            .get_children(&root.id)
            .unwrap()
            .into_iter()
            .find(|entry| entry.title == "clip")
            .unwrap();
        let extras = cache.extras(&entry);
        assert_eq!(extras.thumbnail_key.as_deref(), Some(checksum.as_str()));
        assert_eq!(extras.duration_millis, None);
        assert_eq!(extras.description, None);

        let stop = AtomicBool::new(false);
        assert_eq!(
            cache.get_or_create(&source, &stop).as_deref(),
            Some(checksum.as_str())
        );
        assert_eq!(probe.calls(), 1, "completa lo que faltaba");
        assert_eq!(provider.calls(), 0, "el JPG ya existía");
        let extras = cache.extras(&entry);
        assert_eq!(extras.duration_millis, Some(3_723_450));
        assert_eq!(extras.description.as_deref(), Some("HEVC · E-AC3 5.1"));
        let index_text = fs::read_to_string(cache.index_path()).unwrap();
        assert!(index_text.contains("\"DurationTicks\": 37234500000"));
        assert!(index_text.contains("\"VideoFourCc\": \"HEVC\""));
    }
}
