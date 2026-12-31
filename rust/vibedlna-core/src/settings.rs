//! Configuración local de la app nativa.
//!
//! La app Rust usa su propia carpeta (`%APPDATA%\VibeDLNA-rs`), de modo que
//! puede convivir con WinForms sin tocar sus datos. La primera vez intenta
//! importar una sola vez la configuración de WinForms para no obligar a
//! reconfigurar carpetas, UUID y puerto.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::env;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use uuid::Uuid;

pub const DEFAULT_PORT: u16 = 8210;
pub const APP_FOLDER: &str = "VibeDLNA-rs";
pub const DEV_APP_FOLDER: &str = "VibeDLNA-rs-dev";
const LEGACY_APP_FOLDER: &str = "VibeDLNA";
const LEGACY_DEV_FOLDER: &str = "VibeDLNA-dev";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemeChoice {
    #[default]
    System,
    Light,
    Dark,
}

impl ThemeChoice {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AppSettings {
    pub device_name: String,
    // Campo explícito para que un JSON sin `uuid` llegue vacío a `normalize` y
    // el UUID recién generado se persista, en lugar de quedar solo en memoria.
    #[serde(default)]
    pub uuid: String,
    pub port: u16,
    pub media_folders: Vec<PathBuf>,
    pub share_videos: bool,
    pub share_audio: bool,
    pub share_images: bool,
    pub auto_scan: bool,
    pub auto_start_server: bool,
    pub keep_awake: bool,
    pub start_with_windows: bool,
    pub minimize_to_tray: bool,
    pub start_minimized: bool,
    pub theme: ThemeChoice,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            device_name: default_device_name(),
            uuid: Uuid::new_v4().to_string(),
            port: DEFAULT_PORT,
            media_folders: Vec::new(),
            share_videos: true,
            share_audio: true,
            share_images: true,
            auto_scan: true,
            auto_start_server: true,
            keep_awake: false,
            start_with_windows: false,
            minimize_to_tray: true,
            start_minimized: true,
            theme: ThemeChoice::System,
        }
    }
}

impl AppSettings {
    /// Repara valores que no deben llegar al servidor con las mismas reglas que
    /// `SettingsService.Normalize` de WinForms: prefijos antiguos del nombre,
    /// UUID inválido, puerto cero, al menos un tipo compartido y carpetas
    /// normalizadas, sin vacías y sin duplicados (sin distinguir mayúsculas).
    pub fn normalize(&mut self) {
        self.device_name = if self.device_name.trim().is_empty() {
            default_device_name()
        } else {
            let lower = self.device_name.to_ascii_lowercase();
            if lower.starts_with("carpeta dlna - ") {
                format!(
                    "VibeDLNA - {}",
                    &self.device_name["Carpeta DLNA - ".len()..]
                )
            } else if lower.starts_with("folder dlna - ") {
                format!("VibeDLNA - {}", &self.device_name["Folder DLNA - ".len()..])
            } else {
                self.device_name.clone()
            }
        };

        let uuid = self.uuid.trim();
        self.uuid = match Uuid::parse_str(uuid) {
            Ok(parsed) => parsed.to_string(),
            Err(_) => Uuid::new_v4().to_string(),
        };

        if self.port == 0 {
            self.port = DEFAULT_PORT;
        }

        if !self.share_videos && !self.share_audio && !self.share_images {
            self.share_videos = true;
        }

        let mut seen = HashSet::new();
        let mut folders = Vec::new();
        for folder in &self.media_folders {
            let text = folder.to_string_lossy();
            let trimmed = text.trim();
            if trimmed.is_empty() {
                continue;
            }
            let cleaned = PathBuf::from(trimmed);
            let key = cleaned.to_string_lossy().to_lowercase();
            if seen.insert(key) {
                folders.push(cleaned);
            }
        }
        self.media_folders = folders;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSource {
    Existing,
    ImportedLegacy,
    Created,
}

#[derive(Debug)]
pub struct LoadedSettings {
    pub settings: AppSettings,
    pub source: SettingsSource,
}

#[derive(Debug)]
pub enum SettingsError {
    Io {
        path: PathBuf,
        source: io::Error,
    },
    Json {
        path: PathBuf,
        source: serde_json::Error,
    },
}

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => {
                write!(f, "No se pudo acceder a «{}»: {source}", path.display())
            }
            Self::Json { path, source } => {
                write!(
                    f,
                    "La configuración «{}» no es válida: {source}",
                    path.display()
                )
            }
        }
    }
}

