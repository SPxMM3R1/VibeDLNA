//! Actualizador nativo de VibeDLNA.
//!
//! Consulta la última release de GitHub con WinHTTP (sin crates HTTP externos),
//! elige solo paquetes de la app nativa y, si el usuario lo pide, descarga,
//! verifica tamaño y SHA-256, extrae el ZIP y lanza un script de PowerShell
//! oculto que reemplaza el ejecutable cuando el proceso termina.
//!
//! Las releases actuales de GitHub son de WinForms (`VibeDLNA-windows.zip`,
//! `VibeDLNA-Setup-*.exe`); por eso el actualizador nativo **no** acepta esos
//! nombres y las muestra como «no contiene un paquete compatible». Los assets
//! previstos para la app nativa son `VibeDLNA-rs-windows.zip`,
//! `VibeDLNA-rs-Setup-*.exe` o `vibedlna.exe`.

use std::cmp::Ordering;
use std::fmt;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;
use sha2::{Digest, Sha256};

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");

const GITHUB_LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/SPxMM3R1/VibeDLNA/releases/latest";
const UPDATE_API_ENV: &str = "VIBEDLNA_RS_UPDATE_API_URL";
const RUST_ZIP_ASSET: &str = "VibeDLNA-rs-windows.zip";
const RUST_SETUP_PREFIX: &str = "VibeDLNA-rs-Setup-";
const RUST_PORTABLE_ASSET: &str = "vibedlna.exe";
const RUST_EXECUTABLE_NAME: &str = "vibedlna.exe";
const ALLOWED_GITHUB_HOSTS: [&str; 4] = [
    "github.com",
    "api.github.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
];
const API_ERROR_MESSAGE: &str = "No se pudo consultar GitHub en este momento.";
const INVALID_TAG_MESSAGE: &str = "La release más reciente de GitHub no tiene una versión válida.";
const INVALID_ASSET_MESSAGE: &str = "La release no tiene un paquete de actualización válido.";
const PREPARE_ERROR_MESSAGE: &str = "No se pudo descargar o preparar la actualización.";
const START_ERROR_MESSAGE: &str = "No se pudo iniciar el actualizador.";
const STARTED_MESSAGE: &str = "Actualización iniciada. VibeDLNA se reiniciará en unos segundos.";

const MAX_API_BYTES: usize = 2 * 1024 * 1024;
const MAX_DOWNLOAD_BYTES: usize = 256 * 1024 * 1024;
const MAX_EXTRACTED_ENTRY_BYTES: u64 = 256 * 1024 * 1024;
const MAX_EXTRACTED_TOTAL_BYTES: u64 = 512 * 1024 * 1024;

// ── Versiones ────────────────────────────────────────────────────────────

/// Versión `major.minor.patch`, como la que usa WinForms (`Version` de 3
/// componentes).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Version {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
}

impl Version {
    pub const fn new(major: u64, minor: u64, patch: u64) -> Self {
        Self {
            major,
            minor,
            patch,
        }
    }

    /// Analiza un tag o versión: `v` opcional, sufijo tras `-` ignorado y de
    /// dos a cuatro componentes numéricos (el cuarto se ignora). Réplica de
    /// `GitHubUpdateService.TryParseVersion`.
    pub fn parse_tag(tag: &str) -> Option<Self> {
        let value = tag.trim();
        if value.is_empty() {
            return None;
        }
        let value = match value.as_bytes().first() {
            Some(b'v' | b'V') => &value[1..],
            _ => value,
        };
        let value = value.split('-').next().unwrap_or(value);
        let parts: Vec<&str> = value.split('.').collect();
        if !(2..=4).contains(&parts.len()) {
            return None;
        }
        let mut numbers = [0u64; 4];
        for (index, part) in parts.iter().enumerate() {
            if part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()) {
                return None;
            }
            // `System.Version` guarda cada componente como Int32 no negativo.
            let parsed = part.parse::<i32>().ok().filter(|value| *value >= 0)?;
            numbers[index] = parsed as u64;
        }
        Some(Self::new(numbers[0], numbers[1], numbers[2]))
    }

    pub fn current() -> Self {
        Self::parse_tag(CURRENT_VERSION).unwrap_or(Self::new(0, 0, 0))
    }
}

