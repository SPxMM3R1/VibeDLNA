//! Textos y filas que la interfaz muestra a partir de un escaneo real.
//! Se mantiene separado de Slint para poder probarlo sin abrir ventana.

use chrono::{DateTime, Duration as ChronoDuration, Utc};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use vibedlna_core::activity_log::ActivityKind;
use vibedlna_core::library::{FolderScan, LibraryScan};
use vibedlna_core::settings::{AppSettings, SettingsSource};
use vibedlna_core::viewing::ActivitySnapshot;

pub const MAX_VISIBLE_FOLDERS: usize = 5;
pub const SCANNING_TITLE: &str = "LEYENDO CARPETAS…";
pub const SCANNING_DETAIL: &str =
    "Recorriendo las carpetas configuradas y contando videos, música e imágenes.";
pub const SCANNING_BAY_NOTE: &str = "Leyendo las carpetas configuradas…";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderRowData {
    pub title: String,
    pub detail: String,
    pub summary: String,
    pub status: String,
    pub available: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScanView {
    pub hero_title: String,
    pub hero_detail: String,
    pub bay_note: String,
    pub library_note: String,
    pub rows: Vec<FolderRowData>,
    pub extra_folders: usize,
}

fn plural(count: usize, singular: &str, plural: &str) -> String {
    if count == 1 {
        format!("1 {singular}")
    } else {
        format!("{count} {plural}")
    }
}

fn plural_count(count: usize, singular: &str, plural: &str) -> String {
    if count == 1 {
        format!("1 {singular}")
    } else {
        format!("{count} {plural}")
    }
}

/// Tamaño legible en español, con coma decimal y unidades binarias.
pub fn format_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64;
    let mut unit = 0usize;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    let number = format!("{value:.1}").replace('.', ",");
    format!("{number} {}", UNITS[unit])
}

fn counts_label(counts: &vibedlna_core::library::LibraryCounts) -> String {
    if counts.total_items() == 0 {
        return "Sin medios admitidos".to_string();
    }
    let mut parts = Vec::new();
    if counts.videos > 0 {
        parts.push(plural(counts.videos, "video", "videos"));
    }
    if counts.audio > 0 {
        parts.push(plural(counts.audio, "audio", "audios"));
    }
    if counts.images > 0 {
        parts.push(plural(counts.images, "imagen", "imágenes"));
    }
    parts.push(format_size(counts.bytes));
    parts.join(" · ")
}

pub fn row_from_scan(folder: &FolderScan) -> FolderRowData {
    if !folder.available {
        return FolderRowData {
            title: folder.name.clone(),
            detail: folder.path.display().to_string(),
            summary: folder
                .issue
                .clone()
                .unwrap_or_else(|| "No se pudo leer la carpeta".to_string()),
            status: "SIN ACCESO".to_string(),
            available: false,
        };
    }

    FolderRowData {
        title: folder.name.clone(),
        detail: folder.path.display().to_string(),
        summary: counts_label(&folder.counts),
        status: if folder.counts.skipped > 0 {
            "PARCIAL".to_string()
        } else {
            "LISTA".to_string()
        },
        available: true,
    }
}

/// Construye el estado visible tras un escaneo, antes de superponer el estado
/// real del servidor (`apply_server_feedback`). No oculta carpetas sin acceso.
pub fn summary_for_scan(scan: &LibraryScan) -> ScanView {
    let shared = scan.shared_folder_count();
    let available = scan.available_folder_count();
    let unavailable = shared - available;
    let total = scan.totals.total_items();

    let (hero_title, hero_detail, bay_note) = if total > 0 {
        let folder_noun = if shared == 1 { "carpeta" } else { "carpetas" };
        let mut detail = format!(
            "{} en {} de {} {folder_noun}.",
            plural_count(total, "archivo listo", "archivos listos"),
            available,
            shared
        );
        if unavailable > 0 {
            detail.push_str(&format!(
                " {} sin acceso.",
                plural_count(unavailable, "carpeta", "carpetas")
            ));
        }
        (
            "BIBLIOTECA LISTA".to_string(),
            detail,
            "Escaneo local completado.".to_string(),
        )
    } else if shared == 0 {
        (
            "SIN CARPETAS TODAVÍA".to_string(),
            "Añade una carpeta en la pestaña Carpetas o abre la app con --media <ruta>. También puedes importar la configuración de WinForms.".to_string(),
            "Sin carpetas configuradas; no hay nada que leer.".to_string(),
        )
    } else if available == 0 {
        let detail = if shared == 1 {
            "No se pudo leer la carpeta configurada. Revisa la ruta en la lista de la izquierda."
                .to_string()
        } else {
            format!(
                "No se pudo leer ninguna de las {shared} carpetas configuradas. Revisa las rutas en la lista de la izquierda."
            )
        };
        (
            "CARPETAS SIN ACCESO".to_string(),
            detail,
            "Sin acceso a las carpetas configuradas; no hay nada que leer.".to_string(),
        )
    } else {
        (
            "BIBLIOTECA VACÍA".to_string(),
            format!(
                "Las carpetas leídas ({available} de {shared}) no tienen videos, audios ni imágenes admitidos."
            ),
            "Carpetas leídas; no hay medios admitidos todavía.".to_string(),
        )
    };

    let mut library_note = String::from("Solo lectura, sin abrir archivos.");
    if scan.totals.skipped > 0 {
        library_note.push_str(&format!(
            " {} sin leer.",
            plural_count(scan.totals.skipped, "entrada", "entradas")
        ));
    }
    if unavailable > 0 {
        library_note.push_str(&format!(
            " {} sin acceso.",
            plural_count(unavailable, "carpeta", "carpetas")
        ));
    }
    if shared > MAX_VISIBLE_FOLDERS {
        library_note.push_str(&format!(" Mostrando {MAX_VISIBLE_FOLDERS} de {shared}."));
    }

    let rows = scan
        .folders
        .iter()
        .take(MAX_VISIBLE_FOLDERS)
        .map(row_from_scan)
        .collect();
    ScanView {
        hero_title,
        hero_detail,
        bay_note,
        library_note,
        rows,
        extra_folders: shared.saturating_sub(MAX_VISIBLE_FOLDERS),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ServerFeedback {
    pub active: bool,
    pub address: Option<String>,
    pub can_start: bool,
}

/// Superpone el estado real del servidor DLNA a un `ScanView`: título de
/// emisión, dirección en el detalle, nota de la bahía. No simula nada: si el
/// servidor no está activo, lo dice.
pub fn apply_server_feedback(view: &mut ScanView, server: &ServerFeedback) {
    if server.active {
        if view.hero_title == "BIBLIOTECA LISTA" {
            view.hero_title = "BIBLIOTECA AL AIRE".to_string();
        }
        match server
            .address
            .as_deref()
            .filter(|address| !address.is_empty())
        {
            Some(address) => {
                if !view.hero_detail.is_empty() {
                    view.hero_detail.push(' ');
                }
                view.hero_detail
                    .push_str(&format!("Servidor DLNA/UPnP activo en {address}."));
            }
            None => {
                if !view.hero_detail.is_empty() {
                    view.hero_detail.push(' ');
                }
                view.hero_detail.push_str("Servidor DLNA/UPnP activo.");
            }
        }
        view.bay_note = "Servidor DLNA activo; esperando reproductor.".to_string();
    } else if server.can_start {
        if !view.hero_detail.is_empty() {
            view.hero_detail.push(' ');
            view.hero_detail.push_str("El servidor DLNA está detenido.");
        }
        view.bay_note = "Servidor DLNA detenido; puedes iniciarlo cuando quieras.".to_string();
    } else {
        if view.hero_detail.is_empty() {
            view.hero_detail = "No hay carpetas disponibles para compartir.".to_string();
        }
        view.bay_note = "Sin carpetas disponibles; no hay nada que emitir.".to_string();
    }
}

/// Pie de la app: dónde viven los datos y de dónde salió la configuración.
pub fn data_note(data_dir: &Path, source: Option<SettingsSource>, media_override: bool) -> String {
    let source_label = match source {
        Some(SettingsSource::Existing) => "configuración nativa",
        Some(SettingsSource::ImportedLegacy) => "configuración importada de WinForms",
        Some(SettingsSource::Created) => "configuración nueva",
        None => "configuración no válida; usando valores por defecto",
    };
    let mut note = format!("DATOS · {} · {source_label}", data_dir.display());
    if media_override {
        note.push_str(" · --media (solo esta sesión)");
    }
    note
}

/// Textos de estado vacío de las pantallas de Actividad y Reproductores.
pub const ACTIVITY_EMPTY_SESSION: &str = "Todavía no hay movimientos en esta sesión.";
pub const ACTIVITY_EMPTY_FILTER: &str = "Nada coincide con el filtro.";

/// Línea de la sesión tal como la registra la app (`activity`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionEntry {
    /// Hora local `HH:MM:SS` del momento del registro.
    pub time: String,
    pub kind: ActivityKind,
    pub message: String,
}

/// Fila de la pantalla de Actividad. `tone`: 0 reproduce, 1 navega, 2 servidor,
/// 3 error (la vista elige el color).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityRowData {
    pub time: String,
    pub kind: String,
    pub tone: i32,
    pub message: String,
}