impl std::error::Error for SettingsError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Json { source, .. } => Some(source),
        }
    }
}

/// Resuelve las rutas de datos de la app nativa y, si existe, la de WinForms.
#[derive(Debug, Clone)]
pub struct SettingsStore {
    dir: PathBuf,
    legacy_dir: Option<PathBuf>,
}

impl SettingsStore {
    /// `VIBEDLNA_RS_DATA_DIR` aísla los datos (pruebas y QA). `VIBEDLNA_RS_DEV=1`
    /// usa la carpeta y la configuración heredada de desarrollo.
    pub fn for_current_user() -> Self {
        if let Some(custom) = env::var_os("VIBEDLNA_RS_DATA_DIR").filter(|v| !v.is_empty()) {
            return Self::isolated(PathBuf::from(custom));
        }

        let app_data = roaming_app_data();
        let dev = env_flag("VIBEDLNA_RS_DEV");
        let (app_folder, legacy_folder) = if dev {
            (DEV_APP_FOLDER, LEGACY_DEV_FOLDER)
        } else {
            (APP_FOLDER, LEGACY_APP_FOLDER)
        };
        Self {
            dir: app_data.join(app_folder),
            legacy_dir: Some(app_data.join(legacy_folder)),
        }
    }

    /// Datos nuevos en una carpeta explícita, sin importar nada de WinForms.
    pub fn isolated(dir: impl Into<PathBuf>) -> Self {
        Self {
            dir: dir.into(),
            legacy_dir: None,
        }
    }