impl fmt::Display for Version {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

impl Ord for Version {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch).cmp(&(other.major, other.minor, other.patch))
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

// ── Modelo de release y resultado ────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateCheckState {
    UpToDate,
    Available,
    NoRelease,
    Unavailable,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseAsset {
    pub name: String,
    pub download_url: String,
    pub size: u64,
    pub sha256: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseInfo {
    pub tag_name: String,
    pub version: Version,
    pub name: String,
    pub html_url: String,
    pub asset: Option<ReleaseAsset>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateCheckResult {
    pub state: UpdateCheckState,
    pub current_version: Version,
    pub release: Option<ReleaseInfo>,
    pub message: String,
}

impl UpdateCheckResult {
    pub fn available(&self) -> bool {
        self.state == UpdateCheckState::Available
    }

    /// Frase que acompaña a «Revisado hoy a las HH:mm · …», igual que
    /// `MainForm.BuildUpdateStatus`.
    pub fn status_phrase(&self) -> String {
        match (self.state, self.release.as_ref()) {
            (UpdateCheckState::UpToDate, _) => "estás al día".to_string(),
            (UpdateCheckState::Available, Some(release)) => {
                format!("hay v{} disponible", release.version)
            }
            _ => self.message.clone(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallResult {
    pub started: bool,
    pub message: String,
}

impl InstallResult {
    fn failed(message: impl Into<String>) -> Self {
        Self {
            started: false,
            message: message.into(),
        }
    }

    fn started() -> Self {
        Self {
            started: true,
            message: STARTED_MESSAGE.to_string(),
        }
    }
}

// ── URLs y entorno de QA ─────────────────────────────────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
struct UrlParts {
    scheme: String,
    host: String,
    port: u16,
    path: String,
}

fn parse_url(input: &str) -> Option<UrlParts> {
    let input = input.trim();
    if input.is_empty()
        || input
            .chars()
            .any(|ch| ch.is_control() || ch.is_whitespace())
    {
        return None;
    }
    let (scheme, rest) = input.split_once("://")?;
    let scheme = scheme.to_ascii_lowercase();
    if scheme != "http" && scheme != "https" {
        return None;
    }
    let authority_end = rest.find(['/', '?', '#']).unwrap_or(rest.len());
    let authority = &rest[..authority_end];
    if authority.is_empty() || authority.contains('@') {
        return None;
    }
    let (host, port) = if let Some(bracketed) = authority.strip_prefix('[') {
        let close = bracketed.find(']')?;
        let host = &bracketed[..close];
        let tail = &bracketed[close + 1..];
        let port = if tail.is_empty() {
            None
        } else {
            Some(tail.strip_prefix(':')?.parse::<u16>().ok()?)
        };
        (host.to_ascii_lowercase(), port)
    } else if let Some((host, port_text)) = authority.rsplit_once(':') {
        if host.is_empty() || port_text.is_empty() {
            return None;
        }
        let port = port_text.parse::<u16>().ok()?;
        (host.to_ascii_lowercase(), Some(port))
    } else {
        (authority.to_ascii_lowercase(), None)
    };
    if host.is_empty() {
        return None;
    }
    if port == Some(0) {
        return None;
    }
    let port = port.unwrap_or(if scheme == "https" { 443 } else { 80 });
    let mut path = &rest[authority_end..];
    if let Some(hash) = path.find('#') {
        path = &path[..hash];
    }
    let path = if path.is_empty() {
        "/".to_string()
    } else if path.starts_with('?') {
        format!("/{path}")
    } else if path.starts_with('/') {
        path.to_string()
    } else {
        return None;
    };
    Some(UrlParts {
        scheme,
        host,
        port,
        path,
    })
}

fn is_loopback_host(host: &str) -> bool {
    host.eq_ignore_ascii_case("localhost")
        || host == "127.0.0.1"
        || host == "::1"
        || host == "[::1]"
}

/// En producción solo se aceptan URLs HTTPS de GitHub. En QA se permite HTTP
/// en loopback cuando la URL de la API se redirige a un servidor local.
fn is_allowed_update_url(url: &str, allow_local_http: bool) -> bool {
    let Some(parts) = parse_url(url) else {
        return false;
    };
    if parts.scheme == "https" {
        ALLOWED_GITHUB_HOSTS
            .iter()
            .any(|host| parts.host.eq_ignore_ascii_case(host))
            || (allow_local_http && is_loopback_host(&parts.host))
    } else {
        allow_local_http && is_loopback_host(&parts.host)
    }
}

fn update_api_override() -> Option<String> {
    std::env::var(UPDATE_API_ENV)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn local_http_allowed_for(api_override: Option<&str>) -> bool {
    api_override
        .and_then(parse_url)
        .is_some_and(|parts| parts.scheme == "http" && is_loopback_host(&parts.host))
}

fn local_http_allowed() -> bool {
    local_http_allowed_for(update_api_override().as_deref())
}

fn update_api_url() -> String {
    update_api_override().unwrap_or_else(|| GITHUB_LATEST_RELEASE_URL.to_string())
}

fn request_headers(current: Version, accept: &str) -> String {
    format!("User-Agent: VibeDLNA/{current}\r\nAccept: {accept}\r\n")
}

fn api_headers(current: Version) -> String {
    format!(
        "{}X-GitHub-Api-Version: 2022-11-28\r\n",
        request_headers(current, "application/vnd.github+json")
    )
}

// ── Parseo de la release ─────────────────────────────────────────────────

fn error_result(current: Version, message: &str) -> UpdateCheckResult {
    UpdateCheckResult {
        state: UpdateCheckState::Error,
        current_version: current,
        release: None,
        message: message.to_string(),
    }
}

fn read_string(object: &Value, key: &str) -> String {
    object
        .get(key)
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string()
}

fn read_asset(value: &Value, allow_local_http: bool) -> Option<ReleaseAsset> {
    let name = read_string(value, "name");
    let download_url = read_string(value, "browser_download_url");
    if name.trim().is_empty() || !is_allowed_update_url(&download_url, allow_local_http) {
        return None;
    }
    let size = value
        .get("size")
        .and_then(Value::as_u64)
        .or_else(|| {
            value
                .get("size")
                .and_then(Value::as_i64)
                .filter(|size| *size >= 0)
                .map(|size| size as u64)
        })
        .unwrap_or(0);
    let mut digest = read_string(value, "digest");
    if digest
        .get(..7)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("sha256:"))
    {
        digest = digest[7..].trim().to_string();
    }
    let sha256 = (!digest.trim().is_empty()).then(|| digest.trim().to_string());
    Some(ReleaseAsset {
        name,
        download_url,
        size,
        sha256,
    })
}

fn starts_with_ignore_ascii_case(text: &str, prefix: &str) -> bool {
    text.get(..prefix.len())
        .is_some_and(|head| head.eq_ignore_ascii_case(prefix))
}

fn select_asset(assets: &[Value], allow_local_http: bool) -> Option<ReleaseAsset> {
    let candidates: Vec<ReleaseAsset> = assets
        .iter()
        .filter_map(|asset| read_asset(asset, allow_local_http))
        .collect();
    candidates
        .iter()
        .find(|asset| asset.name.eq_ignore_ascii_case(RUST_ZIP_ASSET))
        .or_else(|| {
            candidates.iter().find(|asset| {
                starts_with_ignore_ascii_case(&asset.name, RUST_SETUP_PREFIX)
                    && asset.name.to_ascii_lowercase().ends_with(".exe")
            })
        })
        .or_else(|| {
            candidates
                .iter()
                .find(|asset| asset.name.eq_ignore_ascii_case(RUST_PORTABLE_ASSET))
        })
        .cloned()
}

/// Interpreta el JSON de `releases/latest` y decide el estado. Es pura para
/// poder probar todos los casos sin red.
pub fn parse_release_json(
    body: &str,
    current: Version,
    allow_local_http: bool,
) -> UpdateCheckResult {
    let Ok(root) = serde_json::from_str::<Value>(body) else {
        return error_result(current, API_ERROR_MESSAGE);
    };
    let tag_name = read_string(&root, "tag_name");
    let Some(version) = Version::parse_tag(&tag_name) else {
        return error_result(current, INVALID_TAG_MESSAGE);
    };
    let name = {
        let name = read_string(&root, "name");
        if name.is_empty() {
            tag_name.clone()
        } else {
            name
        }
    };
    let assets = root
        .get("assets")
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .unwrap_or(&[]);
    let release = ReleaseInfo {
        tag_name,
        version,
        name,
        html_url: read_string(&root, "html_url"),
        asset: select_asset(assets, allow_local_http),
    };
    if release.version <= current {
        return UpdateCheckResult {
            state: UpdateCheckState::UpToDate,
            current_version: current,
            message: format!("VibeDLNA está actualizada (v{current})."),
            release: Some(release),
        };
    }
    if release.asset.is_none() {
        return UpdateCheckResult {
            state: UpdateCheckState::Unavailable,
            current_version: current,
            message: format!(
                "Hay v{}, pero no contiene un paquete compatible.",
                release.version
            ),
            release: Some(release),
        };
    }
    UpdateCheckResult {
        state: UpdateCheckState::Available,
        current_version: current,
        message: format!("Hay una actualización disponible: v{}.", release.version),
        release: Some(release),
    }
}

/// Consulta la última release en GitHub (o en el mock local de QA).
pub fn check_for_update(current: Version) -> UpdateCheckResult {
    let api_url = update_api_url();
    let allow_local_http = local_http_allowed();
    if !is_allowed_update_url(&api_url, allow_local_http) {
        return error_result(current, API_ERROR_MESSAGE);
    }
    let headers = api_headers(current);
    match http_get_bytes(&api_url, &headers, MAX_API_BYTES) {
        Ok((404, _)) => UpdateCheckResult {
            state: UpdateCheckState::NoRelease,
            current_version: current,
            release: None,
            message: "No hay una release publicada todavía.".to_string(),
        },
        Ok((200, body)) => match String::from_utf8(body) {
            Ok(text) => parse_release_json(&text, current, allow_local_http),
            Err(_) => error_result(current, API_ERROR_MESSAGE),
        },
        Ok(_) | Err(_) => error_result(current, API_ERROR_MESSAGE),
    }
}

// ── Descarga e instalación ───────────────────────────────────────────────

fn unique_suffix() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or(0);
    format!("{nanos}-{}", std::process::id())
}

fn sha256_file(path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|error| error.to_string())?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    loop {
        let read = file.read(&mut buffer).map_err(|error| error.to_string())?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
    }
    let digest = hasher.finalize();
    let mut text = String::with_capacity(digest.len() * 2);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(text, "{byte:02x}");
    }
    Ok(text)
}

fn can_write_directory(directory: &Path) -> bool {
    let probe = directory.join(format!(".vibedlna-rs-update-{}.tmp", unique_suffix()));
    match OpenOptions::new().write(true).create_new(true).open(&probe) {
        Ok(_) => {
            let _ = fs::remove_file(&probe);
            true
        }
        Err(_) => {
            let _ = fs::remove_file(&probe);
            false
        }
    }
}

fn find_vibedlna_exe(root: &Path) -> Option<PathBuf> {
    fn visit(directory: &Path, found: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(directory) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(file_type) = entry.file_type() else {
                continue;
            };
            if file_type.is_dir() {
                visit(&path, found);
            } else if file_type.is_file()
                && path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.eq_ignore_ascii_case(RUST_EXECUTABLE_NAME))
            {
                found.push(path);
            }
        }
    }
    let mut found = Vec::new();
    visit(root, &mut found);
    found.into_iter().min_by_key(|path| path.as_os_str().len())
}

/// Descarga el asset, lo verifica y, si procede, lanza el script que sustituye
/// el ejecutable en curso. Debe llamarse desde un hilo que no sea el de UI.
pub fn download_and_start(release: &ReleaseInfo) -> InstallResult {
    let Some(asset) = release.asset.as_ref() else {
        return InstallResult::failed(INVALID_ASSET_MESSAGE);
    };
    if !is_allowed_update_url(&asset.download_url, local_http_allowed()) {
        return InstallResult::failed(INVALID_ASSET_MESSAGE);
    }
    let work_directory = std::env::temp_dir()
        .join("VibeDLNA-rs-Update")
        .join(unique_suffix());
    match prepare_and_start(asset, &work_directory) {
        PrepareOutcome::Started => InstallResult::started(),
        PrepareOutcome::Failed(message) => {
            let _ = fs::remove_dir_all(&work_directory);
            InstallResult::failed(message)
        }
        PrepareOutcome::Unexpected => {
            let _ = fs::remove_dir_all(&work_directory);
            InstallResult::failed(PREPARE_ERROR_MESSAGE)
        }
    }
}

enum PrepareOutcome {
    Started,
    Failed(String),
    Unexpected,
}

fn prepare_and_start(asset: &ReleaseAsset, work_directory: &Path) -> PrepareOutcome {
    let Some(asset_name) = Path::new(&asset.name)
        .file_name()
        .and_then(|name| name.to_str())
        .filter(|name| !name.is_empty() && *name != "." && *name != "..")
    else {
        return PrepareOutcome::Failed(
            "El paquete de actualización no tiene un nombre válido.".to_string(),
        );
    };
    if asset_name != asset.name.as_str() {
        return PrepareOutcome::Failed(
            "El paquete de actualización no tiene un nombre válido.".to_string(),
        );
    }
    if fs::create_dir_all(work_directory).is_err() {
        return PrepareOutcome::Unexpected;
    }
    let download_path = work_directory.join(asset_name);
    let headers = request_headers(Version::current(), "*/*");
    let Ok((status, _)) = http_download_to_file(
        &asset.download_url,
        &headers,
        &download_path,
        MAX_DOWNLOAD_BYTES,
    ) else {
        return PrepareOutcome::Unexpected;
    };
    if !(200..300).contains(&status) {
        return PrepareOutcome::Unexpected;
    }
    let Ok(metadata) = fs::metadata(&download_path) else {
        return PrepareOutcome::Unexpected;
    };
    if asset.size > 0 && metadata.len() != asset.size {
        return PrepareOutcome::Failed(
            "El paquete descargado no coincide con el tamaño publicado.".to_string(),
        );
    }
    if let Some(expected) = asset
        .sha256
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        let Ok(actual) = sha256_file(&download_path) else {
            return PrepareOutcome::Unexpected;
        };
        if !actual.eq_ignore_ascii_case(expected) {
            return PrepareOutcome::Failed(
                "La verificación SHA-256 del paquete falló.".to_string(),
            );
        }
    }
    let lower_name = asset_name.to_ascii_lowercase();
    let started = if lower_name.ends_with(".zip") {
        let extracted_directory = work_directory.join("extracted");
        if extract_zip_safely(&download_path, &extracted_directory).is_err() {
            return PrepareOutcome::Unexpected;
        }
        let Some(executable) = find_vibedlna_exe(&extracted_directory) else {
            return PrepareOutcome::Failed("El ZIP no contiene vibedlna.exe.".to_string());
        };
        launch_portable_updater(&executable, work_directory)
    } else if lower_name.ends_with(".exe") {
        if starts_with_ignore_ascii_case(asset_name, RUST_SETUP_PREFIX) {
            launch_installer(&download_path, work_directory)
        } else {
            launch_portable_updater(&download_path, work_directory)
        }
    } else {
        return PrepareOutcome::Failed("El formato del paquete no es compatible.".to_string());
    };
    if started {
        PrepareOutcome::Started
    } else {
        PrepareOutcome::Failed(START_ERROR_MESSAGE.to_string())
    }
}

fn launch_installer(installer_path: &Path, working_directory: &Path) -> bool {
    #[cfg(windows)]
    {
        std::process::Command::new(installer_path)
            .current_dir(working_directory)
            .spawn()
            .is_ok()
    }
    #[cfg(not(windows))]
    {
        let _ = (installer_path, working_directory);
        false
    }
}

fn launch_portable_updater(source: &Path, work_directory: &Path) -> bool {
    let Ok(target) = std::env::current_exe() else {
        return false;
    };
    let Some(target_directory) = target.parent() else {
        return false;
    };
    if !can_write_directory(target_directory) {
        return false;
    }
    let script_path = work_directory.join("apply-update.ps1");
    if fs::write(&script_path, UPDATE_SCRIPT).is_err() {
        return false;
    }
    let source = fs::canonicalize(source).unwrap_or_else(|_| source.to_path_buf());
    let target = fs::canonicalize(&target).unwrap_or(target);
    let work_directory =
        fs::canonicalize(work_directory).unwrap_or_else(|_| work_directory.to_path_buf());
    // El script borra su propia carpeta de trabajo al final; si PowerShell se
    // ejecutara con esa carpeta como directorio actual, Windows podría impedir
    // eliminarla. Se lanza desde la carpeta padre.
    let run_directory = work_directory
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| work_directory.clone());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let mut command = std::process::Command::new("powershell.exe");
        command
            .current_dir(&run_directory)
            .args([
                "-NoLogo",
                "-NoProfile",
                "-ExecutionPolicy",
                "Bypass",
                "-File",
            ])
            .arg(&script_path)
            .arg("-Source")
            .arg(&source)
            .arg("-Target")
            .arg(&target)
            .arg("-ProcessId")
            .arg(std::process::id().to_string())
            .arg("-WorkDirectory")
            .arg(&work_directory)
            .creation_flags(CREATE_NO_WINDOW);
        command.spawn().is_ok()
    }
    #[cfg(not(windows))]
    {
        let _ = (source, target, script_path, work_directory);
        false
    }
}