pub fn activity_tone(kind: ActivityKind) -> i32 {
    match kind {
        ActivityKind::Play => 0,
        ActivityKind::Nav => 1,
        ActivityKind::Sys => 2,
        ActivityKind::Err => 3,
    }
}

/// Convierte las líneas de la sesión en filas de la UI.
pub fn activity_rows(entries: &[SessionEntry]) -> Vec<ActivityRowData> {
    entries
        .iter()
        .map(|entry| ActivityRowData {
            time: entry.time.clone(),
            kind: entry.kind.label().to_string(),
            tone: activity_tone(entry.kind),
            message: entry.message.clone(),
        })
        .collect()
}

/// Contador del encabezado del registro: total, o «visibles de total» con
/// filtro/búsqueda activos.
pub fn activity_count_text(visible: usize, total: usize) -> String {
    if total == 0 {
        "SIN MOVIMIENTOS".to_string()
    } else if visible == total {
        if total == 1 {
            "1 MOVIMIENTO".to_string()
        } else {
            format!("{total} MOVIMIENTOS")
        }
    } else {
        format!("{visible} DE {total}")
    }
}

/// Identificador abreviado `4f1c…a92e` (solo si mide 8 caracteres).
pub fn short_player_id(player_id: Option<&str>) -> Option<String> {
    let id = player_id
        .map(str::trim)
        .filter(|id| id.chars().count() == 8)?;
    let first: String = id.chars().take(4).collect();
    let last: String = id.chars().skip(4).collect();
    Some(format!("{first}…{last}"))
}

/// Meta de un reproductor como en WinForms: nombre del dispositivo (si no es
/// igual al modelo) y `uuid` corto o, si no hay id, la IP.
pub fn player_meta(
    device_name: Option<&str>,
    model: Option<&str>,
    player_id: Option<&str>,
    ip: &str,
) -> String {
    let mut parts = Vec::new();
    if let Some(device) = device_name.map(str::trim).filter(|name| !name.is_empty()) {
        let same_as_model = model
            .map(str::trim)
            .is_some_and(|model| model.eq_ignore_ascii_case(device));
        if !same_as_model {
            parts.push(device.to_string());
        }
    }
    if let Some(short) = short_player_id(player_id) {
        parts.push(format!("uuid {short}"));
    } else if !ip.trim().is_empty() {
        parts.push(ip.trim().to_string());
    }
    parts.join(" · ")
}

/// Tiempo relativo en español (`hace un momento`, `hace 5 minutos`…).
pub fn format_ago(when: DateTime<Utc>, now: DateTime<Utc>) -> String {
    let elapsed = now.signed_duration_since(when);
    if elapsed < ChronoDuration::minutes(1) {
        return "hace un momento".to_string();
    }
    if elapsed < ChronoDuration::hours(1) {
        let minutes = elapsed.num_minutes();
        return if minutes == 1 {
            "hace 1 minuto".to_string()
        } else {
            format!("hace {minutes} minutos")
        };
    }
    if elapsed < ChronoDuration::days(1) {
        let hours = elapsed.num_hours();
        return if hours == 1 {
            "hace 1 hora".to_string()
        } else {
            format!("hace {hours} horas")
        };
    }
    if elapsed < ChronoDuration::days(30) {
        let days = elapsed.num_days();
        return if days == 1 {
            "hace 1 día".to_string()
        } else {
            format!("hace {days} días")
        };
    }
    "hace más de un mes".to_string()
}

/// Porcentaje entero con redondeo away-from-zero, como `ViewFormat.Percent`.
pub fn format_percent(percent: f64) -> String {
    let clamped = if percent.is_nan() {
        0.0
    } else {
        percent.clamp(0.0, 100.0)
    };
    format!("{}", clamped.round() as i64)
}

/// Duración `h:mm:ss` o `m:ss` (segundos truncados, nunca negativa).
#[cfg_attr(not(test), allow(dead_code))]
pub fn format_clock(seconds: i64) -> String {
    let total = seconds.max(0);
    let hours = total / 3600;
    let minutes = total % 3600 / 60;
    let seconds = total % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
    }
}

/// Progreso de una reproducción: `1:12:40 de 2:46:00` o `44 %` si falta la
/// duración. Es el mismo formato que `ViewFormat.Progress`.
#[cfg_attr(not(test), allow(dead_code))]
pub fn format_progress(position_ms: Option<i64>, duration_ms: Option<i64>, percent: f64) -> String {
    if let (Some(position), Some(duration)) = (position_ms, duration_ms) {
        if duration > 0 {
            return format!(
                "{} de {}",
                format_clock(position / 1000),
                format_clock(duration / 1000)
            );
        }
    }
    format!("{} %", format_percent(percent))
}

/// Fila de «Vistos en la red».
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlayerRowData {
    pub name: String,
    pub meta: String,
    pub chip: String,
    pub watching: bool,
}

/// Fila de «Seguir viendo».
#[derive(Debug, Clone, PartialEq)]
pub struct ResumeRowData {
    pub title: String,
    pub meta: String,
    pub percent: String,
    pub progress: f32,
}

/// Datos ya formateados de la pantalla de Reproductores.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlayersView {
    pub players: Vec<PlayerRowData>,
    pub resume: Vec<ResumeRowData>,
    pub watching_count: usize,
}