    pub fn with_legacy(dir: impl Into<PathBuf>, legacy_dir: impl Into<PathBuf>) -> Self {
        Self {
            dir: dir.into(),
            legacy_dir: Some(legacy_dir.into()),
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn settings_path(&self) -> PathBuf {
        self.dir.join("settings.json")
    }

    pub fn legacy_settings_path(&self) -> Option<PathBuf> {
        self.legacy_dir
            .as_ref()
            .map(|dir| dir.join("settings.json"))
    }

    /// Carga la configuración nativa. Si no existe, importa la de WinForms una
    /// sola vez o crea una nueva. Siempre deja `settings.json` en disco.
    pub fn load_or_initialize(&self) -> Result<LoadedSettings, SettingsError> {
        let path = self.settings_path();
        if path.exists() {
            let (settings, changed) = read_settings_file(&path)?;
            if changed {
                // Si la normalización reparó UUID, puerto o carpetas, se persiste
                // enseguida para que el UUID no cambie entre arranques.
                self.save(&settings)?;
            }
            return Ok(LoadedSettings {
                settings,
                source: SettingsSource::Existing,
            });
        }

        if let Some(legacy_path) = self.legacy_settings_path().filter(|path| path.exists()) {
            let raw = fs::read_to_string(&legacy_path).map_err(|source| SettingsError::Io {
                path: legacy_path.clone(),
                source,
            })?;
            let mut settings =
                legacy_from_json(strip_bom(&raw)).map_err(|source| SettingsError::Json {
                    path: legacy_path.clone(),
                    source,
                })?;
            settings.normalize();
            self.save(&settings)?;
            return Ok(LoadedSettings {
                settings,
                source: SettingsSource::ImportedLegacy,
            });
        }

        let mut settings = AppSettings::default();
        settings.normalize();
        self.save(&settings)?;
        Ok(LoadedSettings {
            settings,
            source: SettingsSource::Created,
        })
    }

    pub fn save(&self, settings: &AppSettings) -> Result<(), SettingsError> {
        let path = self.settings_path();
        let temporary_path = self.dir.join("settings.json.tmp");
        fs::create_dir_all(&self.dir).map_err(|source| SettingsError::Io {
            path: self.dir.clone(),
            source,
        })?;
        let mut normalized = settings.clone();
        normalized.normalize();
        let mut json =
            serde_json::to_string_pretty(&normalized).map_err(|source| SettingsError::Json {
                path: path.clone(),
                source,
            })?;
        json.push('\n');
        fs::write(&temporary_path, json).map_err(|source| SettingsError::Io {
            path: temporary_path.clone(),
            source,
        })?;
        // En Windows `rename` reemplaza el destino de forma atómica cuando ya
        // existe (MOVEFILE_REPLACE_EXISTING), igual que el guardado de WinForms.
        fs::rename(&temporary_path, &path).map_err(|source| SettingsError::Io {
            path: path.clone(),
            source,
        })
    }
}

fn read_settings_file(path: &Path) -> Result<(AppSettings, bool), SettingsError> {
    let raw = fs::read_to_string(path).map_err(|source| SettingsError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let parsed: AppSettings =
        serde_json::from_str(strip_bom(&raw)).map_err(|source| SettingsError::Json {
            path: path.to_path_buf(),
            source,
        })?;
    let mut settings = parsed.clone();
    settings.normalize();
    let changed = settings != parsed;
    Ok((settings, changed))
}

/// .NET y PowerShell pueden escribir un BOM UTF-8 al comienzo del archivo.
/// `serde_json` no lo acepta; se descarta antes de interpretar el JSON.
fn strip_bom(raw: &str) -> &str {
    raw.strip_prefix('\u{feff}').unwrap_or(raw)
}

fn roaming_app_data() -> PathBuf {
    if let Some(path) = env::var_os("APPDATA").filter(|value| !value.is_empty()) {
        return PathBuf::from(path);
    }
    env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .map(|home| home.join("AppData").join("Roaming"))
        .unwrap_or_else(|| PathBuf::from("."))
}

fn env_flag(name: &str) -> bool {
    env::var_os(name).is_some_and(|value| {
        let value = value.to_string_lossy();
        !value.is_empty() && value != "0"
    })
}

fn default_device_name() -> String {
    let machine = env::var("COMPUTERNAME")
        .ok()
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| "PC".to_string());
    format!("VibeDLNA - {machine}")
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Deserialize)]
struct LegacySettings {
    #[serde(rename = "MediaFolder", default)]
    media_folder: String,
    #[serde(rename = "MediaFolders", default)]
    media_folders: Vec<String>,
    #[serde(rename = "DeviceName", default)]
    device_name: String,
    #[serde(rename = "Uuid", default)]
    uuid: String,
    #[serde(rename = "Port", default)]
    port: Option<i64>,
    #[serde(rename = "ShareVideos", default = "default_true")]
    share_videos: bool,
    #[serde(rename = "ShareAudio", default = "default_true")]
    share_audio: bool,
    #[serde(rename = "ShareImages", default = "default_true")]
    share_images: bool,
    #[serde(rename = "AutoRescanLibrary", default = "default_true")]
    auto_rescan_library: bool,
    #[serde(rename = "AutoStartServer", default = "default_true")]
    auto_start_server: bool,
    #[serde(rename = "KeepAwake", default)]
    keep_awake: bool,
    #[serde(rename = "StartWithWindows", default)]
    start_with_windows: bool,
    #[serde(rename = "MinimizeToTray", default = "default_true")]
    minimize_to_tray: bool,
    #[serde(rename = "StartMinimized", default = "default_true")]
    start_minimized: bool,
    #[serde(rename = "ThemeMode", default)]
    theme_mode: String,
}

fn legacy_from_json(raw: &str) -> Result<AppSettings, serde_json::Error> {
    let legacy: LegacySettings = serde_json::from_str(raw)?;
    let mut folders: Vec<PathBuf> = legacy
        .media_folders
        .iter()
        .cloned()
        .map(PathBuf::from)
        .collect();
    // Igual que WinForms: la carpeta única antigua se coloca al principio si no
    // está ya en la lista; si ya estaba, se respeta el orden existente.
    if !legacy.media_folder.trim().is_empty()
        && !legacy
            .media_folders
            .iter()
            .any(|folder| folder.eq_ignore_ascii_case(&legacy.media_folder))
    {
        folders.insert(0, PathBuf::from(legacy.media_folder));
    }
    let theme = match legacy.theme_mode.trim().to_ascii_lowercase().as_str() {
        "light" => ThemeChoice::Light,
        "dark" => ThemeChoice::Dark,
        _ => ThemeChoice::System,
    };
    Ok(AppSettings {
        device_name: legacy.device_name,
        uuid: legacy.uuid,
        port: legacy
            .port
            .and_then(|port| u16::try_from(port).ok())
            .filter(|port| (1..=65535).contains(port))
            .unwrap_or(DEFAULT_PORT),
        media_folders: folders,
        share_videos: legacy.share_videos,
        share_audio: legacy.share_audio,
        share_images: legacy.share_images,
        auto_scan: legacy.auto_rescan_library,
        auto_start_server: legacy.auto_start_server,
        keep_awake: legacy.keep_awake,
        start_with_windows: legacy.start_with_windows,
        minimize_to_tray: legacy.minimize_to_tray,
        start_minimized: legacy.start_minimized,
        theme,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings_json(settings: &AppSettings) -> String {
        serde_json::to_string_pretty(settings).unwrap()
    }

    #[test]
    fn valores_por_defecto() {
        let mut settings = AppSettings::default();
        settings.normalize();
        assert_eq!(settings.port, 8210);
        assert!(Uuid::parse_str(&settings.uuid).is_ok());
        assert!(settings.device_name.starts_with("VibeDLNA - "));
        assert!(settings.media_folders.is_empty());
        assert!(settings.share_videos && settings.share_audio && settings.share_images);
        assert_eq!(settings.theme, ThemeChoice::System);
    }

    #[test]
    fn normaliza_uuid_puerto_y_carpetas_repetidas() {
        let mut settings = AppSettings {
            device_name: "   ".into(),
            uuid: "no-es-un-uuid".into(),
            port: 0,
            media_folders: vec![
                PathBuf::from(r"D:\Media"),
                PathBuf::from(r"  D:\Media  "),
                PathBuf::from(""),
                PathBuf::from(r"  "),
                PathBuf::from(r"D:\Series"),
            ],
            ..AppSettings::default()
        };
        settings.normalize();
        assert!(settings.device_name.starts_with("VibeDLNA - "));
        assert!(Uuid::parse_str(&settings.uuid).is_ok());
        assert_eq!(settings.port, 8210);
        if cfg!(windows) {
            assert_eq!(settings.media_folders.len(), 2);
        }
        assert_eq!(settings.media_folders[0], PathBuf::from(r"D:\Media"));
    }

    #[test]
    fn crea_la_configuracion_y_conserva_el_uuid() {
        let temp = tempfile::tempdir().unwrap();
        let store = SettingsStore::isolated(temp.path());

        let first = store.load_or_initialize().unwrap();
        assert_eq!(first.source, SettingsSource::Created);
        assert!(store.settings_path().exists());

        let second = store.load_or_initialize().unwrap();
        assert_eq!(second.source, SettingsSource::Existing);
        assert_eq!(first.settings.uuid, second.settings.uuid);
        assert_eq!(first.settings, second.settings);

        let on_disk: AppSettings =
            serde_json::from_str(&fs::read_to_string(store.settings_path()).unwrap()).unwrap();
        assert_eq!(on_disk, second.settings);
    }

    #[test]
    fn acepta_json_parcial_con_campos_nuevos() {
        let temp = tempfile::tempdir().unwrap();
        let store = SettingsStore::isolated(temp.path());
        fs::write(
            store.settings_path(),
            r#"{
                "deviceName": "VibeDLNA - Estudio",
                "uuid": "0f8fad5b-d9cb-469f-a165-70867728950e",
                "port": 8300,
                "mediaFolders": ["D:\\Media"]
            }"#,
        )
        .unwrap();

        let loaded = store.load_or_initialize().unwrap();
        assert_eq!(loaded.source, SettingsSource::Existing);
        assert_eq!(loaded.settings.device_name, "VibeDLNA - Estudio");
        assert_eq!(loaded.settings.uuid, "0f8fad5b-d9cb-469f-a165-70867728950e");
        assert_eq!(loaded.settings.port, 8300);
        assert_eq!(
            loaded.settings.media_folders,
            vec![PathBuf::from(r"D:\Media")]
        );
        assert!(loaded.settings.share_videos);
        assert!(loaded.settings.auto_start_server);
    }

    #[test]
    fn importa_una_sola_vez_la_configuracion_de_winforms() {
        let temp = tempfile::tempdir().unwrap();
        let legacy = temp.path().join("legacy");
        let current = temp.path().join("nuevo");
        fs::create_dir_all(&legacy).unwrap();
        fs::write(
            legacy.join("settings.json"),
            r#"{
                "MediaFolder": "D:\\Peliculas",
                "MediaFolders": ["D:\\Peliculas", "D:\\Series"],
                "DeviceName": "VibeDLNA - Salon",
                "AutoStartServer": false,
                "AutoRescanLibrary": false,
                "ShareVideos": true,
                "ShareAudio": false,
                "ShareImages": true,
                "KeepAwake": true,
                "StartWithWindows": true,
                "MinimizeToTray": false,
                "StartMinimized": false,
                "ThemeMode": "Dark",
                "Port": 8250,
                "Uuid": "0f8fad5b-d9cb-469f-a165-70867728950e"
            }"#,
        )
        .unwrap();
        let store = SettingsStore::with_legacy(&current, &legacy);

        let loaded = store.load_or_initialize().unwrap();
        assert_eq!(loaded.source, SettingsSource::ImportedLegacy);
        assert_eq!(loaded.settings.port, 8250);
        assert_eq!(loaded.settings.device_name, "VibeDLNA - Salon");
        assert_eq!(loaded.settings.uuid, "0f8fad5b-d9cb-469f-a165-70867728950e");
        assert_eq!(loaded.settings.theme, ThemeChoice::Dark);
        assert!(!loaded.settings.share_audio);
        assert!(loaded.settings.share_videos && loaded.settings.share_images);
        assert!(!loaded.settings.auto_start_server);
        assert!(!loaded.settings.auto_scan);
        assert!(loaded.settings.keep_awake && loaded.settings.start_with_windows);
        assert!(!loaded.settings.minimize_to_tray && !loaded.settings.start_minimized);
        assert_eq!(
            loaded.settings.media_folders,
            vec![PathBuf::from(r"D:\Peliculas"), PathBuf::from(r"D:\Series")]
        );
        assert!(store.settings_path().exists());
        let legacy_before = fs::read_to_string(legacy.join("settings.json")).unwrap();

        // Una segunda carga ya usa la configuración nativa, aunque WinForms cambie.
        fs::write(
            legacy.join("settings.json"),
            r#"{"DeviceName": "Otro nombre", "Port": 9999}"#,
        )
        .unwrap();
        let again = store.load_or_initialize().unwrap();
        assert_eq!(again.source, SettingsSource::Existing);
        assert_eq!(again.settings.device_name, "VibeDLNA - Salon");
        assert_eq!(again.settings.port, 8250);
        let _ = legacy_before;
    }

    #[test]
    fn importa_tambien_la_carpeta_unica_antigua() {
        let temp = tempfile::tempdir().unwrap();
        let legacy = temp.path().join("legacy");
        let current = temp.path().join("nuevo");
        fs::create_dir_all(&legacy).unwrap();
        fs::write(
            legacy.join("settings.json"),
            r#"{"MediaFolder": "D:\\Solo", "MediaFolders": [], "ThemeMode": "Light"}"#,
        )
        .unwrap();
        let loaded = SettingsStore::with_legacy(&current, &legacy)
            .load_or_initialize()
            .unwrap();
        assert_eq!(loaded.source, SettingsSource::ImportedLegacy);
        assert_eq!(
            loaded.settings.media_folders,
            vec![PathBuf::from(r"D:\Solo")]
        );
        assert_eq!(loaded.settings.theme, ThemeChoice::Light);
    }

    #[test]
    fn informa_de_un_json_invalido_sin_sobrescribirlo() {
        let temp = tempfile::tempdir().unwrap();
        let store = SettingsStore::isolated(temp.path());
        fs::write(store.settings_path(), "{ esto no es json").unwrap();
        let error = store.load_or_initialize().unwrap_err();
        assert!(matches!(error, SettingsError::Json { .. }));
        assert_eq!(
            fs::read_to_string(store.settings_path()).unwrap(),
            "{ esto no es json"
        );
    }

    #[test]
    fn acepta_un_bom_utf8_en_la_configuracion_nativa() {
        let temp = tempfile::tempdir().unwrap();
        let store = SettingsStore::isolated(temp.path());
        let body = "{\n  \"deviceName\": \"VibeDLNA - Estudio\",\n  \"uuid\": \"0f8fad5b-d9cb-469f-a165-70867728950e\"\n}";
        fs::write(store.settings_path(), format!("\u{feff}{body}")).unwrap();

        let loaded = store.load_or_initialize().unwrap();
        assert_eq!(loaded.source, SettingsSource::Existing);
        assert_eq!(loaded.settings.device_name, "VibeDLNA - Estudio");
        assert_eq!(loaded.settings.uuid, "0f8fad5b-d9cb-469f-a165-70867728950e");
    }

    #[test]
    fn importa_un_legado_con_bom_utf8() {
        let temp = tempfile::tempdir().unwrap();
        let legacy = temp.path().join("legacy");
        let current = temp.path().join("nuevo");
        fs::create_dir_all(&legacy).unwrap();
        let body = r#"{
            "MediaFolder": "D:\\Peliculas",
            "MediaFolders": ["D:\\Peliculas"],
            "DeviceName": "VibeDLNA - Salon",
            "Port": 8210,
            "Uuid": "0f8fad5b-d9cb-469f-a165-70867728950e",
            "ThemeMode": "Dark"
        }"#;
        fs::write(legacy.join("settings.json"), format!("\u{feff}{body}")).unwrap();

        let loaded = SettingsStore::with_legacy(&current, &legacy)
            .load_or_initialize()
            .unwrap();
        assert_eq!(loaded.source, SettingsSource::ImportedLegacy);
        assert_eq!(loaded.settings.port, 8210);
        assert_eq!(loaded.settings.theme, ThemeChoice::Dark);
        assert_eq!(
            loaded.settings.media_folders,
            vec![PathBuf::from(r"D:\Peliculas")]
        );
        assert!(current.join("settings.json").exists());
    }