const UPDATE_SCRIPT: &str = r#"param(
    [Parameter(Mandatory = $true)][string]$Source,
    [Parameter(Mandatory = $true)][string]$Target,
    [Parameter(Mandatory = $true)][int]$ProcessId,
    [Parameter(Mandatory = $true)][string]$WorkDirectory
)

$ErrorActionPreference = "Stop"

for ($attempt = 0; $attempt -lt 180; $attempt++) {
    $runningProcess = Get-Process -Id $ProcessId -ErrorAction SilentlyContinue
    if ($null -eq $runningProcess) {
        break
    }

    Start-Sleep -Milliseconds 500
}

$copied = $false
for ($attempt = 0; $attempt -lt 30; $attempt++) {
    try {
        Copy-Item -LiteralPath $Source -Destination $Target -Force
        $copied = $true
        break
    }
    catch {
        Start-Sleep -Milliseconds 500
    }
}

if (-not $copied) {
    throw "No se pudo reemplazar vibedlna.exe."
}

$targetDirectory = Split-Path -Parent $Target
Start-Process -FilePath $Target -WorkingDirectory $targetDirectory

try {
    Remove-Item -LiteralPath $WorkDirectory -Recurse -Force -ErrorAction SilentlyContinue
}
catch {
    # La carpeta temporal se puede limpiar más tarde.
}
"#;