/// Construye las filas de Reproductores a partir de la instantánea real de
/// actividad. Con el servidor detenido no se marca a nadie como «Viendo».
pub fn players_view(
    snapshot: &ActivitySnapshot,
    server_active: bool,
    now: DateTime<Utc>,
) -> PlayersView {
    let watching_keys: HashSet<&str> = if server_active {
        snapshot
            .watching_now
            .iter()
            .map(|watching| watching.client_key.as_str())
            .collect()
    } else {
        HashSet::new()
    };
    let players = snapshot
        .known_players
        .iter()
        .map(|player| {
            let watching = server_active && watching_keys.contains(player.key.as_str());
            PlayerRowData {
                name: player.name.clone(),
                meta: player_meta(
                    player.device_name.as_deref(),
                    player.model.as_deref(),
                    player.player_id.as_deref(),
                    &player.ip,
                ),
                chip: if watching {
                    "Viendo".to_string()
                } else {
                    format_ago(player.last_seen, now)
                },
                watching,
            }
        })
        .collect();
    let resume = snapshot
        .continue_watching
        .iter()
        .map(|entry| {
            let folder = Path::new(&entry.file_path)
                .parent()
                .map(|parent| parent.display().to_string())
                .unwrap_or_default();
            ResumeRowData {
                title: entry.title.clone(),
                meta: format!("{folder} · en {}", entry.player_name),
                percent: format!("{} %", format_percent(entry.percent)),
                progress: (entry.percent.clamp(0.0, 100.0) / 100.0) as f32,
            }
        })
        .collect();
    PlayersView {
        players,
        resume,
        watching_count: if server_active {
            snapshot.watching_now.len()
        } else {
            0
        },
    }
}

/// Resultado de añadir una carpeta a la configuración.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AddFolderOutcome {
    Added,
    Duplicate,
    Empty,
}

/// Añade una carpeta a `media_folders` sin duplicar (comparación sin distinguir
/// mayúsculas, como WinForms). No toca el disco ni guarda la configuración.
pub fn add_media_folder(settings: &mut AppSettings, folder: &Path) -> AddFolderOutcome {
    let text = folder.to_string_lossy();
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return AddFolderOutcome::Empty;
    }
    let duplicate = settings
        .media_folders
        .iter()
        .any(|existing| existing.to_string_lossy().eq_ignore_ascii_case(trimmed));
    if duplicate {
        return AddFolderOutcome::Duplicate;
    }
    settings.media_folders.push(PathBuf::from(trimmed));
    AddFolderOutcome::Added
}

/// Quita una carpeta de `media_folders` (comparación sin mayúsculas). Devuelve
/// si había alguna coincidencia.
pub fn remove_media_folder(settings: &mut AppSettings, folder: &Path) -> bool {
    let target = folder.to_string_lossy();
    let before = settings.media_folders.len();
    settings
        .media_folders
        .retain(|existing| !existing.to_string_lossy().eq_ignore_ascii_case(&target));
    settings.media_folders.len() != before
}

/// Tipo de archivo compartido (píldoras de «Qué se comparte»).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShareKind {
    Videos,
    Audio,
    Images,
}

pub fn share_enabled(settings: &AppSettings, kind: ShareKind) -> bool {
    match kind {
        ShareKind::Videos => settings.share_videos,
        ShareKind::Audio => settings.share_audio,
        ShareKind::Images => settings.share_images,
    }
}

/// Activa o desactiva un tipo de archivo. Devuelve `false` sin cambiar nada si
/// se intenta apagar el último tipo activo (como WinForms).
pub fn set_share_enabled(settings: &mut AppSettings, kind: ShareKind, enabled: bool) -> bool {
    const KINDS: [ShareKind; 3] = [ShareKind::Videos, ShareKind::Audio, ShareKind::Images];
    if !enabled && share_enabled(settings, kind) {
        let another_enabled = KINDS
            .iter()
            .any(|other| *other != kind && share_enabled(settings, *other));
        if !another_enabled {
            return false;
        }
    }
    match kind {
        ShareKind::Videos => settings.share_videos = enabled,
        ShareKind::Audio => settings.share_audio = enabled,
        ShareKind::Images => settings.share_images = enabled,
    }
    true
}

/// Fila de la pantalla Carpetas. `tone`: 0 lista, 1 aviso/sin escanear,
/// 2 sin acceso.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderPageRowData {
    pub path: String,
    pub name: String,
    pub meta: String,
    pub chip: String,
    pub tone: i32,
}

/// Construye las filas de Carpetas a partir de las carpetas configuradas y del
/// último escaneo (si todavía no hay escaneo, comprueba la existencia en disco).
pub fn folders_view(folders: &[PathBuf], scan: Option<&LibraryScan>) -> Vec<FolderPageRowData> {
    folders
        .iter()
        .map(|folder| {
            let path_text = folder.display().to_string();
            let scanned = scan.and_then(|scan| {
                scan.folders
                    .iter()
                    .find(|item| item.path.to_string_lossy().eq_ignore_ascii_case(&path_text))
            });
            if let Some(item) = scanned {
                if item.available {
                    let (chip, tone) = if item.counts.skipped > 0 {
                        ("PARCIAL".to_string(), 1)
                    } else {
                        ("LISTA".to_string(), 0)
                    };
                    return FolderPageRowData {
                        path: path_text.clone(),
                        name: item.name.clone(),
                        meta: format!("{} · {}", path_text, counts_label(&item.counts)),
                        chip,
                        tone,
                    };
                }
                return FolderPageRowData {
                    path: path_text.clone(),
                    name: item.name.clone(),
                    meta: format!(
                        "{} · {}",
                        path_text,
                        item.issue
                            .as_deref()
                            .unwrap_or("No se pudo leer la carpeta.")
                    ),
                    chip: "SIN ACCESO".to_string(),
                    tone: 2,
                };
            }
            let name = folder
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_else(|| path_text.clone());
            let available = folder.is_dir();
            FolderPageRowData {
                path: path_text.clone(),
                name,
                meta: if available {
                    format!("{path_text} · Aún sin escanear.")
                } else {
                    format!("{path_text} · La carpeta no está disponible.")
                },
                chip: if available {
                    "SIN ESCANEAR"
                } else {
                    "NO DISPONIBLE"
                }
                .to_string(),
                tone: if available { 1 } else { 2 },
            }
        })
        .collect()
}

/// Resultado de validar el nombre del servidor escrito en Opciones.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceNameChange {
    Empty,
    Unchanged,
    Changed,
}

/// Recorta el nombre y decide si cambia. Un nombre vacío no se acepta y uno
/// igual al actual (sin espacios sobrantes) no necesita guardarse.
pub fn normalize_device_name(current: &str, input: &str) -> (DeviceNameChange, String) {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return (DeviceNameChange::Empty, current.to_string());
    }
    if trimmed == current {
        return (DeviceNameChange::Unchanged, current.to_string());
    }
    (DeviceNameChange::Changed, trimmed.to_string())
}

// ── Paleta de comandos (Ctrl+K) ──────────────────────────────────────────

/// Un comando de la paleta: metadatos para buscar y mostrar. La acción real
/// vive en `main.rs`, indexada por `id`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommandItem {
    pub id: &'static str,
    pub group: &'static str,
    pub title: String,
    pub keywords: &'static str,
}