    #[test]
    fn guardar_y_cargar_conserva_todos_los_campos() {
        let temp = tempfile::tempdir().unwrap();
        let store = SettingsStore::isolated(temp.path());
        let mut settings = AppSettings {
            device_name: "VibeDLNA - Estudio".into(),
            uuid: "0f8fad5b-d9cb-469f-a165-70867728950e".into(),
            port: 8220,
            media_folders: vec![PathBuf::from(r"D:\Media"), PathBuf::from(r"D:\Series")],
            share_videos: true,
            share_audio: false,
            share_images: true,
            auto_scan: false,
            auto_start_server: false,
            keep_awake: true,
            start_with_windows: true,
            minimize_to_tray: false,
            start_minimized: false,
            theme: ThemeChoice::Dark,
        };
        store.save(&settings).unwrap();
        let loaded = store.load_or_initialize().unwrap();
        assert_eq!(loaded.settings, settings);
        assert_eq!(loaded.source, SettingsSource::Existing);
        // El guardado también normaliza antes de escribir en el uso normal.
        settings.port = 0;
        store.save(&settings).unwrap();
        let repaired = store.load_or_initialize().unwrap();
        assert_eq!(repaired.settings.port, 8210);
        assert_eq!(settings_json(&repaired.settings).matches("uuid").count(), 1);
    }