// ── ZIP mínimo y seguro ──────────────────────────────────────────────────

const EOCD_SIGNATURE: u32 = 0x0605_4b50;
const CENTRAL_SIGNATURE: u32 = 0x0201_4b50;
const LOCAL_SIGNATURE: u32 = 0x0403_4b50;

fn read_u16(data: &[u8], offset: usize) -> Option<u16> {
    let bytes = data.get(offset..offset + 2)?;
    Some(u16::from_le_bytes([bytes[0], bytes[1]]))
}

fn read_u32(data: &[u8], offset: usize) -> Option<u32> {
    let bytes = data.get(offset..offset + 4)?;
    Some(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
}

fn extract_zip_safely(archive_path: &Path, destination: &Path) -> Result<(), String> {
    let data = fs::read(archive_path).map_err(|error| error.to_string())?;
    if fs::create_dir_all(destination).is_err() {
        return Err("No se pudo crear la carpeta de extracción.".to_string());
    }
    extract_zip_bytes(&data, destination)
}

fn safe_entry_path(root: &Path, name: &str) -> Option<PathBuf> {
    if name.is_empty() || name.contains('\0') {
        return None;
    }
    let normalized = name.replace('\\', "/");
    if normalized.starts_with('/') {
        return None;
    }
    let mut relative = PathBuf::new();
    for part in normalized.split('/') {
        if part.is_empty() {
            continue;
        }
        if part == "." || part == ".." || part.contains(':') {
            return None;
        }
        if part.chars().any(char::is_control) {
            return None;
        }
        relative.push(part);
    }
    if relative.as_os_str().is_empty() {
        return None;
    }
    Some(root.join(relative))
}

fn extract_zip_bytes(data: &[u8], destination: &Path) -> Result<(), String> {
    if data.len() < 22 {
        return Err("ZIP incompleto.".to_string());
    }
    let search_start = data.len().saturating_sub(22 + usize::from(u16::MAX));
    let mut eocd = None;
    for position in (search_start..=data.len() - 22).rev() {
        if read_u32(data, position) == Some(EOCD_SIGNATURE) {
            let comment_length = usize::from(read_u16(data, position + 20).unwrap_or(0));
            if position + 22 + comment_length == data.len() {
                eocd = Some(position);
                break;
            }
        }
    }
    let eocd = eocd.ok_or_else(|| "ZIP sin directorio central.".to_string())?;
    let disk = read_u16(data, eocd + 4).unwrap_or(1);
    let central_disk = read_u16(data, eocd + 6).unwrap_or(1);
    let entries_on_disk = read_u16(data, eocd + 8).unwrap_or(0);
    let total_entries = read_u16(data, eocd + 10).unwrap_or(0);
    let central_size = read_u32(data, eocd + 12).unwrap_or(u32::MAX);
    let central_offset = read_u32(data, eocd + 16).unwrap_or(u32::MAX);
    if disk != 0
        || central_disk != 0
        || entries_on_disk != total_entries
        || total_entries == u16::MAX
        || central_size == u32::MAX
        || central_offset == u32::MAX
    {
        return Err("ZIP multidisco o ZIP64 no compatible.".to_string());
    }
    let central_start = central_offset as usize;
    let central_end = central_start
        .checked_add(central_size as usize)
        .filter(|end| *end <= eocd)
        .ok_or_else(|| "Directorio central fuera del archivo.".to_string())?;

    struct Entry {
        name: String,
        method: u16,
        crc: u32,
        compressed_size: u64,
        uncompressed_size: u64,
        local_offset: u64,
    }
    let mut entries = Vec::with_capacity(usize::from(total_entries));
    let mut cursor = central_start;
    for _ in 0..total_entries {
        if cursor + 46 > central_end || read_u32(data, cursor) != Some(CENTRAL_SIGNATURE) {
            return Err("Entrada central inválida.".to_string());
        }
        let flags = read_u16(data, cursor + 8).unwrap_or(0);
        let method = read_u16(data, cursor + 10).unwrap_or(u16::MAX);
        let crc = read_u32(data, cursor + 16).unwrap_or(0);
        let compressed_size = u64::from(read_u32(data, cursor + 20).unwrap_or(u32::MAX));
        let uncompressed_size = u64::from(read_u32(data, cursor + 24).unwrap_or(u32::MAX));
        let name_length = usize::from(read_u16(data, cursor + 28).unwrap_or(0));
        let extra_length = usize::from(read_u16(data, cursor + 30).unwrap_or(0));
        let comment_length = usize::from(read_u16(data, cursor + 32).unwrap_or(0));
        let disk_start = read_u16(data, cursor + 34).unwrap_or(1);
        let local_offset = u64::from(read_u32(data, cursor + 42).unwrap_or(u32::MAX));
        let name_start = cursor + 46;
        let name_end = name_start
            .checked_add(name_length)
            .filter(|end| *end <= central_end)
            .ok_or_else(|| "Nombre de entrada inválido.".to_string())?;
        let name = String::from_utf8_lossy(&data[name_start..name_end]).into_owned();
        cursor = name_end
            .checked_add(extra_length)
            .and_then(|value| value.checked_add(comment_length))
            .filter(|value| *value <= central_end)
            .ok_or_else(|| "Entrada central fuera del directorio.".to_string())?;
        if flags & 0x0001 != 0 {
            return Err("El ZIP está cifrado.".to_string());
        }
        if method != 0 && method != 8 {
            return Err("Método de compresión no compatible.".to_string());
        }
        if disk_start != 0
            || compressed_size > u64::from(u32::MAX)
            || uncompressed_size > u64::from(u32::MAX)
            || local_offset > u64::from(u32::MAX)
            || compressed_size == u64::from(u32::MAX)
            || uncompressed_size == u64::from(u32::MAX)
            || local_offset == u64::from(u32::MAX)
        {
            return Err("Entrada ZIP no compatible.".to_string());
        }
        entries.push(Entry {
            name,
            method,
            crc,
            compressed_size,
            uncompressed_size,
            local_offset,
        });
    }

    let mut extracted_total: u64 = 0;
    for entry in entries {
        let Some(target) = safe_entry_path(destination, &entry.name) else {
            return Err("El paquete contiene una ruta no válida.".to_string());
        };
        if entry.name.ends_with('/') || entry.name.ends_with('\\') {
            fs::create_dir_all(&target).map_err(|error| error.to_string())?;
            continue;
        }
        if entry.uncompressed_size > MAX_EXTRACTED_ENTRY_BYTES
            || entry.compressed_size > MAX_EXTRACTED_ENTRY_BYTES
        {
            return Err("Una entrada del ZIP es demasiado grande.".to_string());
        }
        extracted_total = extracted_total
            .checked_add(entry.uncompressed_size)
            .filter(|total| *total <= MAX_EXTRACTED_TOTAL_BYTES)
            .ok_or_else(|| "El contenido del ZIP es demasiado grande.".to_string())?;
        let header = entry.local_offset as usize;
        if header + 30 > data.len() || read_u32(data, header) != Some(LOCAL_SIGNATURE) {
            return Err("Cabecera local inválida.".to_string());
        }
        let local_name_length = usize::from(read_u16(data, header + 26).unwrap_or(0));
        let local_extra_length = usize::from(read_u16(data, header + 28).unwrap_or(0));
        let data_start = header
            .checked_add(30)
            .and_then(|value| value.checked_add(local_name_length))
            .and_then(|value| value.checked_add(local_extra_length))
            .ok_or_else(|| "Cabecera local fuera del archivo.".to_string())?;
        let data_end = data_start
            .checked_add(entry.compressed_size as usize)
            .filter(|end| *end <= data.len())
            .ok_or_else(|| "Contenido de entrada fuera del archivo.".to_string())?;
        let compressed = &data[data_start..data_end];
        let mut output = Vec::with_capacity(entry.uncompressed_size.min(16 * 1024 * 1024) as usize);
        match entry.method {
            0 => {
                if compressed.len() as u64 != entry.uncompressed_size {
                    return Err("Tamaño de entrada almacenada incoherente.".to_string());
                }
                output.extend_from_slice(compressed);
            }
            8 => {
                let decoder = flate2::read::DeflateDecoder::new(compressed);
                let limit = entry.uncompressed_size.saturating_add(1);
                decoder
                    .take(limit)
                    .read_to_end(&mut output)
                    .map_err(|error| error.to_string())?;
                if output.len() as u64 != entry.uncompressed_size {
                    return Err("Tamaño de entrada descomprimida incoherente.".to_string());
                }
            }
            _ => return Err("Método de compresión no compatible.".to_string()),
        }
        if crc32fast::hash(&output) != entry.crc {
            return Err("La suma de comprobación de una entrada no coincide.".to_string());
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|error| error.to_string())?;
        }
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&target)
            .map_err(|error| error.to_string())?;
        file.write_all(&output).map_err(|error| error.to_string())?;
    }
    Ok(())
}