/// Catálogo fijo de secciones y acciones implementadas. Los títulos que
/// dependen del estado se resuelven al abrir o refrescar la paleta.
pub fn command_catalog(server_active: bool, dark_theme: bool) -> Vec<CommandItem> {
    vec![
        CommandItem {
            id: "nav.inicio",
            group: "Ir",
            title: "Inicio".to_string(),
            keywords: "inicio hogar principal resumen estado servidor home",
        },
        CommandItem {
            id: "nav.carpetas",
            group: "Ir",
            title: "Carpetas".to_string(),
            keywords: "carpetas biblioteca archivos compartir videos musica imagenes",
        },
        CommandItem {
            id: "nav.reproductores",
            group: "Ir",
            title: "Reproductores".to_string(),
            keywords: "reproductores television tv equipos clientes players dispositivos",
        },
        CommandItem {
            id: "nav.actividad",
            group: "Ir",
            title: "Actividad".to_string(),
            keywords: "actividad registro historial log eventos movimientos",
        },
        CommandItem {
            id: "nav.opciones",
            group: "Ir",
            title: "Opciones".to_string(),
            keywords: "opciones ajustes configuracion preferencias settings",
        },
        CommandItem {
            id: "server.toggle",
            group: "Servidor",
            title: if server_active {
                "Detener servidor".to_string()
            } else {
                "Iniciar servidor".to_string()
            },
            keywords: if server_active {
                "servidor detener apagar parar stop"
            } else {
                "servidor encender iniciar prender compartir start"
            },
        },
        CommandItem {
            id: "server.rescan",
            group: "Servidor",
            title: "Reescanear biblioteca".to_string(),
            keywords: "reescanear escanear actualizar biblioteca archivos",
        },
        CommandItem {
            id: "server.copy",
            group: "Servidor",
            title: "Copiar dirección".to_string(),
            keywords: "copiar direccion url enlace servidor",
        },
        CommandItem {
            id: "folders.add",
            group: "Servidor",
            title: "Añadir carpeta".to_string(),
            keywords: "agregar anadir carpeta compartir biblioteca",
        },
        CommandItem {
            id: "app.theme",
            group: "Sistema",
            title: if dark_theme {
                "Cambiar a tema claro".to_string()
            } else {
                "Cambiar a tema oscuro".to_string()
            },
            keywords: if dark_theme {
                "tema claro apariencia color cambiar aclarar"
            } else {
                "tema oscuro apariencia color cambiar oscurecer"
            },
        },
        CommandItem {
            id: "app.updates",
            group: "Sistema",
            title: "Buscar actualizaciones".to_string(),
            keywords: "buscar actualizaciones actualizar version github update",
        },
    ]
}

/// Minúsculas, sin acentos latinos ni marcas combinables y con los espacios
/// colapsados. Cubre el español y las letras acentuadas habituales del
/// catálogo sin depender de tablas Unicode externas.
pub fn normalize_command_query(text: &str) -> String {
    let mut out = String::new();
    let mut pending_space = false;
    for ch in text.chars().flat_map(|ch| ch.to_lowercase()) {
        if is_combining_mark(ch) {
            continue;
        }
        if ch.is_whitespace() {
            if !out.is_empty() {
                pending_space = true;
            }
            continue;
        }
        if pending_space {
            out.push(' ');
            pending_space = false;
        }
        if let Some(folded) = fold_latin_char(ch) {
            out.push_str(folded);
        } else {
            out.push(ch);
        }
    }
    out
}

fn is_combining_mark(ch: char) -> bool {
    matches!(
        ch as u32,
        0x0300..=0x036F | 0x1AB0..=0x1AFF | 0x1DC0..=0x1DFF | 0x20D0..=0x20FF | 0xFE20..=0xFE2F
    )
}

fn fold_latin_char(ch: char) -> Option<&'static str> {
    Some(match ch {
        'á' | 'à' | 'ä' | 'â' | 'ã' | 'å' | 'ā' | 'ă' | 'ą' => "a",
        'é' | 'è' | 'ë' | 'ê' | 'ē' | 'ĕ' | 'ė' | 'ę' | 'ě' => "e",
        'í' | 'ì' | 'ï' | 'î' | 'ī' | 'ĭ' | 'į' | 'ı' => "i",
        'ó' | 'ò' | 'ö' | 'ô' | 'õ' | 'ø' | 'ō' | 'ŏ' | 'ő' => "o",
        'ú' | 'ù' | 'ü' | 'û' | 'ū' | 'ŭ' | 'ů' | 'ű' | 'ų' => "u",
        'ñ' | 'ń' | 'ņ' | 'ň' => "n",
        'ç' | 'ć' | 'ĉ' | 'ċ' | 'č' => "c",
        'ý' | 'ÿ' | 'ŷ' => "y",
        'ź' | 'ż' | 'ž' => "z",
        'ł' => "l",
        'ß' => "ss",
        'æ' => "ae",
        'œ' => "oe",
        'ð' => "d",
        'þ' => "th",
        _ => return None,
    })
}

/// Filtra por todos los términos (AND) y ordena por cercanía al título,
/// conservando el orden del catálogo en los empates. Réplica de
/// `CommandSearch` de WinForms.
pub fn filter_commands(commands: &[CommandItem], query: &str) -> Vec<CommandItem> {
    let normalized = normalize_command_query(query);
    if normalized.is_empty() {
        return commands.to_vec();
    }
    let tokens: Vec<&str> = normalized.split(' ').collect();
    let mut matches: Vec<(usize, i32)> = Vec::new();
    for (index, item) in commands.iter().enumerate() {
        let title = normalize_command_query(&item.title);
        let keywords = normalize_command_query(item.keywords);
        let group = normalize_command_query(item.group);
        let title_words: Vec<&str> = title.split(' ').collect();
        let keyword_words: Vec<&str> = keywords.split(' ').collect();
        let mut score = 0;
        let mut matches_all = true;
        for token in &tokens {
            let token_score = score_command_token(
                token,
                &title,
                &title_words,
                &keywords,
                &keyword_words,
                &group,
            );
            if token_score == 0 {
                matches_all = false;
                break;
            }
            score += token_score;
        }
        if matches_all {
            matches.push((index, score));
        }
    }
    matches.sort_by(|left, right| right.1.cmp(&left.1).then(left.0.cmp(&right.0)));
    matches
        .into_iter()
        .map(|(index, _)| commands[index].clone())
        .collect()
}

fn score_command_token(
    token: &str,
    title: &str,
    title_words: &[&str],
    keywords: &str,
    keyword_words: &[&str],
    group: &str,
) -> i32 {
    if title == token {
        120
    } else if title.starts_with(token) {
        80
    } else if title_words.iter().any(|word| word.starts_with(token)) {
        55
    } else if token.chars().count() >= 4 && title.contains(token) {
        35
    } else if keyword_words.iter().any(|word| word.starts_with(token)) {
        25
    } else if token.chars().count() >= 4 && keywords.contains(token) {
        12
    } else if group.contains(token) {
        8
    } else {
        0
    }
}

/// Fila lista para pintar la paleta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PaletteRowData {
    pub id: String,
    pub group: String,
    pub title: String,
    pub selected: bool,
}

/// Convierte los comandos filtrados en filas con la selección actual. El
/// índice fuera de rango no marca ninguna fila.
pub fn palette_rows(commands: &[CommandItem], selected: usize) -> Vec<PaletteRowData> {
    commands
        .iter()
        .enumerate()
        .map(|(index, item)| PaletteRowData {
            id: item.id.to_string(),
            group: item.group.to_uppercase(),
            title: item.title.clone(),
            selected: index == selected,
        })
        .collect()
}

/// Mueve la selección con límites (sin dar la vuelta), como WinForms.
pub fn palette_move_selection(current: usize, visible: usize, delta: isize) -> usize {
    if visible == 0 {
        return 0;
    }
    let max = visible - 1;
    let current = current.min(max) as isize;
    (current + delta).clamp(0, max as isize) as usize
}