    #[test]
    fn normaliza_igual_que_winforms() {
        let mut settings = AppSettings {
            device_name: "Carpeta DLNA - Sala".into(),
            share_videos: false,
            share_audio: false,
            share_images: false,
            media_folders: vec![
                PathBuf::from(r"  D:\A  "),
                PathBuf::from(r"d:\a"),
                PathBuf::from(""),
                PathBuf::from(r"D:\B"),
            ],
            uuid: " 0f8fad5b-d9cb-469f-a165-70867728950e ".into(),
            port: 0,
            ..AppSettings::default()
        };
        settings.normalize();
        assert_eq!(settings.device_name, "VibeDLNA - Sala");
        assert!(settings.share_videos);
        assert!(!settings.share_audio && !settings.share_images);
        assert_eq!(
            settings.media_folders,
            vec![PathBuf::from(r"D:\A"), PathBuf::from(r"D:\B")]
        );
        assert_eq!(settings.uuid, "0f8fad5b-d9cb-469f-a165-70867728950e");
        assert_eq!(settings.port, 8210);

        let mut english = AppSettings {
            device_name: "Folder DLNA - Estudio".into(),
            ..AppSettings::default()
        };
        english.normalize();
        assert_eq!(english.device_name, "VibeDLNA - Estudio");
    }