// ── WinHTTP ──────────────────────────────────────────────────────────────

#[cfg(windows)]
mod winhttp {
    use std::ffi::c_void;
    use std::ptr;

    use windows_sys::Win32::Foundation::GetLastError;
    use windows_sys::Win32::Networking::WinHttp::{
        WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE, WINHTTP_OPTION_REDIRECT_POLICY,
        WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS, WINHTTP_QUERY_FLAG_NUMBER,
        WINHTTP_QUERY_STATUS_CODE, WinHttpCloseHandle, WinHttpConnect, WinHttpOpen,
        WinHttpOpenRequest, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
        WinHttpSendRequest, WinHttpSetOption, WinHttpSetTimeouts,
    };

    use super::{UrlParts, parse_url};

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn last_error(operation: &str) -> String {
        let code = unsafe { GetLastError() };
        format!("{operation} falló (error {code})")
    }

    /// GET con WinHTTP. Sigue redirecciones (GitHub redirige los assets a
    /// `release-assets.githubusercontent.com`) y entrega el cuerpo por trozos.
    pub fn get<F>(
        url: &str,
        headers: &str,
        max_bytes: usize,
        mut consume: F,
    ) -> Result<(u16, usize), String>
    where
        F: FnMut(&[u8]) -> Result<(), String>,
    {
        let parts: UrlParts = parse_url(url).ok_or_else(|| "URL no válida".to_string())?;
        unsafe {
            let agent = wide("VibeDLNA-rs");
            let session = WinHttpOpen(
                agent.as_ptr(),
                WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                ptr::null(),
                ptr::null(),
                0,
            );
            if session.is_null() {
                return Err(last_error("WinHttpOpen"));
            }
            let result = (|| -> Result<(u16, usize), String> {
                // 45 s como máximo aproximado, repartidos entre fases.
                let _ = WinHttpSetTimeouts(session, 10_000, 15_000, 30_000, 30_000);
                let host = wide(&parts.host);
                let connection = WinHttpConnect(session, host.as_ptr(), parts.port, 0);
                if connection.is_null() {
                    return Err(last_error("WinHttpConnect"));
                }
                let result = (|| -> Result<(u16, usize), String> {
                    let verb = wide("GET");
                    let object = wide(&parts.path);
                    let flags = if parts.scheme == "https" {
                        WINHTTP_FLAG_SECURE
                    } else {
                        0
                    };
                    let request = WinHttpOpenRequest(
                        connection,
                        verb.as_ptr(),
                        object.as_ptr(),
                        ptr::null(),
                        ptr::null(),
                        ptr::null(),
                        flags,
                    );
                    if request.is_null() {
                        return Err(last_error("WinHttpOpenRequest"));
                    }
                    let result = (|| -> Result<(u16, usize), String> {
                        let redirect = WINHTTP_OPTION_REDIRECT_POLICY_ALWAYS;
                        if WinHttpSetOption(
                            request,
                            WINHTTP_OPTION_REDIRECT_POLICY,
                            (&redirect as *const u32).cast(),
                            std::mem::size_of::<u32>() as u32,
                        ) == 0
                        {
                            return Err(last_error("WinHttpSetOption"));
                        }
                        let headers_w = wide(headers);
                        let headers_length = u32::try_from(headers_w.len().saturating_sub(1))
                            .map_err(|_| "Las cabeceras HTTP son demasiado largas.".to_string())?;
                        if WinHttpSendRequest(
                            request,
                            headers_w.as_ptr(),
                            headers_length,
                            ptr::null(),
                            0,
                            0,
                            0,
                        ) == 0
                        {
                            return Err(last_error("WinHttpSendRequest"));
                        }
                        if WinHttpReceiveResponse(request, ptr::null_mut()) == 0 {
                            return Err(last_error("WinHttpReceiveResponse"));
                        }
                        let mut status: u32 = 0;
                        let mut status_length = std::mem::size_of::<u32>() as u32;
                        if WinHttpQueryHeaders(
                            request,
                            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                            ptr::null(),
                            (&mut status as *mut u32).cast(),
                            &mut status_length,
                            ptr::null_mut(),
                        ) == 0
                        {
                            return Err(last_error("WinHttpQueryHeaders"));
                        }
                        let mut buffer = vec![0u8; 64 * 1024];
                        let mut total: usize = 0;
                        loop {
                            let mut read: u32 = 0;
                            if WinHttpReadData(
                                request,
                                buffer.as_mut_ptr().cast::<c_void>(),
                                buffer.len() as u32,
                                &mut read,
                            ) == 0
                            {
                                return Err(last_error("WinHttpReadData"));
                            }
                            if read == 0 {
                                break;
                            }
                            let chunk = &buffer[..read as usize];
                            total = total
                                .checked_add(chunk.len())
                                .filter(|total| *total <= max_bytes)
                                .ok_or_else(|| "La respuesta es demasiado grande.".to_string())?;
                            consume(chunk)?;
                        }
                        let status = u16::try_from(status)
                            .map_err(|_| "Código HTTP no válido.".to_string())?;
                        Ok((status, total))
                    })();
                    WinHttpCloseHandle(request);
                    result
                })();
                WinHttpCloseHandle(connection);
                result
            })();
            WinHttpCloseHandle(session);
            result
        }
    }
}