/// Contador del pie: «9 COMANDOS» o «2 DE 9 COMANDOS».
pub fn palette_count_text(visible: usize, total: usize) -> String {
    if total == 0 {
        return "SIN COMANDOS".to_string();
    }
    let noun = if total == 1 { "COMANDO" } else { "COMANDOS" };
    if visible == total {
        format!("{total} {noun}")
    } else {
        format!("{visible} DE {total} {noun}")
    }
}

/// Título del estado vacío: distingue catálogo vacío de una búsqueda sin
/// resultados.
pub fn palette_empty_title(query: &str, total: usize) -> String {
    if total == 0 {
        "No hay comandos disponibles.".to_string()
    } else {
        format!("Sin resultados para «{}»", query.trim())
    }
}

/// Política de «mantener despierto»: solo con el ajuste activo y mientras
/// haya al menos un reproductor viendo algo en este momento.
pub fn keep_awake_wanted(keep_awake: bool, watching_count: usize) -> bool {
    keep_awake && watching_count > 0
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    use vibedlna_core::library::{FolderScan, LibraryCounts, LibraryScan};

    fn available(name: &str, videos: usize, audio: usize, images: usize, bytes: u64) -> FolderScan {
        FolderScan {
            path: PathBuf::from(format!(r"D:\{name}")),
            key: "0123456789abcdef".into(),
            name: name.into(),
            available: true,
            counts: LibraryCounts {
                videos,
                audio,
                images,
                bytes,
                skipped: 0,
            },
            issue: None,
        }
    }

    fn unavailable(name: &str, issue: &str) -> FolderScan {
        FolderScan {
            path: PathBuf::from(format!(r"D:\{name}")),
            key: "fedcba9876543210".into(),
            name: name.into(),
            available: false,
            counts: LibraryCounts::default(),
            issue: Some(issue.into()),
        }
    }

    fn library(folders: Vec<FolderScan>) -> LibraryScan {
        let mut totals = LibraryCounts::default();
        for folder in &folders {
            totals.add(&folder.counts);
        }
        LibraryScan { folders, totals }
    }

    #[test]
    fn formatea_tamanos_en_espanol() {
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(1023), "1023 B");
        assert_eq!(format_size(1024), "1,0 KB");
        assert_eq!(format_size(1536), "1,5 KB");
        assert_eq!(format_size(1024 * 1024), "1,0 MB");
        assert_eq!(format_size(3 * 1024 * 1024 * 1024 / 2), "1,5 GB");
    }

    #[test]
    fn fila_disponible_resume_conteos_y_tamano() {
        let row = row_from_scan(&available("Peliculas", 3, 1, 2, 2048));
        assert_eq!(row.title, "Peliculas");
        assert_eq!(row.detail, r"D:\Peliculas");
        assert_eq!(row.summary, "3 videos · 1 audio · 2 imágenes · 2,0 KB");
        assert_eq!(row.status, "LISTA");
        assert!(row.available);
    }

    #[test]
    fn fila_disponible_sin_medios_lo_dice() {
        let row = row_from_scan(&available("Vacia", 0, 0, 0, 0));
        assert_eq!(row.summary, "Sin medios admitidos");
        assert_eq!(row.status, "LISTA");
    }

    #[test]
    fn fila_disponible_parcial_avisa_de_entradas_sin_leer() {
        let mut folder = available("Peliculas", 1, 0, 0, 1024);
        folder.counts.skipped = 2;
        let row = row_from_scan(&folder);
        assert_eq!(row.status, "PARCIAL");
        assert!(row.available);
    }

    #[test]
    fn fila_no_disponible_explica_el_problema() {
        let row = row_from_scan(&unavailable("Ausente", "No se encontró la carpeta"));
        assert_eq!(row.title, "Ausente");
        assert_eq!(row.detail, r"D:\Ausente");
        assert_eq!(row.summary, "No se encontró la carpeta");
        assert_eq!(row.status, "SIN ACCESO");
        assert!(!row.available);
    }

    #[test]
    fn resumen_sin_carpetas_invita_a_usar_media() {
        let view = summary_for_scan(&library(vec![]));
        assert_eq!(view.hero_title, "SIN CARPETAS TODAVÍA");
        assert!(view.hero_detail.contains("--media <ruta>"));
        assert!(view.bay_note.contains("Sin carpetas"));
        assert_eq!(view.library_note, "Solo lectura, sin abrir archivos.");
        assert!(view.rows.is_empty());
        assert_eq!(view.extra_folders, 0);
    }

    #[test]
    fn resumen_listo_con_una_carpeta_ausente() {
        let view = summary_for_scan(&library(vec![
            available("Peliculas", 2, 1, 0, 2048),
            unavailable("Musica", "No se encontró la carpeta"),
        ]));
        assert_eq!(view.hero_title, "BIBLIOTECA LISTA");
        assert_eq!(
            view.hero_detail,
            "3 archivos listos en 1 de 2 carpetas. 1 carpeta sin acceso."
        );
        assert_eq!(view.bay_note, "Escaneo local completado.");
        assert!(view.library_note.contains("1 carpeta sin acceso."));
        assert_eq!(view.rows.len(), 2);
        assert_eq!(view.extra_folders, 0);
    }

    #[test]
    fn resumen_concuerda_en_singular() {
        let view = summary_for_scan(&library(vec![available("Cine", 1, 0, 0, 1024)]));
        assert_eq!(view.hero_detail, "1 archivo listo en 1 de 1 carpeta.");
    }

    #[test]
    fn resumen_todo_sin_acceso() {
        let view = summary_for_scan(&library(vec![
            unavailable("Cine", "No se encontró la carpeta"),
            unavailable("Series", "Sin permiso para leer la carpeta"),
        ]));
        assert_eq!(view.hero_title, "CARPETAS SIN ACCESO");
        assert!(view.hero_detail.contains("ninguna de las 2 carpetas"));
        assert!(view.bay_note.contains("Sin acceso"));
        assert!(view.library_note.contains("2 carpetas sin acceso."));
    }

    #[test]
    fn resumen_carpetas_leidas_sin_medios() {
        let view = summary_for_scan(&library(vec![
            available("Vacia", 0, 0, 0, 0),
            unavailable("Ausente", "No se encontró la carpeta"),
        ]));
        assert_eq!(view.hero_title, "BIBLIOTECA VACÍA");
        assert!(view.hero_detail.contains("(1 de 2)"));
        assert!(view.library_note.contains("1 carpeta sin acceso."));
    }

    #[test]
    fn resumen_limita_la_lista_y_lo_advierte() {
        let folders = (1..=7)
            .map(|index| available(&format!("Carpeta {index}"), 0, 0, 0, 0))
            .collect();
        let view = summary_for_scan(&library(folders));
        assert_eq!(view.rows.len(), MAX_VISIBLE_FOLDERS);
        assert_eq!(view.extra_folders, 2);
        assert!(view.library_note.contains("Mostrando 5 de 7."));
    }

    #[test]
    fn resumen_suma_entradas_sin_leer() {
        let mut folder = available("Cine", 1, 0, 0, 1024);
        folder.counts.skipped = 3;
        let view = summary_for_scan(&library(vec![folder]));
        assert!(view.library_note.contains("3 entradas sin leer."));
    }

    #[test]
    fn servidor_activo_pone_la_biblioteca_al_aire_con_direccion() {
        let mut view = summary_for_scan(&library(vec![available("Cine", 2, 0, 0, 4096)]));
        apply_server_feedback(
            &mut view,
            &ServerFeedback {
                active: true,
                address: Some("http://192.168.1.20:8210".into()),
                can_start: true,
            },
        );
        assert_eq!(view.hero_title, "BIBLIOTECA AL AIRE");
        assert_eq!(
            view.hero_detail,
            "2 archivos listos en 1 de 1 carpeta. Servidor DLNA/UPnP activo en http://192.168.1.20:8210."
        );
        assert_eq!(
            view.bay_note,
            "Servidor DLNA activo; esperando reproductor."
        );
    }

    #[test]
    fn servidor_detenido_con_carpetas_se_puede_iniciar() {
        let mut view = summary_for_scan(&library(vec![available("Cine", 2, 0, 0, 4096)]));
        apply_server_feedback(
            &mut view,
            &ServerFeedback {
                active: false,
                address: None,
                can_start: true,
            },
        );
        assert_eq!(view.hero_title, "BIBLIOTECA LISTA");
        assert_eq!(
            view.hero_detail,
            "2 archivos listos en 1 de 1 carpeta. El servidor DLNA está detenido."
        );
        assert_eq!(
            view.bay_note,
            "Servidor DLNA detenido; puedes iniciarlo cuando quieras."
        );
    }

    #[test]
    fn sin_carpetas_no_se_ofrece_iniciar_servidor() {
        let mut view = summary_for_scan(&library(vec![]));
        apply_server_feedback(
            &mut view,
            &ServerFeedback {
                active: false,
                address: None,
                can_start: false,
            },
        );
        assert_eq!(view.hero_title, "SIN CARPETAS TODAVÍA");
        assert!(view.hero_detail.contains("--media <ruta>"));
        assert_eq!(
            view.bay_note,
            "Sin carpetas disponibles; no hay nada que emitir."
        );
    }

    #[test]
    fn nota_de_datos_indica_origen_y_override() {
        let dir = Path::new(r"C:\Users\Prueba\AppData\Roaming\VibeDLNA-rs");
        let note = data_note(dir, Some(SettingsSource::ImportedLegacy), true);
        assert!(note.contains(r"C:\Users\Prueba\AppData\Roaming\VibeDLNA-rs"));
        assert!(note.contains("configuración importada de WinForms"));
        assert!(note.contains("--media (solo esta sesión)"));
        let new_note = data_note(dir, Some(SettingsSource::Created), false);
        assert!(new_note.contains("configuración nueva"));
        assert!(!new_note.contains("--media"));
        let broken = data_note(dir, None, false);
        assert!(broken.contains("configuración no válida"));
    }

    #[test]
    fn formatos_de_reloj_porcentaje_y_progreso() {
        assert_eq!(format_clock(0), "0:00");
        assert_eq!(format_clock(65), "1:05");
        assert_eq!(format_clock(4 * 3600 + 5 * 60 + 2), "4:05:02");
        assert_eq!(format_clock(-3), "0:00");

        assert_eq!(format_percent(49.7), "50");
        assert_eq!(format_percent(49.4), "49");
        assert_eq!(format_percent(49.5), "50");
        assert_eq!(format_percent(-5.0), "0");
        assert_eq!(format_percent(150.0), "100");
        assert_eq!(format_percent(95.0), "95");
        assert_eq!(format_percent(f64::NAN), "0");

        assert_eq!(
            format_progress(Some(4_360_000), Some(9_960_000), 43.7),
            "1:12:40 de 2:46:00"
        );
        assert_eq!(format_progress(Some(500), Some(1000), 50.0), "0:00 de 0:01");
        assert_eq!(format_progress(None, Some(1000), 44.2), "44 %");
        assert_eq!(format_progress(Some(1000), Some(0), 44.2), "44 %");
        assert_eq!(format_progress(Some(1000), None, 0.0), "0 %");
    }

    #[test]
    fn tiempo_relativo_como_winforms() {
        let now = chrono::TimeZone::timestamp_opt(&Utc, 1_800_000_000, 0)
            .single()
            .unwrap();
        let ago = |seconds: i64| format_ago(now - ChronoDuration::seconds(seconds), now);
        assert_eq!(ago(0), "hace un momento");
        assert_eq!(ago(30), "hace un momento");
        assert_eq!(ago(-10), "hace un momento");
        assert_eq!(ago(60), "hace 1 minuto");
        assert_eq!(ago(5 * 60 + 59), "hace 5 minutos");
        assert_eq!(ago(59 * 60 + 59), "hace 59 minutos");
        assert_eq!(ago(3600), "hace 1 hora");
        assert_eq!(ago(3 * 3600 + 59 * 60), "hace 3 horas");
        assert_eq!(ago(24 * 3600), "hace 1 día");
        assert_eq!(ago(10 * 24 * 3600), "hace 10 días");
        assert_eq!(ago(30 * 24 * 3600), "hace más de un mes");
    }

    #[test]
    fn meta_de_reproductor_y_id_abreviado() {
        assert_eq!(short_player_id(None), None);
        assert_eq!(short_player_id(Some("abc")), None);
        assert_eq!(
            short_player_id(Some("4f1ca92e")),
            Some("4f1c…a92e".to_string())
        );
        assert_eq!(
            player_meta(
                Some("Living"),
                Some("Hisense 65A6"),
                Some("4f1ca92e"),
                "192.168.1.34"
            ),
            "Living · uuid 4f1c…a92e"
        );
        assert_eq!(
            player_meta(
                Some("Hisense 65A6"),
                Some("Hisense 65A6"),
                Some("4f1ca92e"),
                "192.168.1.34"
            ),
            "uuid 4f1c…a92e"
        );
        assert_eq!(
            player_meta(None, None, None, "192.168.1.52"),
            "192.168.1.52"
        );
        assert_eq!(
            player_meta(Some("  "), Some("Model"), Some("abc"), "10.0.0.8"),
            "10.0.0.8"
        );
        assert_eq!(
            player_meta(Some("Sala"), Some("Model"), None, "10.0.0.8"),
            "Sala · 10.0.0.8"
        );
    }

    #[test]
    fn filas_de_reproductores_y_seguir_viendo() {
        use vibedlna_core::viewing::{ContinueWatchingEntry, KnownPlayer, WatchingNow};
        let now = chrono::TimeZone::timestamp_opt(&Utc, 1_800_000_000, 0)
            .single()
            .unwrap();
        let snapshot = ActivitySnapshot {
            watching_now: vec![WatchingNow {
                client_name: "Hisense 65A6".into(),
                client_key: "player|4f1ca92e".into(),
                client_display_name: "VibeDLNA Player · Hisense 65A6".into(),
                file_path: r"D:\Peliculas\Dune.mkv".into(),
                title: "Dune".into(),
                position_ms: Some(5000),
                duration_ms: Some(10000),
                percent: 50.0,
                last_seen: now - ChronoDuration::seconds(2),
            }],
            continue_watching: vec![ContinueWatchingEntry {
                player_id: "4f1ca92e".into(),
                player_name: "Hisense 65A6".into(),
                file_path: r"D:\Peliculas\Dune.mkv".into(),
                title: "Dune".into(),
                percent: 49.7,
                position_ms: Some(4970),
                duration_ms: Some(10000),
                updated_at: now - ChronoDuration::minutes(5),
            }],
            known_players: vec![
                KnownPlayer {
                    key: "player|4f1ca92e".into(),
                    kind: "VibeDlnaPlayer".into(),
                    player_id: Some("4f1ca92e".into()),
                    name: "VibeDLNA Player · Hisense 65A6".into(),
                    model: Some("Hisense 65A6".into()),
                    device_name: Some("Living".into()),
                    ip: "192.168.1.34".into(),
                    last_seen: now - ChronoDuration::minutes(5),
                },
                KnownPlayer {
                    key: "Vlc|192.168.1.52".into(),
                    kind: "Vlc".into(),
                    player_id: None,
                    name: "VLC 3.0.18".into(),
                    model: None,
                    device_name: None,
                    ip: "192.168.1.52".into(),
                    last_seen: now - ChronoDuration::hours(2),
                },
            ],
        };

        let view = players_view(&snapshot, true, now);
        assert_eq!(view.watching_count, 1);
        assert_eq!(view.players.len(), 2);
        assert_eq!(view.players[0].name, "VibeDLNA Player · Hisense 65A6");
        assert_eq!(view.players[0].meta, "Living · uuid 4f1c…a92e");
        assert_eq!(view.players[0].chip, "Viendo");
        assert!(view.players[0].watching);
        assert_eq!(view.players[1].name, "VLC 3.0.18");
        assert_eq!(view.players[1].meta, "192.168.1.52");
        assert_eq!(view.players[1].chip, "hace 2 horas");
        assert!(!view.players[1].watching);

        assert_eq!(view.resume.len(), 1);
        assert_eq!(view.resume[0].title, "Dune");
        assert_eq!(view.resume[0].meta, r"D:\Peliculas · en Hisense 65A6");
        assert_eq!(view.resume[0].percent, "50 %");
        assert!((view.resume[0].progress - 0.497).abs() < 1e-5);

        let stopped = players_view(&snapshot, false, now);
        assert_eq!(stopped.watching_count, 0);
        assert!(!stopped.players[0].watching);
        assert_eq!(stopped.players[0].chip, "hace 5 minutos");
        assert_eq!(stopped.resume.len(), 1);
    }

    #[test]
    fn filas_y_contador_de_actividad() {
        let entries = vec![
            SessionEntry {
                time: "10:00:05".into(),
                kind: ActivityKind::Err,
                message: "Error al iniciar: ocupado".into(),
            },
            SessionEntry {
                time: "10:00:04".into(),
                kind: ActivityKind::Play,
                message: "Ana reproduce Dune".into(),
            },
            SessionEntry {
                time: "10:00:03".into(),
                kind: ActivityKind::Nav,
                message: "Ana abrió D:\\Pelis (1 de 1)".into(),
            },
            SessionEntry {
                time: "10:00:02".into(),
                kind: ActivityKind::Sys,
                message: "App lista.".into(),
            },
        ];
        let rows = activity_rows(&entries);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0].time, "10:00:05");
        assert_eq!(rows[0].kind, "Error");
        assert_eq!(rows[0].tone, 3);
        assert_eq!(rows[1].kind, "Reproduce");
        assert_eq!(rows[1].tone, 0);
        assert_eq!(rows[2].kind, "Navega");
        assert_eq!(rows[2].tone, 1);
        assert_eq!(rows[3].kind, "Servidor");
        assert_eq!(rows[3].tone, 2);

        assert_eq!(activity_count_text(0, 0), "SIN MOVIMIENTOS");
        assert_eq!(activity_count_text(1, 1), "1 MOVIMIENTO");
        assert_eq!(activity_count_text(3, 3), "3 MOVIMIENTOS");
        assert_eq!(activity_count_text(2, 5), "2 DE 5");
    }

    #[test]
    fn anadir_y_quitar_carpetas_sin_duplicar() {
        let mut settings = AppSettings::default();
        settings.media_folders = vec![PathBuf::from(r"D:\Peliculas")];
        assert_eq!(
            add_media_folder(&mut settings, Path::new(r"D:\Musica")),
            AddFolderOutcome::Added
        );
        assert_eq!(
            add_media_folder(&mut settings, Path::new(r" d:\musica ")),
            AddFolderOutcome::Duplicate
        );
        assert_eq!(
            add_media_folder(&mut settings, Path::new("   ")),
            AddFolderOutcome::Empty
        );
        assert_eq!(
            settings.media_folders,
            vec![PathBuf::from(r"D:\Peliculas"), PathBuf::from(r"D:\Musica")]
        );

        assert!(remove_media_folder(
            &mut settings,
            Path::new(r"d:\PELICULAS")
        ));
        assert_eq!(settings.media_folders, vec![PathBuf::from(r"D:\Musica")]);
        assert!(!remove_media_folder(&mut settings, Path::new(r"D:\Otra")));
        assert!(remove_media_folder(&mut settings, Path::new(r"D:\Musica")));
        assert!(settings.media_folders.is_empty());
    }

    #[test]
    fn no_se_puede_apagar_el_ultimo_tipo_compartido() {
        let mut settings = AppSettings::default();
        settings.share_videos = true;
        settings.share_audio = false;
        settings.share_images = false;
        assert!(!set_share_enabled(&mut settings, ShareKind::Videos, false));
        assert!(settings.share_videos);

        assert!(set_share_enabled(&mut settings, ShareKind::Audio, true));
        assert!(settings.share_audio);
        assert!(set_share_enabled(&mut settings, ShareKind::Videos, false));
        assert!(!settings.share_videos);
        assert!(settings.share_audio);

        assert!(set_share_enabled(&mut settings, ShareKind::Images, true));
        assert!(set_share_enabled(&mut settings, ShareKind::Audio, false));
        assert!(!set_share_enabled(&mut settings, ShareKind::Images, false));
        assert!(settings.share_images);
        assert!(share_enabled(&settings, ShareKind::Images));
        assert!(!share_enabled(&settings, ShareKind::Audio));
    }

    #[test]
    fn filas_de_carpetas_con_y_sin_escaneo() {
        let folders = vec![
            PathBuf::from(r"D:\Pelis"),
            PathBuf::from(r"D:\Musica"),
            PathBuf::from(r"D:\Fotos"),
            PathBuf::from(r"D:\Vacia"),
            PathBuf::from(r"D:\NoScan"),
        ];
        let mut musica = available("Musica", 2, 0, 0, 2048);
        musica.counts.skipped = 2;
        let scan = library(vec![
            available("Pelis", 3, 1, 2, 2048),
            musica,
            unavailable("Fotos", "No se encontró la carpeta"),
            available("Vacia", 0, 0, 0, 0),
        ]);
        let rows = folders_view(&folders, Some(&scan));
        assert_eq!(rows.len(), 5);
        assert_eq!(rows[0].path, r"D:\Pelis");
        assert_eq!(rows[0].name, "Pelis");
        assert_eq!(
            rows[0].meta,
            r"D:\Pelis · 3 videos · 1 audio · 2 imágenes · 2,0 KB"
        );
        assert_eq!(rows[0].chip, "LISTA");
        assert_eq!(rows[0].tone, 0);
        assert_eq!(rows[1].chip, "PARCIAL");
        assert_eq!(rows[1].tone, 1);
        assert_eq!(rows[2].chip, "SIN ACCESO");
        assert_eq!(rows[2].tone, 2);
        assert!(rows[2].meta.contains("No se encontró la carpeta"));
        assert_eq!(rows[3].chip, "LISTA");
        assert!(rows[3].meta.contains("Sin medios admitidos"));
        assert_eq!(rows[4].chip, "NO DISPONIBLE");
        assert_eq!(rows[4].tone, 2);
        assert!(rows[4].meta.contains("no está disponible"));

        let temp = tempfile::tempdir().unwrap();
        let existing = temp.path().to_path_buf();
        let rows = folders_view(&[existing.clone()], None);
        assert_eq!(rows[0].chip, "SIN ESCANEAR");
        assert_eq!(rows[0].tone, 1);
        assert!(rows[0].meta.contains("Aún sin escanear"));
        assert_eq!(
            rows[0].name,
            existing.file_name().unwrap().to_string_lossy()
        );
    }

    #[test]
    fn nombre_de_la_tv_se_recorta_y_no_acepta_vacio() {
        assert_eq!(
            normalize_device_name("VibeDLNA - Salón", "  VibeDLNA - Salón  "),
            (DeviceNameChange::Unchanged, "VibeDLNA - Salón".to_string())
        );
        assert_eq!(
            normalize_device_name("VibeDLNA - Salón", "   "),
            (DeviceNameChange::Empty, "VibeDLNA - Salón".to_string())
        );
        assert_eq!(
            normalize_device_name("VibeDLNA - Salón", "  Salón de estar "),
            (DeviceNameChange::Changed, "Salón de estar".to_string())
        );
    }

    fn ids(commands: &[CommandItem]) -> Vec<&'static str> {
        commands.iter().map(|item| item.id).collect()
    }

    #[test]
    fn catalogo_de_comandos_expone_secciones_y_acciones_segun_el_estado() {
        let apagado = command_catalog(false, true);
        let encendido = command_catalog(true, false);
        assert_eq!(apagado.len(), 11);
        assert_eq!(ids(&apagado), ids(&encendido));
        let mut unique = apagado.iter().map(|item| item.id).collect::<Vec<_>>();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), apagado.len());

        let mut grupos: Vec<&str> = Vec::new();
        for item in &apagado {
            if !grupos.contains(&item.group) {
                grupos.push(item.group);
            }
        }
        assert_eq!(grupos, vec!["Ir", "Servidor", "Sistema"]);

        let toggle_apagado = apagado
            .iter()
            .find(|item| item.id == "server.toggle")
            .unwrap();
        assert_eq!(toggle_apagado.title, "Iniciar servidor");
        let toggle_encendido = encendido
            .iter()
            .find(|item| item.id == "server.toggle")
            .unwrap();
        assert_eq!(toggle_encendido.title, "Detener servidor");
        let tema_apagado = apagado.iter().find(|item| item.id == "app.theme").unwrap();
        assert_eq!(tema_apagado.title, "Cambiar a tema claro");
        let tema_encendido = encendido
            .iter()
            .find(|item| item.id == "app.theme")
            .unwrap();
        assert_eq!(tema_encendido.title, "Cambiar a tema oscuro");

        assert!(
            !filter_commands(&encendido, "iniciar")
                .iter()
                .any(|item| item.id == "server.toggle")
        );
        assert!(
            filter_commands(&apagado, "iniciar")
                .iter()
                .any(|item| item.id == "server.toggle")
        );
        assert!(
            !filter_commands(&apagado, "oscuro")
                .iter()
                .any(|item| item.id == "app.theme")
        );
        assert!(
            filter_commands(&encendido, "oscuro")
                .iter()
                .any(|item| item.id == "app.theme")
        );
    }

    #[test]
    fn busqueda_de_comandos_ignora_acentos_y_mayusculas() {
        let commands = command_catalog(false, true);
        assert_eq!(
            ids(&filter_commands(&commands, "configuración")),
            vec!["nav.opciones"]
        );
        assert_eq!(
            ids(&filter_commands(&commands, "AGREGAR CARPETA")),
            vec!["folders.add"]
        );
        assert_eq!(
            ids(&filter_commands(&commands, "añadir")),
            vec!["folders.add"]
        );
        assert_eq!(
            ids(&filter_commands(&commands, "AJUSTES")),
            vec!["nav.opciones"]
        );
        assert_eq!(
            ids(&filter_commands(&commands, "copiar direccion")),
            vec!["server.copy"]
        );
        assert_eq!(
            ids(&filter_commands(&commands, "actualizaciones")),
            vec!["app.updates"]
        );
    }

    #[test]
    fn busqueda_de_comandos_prioriza_titulos_sobre_coincidencias_parciales() {
        let commands = command_catalog(false, true);
        let resultados = filter_commands(&commands, "car");
        assert_eq!(ids(&resultados), vec!["nav.carpetas", "folders.add"]);
        assert_eq!(
            filter_commands(&commands, "tema").first().unwrap().id,
            "app.theme"
        );
        assert_eq!(
            filter_commands(&commands, "servidor").first().unwrap().id,
            "server.toggle"
        );
    }

    #[test]
    fn busqueda_vacia_conserva_el_catalogo_y_sin_coincidencias_devuelve_vacio() {
        let commands = command_catalog(false, true);
        assert_eq!(ids(&filter_commands(&commands, "")), ids(&commands));
        assert_eq!(ids(&filter_commands(&commands, "   ")), ids(&commands));
        assert!(filter_commands(&commands, "zzzz").is_empty());
        assert!(filter_commands(&commands, "iniciar zzzz").is_empty());
    }

    #[test]
    fn normalizacion_de_busqueda_quita_acentos_y_colapsa_espacios() {
        assert_eq!(
            normalize_command_query("  Dirección\tCON   acentos "),
            "direccion con acentos"
        );
        assert_eq!(normalize_command_query("Información"), "informacion");
        assert_eq!(normalize_command_query("Direccio\u{0301}n"), "direccion");
        assert_eq!(normalize_command_query("Añadir"), "anadir");
        assert_eq!(normalize_command_query(""), "");
        assert_eq!(normalize_command_query("   "), "");
    }

    #[test]
    fn seleccion_y_contadores_de_la_paleta() {
        let commands = command_catalog(false, true);
        let rows = palette_rows(&commands, 1);
        assert_eq!(rows.len(), 11);
        assert_eq!(rows[0].group, "IR");
        assert_eq!(rows[1].title, "Carpetas");
        assert!(!rows[0].selected);
        assert!(rows[1].selected);
        let none = palette_rows(&commands, 99);
        assert!(none.iter().all(|row| !row.selected));

        assert_eq!(palette_move_selection(0, 11, 1), 1);
        assert_eq!(palette_move_selection(10, 11, 1), 10);
        assert_eq!(palette_move_selection(0, 11, -1), 0);
        assert_eq!(palette_move_selection(3, 11, 5), 8);
        assert_eq!(palette_move_selection(8, 11, -5), 3);
        assert_eq!(palette_move_selection(6, 11, -5), 1);
        assert_eq!(palette_move_selection(4, 0, 3), 0);

        assert_eq!(palette_count_text(11, 11), "11 COMANDOS");
        assert_eq!(palette_count_text(2, 11), "2 DE 11 COMANDOS");
        assert_eq!(palette_count_text(0, 11), "0 DE 11 COMANDOS");
        assert_eq!(palette_count_text(1, 1), "1 COMANDO");
        assert_eq!(palette_count_text(0, 0), "SIN COMANDOS");
        assert_eq!(
            palette_empty_title("  zzz  ", 11),
            "Sin resultados para «zzz»"
        );
        assert_eq!(palette_empty_title("", 0), "No hay comandos disponibles.");
    }

    #[test]
    fn mantener_despierto_solo_con_ajuste_y_alguien_viendo() {
        assert!(!keep_awake_wanted(false, 0));
        assert!(!keep_awake_wanted(false, 2));
        assert!(!keep_awake_wanted(true, 0));
        assert!(keep_awake_wanted(true, 1));
        assert!(keep_awake_wanted(true, 3));
    }
}