    #[test]
    fn importa_la_carpeta_unica_al_principio_si_falta() {
        let temp = tempfile::tempdir().unwrap();
        let legacy = temp.path().join("legacy");
        let current = temp.path().join("nuevo");
        fs::create_dir_all(&legacy).unwrap();
        fs::write(
            legacy.join("settings.json"),
            r#"{
                "MediaFolder": "D:\\Pref",
                "MediaFolders": ["D:\\Otra"],
                "Uuid": "0f8fad5b-d9cb-469f-a165-70867728950e"
            }"#,
        )
        .unwrap();
        let loaded = SettingsStore::with_legacy(&current, &legacy)
            .load_or_initialize()
            .unwrap();
        assert_eq!(
            loaded.settings.media_folders,
            vec![PathBuf::from(r"D:\Pref"), PathBuf::from(r"D:\Otra")]
        );
    }

    #[test]
    fn importa_sin_reordenar_si_la_carpeta_unica_ya_esta() {
        let temp = tempfile::tempdir().unwrap();
        let legacy = temp.path().join("legacy");
        let current = temp.path().join("nuevo");
        fs::create_dir_all(&legacy).unwrap();
        fs::write(
            legacy.join("settings.json"),
            r#"{
                "MediaFolder": "D:\\Segunda",
                "MediaFolders": ["D:\\Primera", "D:\\Segunda"],
                "Uuid": "0f8fad5b-d9cb-469f-a165-70867728950e"
            }"#,
        )
        .unwrap();
        let loaded = SettingsStore::with_legacy(&current, &legacy)
            .load_or_initialize()
            .unwrap();
        assert_eq!(
            loaded.settings.media_folders,
            vec![PathBuf::from(r"D:\Primera"), PathBuf::from(r"D:\Segunda")]
        );
    }

    #[test]
    fn repara_y_persiste_el_uuid_y_las_reglas_al_cargar() {
        let temp = tempfile::tempdir().unwrap();
        let store = SettingsStore::isolated(temp.path());
        fs::write(
            store.settings_path(),
            r#"{
                "deviceName": "Folder DLNA - Estudio",
                "uuid": "",
                "port": 0,
                "mediaFolders": ["D:\\A", "d:\\a"],
                "shareVideos": false,
                "shareAudio": false,
                "shareImages": false
            }"#,
        )
        .unwrap();

        let first = store.load_or_initialize().unwrap();
        assert_eq!(first.source, SettingsSource::Existing);
        assert!(Uuid::parse_str(&first.settings.uuid).is_ok());
        assert_eq!(first.settings.device_name, "VibeDLNA - Estudio");
        assert_eq!(first.settings.port, 8210);
        assert!(first.settings.share_videos);
        assert_eq!(first.settings.media_folders, vec![PathBuf::from(r"D:\A")]);
        assert!(!store.dir().join("settings.json.tmp").exists());

        let on_disk: AppSettings =
            serde_json::from_str(&fs::read_to_string(store.settings_path()).unwrap()).unwrap();
        assert_eq!(on_disk.uuid, first.settings.uuid);
        assert_eq!(on_disk.port, 8210);
        assert!(on_disk.share_videos);
        assert_eq!(on_disk.media_folders, vec![PathBuf::from(r"D:\A")]);

        // El UUID reparado ya está en disco: no cambia en el siguiente arranque.
        let second = store.load_or_initialize().unwrap();
        assert_eq!(second.settings.uuid, first.settings.uuid);
    }

    #[test]
    fn importa_puertos_legados_fuera_de_rango_como_8210() {
        let temp = tempfile::tempdir().unwrap();
        let legacy = temp.path().join("legacy");
        let current = temp.path().join("nuevo");
        fs::create_dir_all(&legacy).unwrap();
        fs::write(
            legacy.join("settings.json"),
            r#"{"Port": -5, "Uuid": "0f8fad5b-d9cb-469f-a165-70867728950e"}"#,
        )
        .unwrap();
        let loaded = SettingsStore::with_legacy(&current, &legacy)
            .load_or_initialize()
            .unwrap();
        assert_eq!(loaded.settings.port, 8210);
    }

    #[test]
    fn persiste_el_uuid_si_falta_en_la_configuracion_nativa() {
        let temp = tempfile::tempdir().unwrap();
        let store = SettingsStore::isolated(temp.path());
        fs::write(
            store.settings_path(),
            r#"{"deviceName": "VibeDLNA - Estudio", "mediaFolders": []}"#,
        )
        .unwrap();

        let first = store.load_or_initialize().unwrap();
        assert!(Uuid::parse_str(&first.settings.uuid).is_ok());
        let on_disk: AppSettings =
            serde_json::from_str(&fs::read_to_string(store.settings_path()).unwrap()).unwrap();
        assert_eq!(on_disk.uuid, first.settings.uuid);

        let second = store.load_or_initialize().unwrap();
        assert_eq!(second.settings.uuid, first.settings.uuid);
    }
}