#[cfg(windows)]
fn http_get_bytes(url: &str, headers: &str, max_bytes: usize) -> Result<(u16, Vec<u8>), String> {
    let mut body = Vec::new();
    let (status, _) = winhttp::get(url, headers, max_bytes, |chunk| {
        body.extend_from_slice(chunk);
        Ok(())
    })?;
    Ok((status, body))
}

#[cfg(not(windows))]
fn http_get_bytes(_url: &str, _headers: &str, _max_bytes: usize) -> Result<(u16, Vec<u8>), String> {
    Err("WinHTTP solo está disponible en Windows.".to_string())
}

#[cfg(windows)]
fn http_download_to_file(
    url: &str,
    headers: &str,
    destination: &Path,
    max_bytes: usize,
) -> Result<(u16, usize), String> {
    let mut file = File::create(destination).map_err(|error| error.to_string())?;
    let (status, total) = winhttp::get(url, headers, max_bytes, |chunk| {
        file.write_all(chunk).map_err(|error| error.to_string())
    })?;
    file.flush().map_err(|error| error.to_string())?;
    Ok((status, total))
}

#[cfg(not(windows))]
fn http_download_to_file(
    _url: &str,
    _headers: &str,
    _destination: &Path,
    _max_bytes: usize,
) -> Result<(u16, usize), String> {
    Err("WinHTTP solo está disponible en Windows.".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release_json(tag: &str, assets: &[(&str, &str, u64, &str)]) -> String {
        let assets: Vec<Value> = assets
            .iter()
            .map(|(name, url, size, digest)| {
                serde_json::json!({
                    "name": name,
                    "browser_download_url": url,
                    "size": size,
                    "digest": digest,
                })
            })
            .collect();
        serde_json::json!({
            "tag_name": tag,
            "name": format!("VibeDLNA {tag}"),
            "html_url": "https://github.com/SPxMM3R1/VibeDLNA/releases/tag/test",
            "assets": assets,
        })
        .to_string()
    }

    const GITHUB: &str = "https://github.com/SPxMM3R1/VibeDLNA/releases/download/v0.2.0";

    #[test]
    fn versiones_con_v_sufijo_y_componentes() {
        assert_eq!(Version::parse_tag("v1.1.1"), Some(Version::new(1, 1, 1)));
        assert_eq!(Version::parse_tag("1.2"), Some(Version::new(1, 2, 0)));
        assert_eq!(
            Version::parse_tag("v2.0.0-beta.1"),
            Some(Version::new(2, 0, 0))
        );
        assert_eq!(
            Version::parse_tag("1.2-beta.1"),
            Some(Version::new(1, 2, 0))
        );
        assert_eq!(Version::parse_tag("1.2.3.4"), Some(Version::new(1, 2, 3)));
        assert_eq!(
            Version::parse_tag("  v0.1.0  "),
            Some(Version::new(0, 1, 0))
        );
        for invalid in ["", "v", "1", "1.x", "1.2.3.4.5", "1..2", "1.2.+3"] {
            assert!(Version::parse_tag(invalid).is_none(), "{invalid}");
        }
        assert!(Version::new(0, 2, 0) > Version::new(0, 1, 9));
        assert_eq!(Version::new(1, 0, 0).to_string(), "1.0.0");
    }

    #[test]
    fn release_de_winforms_no_es_compatible_con_la_app_nativa() {
        let body = release_json(
            "v1.1.1",
            &[
                (
                    "VibeDLNA-Setup-1.1.1.exe",
                    "https://github.com/SPxMM3R1/VibeDLNA/releases/download/v1.1.1/VibeDLNA-Setup-1.1.1.exe",
                    12,
                    "",
                ),
                (
                    "VibeDLNA-windows.zip",
                    "https://github.com/SPxMM3R1/VibeDLNA/releases/download/v1.1.1/VibeDLNA-windows.zip",
                    34,
                    "sha256:aa",
                ),
            ],
        );
        let result = parse_release_json(&body, Version::new(0, 1, 0), false);
        assert_eq!(result.state, UpdateCheckState::Unavailable);
        assert_eq!(
            result.message,
            "Hay v1.1.1, pero no contiene un paquete compatible."
        );
        assert_eq!(result.status_phrase(), result.message);
        assert!(!result.available());
        assert!(result.release.unwrap().asset.is_none());
    }

    #[test]
    fn elige_el_zip_nativo_y_prepara_el_update() {
        let body = release_json(
            "v0.2.0",
            &[
                (
                    "VibeDLNA-windows.zip",
                    "https://github.com/SPxMM3R1/VibeDLNA/releases/download/v0.2.0/VibeDLNA-windows.zip",
                    10,
                    "",
                ),
                (
                    "VibeDLNA-rs-windows.zip",
                    "https://github.com/SPxMM3R1/VibeDLNA/releases/download/v0.2.0/VibeDLNA-rs-windows.zip",
                    1234,
                    "SHA256:ABCDEF",
                ),
                (
                    "vibedlna.exe",
                    "https://github.com/SPxMM3R1/VibeDLNA/releases/download/v0.2.0/vibedlna.exe",
                    99,
                    "",
                ),
            ],
        );
        let result = parse_release_json(&body, Version::new(0, 1, 0), false);
        assert_eq!(result.state, UpdateCheckState::Available);
        assert!(result.available());
        assert_eq!(result.message, "Hay una actualización disponible: v0.2.0.");
        assert_eq!(result.status_phrase(), "hay v0.2.0 disponible");
        let release = result.release.unwrap();
        assert_eq!(release.name, "VibeDLNA v0.2.0");
        assert_eq!(release.version, Version::new(0, 2, 0));
        let asset = release.asset.unwrap();
        assert_eq!(asset.name, "VibeDLNA-rs-windows.zip");
        assert_eq!(asset.size, 1234);
        assert_eq!(asset.sha256.as_deref(), Some("ABCDEF"));
    }

    #[test]
    fn elige_instalador_o_portable_si_no_hay_zip() {
        let setup = release_json(
            "v0.3.0",
            &[(
                "VibeDLNA-rs-Setup-0.3.0.exe",
                &format!("{GITHUB}/VibeDLNA-rs-Setup-0.3.0.exe"),
                55,
                "",
            )],
        );
        let result = parse_release_json(&setup, Version::new(0, 1, 0), false);
        assert_eq!(result.state, UpdateCheckState::Available);
        assert_eq!(
            result.release.unwrap().asset.unwrap().name,
            "VibeDLNA-rs-Setup-0.3.0.exe"
        );

        let portable = release_json(
            "v0.3.0",
            &[("vibedlna.exe", &format!("{GITHUB}/vibedlna.exe"), 77, "")],
        );
        let result = parse_release_json(&portable, Version::new(0, 1, 0), false);
        assert_eq!(result.state, UpdateCheckState::Available);
        assert_eq!(result.release.unwrap().asset.unwrap().name, "vibedlna.exe");
    }

    #[test]
    fn ignora_assets_con_url_no_permitida_y_acepta_loopback_solo_en_qa() {
        let body = release_json(
            "v0.2.0",
            &[(
                "VibeDLNA-rs-windows.zip",
                "http://127.0.0.1:9999/VibeDLNA-rs-windows.zip",
                10,
                "",
            )],
        );
        let production = parse_release_json(&body, Version::new(0, 1, 0), false);
        assert_eq!(production.state, UpdateCheckState::Unavailable);
        let qa = parse_release_json(&body, Version::new(0, 1, 0), true);
        assert_eq!(qa.state, UpdateCheckState::Available);
        assert_eq!(
            qa.release.unwrap().asset.unwrap().download_url,
            "http://127.0.0.1:9999/VibeDLNA-rs-windows.zip"
        );

        let malicious = release_json(
            "v0.2.0",
            &[(
                "VibeDLNA-rs-windows.zip",
                "https://github.com.evil.example/VibeDLNA-rs-windows.zip",
                10,
                "",
            )],
        );
        assert_eq!(
            parse_release_json(&malicious, Version::new(0, 1, 0), true).state,
            UpdateCheckState::Unavailable
        );
    }

    #[test]
    fn estados_de_version_actual_y_errores() {
        let same = release_json(
            "v0.1.0",
            &[(
                "VibeDLNA-rs-windows.zip",
                &format!("{GITHUB}/VibeDLNA-rs-windows.zip"),
                10,
                "",
            )],
        );
        let result = parse_release_json(&same, Version::new(0, 1, 0), false);
        assert_eq!(result.state, UpdateCheckState::UpToDate);
        assert_eq!(result.message, "VibeDLNA está actualizada (v0.1.0).");
        assert_eq!(result.status_phrase(), "estás al día");

        let newer = release_json(
            "v0.1.1",
            &[(
                "VibeDLNA-rs-windows.zip",
                &format!("{GITHUB}/VibeDLNA-rs-windows.zip"),
                10,
                "",
            )],
        );
        assert_eq!(
            parse_release_json(&newer, Version::new(0, 1, 0), false).state,
            UpdateCheckState::Available
        );

        let invalid_tag =
            parse_release_json(&release_json("nightly", &[]), Version::new(0, 1, 0), false);
        assert_eq!(invalid_tag.state, UpdateCheckState::Error);
        assert_eq!(invalid_tag.message, INVALID_TAG_MESSAGE);
        assert_eq!(
            parse_release_json("no es json", Version::new(0, 1, 0), false).message,
            API_ERROR_MESSAGE
        );
    }

    #[test]
    fn urls_permitidas_y_parseo() {
        for url in [
            "https://api.github.com/repos/SPxMM3R1/VibeDLNA/releases/latest",
            "https://github.com/SPxMM3R1/VibeDLNA/releases/download/v1/x.zip?token=1",
            "https://objects.githubusercontent.com/a/b",
            "https://release-assets.githubusercontent.com/a/b",
        ] {
            assert!(is_allowed_update_url(url, false), "{url}");
        }
        for url in [
            "http://github.com/a",
            "https://github.com.evil.example/a",
            "https://example.com/a.zip",
            "file:///C:/a.zip",
            "https://user@github.com/a",
            "not a url",
        ] {
            assert!(!is_allowed_update_url(url, true), "{url}");
        }
        assert!(is_allowed_update_url("http://127.0.0.1:8080/a", false) == false);
        assert!(is_allowed_update_url("http://127.0.0.1:8080/a", true));
        assert!(is_allowed_update_url("http://localhost:8080/a?x=1", true));
        let parts = parse_url("https://api.github.com/repos/x?page=1#frag").unwrap();
        assert_eq!(parts.host, "api.github.com");
        assert_eq!(parts.port, 443);
        assert_eq!(parts.path, "/repos/x?page=1");
        assert!(local_http_allowed_for(Some("http://127.0.0.1:9000/latest")));
        assert!(!local_http_allowed_for(Some("https://api.github.com/x")));
        assert!(!local_http_allowed_for(None));
    }

    fn deflate(data: &[u8]) -> Vec<u8> {
        let mut encoder =
            flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(data).unwrap();
        encoder.finish().unwrap()
    }

    fn build_zip(entries: &[(&str, &[u8], bool)]) -> Vec<u8> {
        let mut archive = Vec::new();
        let mut central = Vec::new();
        for (name, content, compressed) in entries {
            let method: u16 = if *compressed { 8 } else { 0 };
            let payload = if *compressed {
                deflate(content)
            } else {
                content.to_vec()
            };
            let crc = crc32fast::hash(content);
            let offset = archive.len() as u32;
            archive.extend_from_slice(&LOCAL_SIGNATURE.to_le_bytes());
            archive.extend_from_slice(&20u16.to_le_bytes());
            archive.extend_from_slice(&0u16.to_le_bytes());
            archive.extend_from_slice(&method.to_le_bytes());
            archive.extend_from_slice(&0u16.to_le_bytes());
            archive.extend_from_slice(&0u16.to_le_bytes());
            archive.extend_from_slice(&crc.to_le_bytes());
            archive.extend_from_slice(&(payload.len() as u32).to_le_bytes());
            archive.extend_from_slice(&(content.len() as u32).to_le_bytes());
            archive.extend_from_slice(&(name.len() as u16).to_le_bytes());
            archive.extend_from_slice(&0u16.to_le_bytes());
            archive.extend_from_slice(name.as_bytes());
            archive.extend_from_slice(&payload);

            central.extend_from_slice(&CENTRAL_SIGNATURE.to_le_bytes());
            central.extend_from_slice(&20u16.to_le_bytes());
            central.extend_from_slice(&20u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&method.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&crc.to_le_bytes());
            central.extend_from_slice(&(payload.len() as u32).to_le_bytes());
            central.extend_from_slice(&(content.len() as u32).to_le_bytes());
            central.extend_from_slice(&(name.len() as u16).to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u16.to_le_bytes());
            central.extend_from_slice(&0u32.to_le_bytes());
            central.extend_from_slice(&offset.to_le_bytes());
            central.extend_from_slice(name.as_bytes());
        }
        let central_offset = archive.len() as u32;
        archive.extend_from_slice(&central);
        archive.extend_from_slice(&EOCD_SIGNATURE.to_le_bytes());
        archive.extend_from_slice(&0u16.to_le_bytes());
        archive.extend_from_slice(&0u16.to_le_bytes());
        archive.extend_from_slice(&(entries.len() as u16).to_le_bytes());
        archive.extend_from_slice(&(entries.len() as u16).to_le_bytes());
        archive.extend_from_slice(&(central.len() as u32).to_le_bytes());
        archive.extend_from_slice(&central_offset.to_le_bytes());
        archive.extend_from_slice(&0u16.to_le_bytes());
        archive
    }

    #[test]
    fn extrae_zip_con_deflate_y_encuentra_el_ejecutable() {
        let directory = tempfile::tempdir().unwrap();
        let archive = build_zip(&[
            ("VibeDLNA-rs/vibedlna.exe", b"ejecutable de prueba", true),
            ("VibeDLNA-rs/README.txt", b"hola", false),
            ("VibeDLNA-rs/docs/", b"", false),
        ]);
        extract_zip_bytes(&archive, directory.path()).unwrap();
        let executable = find_vibedlna_exe(directory.path()).unwrap();
        assert_eq!(
            fs::read(&executable).unwrap(),
            b"ejecutable de prueba".to_vec()
        );
        assert_eq!(
            fs::read_to_string(directory.path().join("VibeDLNA-rs/README.txt")).unwrap(),
            "hola"
        );
        assert!(directory.path().join("VibeDLNA-rs/docs").is_dir());
    }

    #[test]
    fn rechaza_rutas_zip_inseguras_y_crc_incorrecto() {
        let directory = tempfile::tempdir().unwrap();
        let traversal = build_zip(&[("../fuera.txt", b"malo", false)]);
        assert!(extract_zip_bytes(&traversal, directory.path()).is_err());
        assert!(
            !directory
                .path()
                .parent()
                .unwrap()
                .join("fuera.txt")
                .exists()
        );
        let absolute = build_zip(&[("/absoluto.txt", b"malo", false)]);
        assert!(extract_zip_bytes(&absolute, directory.path()).is_err());
        let windows_path = build_zip(&[("C:\\malo.txt", b"malo", false)]);
        assert!(extract_zip_bytes(&windows_path, directory.path()).is_err());

        let mut corrupt = build_zip(&[("vibedlna.exe", b"contenido", false)]);
        let content_start = 30 + "vibedlna.exe".len();
        corrupt[content_start] ^= 0xFF;
        assert!(extract_zip_bytes(&corrupt, directory.path()).is_err());
    }

    #[test]
    fn sha256_de_archivo_y_script_de_reemplazo() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("abc.bin");
        fs::write(&path, b"abc").unwrap();
        assert_eq!(
            sha256_file(&path).unwrap(),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert!(
            UPDATE_SCRIPT.contains("Copy-Item -LiteralPath $Source -Destination $Target -Force")
        );
        assert!(UPDATE_SCRIPT.contains("Get-Process -Id $ProcessId"));
        assert!(UPDATE_SCRIPT.contains("Remove-Item -LiteralPath $WorkDirectory -Recurse -Force"));
        assert!(UPDATE_SCRIPT.contains("Start-Process -FilePath $Target"));
        assert!(can_write_directory(directory.path()));
    }
}
