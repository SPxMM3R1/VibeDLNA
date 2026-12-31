#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod activity;
mod folder_picker;
mod platform;
mod updater;
mod view_model;

slint::include_modules!();

use activity::{ActivitySession, ActivitySink, ActivityViewState};
use folder_picker::pick_folder;
use slint::{ComponentHandle, ModelRc, VecModel};
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use vibedlna_core::app_log::{AppLog, local_now};
use vibedlna_core::dlna_server::{DlnaConfig, DlnaServer, LibraryChangedCallback, MessageCallback};
use vibedlna_core::library::{LibraryScan, ShareOptions, scan_library};
use vibedlna_core::settings::{
    AppSettings, LoadedSettings, SettingsSource, SettingsStore, ThemeChoice,
};
use vibedlna_core::ssdp::local_ipv4;
use vibedlna_core::viewing::load_saved_snapshot;
use view_model::{
    ACTIVITY_EMPTY_FILTER, ACTIVITY_EMPTY_SESSION, ActivityRowData, AddFolderOutcome, CommandItem,
    DeviceNameChange, FolderPageRowData, FolderRowData, PaletteRowData, PlayerRowData,
    ResumeRowData, SCANNING_BAY_NOTE, SCANNING_DETAIL, SCANNING_TITLE, ServerFeedback, ShareKind,
    activity_count_text, activity_rows, add_media_folder, apply_server_feedback, command_catalog,
    data_note, filter_commands, folders_view, keep_awake_wanted, normalize_device_name,
    palette_count_text, palette_empty_title, palette_move_selection, palette_rows, players_view,
    remove_media_folder, set_share_enabled, summary_for_scan,
};

#[cfg(feature = "qa")]
fn schedule_qa_snapshot(ui: &AppWindow) {
    let Some(path) = std::env::var_os("VIBEDLNA_RS_QA_SNAPSHOT").filter(|value| !value.is_empty())
    else {
        return;
    };
    let path = PathBuf::from(path);
    let weak = ui.as_weak();
    let timer = slint::Timer::default();
    let delay_ms = std::env::var("VIBEDLNA_RS_QA_SNAPSHOT_DELAY_MS")
        .ok()
        .and_then(|value| value.trim().parse::<u64>().ok())
        .map(|value| value.clamp(100, 60_000))
        .unwrap_or(1800);
    timer.start(
        slint::TimerMode::SingleShot,
        Duration::from_millis(delay_ms),
        move || {
            let Some(ui) = weak.upgrade() else {
                std::process::exit(2);
            };
            match ui.window().take_snapshot() {
                Ok(snapshot) => match write_snapshot_png(&path, &snapshot) {
                    Ok(()) => println!("QA snapshot: {}", path.display()),
                    Err(error) => eprintln!("QA snapshot: no se pudo escribir: {error}"),
                },
                Err(error) => eprintln!("QA snapshot: {error}"),
            }
            std::process::exit(0);
        },
    );
    // El temporizador debe seguir vivo mientras corre el bucle de eventos.
    std::mem::forget(timer);
}

#[cfg(feature = "qa")]
fn qa_initial_section() -> i32 {
    std::env::var("VIBEDLNA_RS_QA_SECTION")
        .ok()
        .and_then(|value| value.trim().parse::<i32>().ok())
        .map(|value| match value {
            1 => 1,
            2 => 2,
            3 => 3,
            4 => 4,
            _ => 0,
        })
        .unwrap_or(0)
}

#[cfg(feature = "qa")]
fn write_snapshot_png(
    path: &std::path::Path,
    buffer: &slint::SharedPixelBuffer<slint::Rgba8Pixel>,
) -> Result<(), Box<dyn std::error::Error>> {
    use std::io::BufWriter;

    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        std::fs::create_dir_all(parent)?;
    }
    let file = std::fs::File::create(path)?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), buffer.width(), buffer.height());
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(buffer.as_bytes())?;
    writer.finish()?;
    Ok(())
}

const HELP: &str = "\
VibeDLNA (Rust) · app nativa, fase 3

USO:
  vibedlna [--data-dir <carpeta>] [--media <carpeta>]... [--minimized]

OPCIONES:
  --data-dir <carpeta>  Usa una carpeta de datos aislada, sin importar WinForms.
  --media <carpeta>     Lee esta carpeta durante esta sesión. Se puede repetir.
  --minimized           Arranca oculta en la bandeja si está activado cerrar a la bandeja.
  -h, --help            Muestra esta ayuda.
  -V, --version         Muestra la versión del shell.

Sin --data-dir se usa %APPDATA%\\VibeDLNA-rs, o %APPDATA%\\VibeDLNA-rs-dev
cuando VIBEDLNA_RS_DEV=1. En el primer arranque se importa una sola vez la
configuración de WinForms (%APPDATA%\\VibeDLNA\\settings.json) si existe.
Si hay carpetas disponibles y autoStartServer está activo, la app inicia el
servidor DLNA/UPnP (HTTP en el puerto configurado, 8210 por defecto, y SSDP).
";

#[derive(Debug, Default, PartialEq, Eq)]
struct Cli {
    data_dir: Option<PathBuf>,
    media: Vec<PathBuf>,
    minimized: bool,
}

fn parse_args(args: impl IntoIterator<Item = String>) -> Result<Cli, String> {
    let mut cli = Cli::default();
    let mut args = args.into_iter();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--data-dir" => {
                let value = args
                    .next()
                    .ok_or_else(|| "--data-dir necesita una ruta".to_string())?;
                cli.data_dir = Some(PathBuf::from(value));
            }
            "--media" => {
                let value = args
                    .next()
                    .ok_or_else(|| "--media necesita una ruta".to_string())?;
                cli.media.push(PathBuf::from(value));
            }
            "--minimized" => {
                cli.minimized = true;
            }
            "-h" | "--help" => {
                print!("{HELP}");
                std::process::exit(0);
            }
            "-V" | "--version" => {
                println!("vibedlna {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            other => return Err(format!("Argumento no reconocido: {other}")),
        }
    }
    Ok(cli)
}

fn current_folders(settings: &AppSettings, media_override: &[PathBuf]) -> Vec<PathBuf> {
    let source = if media_override.is_empty() {
        settings.media_folders.as_slice()
    } else {
        media_override
    };
    let mut seen = HashSet::new();
    let mut folders = Vec::new();
    for folder in source {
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
    folders
}

fn count_to_int(count: usize) -> i32 {
    i32::try_from(count).unwrap_or(i32::MAX)
}

fn rows_model(rows: Vec<FolderRowData>) -> ModelRc<FolderRow> {
    let ui_rows: Vec<FolderRow> = rows
        .into_iter()
        .map(|row| FolderRow {
            title: row.title.into(),
            detail: row.detail.into(),
            summary: row.summary.into(),
            status: row.status.into(),
            available: row.available,
        })
        .collect();
    ModelRc::new(VecModel::from(ui_rows))
}

fn activity_rows_model(rows: Vec<ActivityRowData>) -> ModelRc<ActivityRow> {
    let ui_rows: Vec<ActivityRow> = rows
        .into_iter()
        .map(|row| ActivityRow {
            time: row.time.into(),
            kind: row.kind.into(),
            tone: row.tone,
            message: row.message.into(),
        })
        .collect();
    ModelRc::new(VecModel::from(ui_rows))
}

fn player_rows_model(rows: Vec<PlayerRowData>) -> ModelRc<PlayerRow> {
    let ui_rows: Vec<PlayerRow> = rows
        .into_iter()
        .map(|row| PlayerRow {
            name: row.name.into(),
            meta: row.meta.into(),
            chip: row.chip.into(),
            watching: row.watching,
        })
        .collect();
    ModelRc::new(VecModel::from(ui_rows))
}

fn resume_rows_model(rows: Vec<ResumeRowData>) -> ModelRc<ResumeRow> {
    let ui_rows: Vec<ResumeRow> = rows
        .into_iter()
        .map(|row| ResumeRow {
            title: row.title.into(),
            meta: row.meta.into(),
            percent: row.percent.into(),
            progress: row.progress,
        })
        .collect();
    ModelRc::new(VecModel::from(ui_rows))
}

fn folder_rows_model(rows: Vec<FolderPageRowData>) -> ModelRc<FolderPageRow> {
    let ui_rows: Vec<FolderPageRow> = rows
        .into_iter()
        .map(|row| FolderPageRow {
            path: row.path.into(),
            name: row.name.into(),
            meta: row.meta.into(),
            chip: row.chip.into(),
            tone: row.tone,
        })
        .collect();
    ModelRc::new(VecModel::from(ui_rows))
}

fn palette_rows_model(rows: Vec<PaletteRowData>) -> ModelRc<PaletteRow> {
    let ui_rows: Vec<PaletteRow> = rows
        .into_iter()
        .enumerate()
        .map(|(index, row)| PaletteRow {
            index: i32::try_from(index).unwrap_or(i32::MAX),
            id: row.id.into(),
            group: row.group.into(),
            title: row.title.into(),
            selected: row.selected,
        })
        .collect();
    ModelRc::new(VecModel::from(ui_rows))
}

/// Recalcula las filas visibles de Actividad según el filtro, la búsqueda y la
/// sesión actual, y las publica en la UI. Debe llamarse en el hilo de UI.
fn refresh_activity_ui(
    ui: &AppWindow,
    session: &Arc<Mutex<ActivitySession>>,
    state: &Arc<Mutex<ActivityViewState>>,
) {
    let (rows, count, empty, filter, query) = {
        let view = state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone();
        let session = session
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let total = session.len();
        let visible = session.filtered(view.filter, &view.query);
        (
            activity_rows(&visible),
            activity_count_text(visible.len(), total),
            if total == 0 {
                ACTIVITY_EMPTY_SESSION
            } else {
                ACTIVITY_EMPTY_FILTER
            },
            view.filter_index(),
            view.query.clone(),
        )
    };
    let app = ui.global::<AppData>();
    app.set_activity_rows(activity_rows_model(rows));
    app.set_activity_count(count.into());
    app.set_activity_empty(empty.into());
    app.set_activity_filter(filter);
    app.set_activity_query(query.into());
}

/// Publica «Vistos en la red» y «Seguir viendo». Con el servidor activo usa su
/// instantánea en vivo; detenido, lee los JSON guardados sin modificarlos.
fn refresh_players_ui(
    ui: &AppWindow,
    server_slot: &Rc<RefCell<Option<DlnaServer>>>,
    store_dir: &Path,
) {
    let (snapshot, active) = match server_slot.borrow().as_ref() {
        Some(server) => (server.activity_snapshot(), true),
        None => (load_saved_snapshot(store_dir), false),
    };
    let now = chrono::DateTime::<chrono::Utc>::from(std::time::SystemTime::now());
    let view = players_view(&snapshot, active, now);
    let app = ui.global::<AppData>();
    app.set_player_rows(player_rows_model(view.players));
    app.set_resume_rows(resume_rows_model(view.resume));
    app.set_watching_count(i32::try_from(view.watching_count).unwrap_or(i32::MAX));
}

/// Activa o libera la protección de energía según el ajuste y la actividad
/// real del servidor. Debe llamarse desde el hilo de interfaz.
fn refresh_keep_awake(
    server_slot: &Rc<RefCell<Option<DlnaServer>>>,
    settings_state: &Rc<RefCell<AppSettings>>,
    activity: &Arc<ActivitySink>,
    active: &Cell<bool>,
) {
    let keep_awake = settings_state.borrow().keep_awake;
    let watching = server_slot
        .borrow()
        .as_ref()
        .map_or(0, |server| server.activity_snapshot().watching_now.len());
    let wanted = keep_awake_wanted(keep_awake, watching);
    if wanted == active.get() {
        return;
    }
    if platform::set_keep_awake(wanted) {
        active.set(wanted);
        if wanted {
            activity.record("PC despierto mientras hay alguien viendo.");
        } else {
            activity.record("El PC vuelve a seguir el plan de energía.");
        }
    } else {
        activity.record("No se pudo cambiar el estado de energía del PC.");
    }
}

/// Sigue el tema claro/oscuro de Windows mientras el ajuste sea `System`.
/// Se llama desde el temporizador de 2 s; si el usuario elige un tema
/// explícito con el botón «Cambiar tema», deja de aplicarse.
fn refresh_system_theme(
    ui: &AppWindow,
    settings_state: &Rc<RefCell<AppSettings>>,
    activity: &Arc<ActivitySink>,
) {
    if settings_state.borrow().theme != ThemeChoice::System {
        return;
    }
    let dark = platform::system_prefers_dark();
    let theme = ui.global::<Theme>();
    if theme.get_dark() == dark {
        return;
    }
    theme.set_dark(dark);
    activity.record(if dark {
        "Tema del sistema: oscuro."
    } else {
        "Tema del sistema: claro."
    });
}

/// Estado de la paleta de comandos que no vive en Slint: la consulta y el
/// índice seleccionado. El catálogo se reconstruye con el estado real de la
/// app cada vez que se refresca.
#[derive(Debug, Clone, Default)]
struct PaletteState {
    query: String,
    selected: usize,
}

fn palette_catalog(ui: &AppWindow) -> Vec<CommandItem> {
    command_catalog(
        ui.global::<AppData>().get_server_active(),
        ui.global::<Theme>().get_dark(),
    )
}

/// Recalcula filas, selección, contador y resumen accesible de la paleta.
fn refresh_palette_ui(ui: &AppWindow, palette: &Rc<RefCell<PaletteState>>) {
    let app = ui.global::<AppData>();
    let catalog = palette_catalog(ui);
    let total = catalog.len();
    let (query, current) = {
        let state = palette.borrow();
        (state.query.clone(), state.selected)
    };
    let filtered = filter_commands(&catalog, &query);
    let visible = filtered.len();
    let selected = if visible == 0 {
        0
    } else {
        current.min(visible - 1)
    };
    let rows = palette_rows(&filtered, if visible == 0 { usize::MAX } else { selected });
    app.set_palette_rows(palette_rows_model(rows));
    app.set_palette_selected(i32::try_from(selected).unwrap_or(0));
    app.set_palette_count(palette_count_text(visible, total).into());
    app.set_palette_empty_title(palette_empty_title(&query, total).into());
    let chosen = if visible == 0 {
        "Sin resultados".to_string()
    } else {
        filtered[selected].title.clone()
    };
    app.set_palette_summary(
        format!(
            "{visible} de {total} comandos. Seleccionado: {chosen}. Usa flechas para elegir y Enter para ejecutar."
        )
        .into(),
    );
    palette.borrow_mut().selected = selected;
}

fn open_palette(ui: &AppWindow, palette: &Rc<RefCell<PaletteState>>) {
    {
        let mut state = palette.borrow_mut();
        state.query.clear();
        state.selected = 0;
    }
    let app = ui.global::<AppData>();
    app.set_palette_query("".into());
    app.set_palette_open(true);
    refresh_palette_ui(ui, palette);
}

fn close_palette(ui: &AppWindow) {
    ui.global::<AppData>().set_palette_open(false);
    let weak = ui.as_weak();
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(ui) = weak.upgrade() {
            ui.invoke_restore_focus();
        }
    });
}

fn apply_palette_query(ui: &AppWindow, palette: &Rc<RefCell<PaletteState>>, query: String) {
    {
        let mut state = palette.borrow_mut();
        state.query = query;
        state.selected = 0;
    }
    refresh_palette_ui(ui, palette);
}

// ── Actualizador y portapapeles ──────────────────────────────────────────

fn env_flag(name: &str) -> bool {
    std::env::var_os(name).is_some_and(|value| {
        let value = value.to_string_lossy();
        !value.is_empty() && value != "0"
    })
}

fn local_hh_mm() -> String {
    local_now().time.chars().take(5).collect()
}

fn update_status_line(phrase: &str, hh_mm: &str) -> String {
    format!("Revisado hoy a las {hh_mm} · {phrase}")
}

fn auto_check_updates_wanted(qa: bool, forced: bool) -> bool {
    !qa || forced
}

fn should_auto_check_updates() -> bool {
    auto_check_updates_wanted(
        platform::qa_environment(),
        env_flag("VIBEDLNA_RS_QA_UPDATE_AUTOCHECK"),
    )
}

#[derive(Debug, Clone)]
struct UpdaterState {
    busy: bool,
    checked: bool,
    available: bool,
    release: Option<updater::ReleaseInfo>,
    status: String,
}

impl Default for UpdaterState {
    fn default() -> Self {
        Self {
            busy: false,
            checked: false,
            available: false,
            release: None,
            status: "Sin revisar todavía.".to_string(),
        }
    }
}

fn refresh_updater_ui(ui: &AppWindow, updater: &Arc<Mutex<UpdaterState>>) {
    let (status, busy, available) = {
        let state = updater
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        (state.status.clone(), state.busy, state.available)
    };
    let app = ui.global::<AppData>();
    app.set_update_status(status.into());
    app.set_update_busy(busy);
    app.set_update_available(available);
}

/// Lanza la comprobación en segundo plano sin bloquear el hilo de interfaz.
fn start_update_check(
    ui: &AppWindow,
    updater: &Arc<Mutex<UpdaterState>>,
    activity: &Arc<ActivitySink>,
) {
    {
        let mut state = updater
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if state.busy {
            return;
        }
        state.busy = true;
        state.checked = true;
        state.available = false;
        state.release = None;
        state.status = "Comprobando actualizaciones en GitHub…".to_string();
    }
    refresh_updater_ui(ui, updater);
    activity.record("Comprobando actualizaciones en GitHub…");
    let weak = ui.as_weak();
    let state = Arc::clone(updater);
    let activity = Arc::clone(activity);
    std::thread::spawn(move || {
        let result = updater::check_for_update(updater::Version::current());
        let _ = slint::invoke_from_event_loop(move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            let line = update_status_line(&result.status_phrase(), &local_hh_mm());
            {
                let mut state = state
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                state.busy = false;
                state.available = result.available();
                state.release = result.release.clone();
                state.status = line.clone();
            }
            refresh_updater_ui(&ui, &state);
            activity.record(format!("Actualizaciones: {line}"));
        });
    });
}

/// Descarga e inicia el actualizador; si arranca, cierra la app para que el
/// script pueda reemplazar el ejecutable.
fn start_update_install(
    ui: &AppWindow,
    updater: &Arc<Mutex<UpdaterState>>,
    activity: &Arc<ActivitySink>,
) {
    let release = {
        let mut state = updater
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if state.busy || !state.available {
            return;
        }
        let Some(release) = state.release.clone() else {
            return;
        };
        state.busy = true;
        state.status = format!("Descargando v{} desde GitHub…", release.version);
        release
    };
    refresh_updater_ui(ui, updater);
    activity.record(format!("Descargando v{} desde GitHub…", release.version));
    let weak = ui.as_weak();
    let state = Arc::clone(updater);
    let activity = Arc::clone(activity);
    std::thread::spawn(move || {
        let result = updater::download_and_start(&release);
        let _ = slint::invoke_from_event_loop(move || {
            let Some(ui) = weak.upgrade() else {
                return;
            };
            {
                let mut state = state
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                state.busy = false;
                if result.started {
                    state.available = false;
                }
                state.status = result.message.clone();
            }
            refresh_updater_ui(&ui, &state);
            activity.record(format!("Actualizaciones: {}", result.message));
            if result.started {
                let _ = slint::quit_event_loop();
            }
        });
    });
}

/// Ejecuta el comando elegido llamando a los mismos callbacks que usan los
/// botones y pestañas de la ventana.
fn execute_palette_command(ui: &AppWindow, id: &str) {
    let app = ui.global::<AppData>();
    match id {
        "nav.inicio" => app.invoke_select_section(0),
        "nav.carpetas" => app.invoke_select_section(3),
        "nav.reproductores" => app.invoke_select_section(1),
        "nav.actividad" => app.invoke_select_section(2),
        "nav.opciones" => app.invoke_select_section(4),
        "server.toggle" => app.invoke_toggle_server(),
        "server.rescan" => app.invoke_rescan(),
        "server.copy" => app.invoke_copy_address(),
        "folders.add" => app.invoke_add_folder(),
        "app.theme" => app.invoke_toggle_theme(),
        "app.updates" => {
            app.invoke_select_section(4);
            app.invoke_check_updates();
        }
        _ => {}
    }
    ui.invoke_restore_focus();
}

/// Publica la lista completa de carpetas configuradas (con su estado del
/// último escaneo) y el estado de los interruptores de «Qué se comparte».
fn refresh_folders_ui(
    ui: &AppWindow,
    settings_state: &Rc<RefCell<AppSettings>>,
    refresh: &RefreshState,
) {
    let (rows, share_videos, share_audio, share_images, auto_scan) = {
        let settings = settings_state.borrow();
        let scan = refresh
            .last_scan
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone();
        (
            folders_view(&settings.media_folders, scan.as_ref()),
            settings.share_videos,
            settings.share_audio,
            settings.share_images,
            settings.auto_scan,
        )
    };
    let app = ui.global::<AppData>();
    app.set_folder_page_rows(folder_rows_model(rows));
    app.set_share_videos(share_videos);
    app.set_share_audio(share_audio);
    app.set_share_images(share_images);
    app.set_auto_scan(auto_scan);
}

/// Publica los ajustes de la pantalla Opciones (el nombre se resetea al entrar
/// o al guardarlo; mientras se escribe no se pisa).
fn refresh_options_ui(ui: &AppWindow, settings_state: &Rc<RefCell<AppSettings>>) {
    let (name, auto_start, start_with_windows, minimize_to_tray, keep_awake) = {
        let settings = settings_state.borrow();
        (
            settings.device_name.clone(),
            settings.auto_start_server,
            settings.start_with_windows,
            settings.minimize_to_tray,
            settings.keep_awake,
        )
    };
    let app = ui.global::<AppData>();
    app.set_options_name(name.into());
    app.set_auto_start(auto_start);
    app.set_start_with_windows(start_with_windows);
    app.set_minimize_to_tray(minimize_to_tray);
    app.set_keep_awake(keep_awake);
}

/// Cambia de sección y refresca los datos de la sección destino.
fn show_section(
    ui: &AppWindow,
    section: i32,
    session: &Arc<Mutex<ActivitySession>>,
    state: &Arc<Mutex<ActivityViewState>>,
    server_slot: &Rc<RefCell<Option<DlnaServer>>>,
    store_dir: &Path,
    settings_state: &Rc<RefCell<AppSettings>>,
    refresh: &RefreshState,
) {
    let section = match section {
        1 => 1,
        2 => 2,
        3 => 3,
        4 => 4,
        _ => 0,
    };
    ui.global::<AppData>().set_current_section(section);
    match section {
        1 => refresh_players_ui(ui, server_slot, store_dir),
        2 => refresh_activity_ui(ui, session, state),
        3 => {
            ui.global::<AppData>().set_folders_note("".into());
            refresh_folders_ui(ui, settings_state, refresh);
        }
        4 => {
            ui.global::<AppData>().set_options_note("".into());
            refresh_options_ui(ui, settings_state);
        }
        _ => {}
    }
}

/// Ruta de `VibeDLNA.log` que se enseña en Actividad: simbólica si se usa la
/// carpeta estándar de la app; real con `--data-dir`/`VIBEDLNA_RS_DATA_DIR`.
fn activity_log_display(store_dir: &Path, custom_data_dir: bool, dev: bool) -> String {
    if custom_data_dir {
        return store_dir.join("VibeDLNA.log").display().to_string();
    }
    if dev {
        "%APPDATA%\\VibeDLNA-rs-dev\\VibeDLNA.log".to_string()
    } else {
        "%APPDATA%\\VibeDLNA-rs\\VibeDLNA.log".to_string()
    }
}

/// Carpeta de datos que se enseña en Opciones: ruta real con `--data-dir` y
/// `%APPDATA%\VibeDLNA-rs[-dev]` en el uso normal (como hace WinForms).
fn data_dir_display(store_dir: &Path, custom_data_dir: bool, dev: bool) -> String {
    if custom_data_dir {
        return store_dir.display().to_string();
    }
    if dev {
        "%APPDATA%\\VibeDLNA-rs-dev".to_string()
    } else {
        "%APPDATA%\\VibeDLNA-rs".to_string()
    }
}

/// Qué hacer tras guardar un cambio de ajustes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SettingsEffect {
    /// Solo guardar (p. ej. «Compartir al abrir la app»).
    SaveOnly,
    /// Reiniciar el servidor si está activo; si está parado no hace falta escanear.
    RestartIfRunning,
    /// Reiniciar si está activo; si está parado, reescanear con las nuevas
    /// carpetas/opciones (carpetas y tipos compartidos).
    RestartAndScanIfStopped,
}

/// Persiste la configuración ya mutada en `settings_state` y aplica el efecto
/// sobre el servidor y la UI. Devuelve `Err` si no se pudo guardar en disco.
#[allow(clippy::too_many_arguments)]
fn apply_settings_effect(
    ui: &AppWindow,
    settings_state: &Rc<RefCell<AppSettings>>,
    store: &SettingsStore,
    media_override_paths: &[PathBuf],
    server_slot: &Rc<RefCell<Option<DlnaServer>>>,
    server_info: &Arc<Mutex<ServerInfo>>,
    activity: &Arc<ActivitySink>,
    ssdp_enabled: bool,
    thumbnail_cache_dir: &Path,
    store_dir: &Path,
    base_note: &str,
    refresh_state: RefreshState,
    effect: SettingsEffect,
) -> Result<(), String> {
    let (settings_snapshot, folders, options, can_start) = {
        let settings = settings_state.borrow();
        if let Err(error) = store.save(&settings) {
            let message = format!("No se pudo guardar la configuración: {error}");
            activity.record(message.clone());
            ui.global::<AppData>()
                .set_data_note(format!("{message} · {base_note}").into());
            return Err(error.to_string());
        }
        let folders = current_folders(&settings, media_override_paths);
        let options = ShareOptions::from_settings(&settings);
        let can_start = folders_can_start(&folders);
        (settings.clone(), folders, options, can_start)
    };
    ui.global::<AppData>()
        .set_data_note(base_note.to_string().into());
    if effect == SettingsEffect::SaveOnly {
        return Ok(());
    }

    if server_slot.borrow().is_some() {
        // Cambiar carpetas, tipos compartidos, auto-rescan o nombre exige
        // recrear el servidor (la configuración se fija al arrancarlo).
        let server = server_slot.borrow_mut().take();
        if let Some(mut server) = server {
            server.stop();
        }
        activity.record("Servidor detenido.");
        if can_start {
            let _ = start_server_with_ui(
                ui,
                &settings_snapshot,
                &folders,
                options,
                ssdp_enabled,
                Arc::clone(activity),
                server_slot,
                server_info,
                thumbnail_cache_dir,
                store_dir,
                base_note,
                refresh_state,
            );
        } else {
            let info = ServerInfo {
                active: false,
                address: String::new(),
                can_start: false,
            };
            set_server_info(server_info, info.clone());
            apply_server_chrome(ui, &info);
            activity.record("Agrega una carpeta para compartir por DLNA.");
            start_scan(
                ui,
                folders,
                options,
                Arc::clone(server_info),
                refresh_state,
                false,
            );
        }
        return Ok(());
    }

    let info = ServerInfo {
        active: false,
        address: String::new(),
        can_start,
    };
    set_server_info(server_info, info.clone());
    apply_server_chrome(ui, &info);
    if effect == SettingsEffect::RestartAndScanIfStopped {
        start_scan(
            ui,
            folders,
            options,
            Arc::clone(server_info),
            refresh_state,
            false,
        );
    }
    Ok(())
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct ServerInfo {
    active: bool,
    address: String,
    can_start: bool,
}

fn server_chip_label(info: &ServerInfo) -> &'static str {
    if info.active {
        "SERVIDOR EN LÍNEA"
    } else if info.can_start {
        "SERVIDOR DETENIDO"
    } else {
        "SIN SERVIDOR"
    }
}

fn server_action_hint(info: &ServerInfo) -> String {
    if info.active {
        info.address.clone()
    } else if info.can_start {
        "PULSA INICIAR PARA COMPARTIR".to_string()
    } else {
        "AÑADE CARPETAS PRIMERO".to_string()
    }
}

fn server_feedback(info: &ServerInfo) -> ServerFeedback {
    ServerFeedback {
        active: info.active,
        address: (!info.address.is_empty()).then(|| info.address.clone()),
        can_start: info.can_start,
    }
}

fn apply_server_chrome(ui: &AppWindow, info: &ServerInfo) {
    let app = ui.global::<AppData>();
    app.set_server_active(info.active);
    app.set_server_can_start(info.can_start);
    app.set_server_label(server_chip_label(info).into());
    app.set_action_hint(server_action_hint(info).into());
    let address = if info.active && !info.address.is_empty() {
        info.address.clone()
    } else if info.can_start {
        "Se muestra al iniciar el servidor".to_string()
    } else {
        "—".to_string()
    };
    app.set_options_address(address.into());
}

fn read_server_info(info: &Arc<Mutex<ServerInfo>>) -> ServerInfo {
    info.lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone()
}

fn set_server_info(state: &Arc<Mutex<ServerInfo>>, info: ServerInfo) {
    *state
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner()) = info;
}

fn folders_can_start(folders: &[PathBuf]) -> bool {
    folders.iter().any(|folder| folder.is_dir())
}

/// ¿Debe la app esperar a que aparezca alguna carpeta? Solo si el
/// autoarranque está activo, hay carpetas configuradas y ninguna existe
/// todavía (un disco USB o un recurso de red que se monta más tarde).
fn should_wait_for_folders(auto_start_server: bool, folders: &[PathBuf]) -> bool {
    auto_start_server && !folders.is_empty() && !folders_can_start(folders)
}

fn qa_no_ssdp() -> bool {
    std::env::var_os("VIBEDLNA_RS_QA_NO_SSDP").is_some_and(|value| {
        let value = value.to_string_lossy();
        !value.is_empty() && value != "0"
    })
}

/// La bandeja se crea en uso normal. En QA/offscreen se omite para no dejar
/// iconos en el escritorio, salvo que `VIBEDLNA_RS_QA_TRAY=1` la pida para una
/// prueba concreta; `VIBEDLNA_RS_NO_TRAY=1` la desactiva siempre.
fn tray_enabled_by_env() -> bool {
    let enabled = |name: &str| {
        std::env::var_os(name).is_some_and(|value| {
            let value = value.to_string_lossy();
            !value.is_empty() && value != "0"
        })
    };
    if enabled("VIBEDLNA_RS_NO_TRAY") {
        return false;
    }
    if platform::qa_environment() {
        return enabled("VIBEDLNA_RS_QA_TRAY");
    }
    true
}

/// Cuando el servidor detecta cambios en disco y relanza su escaneo, la UI
/// vuelve a leer la biblioteca para enseñar los recuentos actualizados.
fn library_changed_callback(
    ui: &AppWindow,
    folders: Vec<PathBuf>,
    options: ShareOptions,
    server_info: Arc<Mutex<ServerInfo>>,
    refresh: RefreshState,
) -> LibraryChangedCallback {
    let weak = ui.as_weak();
    Arc::new(move || {
        let weak = weak.clone();
        let folders = folders.clone();
        let server_info = Arc::clone(&server_info);
        let refresh = refresh.clone();
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(ui) = weak.upgrade() {
                start_scan(&ui, folders, options, server_info, refresh, false);
            }
        });
    })
}

/// Carpeta de la caché de miniaturas. `--data-dir`/`VIBEDLNA_RS_DATA_DIR`
/// aíslan también la caché; `VIBEDLNA_RS_CACHE_DIR` permite redirigirla en QA.
/// En uso normal vive en `%LOCALAPPDATA%\VibeDLNA-rs\ThumbnailCache` (o `-dev`).
fn resolve_thumbnail_cache_dir(data_dir: Option<&Path>, store_dir: &Path) -> PathBuf {
    if let Some(custom) =
        std::env::var_os("VIBEDLNA_RS_CACHE_DIR").filter(|value| !value.is_empty())
    {
        return PathBuf::from(custom);
    }
    let isolated_env =
        std::env::var_os("VIBEDLNA_RS_DATA_DIR").is_some_and(|value| !value.is_empty());
    if data_dir.is_some() || isolated_env {
        return store_dir.join("ThumbnailCache");
    }
    let dev =
        std::env::var_os("VIBEDLNA_RS_DEV").is_some_and(|value| !value.is_empty() && value != "0");
    let local_app_data = std::env::var_os("LOCALAPPDATA")
        .filter(|value| !value.is_empty())
        .map(PathBuf::from)
        .or_else(|| {
            std::env::var_os("USERPROFILE")
                .filter(|value| !value.is_empty())
                .map(|home| PathBuf::from(home).join("AppData").join("Local"))
        })
        .unwrap_or_else(|| PathBuf::from("."));
    local_app_data
        .join(if dev {
            "VibeDLNA-rs-dev"
        } else {
            "VibeDLNA-rs"
        })
        .join("ThumbnailCache")
}

fn start_server_instance(
    settings: &AppSettings,
    folders: &[PathBuf],
    ssdp_enabled: bool,
    on_message: MessageCallback,
    on_library_changed: LibraryChangedCallback,
    thumbnail_cache_dir: &Path,
    activity_dir: &Path,
) -> Result<DlnaServer, String> {
    if !folders_can_start(folders) {
        return Err("No hay carpetas disponibles para compartir.".to_string());
    }
    let mut config = DlnaConfig::new(
        folders.to_vec(),
        settings.device_name.clone(),
        settings.uuid.clone(),
        settings.port,
        ShareOptions::from_settings(settings),
    );
    config.enable_ssdp = ssdp_enabled;
    config.auto_rescan = settings.auto_scan;
    config.on_library_changed = Some(on_library_changed);
    config.thumbnail_cache_dir = Some(thumbnail_cache_dir.to_path_buf());
    config.activity_dir = Some(activity_dir.to_path_buf());
    config.on_message = Some(on_message);
    DlnaServer::start(config).map_err(|error| error.to_string())
}

/// Inicia el servidor desde el bucle de interfaz, publica el estado real y
/// lanza un escaneo con anuncio. Lo comparten el botón principal y el
/// temporizador que espera a que aparezcan las carpetas configuradas.
#[allow(clippy::too_many_arguments)]
fn start_server_with_ui(
    ui: &AppWindow,
    settings: &AppSettings,
    folders: &[PathBuf],
    options: ShareOptions,
    ssdp_enabled: bool,
    activity: Arc<ActivitySink>,
    server_slot: &Rc<RefCell<Option<DlnaServer>>>,
    server_info: &Arc<Mutex<ServerInfo>>,
    thumbnail_cache_dir: &Path,
    store_dir: &Path,
    base_note: &str,
    refresh_state: RefreshState,
) -> bool {
    let can_start = folders_can_start(folders);
    let valid_folders = folders.iter().filter(|folder| folder.is_dir()).count();
    activity.record(format!(
        "Iniciando el servidor con {valid_folders} carpeta(s)…"
    ));
    let on_library_changed = library_changed_callback(
        ui,
        folders.to_vec(),
        options,
        Arc::clone(server_info),
        refresh_state.clone(),
    );
    match start_server_instance(
        settings,
        folders,
        ssdp_enabled,
        activity.message_callback(),
        on_library_changed,
        thumbnail_cache_dir,
        store_dir,
    ) {
        Ok(server) => {
            let started_url = server.description_url();
            let info = ServerInfo {
                active: true,
                address: server.base_url(),
                can_start,
            };
            *server_slot.borrow_mut() = Some(server);
            set_server_info(server_info, info.clone());
            apply_server_chrome(ui, &info);
            activity.record(format!("Servidor iniciado en {started_url}."));
            ui.global::<AppData>()
                .set_data_note(base_note.to_string().into());
            start_scan(
                ui,
                folders.to_vec(),
                options,
                Arc::clone(server_info),
                refresh_state,
                true,
            );
            true
        }
        Err(error) => {
            let info = ServerInfo {
                active: false,
                address: String::new(),
                can_start,
            };
            set_server_info(server_info, info.clone());
            apply_server_chrome(ui, &info);
            activity.record(format!("No se pudo iniciar el servidor: {error}"));
            ui.global::<AppData>().set_data_note(
                format!("No se pudo iniciar el servidor: {error} · {base_note}").into(),
            );
            false
        }
    }
}

fn apply_scan(ui: &AppWindow, scan: &LibraryScan, server: &ServerInfo) {
    let mut view = summary_for_scan(scan);
    apply_server_feedback(&mut view, &server_feedback(server));
    apply_server_chrome(ui, server);
    let app = ui.global::<AppData>();
    app.set_hero_title(view.hero_title.into());
    app.set_hero_detail(view.hero_detail.into());
    app.set_bay_note(view.bay_note.into());
    app.set_library_note(view.library_note.into());
    app.set_shared_folders(count_to_int(scan.shared_folder_count()));
    app.set_videos(count_to_int(scan.totals.videos));
    app.set_audio(count_to_int(scan.totals.audio));
    app.set_images(count_to_int(scan.totals.images));
    app.set_folder_rows(rows_model(view.rows));
    app.set_scanning(false);
}

/// Lanza el escaneo fuera del hilo de la interfaz y publica el resultado en el
/// bucle de eventos de Slint. El botón queda deshabilitado mientras tanto.
fn start_scan(
    ui: &AppWindow,
    folders: Vec<PathBuf>,
    options: ShareOptions,
    server_info: Arc<Mutex<ServerInfo>>,
    refresh: RefreshState,
    announce: bool,
) {
    let app = ui.global::<AppData>();
    if app.get_scanning() {
        // Un auto-rescan durante un escaneo manual no se pierde: se relanza
        // un refresco silencioso en cuanto termine el actual.
        refresh.pending.store(true, Ordering::SeqCst);
        return;
    }
    app.set_scanning(true);
    if announce {
        app.set_hero_title(SCANNING_TITLE.into());
        app.set_hero_detail(SCANNING_DETAIL.into());
        app.set_bay_note(SCANNING_BAY_NOTE.into());
    }

    let weak = ui.as_weak();
    let retry_folders = folders.clone();
    let retry_server_info = Arc::clone(&server_info);
    let retry_refresh = refresh.clone();
    let scan_slot = Arc::clone(&refresh.last_scan);
    std::thread::spawn(move || {
        let scan = scan_library(&folders, options);
        *scan_slot
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(scan.clone());
        let _ = slint::invoke_from_event_loop(move || {
            if let Some(ui) = weak.upgrade() {
                let info = read_server_info(&server_info);
                apply_scan(&ui, &scan, &info);
                if retry_refresh.pending.swap(false, Ordering::SeqCst) {
                    start_scan(
                        &ui,
                        retry_folders,
                        options,
                        retry_server_info,
                        retry_refresh,
                        false,
                    );
                }
            }
        });
    });
}

/// Coordina los refrescos de la UI: si un auto-rescan llega mientras se está
/// escaneando, queda pendiente un único refresco silencioso al terminar.
#[derive(Clone, Default)]
struct RefreshState {
    pending: Arc<AtomicBool>,
    /// Último escaneo completado, para las filas de la pantalla Carpetas.
    last_scan: Arc<Mutex<Option<LibraryScan>>>,
}

/// Slint usa OpenGL (femtovg) por defecto en winit. En equipos con
/// superposiciones del driver OpenGL (como el OSD «NORMAL» del entorno de
/// pruebas), eso deja un rótulo ajeno a la app. Forzamos el renderer software,
/// que no lo pinta; `SLINT_BACKEND` sigue permitiendo elegir otro explícitamente.
fn select_software_renderer() -> Result<bool, slint::PlatformError> {
    if std::env::var_os("SLINT_BACKEND").is_some() {
        return Ok(false);
    }
    slint::BackendSelector::new()
        .backend_name("winit".to_string())
        .renderer_name("software".to_string())
        .select()?;
    Ok(true)
}

fn main() -> Result<(), slint::PlatformError> {
    let cli = match parse_args(std::env::args().skip(1)) {
        Ok(cli) => cli,
        Err(message) => {
            eprintln!("{message}\n\n{HELP}");
            std::process::exit(2);
        }
    };

    let store = match &cli.data_dir {
        Some(dir) => SettingsStore::isolated(dir),
        None => SettingsStore::for_current_user(),
    };
    let _instance_guard = match platform::acquire_single_instance(store.dir()) {
        Some(guard) => guard,
        None => {
            let silent = cli.minimized
                || std::env::var_os("VIBEDLNA_RS_DEV")
                    .is_some_and(|value| !value.is_empty() && value != "0")
                || platform::qa_environment();
            if !silent {
                platform::show_already_running_message();
            }
            return Ok(());
        }
    };
    let (mut settings, source, load_error) = match store.load_or_initialize() {
        Ok(LoadedSettings { settings, source }) => (settings, Some(source), None),
        Err(error) => {
            eprintln!("Configuración: {error}");
            let mut fallback = AppSettings::default();
            fallback.normalize();
            (fallback, None, Some(error.to_string()))
        }
    };
    // Como WinForms, el registro manda sobre el JSON: si la entrada de inicio
    // con Windows no existe, «Abrir con Windows» aparece desactivado.
    settings.start_with_windows = platform::startup_enabled();
    let can_save = source.is_some();
    let media_override = !cli.media.is_empty();
    let store_dir = store.dir().to_path_buf();
    let custom_data_dir = cli.data_dir.is_some()
        || std::env::var_os("VIBEDLNA_RS_DATA_DIR").is_some_and(|value| !value.is_empty());
    let dev_paths =
        std::env::var_os("VIBEDLNA_RS_DEV").is_some_and(|value| !value.is_empty() && value != "0");
    let thumbnail_cache_dir = resolve_thumbnail_cache_dir(cli.data_dir.as_deref(), store.dir());
    let base_note = Rc::new(data_note(store.dir(), source, media_override));
    let qa_no_ssdp = qa_no_ssdp();

    let software_renderer = select_software_renderer()?;
    let ui = AppWindow::new()?;
    ui.global::<AppData>()
        .set_device_name(settings.device_name.clone().into());
    ui.global::<AppData>()
        .set_version(env!("CARGO_PKG_VERSION").into());
    ui.global::<AppData>()
        .set_data_note((*base_note).clone().into());
    ui.global::<Theme>()
        .set_dark(platform::initial_dark(settings.theme));

    let app_log = Arc::new(AppLog::new(store_dir.clone()));
    let activity = Arc::new(ActivitySink::new(Arc::clone(&app_log)));
    if software_renderer {
        activity.record("Interfaz: renderer software activo (sin OpenGL).");
    }
    let activity_session = activity.session();
    let activity_state = Arc::new(Mutex::new(ActivityViewState::default()));
    {
        let weak = ui.as_weak();
        let session = Arc::clone(&activity_session);
        let state = Arc::clone(&activity_state);
        activity.set_notifier(Arc::new(move || {
            let weak = weak.clone();
            let session = Arc::clone(&session);
            let state = Arc::clone(&state);
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = weak.upgrade() {
                    refresh_activity_ui(&ui, &session, &state);
                }
            });
        }));
    }
    ui.global::<AppData>()
        .set_activity_log_path(activity_log_display(&store_dir, custom_data_dir, dev_paths).into());
    ui.global::<AppData>()
        .set_options_data_dir(data_dir_display(&store_dir, custom_data_dir, dev_paths).into());
    ui.global::<AppData>().set_folders_session_note(
        if media_override {
            "Las carpetas de --media sustituyen a las guardadas durante esta sesión."
        } else {
            ""
        }
        .into(),
    );
    if settings.start_with_windows {
        if let Err(error) = platform::sync_startup(true, settings.start_minimized) {
            activity.record(format!(
                "No se pudo actualizar el inicio con Windows: {error}"
            ));
        }
    }

    let store = Rc::new(store);
    let settings_state = Rc::new(RefCell::new(settings));
    let media_override_paths = Rc::new(cli.media);
    let server_slot: Rc<RefCell<Option<DlnaServer>>> = Rc::new(RefCell::new(None));
    let server_info: Arc<Mutex<ServerInfo>> = Arc::new(Mutex::new(ServerInfo::default()));
    let refresh_state = RefreshState::default();
    let palette_state: Rc<RefCell<PaletteState>> = Rc::new(RefCell::new(PaletteState::default()));
    let updater_state: Arc<Mutex<UpdaterState>> = Arc::new(Mutex::new(UpdaterState::default()));
    let keep_awake_active: Rc<Cell<bool>> = Rc::new(Cell::new(false));
    let tray_slot: Rc<RefCell<Option<VibeTray>>> = Rc::new(RefCell::new(None));

    let (initial_folders, initial_options) = {
        let settings = settings_state.borrow();
        (
            current_folders(&settings, media_override_paths.as_slice()),
            ShareOptions::from_settings(&settings),
        )
    };
    let can_start = folders_can_start(&initial_folders);
    let waiting_for_folders = Rc::new(Cell::new(should_wait_for_folders(
        settings_state.borrow().auto_start_server,
        &initial_folders,
    )));
    let mut initial_server_error: Option<String> = None;
    let mut info = ServerInfo {
        active: false,
        address: String::new(),
        can_start,
    };
    activity.record("App lista.");
    if let Some(error) = &load_error {
        activity.record(format!("No se pudo leer la configuración: {error}"));
    } else {
        match source {
            Some(SettingsSource::ImportedLegacy) => {
                activity.record("Configuración importada de WinForms.");
            }
            Some(SettingsSource::Created) => {
                activity.record("Configuración nueva.");
            }
            _ => {}
        }
    }
    if initial_folders.is_empty() {
        activity.record("Agrega una carpeta para compartir por DLNA.");
    } else if !can_start && waiting_for_folders.get() {
        activity.record(
            "Falta alguna carpeta configurada: el servidor se inicia cuando esté disponible.",
        );
    } else if !can_start {
        activity.record("Las carpetas configuradas todavía no están disponibles.");
    }
    if settings_state.borrow().auto_start_server && can_start {
        let valid_folders = initial_folders
            .iter()
            .filter(|folder| folder.is_dir())
            .count();
        activity.record(format!(
            "Iniciando el servidor con {valid_folders} carpeta(s)…"
        ));
        let on_library_changed = library_changed_callback(
            &ui,
            initial_folders.clone(),
            initial_options,
            Arc::clone(&server_info),
            refresh_state.clone(),
        );
        match start_server_instance(
            &settings_state.borrow(),
            &initial_folders,
            !qa_no_ssdp,
            activity.message_callback(),
            on_library_changed,
            &thumbnail_cache_dir,
            &store_dir,
        ) {
            Ok(server) => {
                info.active = true;
                info.address = server.base_url();
                activity.record(format!(
                    "Servidor iniciado en {}.",
                    server.description_url()
                ));
                *server_slot.borrow_mut() = Some(server);
            }
            Err(error) => {
                activity.record(format!("No se pudo iniciar el servidor: {error}"));
                initial_server_error = Some(format!("No se pudo iniciar el servidor: {error}"));
            }
        }
    }
    set_server_info(&server_info, info.clone());
    apply_server_chrome(&ui, &info);
    if let Some(error) = &initial_server_error {
        ui.global::<AppData>()
            .set_data_note(format!("{error} · {}", *base_note).into());
    }

    {
        let ui_weak = ui.as_weak();
        let settings_state = Rc::clone(&settings_state);
        let media_override_paths = Rc::clone(&media_override_paths);
        let server_slot = Rc::clone(&server_slot);
        let server_info = Arc::clone(&server_info);
        let refresh_state = refresh_state.clone();
        ui.global::<AppData>().on_rescan(move || {
            if let Some(ui) = ui_weak.upgrade() {
                let (folders, options) = {
                    let settings = settings_state.borrow();
                    (
                        current_folders(&settings, media_override_paths.as_slice()),
                        ShareOptions::from_settings(&settings),
                    )
                };
                if let Some(server) = server_slot.borrow().as_ref() {
                    server.rescan();
                }
                start_scan(
                    &ui,
                    folders,
                    options,
                    Arc::clone(&server_info),
                    refresh_state.clone(),
                    true,
                );
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let settings_state = Rc::clone(&settings_state);
        let store = Rc::clone(&store);
        let base_note = Rc::clone(&base_note);
        let activity = Arc::clone(&activity);
        ui.global::<AppData>().on_toggle_theme(move || {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            let theme = ui.global::<Theme>();
            let now_dark = !theme.get_dark();
            theme.set_dark(now_dark);
            if !can_save {
                return;
            }
            let mut settings = settings_state.borrow_mut();
            settings.theme = if now_dark {
                ThemeChoice::Dark
            } else {
                ThemeChoice::Light
            };
            if let Err(error) = store.save(&settings) {
                eprintln!("No se pudo guardar el tema: {error}");
                activity.record(format!("No se pudo guardar el tema en disco: {error}"));
                ui.global::<AppData>()
                    .set_data_note(format!("No se pudo guardar el tema en disco: {error}").into());
            } else {
                ui.global::<AppData>()
                    .set_data_note((*base_note).clone().into());
            }
        });
    }

    {
        let ui_weak = ui.as_weak();
        let settings_state = Rc::clone(&settings_state);
        let media_override_paths = Rc::clone(&media_override_paths);
        let server_slot = Rc::clone(&server_slot);
        let server_info = Arc::clone(&server_info);
        let activity = Arc::clone(&activity);
        let base_note = Rc::clone(&base_note);
        let thumbnail_cache_dir = thumbnail_cache_dir.clone();
        let store_dir = store_dir.clone();
        let refresh_state = refresh_state.clone();
        let waiting_for_folders = Rc::clone(&waiting_for_folders);
        ui.global::<AppData>().on_toggle_server(move || {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            let (folders, settings_snapshot, options) = {
                let settings = settings_state.borrow();
                (
                    current_folders(&settings, media_override_paths.as_slice()),
                    settings.clone(),
                    ShareOptions::from_settings(&settings),
                )
            };
            let can_start = folders_can_start(&folders);
            if server_slot.borrow().is_some() {
                // Detener a mano cancela la espera de carpetas (como WinForms).
                waiting_for_folders.set(false);
                let server = server_slot.borrow_mut().take();
                if let Some(mut server) = server {
                    server.stop();
                }
                activity.record("Servidor detenido.");
                let info = ServerInfo {
                    active: false,
                    address: String::new(),
                    can_start,
                };
                set_server_info(&server_info, info.clone());
                apply_server_chrome(&ui, &info);
                ui.global::<AppData>()
                    .set_data_note((*base_note).clone().into());
                refresh_players_ui(&ui, &server_slot, &store_dir);
                start_scan(
                    &ui,
                    folders,
                    options,
                    Arc::clone(&server_info),
                    refresh_state.clone(),
                    true,
                );
                return;
            }

            waiting_for_folders.set(false);
            let _ = start_server_with_ui(
                &ui,
                &settings_snapshot,
                &folders,
                options,
                !qa_no_ssdp,
                Arc::clone(&activity),
                &server_slot,
                &server_info,
                &thumbnail_cache_dir,
                &store_dir,
                base_note.as_str(),
                refresh_state.clone(),
            );
        });
    }

    // Si el autoarranque está activo pero ninguna carpeta configurada existe
    // todavía (un disco USB o de red que se monta más tarde), la app espera y
    // arranca el servidor en cuanto aparece alguna, como WinForms 1.1.1.
    if waiting_for_folders.get() {
        let ui_weak = ui.as_weak();
        let settings_state = Rc::clone(&settings_state);
        let media_override_paths = Rc::clone(&media_override_paths);
        let server_slot = Rc::clone(&server_slot);
        let server_info = Arc::clone(&server_info);
        let activity = Arc::clone(&activity);
        let base_note = Rc::clone(&base_note);
        let thumbnail_cache_dir = thumbnail_cache_dir.clone();
        let store_dir = store_dir.clone();
        let refresh_state = refresh_state.clone();
        let waiting = Rc::clone(&waiting_for_folders);
        let timer = slint::Timer::default();
        timer.start(
            slint::TimerMode::Repeated,
            Duration::from_secs(1),
            move || {
                if !waiting.get() {
                    return;
                }
                let Some(ui) = ui_weak.upgrade() else {
                    return;
                };
                if server_slot.borrow().is_some() {
                    waiting.set(false);
                    return;
                }
                let (settings_snapshot, folders, options) = {
                    let settings = settings_state.borrow();
                    (
                        settings.clone(),
                        current_folders(&settings, media_override_paths.as_slice()),
                        ShareOptions::from_settings(&settings),
                    )
                };
                if !folders_can_start(&folders) {
                    return;
                }
                activity.record("Las carpetas ya están disponibles: se inicia el servidor.");
                waiting.set(false);
                let _ = start_server_with_ui(
                    &ui,
                    &settings_snapshot,
                    &folders,
                    options,
                    !qa_no_ssdp,
                    Arc::clone(&activity),
                    &server_slot,
                    &server_info,
                    &thumbnail_cache_dir,
                    &store_dir,
                    base_note.as_str(),
                    refresh_state.clone(),
                );
            },
        );
        // El temporizador debe vivir mientras corre el bucle de eventos.
        std::mem::forget(timer);
    }

    // Navegación entre secciones y filtros de la pantalla de Actividad.
    {
        let ui_weak = ui.as_weak();
        let activity_session = Arc::clone(&activity_session);
        let activity_state = Arc::clone(&activity_state);
        let server_slot = Rc::clone(&server_slot);
        let store_dir = store_dir.clone();
        let settings_state = Rc::clone(&settings_state);
        let refresh_state = refresh_state.clone();
        let updater_state = Arc::clone(&updater_state);
        let activity = Arc::clone(&activity);
        ui.global::<AppData>().on_select_section(move |index| {
            if let Some(ui) = ui_weak.upgrade() {
                show_section(
                    &ui,
                    index,
                    &activity_session,
                    &activity_state,
                    &server_slot,
                    &store_dir,
                    &settings_state,
                    &refresh_state,
                );
                if ui.global::<AppData>().get_current_section() == 4 {
                    let should_check = {
                        let state = updater_state
                            .lock()
                            .unwrap_or_else(|poisoned| poisoned.into_inner());
                        !state.checked && !state.busy
                    };
                    if should_check && should_auto_check_updates() {
                        start_update_check(&ui, &updater_state, &activity);
                    }
                }
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let activity_session = Arc::clone(&activity_session);
        let activity_state = Arc::clone(&activity_state);
        ui.global::<AppData>().on_set_activity_filter(move |index| {
            if let Some(ui) = ui_weak.upgrade() {
                activity_state
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .set_filter_index(index);
                refresh_activity_ui(&ui, &activity_session, &activity_state);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let activity_session = Arc::clone(&activity_session);
        let activity_state = Arc::clone(&activity_state);
        ui.global::<AppData>().on_set_activity_query(move |text| {
            if let Some(ui) = ui_weak.upgrade() {
                activity_state
                    .lock()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .query = text.to_string();
                refresh_activity_ui(&ui, &activity_session, &activity_state);
            }
        });
    }

    // ── Ajustes: Carpetas (añadir/quitar, tipos, auto-rescan) y Opciones ──

    {
        let ui_weak = ui.as_weak();
        let settings_state = Rc::clone(&settings_state);
        let store = Rc::clone(&store);
        let media_override_paths = Rc::clone(&media_override_paths);
        let server_slot = Rc::clone(&server_slot);
        let server_info = Arc::clone(&server_info);
        let activity = Arc::clone(&activity);
        let thumbnail_cache_dir = thumbnail_cache_dir.clone();
        let store_dir = store_dir.clone();
        let base_note = Rc::clone(&base_note);
        let refresh_state = refresh_state.clone();
        ui.global::<AppData>().on_add_folder(move || {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            if !can_save {
                ui.global::<AppData>().set_folders_note(
                    "No se pudo guardar la configuración: el archivo no es válido.".into(),
                );
                return;
            }
            // El diálogo nativo se abre antes de bloquear los ajustes.
            let Some(folder) = pick_folder() else {
                return;
            };
            let previous = settings_state.borrow().clone();
            let outcome = add_media_folder(&mut settings_state.borrow_mut(), &folder);
            match outcome {
                AddFolderOutcome::Empty => {
                    ui.global::<AppData>()
                        .set_folders_note("Elige una carpeta válida.".into());
                    return;
                }
                AddFolderOutcome::Duplicate => {
                    ui.global::<AppData>()
                        .set_folders_note("Esa carpeta ya se comparte.".into());
                    return;
                }
                AddFolderOutcome::Added => {}
            }
            activity.record(format!("Carpeta agregada: {}", folder.display()));
            let result = apply_settings_effect(
                &ui,
                &settings_state,
                &store,
                &media_override_paths,
                &server_slot,
                &server_info,
                &activity,
                !qa_no_ssdp,
                &thumbnail_cache_dir,
                &store_dir,
                &base_note,
                refresh_state.clone(),
                SettingsEffect::RestartAndScanIfStopped,
            );
            if result.is_err() {
                *settings_state.borrow_mut() = previous;
            }
            refresh_folders_ui(&ui, &settings_state, &refresh_state);
            match result {
                Ok(()) => ui
                    .global::<AppData>()
                    .set_folders_note("Carpeta agregada.".into()),
                Err(error) => ui
                    .global::<AppData>()
                    .set_folders_note(format!("No se pudo guardar: {error}.").into()),
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let settings_state = Rc::clone(&settings_state);
        let store = Rc::clone(&store);
        let media_override_paths = Rc::clone(&media_override_paths);
        let server_slot = Rc::clone(&server_slot);
        let server_info = Arc::clone(&server_info);
        let activity = Arc::clone(&activity);
        let thumbnail_cache_dir = thumbnail_cache_dir.clone();
        let store_dir = store_dir.clone();
        let base_note = Rc::clone(&base_note);
        let refresh_state = refresh_state.clone();
        ui.global::<AppData>().on_remove_folder(move |path| {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            if !can_save {
                ui.global::<AppData>().set_folders_note(
                    "No se pudo guardar la configuración: el archivo no es válido.".into(),
                );
                return;
            }
            let folder = PathBuf::from(path.as_str());
            let previous = settings_state.borrow().clone();
            if !remove_media_folder(&mut settings_state.borrow_mut(), &folder) {
                refresh_folders_ui(&ui, &settings_state, &refresh_state);
                ui.global::<AppData>()
                    .set_folders_note("Esa carpeta ya no estaba configurada.".into());
                return;
            }
            activity.record(format!("Carpeta quitada: {}", folder.display()));
            let result = apply_settings_effect(
                &ui,
                &settings_state,
                &store,
                &media_override_paths,
                &server_slot,
                &server_info,
                &activity,
                !qa_no_ssdp,
                &thumbnail_cache_dir,
                &store_dir,
                &base_note,
                refresh_state.clone(),
                SettingsEffect::RestartAndScanIfStopped,
            );
            if result.is_err() {
                *settings_state.borrow_mut() = previous;
            }
            refresh_folders_ui(&ui, &settings_state, &refresh_state);
            match result {
                Ok(()) => ui
                    .global::<AppData>()
                    .set_folders_note("Carpeta quitada.".into()),
                Err(error) => ui
                    .global::<AppData>()
                    .set_folders_note(format!("No se pudo guardar: {error}.").into()),
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let settings_state = Rc::clone(&settings_state);
        let store = Rc::clone(&store);
        let media_override_paths = Rc::clone(&media_override_paths);
        let server_slot = Rc::clone(&server_slot);
        let server_info = Arc::clone(&server_info);
        let activity = Arc::clone(&activity);
        let thumbnail_cache_dir = thumbnail_cache_dir.clone();
        let store_dir = store_dir.clone();
        let base_note = Rc::clone(&base_note);
        let refresh_state = refresh_state.clone();
        ui.global::<AppData>().on_set_share(move |kind, value| {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            if !can_save {
                ui.global::<AppData>().set_folders_note(
                    "No se pudo guardar la configuración: el archivo no es válido.".into(),
                );
                return;
            }
            let share_kind = match kind {
                0 => ShareKind::Videos,
                1 => ShareKind::Audio,
                _ => ShareKind::Images,
            };
            let previous = settings_state.borrow().clone();
            if !set_share_enabled(&mut settings_state.borrow_mut(), share_kind, value) {
                refresh_folders_ui(&ui, &settings_state, &refresh_state);
                ui.global::<AppData>()
                    .set_folders_note("Deja al menos un tipo de archivo activo.".into());
                return;
            }
            let result = apply_settings_effect(
                &ui,
                &settings_state,
                &store,
                &media_override_paths,
                &server_slot,
                &server_info,
                &activity,
                !qa_no_ssdp,
                &thumbnail_cache_dir,
                &store_dir,
                &base_note,
                refresh_state.clone(),
                SettingsEffect::RestartAndScanIfStopped,
            );
            if result.is_err() {
                *settings_state.borrow_mut() = previous;
            }
            refresh_folders_ui(&ui, &settings_state, &refresh_state);
            match result {
                Ok(()) => ui.global::<AppData>().set_folders_note("Guardado.".into()),
                Err(error) => ui
                    .global::<AppData>()
                    .set_folders_note(format!("No se pudo guardar: {error}.").into()),
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let settings_state = Rc::clone(&settings_state);
        let store = Rc::clone(&store);
        let media_override_paths = Rc::clone(&media_override_paths);
        let server_slot = Rc::clone(&server_slot);
        let server_info = Arc::clone(&server_info);
        let activity = Arc::clone(&activity);
        let thumbnail_cache_dir = thumbnail_cache_dir.clone();
        let store_dir = store_dir.clone();
        let base_note = Rc::clone(&base_note);
        let refresh_state = refresh_state.clone();
        ui.global::<AppData>().on_set_auto_scan(move |value| {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            if !can_save {
                ui.global::<AppData>().set_folders_note(
                    "No se pudo guardar la configuración: el archivo no es válido.".into(),
                );
                return;
            }
            let previous = settings_state.borrow().clone();
            settings_state.borrow_mut().auto_scan = value;
            let result = apply_settings_effect(
                &ui,
                &settings_state,
                &store,
                &media_override_paths,
                &server_slot,
                &server_info,
                &activity,
                !qa_no_ssdp,
                &thumbnail_cache_dir,
                &store_dir,
                &base_note,
                refresh_state.clone(),
                SettingsEffect::RestartIfRunning,
            );
            if result.is_err() {
                *settings_state.borrow_mut() = previous;
            }
            refresh_folders_ui(&ui, &settings_state, &refresh_state);
            match result {
                Ok(()) => ui.global::<AppData>().set_folders_note("Guardado.".into()),
                Err(error) => ui
                    .global::<AppData>()
                    .set_folders_note(format!("No se pudo guardar: {error}.").into()),
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let settings_state = Rc::clone(&settings_state);
        let store = Rc::clone(&store);
        let media_override_paths = Rc::clone(&media_override_paths);
        let server_slot = Rc::clone(&server_slot);
        let server_info = Arc::clone(&server_info);
        let activity = Arc::clone(&activity);
        let thumbnail_cache_dir = thumbnail_cache_dir.clone();
        let store_dir = store_dir.clone();
        let base_note = Rc::clone(&base_note);
        let refresh_state = refresh_state.clone();
        ui.global::<AppData>().on_set_auto_start(move |value| {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            if !can_save {
                ui.global::<AppData>().set_options_note(
                    "No se pudo guardar la configuración: el archivo no es válido.".into(),
                );
                return;
            }
            let previous = settings_state.borrow().clone();
            settings_state.borrow_mut().auto_start_server = value;
            let result = apply_settings_effect(
                &ui,
                &settings_state,
                &store,
                &media_override_paths,
                &server_slot,
                &server_info,
                &activity,
                !qa_no_ssdp,
                &thumbnail_cache_dir,
                &store_dir,
                &base_note,
                refresh_state.clone(),
                SettingsEffect::SaveOnly,
            );
            if result.is_err() {
                *settings_state.borrow_mut() = previous;
            }
            match result {
                Ok(()) => {
                    ui.global::<AppData>().set_auto_start(value);
                    ui.global::<AppData>().set_options_note("Guardado.".into());
                }
                Err(error) => {
                    refresh_options_ui(&ui, &settings_state);
                    ui.global::<AppData>()
                        .set_options_note(format!("No se pudo guardar: {error}.").into());
                }
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let settings_state = Rc::clone(&settings_state);
        let store = Rc::clone(&store);
        let media_override_paths = Rc::clone(&media_override_paths);
        let server_slot = Rc::clone(&server_slot);
        let server_info = Arc::clone(&server_info);
        let activity = Arc::clone(&activity);
        let thumbnail_cache_dir = thumbnail_cache_dir.clone();
        let store_dir = store_dir.clone();
        let base_note = Rc::clone(&base_note);
        let refresh_state = refresh_state.clone();
        ui.global::<AppData>().on_apply_device_name(move || {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            let current = settings_state.borrow().device_name.clone();
            let raw = ui.global::<AppData>().get_options_name().to_string();
            let (outcome, trimmed) = normalize_device_name(&current, &raw);
            match outcome {
                DeviceNameChange::Empty => {
                    ui.global::<AppData>()
                        .set_options_note("Escribe un nombre para la TV.".into());
                    return;
                }
                DeviceNameChange::Unchanged => {
                    ui.global::<AppData>().set_options_name(trimmed.into());
                    ui.global::<AppData>()
                        .set_options_note("El nombre no cambió.".into());
                    return;
                }
                DeviceNameChange::Changed => {}
            }
            if !can_save {
                ui.global::<AppData>().set_options_note(
                    "No se pudo guardar la configuración: el archivo no es válido.".into(),
                );
                return;
            }
            let previous = settings_state.borrow().clone();
            settings_state.borrow_mut().device_name = trimmed.clone();
            let result = apply_settings_effect(
                &ui,
                &settings_state,
                &store,
                &media_override_paths,
                &server_slot,
                &server_info,
                &activity,
                !qa_no_ssdp,
                &thumbnail_cache_dir,
                &store_dir,
                &base_note,
                refresh_state.clone(),
                SettingsEffect::RestartIfRunning,
            );
            if result.is_err() {
                *settings_state.borrow_mut() = previous;
            }
            match result {
                Ok(()) => {
                    ui.global::<AppData>()
                        .set_options_name(trimmed.clone().into());
                    ui.global::<AppData>().set_device_name(trimmed.into());
                    ui.global::<AppData>()
                        .set_options_note("Nombre guardado.".into());
                }
                Err(error) => {
                    refresh_options_ui(&ui, &settings_state);
                    ui.global::<AppData>()
                        .set_options_note(format!("No se pudo guardar: {error}.").into());
                }
            }
        });
    }

    // ── Tareas de Windows: inicio automático, bandeja y energía ─────────
    {
        let ui_weak = ui.as_weak();
        let settings_state = Rc::clone(&settings_state);
        let store = Rc::clone(&store);
        let media_override_paths = Rc::clone(&media_override_paths);
        let server_slot = Rc::clone(&server_slot);
        let server_info = Arc::clone(&server_info);
        let activity = Arc::clone(&activity);
        let thumbnail_cache_dir = thumbnail_cache_dir.clone();
        let store_dir = store_dir.clone();
        let base_note = Rc::clone(&base_note);
        let refresh_state = refresh_state.clone();
        ui.global::<AppData>()
            .on_set_start_with_windows(move |value| {
                let Some(ui) = ui_weak.upgrade() else {
                    return;
                };
                if !can_save {
                    ui.global::<AppData>().set_options_note(
                        "No se pudo guardar la configuración: el archivo no es válido.".into(),
                    );
                    return;
                }
                let previous = settings_state.borrow().clone();
                settings_state.borrow_mut().start_with_windows = value;
                if let Err(error) = platform::sync_startup(value, previous.start_minimized) {
                    *settings_state.borrow_mut() = previous;
                    refresh_options_ui(&ui, &settings_state);
                    activity.record(format!("No se pudo cambiar el inicio con Windows: {error}"));
                    ui.global::<AppData>().set_options_note(
                        format!("No se pudo cambiar el inicio con Windows: {error}.").into(),
                    );
                    return;
                }
                let result = apply_settings_effect(
                    &ui,
                    &settings_state,
                    &store,
                    &media_override_paths,
                    &server_slot,
                    &server_info,
                    &activity,
                    !qa_no_ssdp,
                    &thumbnail_cache_dir,
                    &store_dir,
                    &base_note,
                    refresh_state.clone(),
                    SettingsEffect::SaveOnly,
                );
                if result.is_err() {
                    *settings_state.borrow_mut() = previous.clone();
                    let _ = platform::sync_startup(
                        previous.start_with_windows,
                        previous.start_minimized,
                    );
                }
                refresh_options_ui(&ui, &settings_state);
                match result {
                    Ok(()) => {
                        ui.global::<AppData>().set_options_note("Guardado.".into());
                    }
                    Err(error) => {
                        ui.global::<AppData>()
                            .set_options_note(format!("No se pudo guardar: {error}.").into());
                    }
                }
            });
    }
    {
        let ui_weak = ui.as_weak();
        let settings_state = Rc::clone(&settings_state);
        let store = Rc::clone(&store);
        let media_override_paths = Rc::clone(&media_override_paths);
        let server_slot = Rc::clone(&server_slot);
        let server_info = Arc::clone(&server_info);
        let activity = Arc::clone(&activity);
        let thumbnail_cache_dir = thumbnail_cache_dir.clone();
        let store_dir = store_dir.clone();
        let base_note = Rc::clone(&base_note);
        let refresh_state = refresh_state.clone();
        ui.global::<AppData>()
            .on_set_minimize_to_tray(move |value| {
                let Some(ui) = ui_weak.upgrade() else {
                    return;
                };
                if !can_save {
                    ui.global::<AppData>().set_options_note(
                        "No se pudo guardar la configuración: el archivo no es válido.".into(),
                    );
                    return;
                }
                let previous = settings_state.borrow().clone();
                settings_state.borrow_mut().minimize_to_tray = value;
                let result = apply_settings_effect(
                    &ui,
                    &settings_state,
                    &store,
                    &media_override_paths,
                    &server_slot,
                    &server_info,
                    &activity,
                    !qa_no_ssdp,
                    &thumbnail_cache_dir,
                    &store_dir,
                    &base_note,
                    refresh_state.clone(),
                    SettingsEffect::SaveOnly,
                );
                if result.is_err() {
                    *settings_state.borrow_mut() = previous;
                }
                refresh_options_ui(&ui, &settings_state);
                match result {
                    Ok(()) => {
                        ui.global::<AppData>().set_options_note("Guardado.".into());
                    }
                    Err(error) => {
                        ui.global::<AppData>()
                            .set_options_note(format!("No se pudo guardar: {error}.").into());
                    }
                }
            });
    }
    {
        let ui_weak = ui.as_weak();
        let settings_state = Rc::clone(&settings_state);
        let store = Rc::clone(&store);
        let media_override_paths = Rc::clone(&media_override_paths);
        let server_slot = Rc::clone(&server_slot);
        let server_info = Arc::clone(&server_info);
        let activity = Arc::clone(&activity);
        let thumbnail_cache_dir = thumbnail_cache_dir.clone();
        let store_dir = store_dir.clone();
        let base_note = Rc::clone(&base_note);
        let refresh_state = refresh_state.clone();
        let keep_awake_active = Rc::clone(&keep_awake_active);
        ui.global::<AppData>().on_set_keep_awake(move |value| {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            if !can_save {
                ui.global::<AppData>().set_options_note(
                    "No se pudo guardar la configuración: el archivo no es válido.".into(),
                );
                return;
            }
            let previous = settings_state.borrow().clone();
            settings_state.borrow_mut().keep_awake = value;
            let result = apply_settings_effect(
                &ui,
                &settings_state,
                &store,
                &media_override_paths,
                &server_slot,
                &server_info,
                &activity,
                !qa_no_ssdp,
                &thumbnail_cache_dir,
                &store_dir,
                &base_note,
                refresh_state.clone(),
                SettingsEffect::SaveOnly,
            );
            if result.is_err() {
                *settings_state.borrow_mut() = previous;
            }
            refresh_options_ui(&ui, &settings_state);
            refresh_keep_awake(&server_slot, &settings_state, &activity, &keep_awake_active);
            match result {
                Ok(()) => {
                    ui.global::<AppData>().set_options_note("Guardado.".into());
                }
                Err(error) => {
                    ui.global::<AppData>()
                        .set_options_note(format!("No se pudo guardar: {error}.").into());
                }
            }
        });
    }

    // ── Actualizaciones y portapapeles ──────────────────────────────────
    {
        let ui_weak = ui.as_weak();
        let server_slot = Rc::clone(&server_slot);
        let activity = Arc::clone(&activity);
        ui.global::<AppData>().on_copy_address(move || {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            let url = match server_slot.borrow().as_ref() {
                Some(server) => server.description_url(),
                None => format!("http://{}:8210/description.xml", local_ipv4()),
            };
            let copied = platform::copy_text_to_clipboard(&url);
            let message = if copied {
                "Dirección copiada."
            } else {
                "No se pudo copiar la dirección."
            };
            activity.record(message);
            if ui.global::<AppData>().get_current_section() == 4 {
                ui.global::<AppData>().set_options_note(message.into());
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let updater_state = Arc::clone(&updater_state);
        let activity = Arc::clone(&activity);
        ui.global::<AppData>().on_check_updates(move || {
            if let Some(ui) = ui_weak.upgrade() {
                start_update_check(&ui, &updater_state, &activity);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let updater_state = Arc::clone(&updater_state);
        let activity = Arc::clone(&activity);
        ui.global::<AppData>().on_update_action(move || {
            if let Some(ui) = ui_weak.upgrade() {
                if ui.global::<AppData>().get_update_available() {
                    start_update_install(&ui, &updater_state, &activity);
                } else {
                    start_update_check(&ui, &updater_state, &activity);
                }
            }
        });
    }

    // ── Paleta de comandos (Ctrl+K) ─────────────────────────────────────
    {
        let ui_weak = ui.as_weak();
        let palette_state = Rc::clone(&palette_state);
        ui.global::<AppData>().on_open_palette(move || {
            if let Some(ui) = ui_weak.upgrade() {
                open_palette(&ui, &palette_state);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        ui.global::<AppData>().on_close_palette(move || {
            if let Some(ui) = ui_weak.upgrade() {
                close_palette(&ui);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let palette_state = Rc::clone(&palette_state);
        ui.global::<AppData>().on_update_palette_query(move |text| {
            if let Some(ui) = ui_weak.upgrade() {
                apply_palette_query(&ui, &palette_state, text.to_string());
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let palette_state = Rc::clone(&palette_state);
        ui.global::<AppData>().on_move_palette(move |delta| {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            if !ui.global::<AppData>().get_palette_open() {
                return;
            }
            let visible = {
                let catalog = palette_catalog(&ui);
                let query = palette_state.borrow().query.clone();
                filter_commands(&catalog, &query).len()
            };
            let current = palette_state.borrow().selected;
            let next = palette_move_selection(current, visible, delta as isize);
            palette_state.borrow_mut().selected = next;
            refresh_palette_ui(&ui, &palette_state);
        });
    }
    {
        let ui_weak = ui.as_weak();
        let palette_state = Rc::clone(&palette_state);
        ui.global::<AppData>().on_choose_palette(move |index| {
            let Some(ui) = ui_weak.upgrade() else {
                return;
            };
            if !ui.global::<AppData>().get_palette_open() {
                return;
            }
            let filtered = {
                let catalog = palette_catalog(&ui);
                let query = palette_state.borrow().query.clone();
                filter_commands(&catalog, &query)
            };
            let Some(item) = usize::try_from(index)
                .ok()
                .and_then(|index| filtered.get(index))
            else {
                return;
            };
            let id = item.id;
            close_palette(&ui);
            let weak = ui.as_weak();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = weak.upgrade() {
                    execute_palette_command(&ui, id);
                }
            });
        });
    }

    // Tema del sistema, energía, Reproductores y Carpetas se refrescan cada 2 s.
    {
        let ui_weak = ui.as_weak();
        let server_slot = Rc::clone(&server_slot);
        let store_dir = store_dir.clone();
        let settings_state = Rc::clone(&settings_state);
        let refresh_state = refresh_state.clone();
        let activity = Arc::clone(&activity);
        let keep_awake_active = Rc::clone(&keep_awake_active);
        let timer = slint::Timer::default();
        timer.start(
            slint::TimerMode::Repeated,
            Duration::from_secs(2),
            move || {
                let Some(ui) = ui_weak.upgrade() else {
                    return;
                };
                refresh_system_theme(&ui, &settings_state, &activity);
                refresh_keep_awake(&server_slot, &settings_state, &activity, &keep_awake_active);
                match ui.global::<AppData>().get_current_section() {
                    1 => refresh_players_ui(&ui, &server_slot, &store_dir),
                    3 => refresh_folders_ui(&ui, &settings_state, &refresh_state),
                    _ => {}
                }
            },
        );
        std::mem::forget(timer);
    }

    refresh_activity_ui(&ui, &activity_session, &activity_state);
    refresh_players_ui(&ui, &server_slot, &store_dir);
    refresh_folders_ui(&ui, &settings_state, &refresh_state);
    refresh_options_ui(&ui, &settings_state);
    refresh_updater_ui(&ui, &updater_state);

    // ── Bandeja del sistema y cierre a bandeja ──────────────────────────
    if tray_enabled_by_env() {
        match VibeTray::new() {
            Ok(tray) => {
                tray.set_server_active(server_slot.borrow().is_some());
                let weak = ui.as_weak();
                tray.on_show_window(move || {
                    if let Some(ui) = weak.upgrade() {
                        let _ = ui.show();
                        ui.invoke_restore_focus();
                    }
                });
                let weak = ui.as_weak();
                tray.on_toggle_server(move || {
                    if let Some(ui) = weak.upgrade() {
                        ui.global::<AppData>().invoke_toggle_server();
                    }
                });
                tray.on_exit_app(move || {
                    let _ = slint::quit_event_loop();
                });
                match tray.show() {
                    Ok(()) => {
                        *tray_slot.borrow_mut() = Some(tray);
                    }
                    Err(error) => {
                        eprintln!("No se pudo mostrar la bandeja: {error}");
                        activity.record(format!("No se pudo mostrar la bandeja: {error}"));
                    }
                }
            }
            Err(error) => {
                eprintln!("No se pudo crear la bandeja: {error}");
                activity.record(format!("No se pudo crear la bandeja: {error}"));
            }
        }
    }
    let tray_active = tray_slot.borrow().is_some();
    if tray_active {
        let weak = ui.as_weak();
        let tray_slot_timer = Rc::clone(&tray_slot);
        let last = Rc::new(Cell::new(server_slot.borrow().is_some()));
        let timer = slint::Timer::default();
        timer.start(
            slint::TimerMode::Repeated,
            Duration::from_millis(250),
            move || {
                let Some(ui) = weak.upgrade() else {
                    return;
                };
                let active = ui.global::<AppData>().get_server_active();
                if active != last.get() {
                    last.set(active);
                    if let Some(tray) = tray_slot_timer.borrow().as_ref() {
                        tray.set_server_active(active);
                    }
                }
            },
        );
        std::mem::forget(timer);
    }
    {
        let ui_weak = ui.as_weak();
        ui.global::<AppData>().on_minimize_window(move || {
            if let Some(ui) = ui_weak.upgrade() {
                ui.window().set_minimized(true);
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        ui.global::<AppData>().on_toggle_maximize(move || {
            if let Some(ui) = ui_weak.upgrade() {
                let window = ui.window();
                window.set_maximized(!window.is_maximized());
            }
        });
    }
    {
        let ui_weak = ui.as_weak();
        let settings_for_close = Rc::clone(&settings_state);
        let activity_for_close = Arc::clone(&activity);
        ui.global::<AppData>().on_close_window(move || {
            if let Some(ui) = ui_weak.upgrade() {
                if tray_active && settings_for_close.borrow().minimize_to_tray {
                    activity_for_close.record("La app quedó en el área de notificación.");
                    let _ = ui.hide();
                } else {
                    let _ = slint::quit_event_loop();
                }
            }
        });
    }
    {
        let settings_for_close = Rc::clone(&settings_state);
        let activity_for_close = Arc::clone(&activity);
        ui.window().on_close_requested(move || {
            if tray_active && settings_for_close.borrow().minimize_to_tray {
                activity_for_close.record("La app quedó en el área de notificación.");
                slint::CloseRequestResponse::HideWindow
            } else {
                let _ = slint::quit_event_loop();
                slint::CloseRequestResponse::HideWindow
            }
        });
    }

    #[cfg(feature = "qa")]
    {
        let section = qa_initial_section();
        if section != 0 {
            show_section(
                &ui,
                section,
                &activity_session,
                &activity_state,
                &server_slot,
                &store_dir,
                &settings_state,
                &refresh_state,
            );
        }
        let palette_qa = std::env::var_os("VIBEDLNA_RS_QA_PALETTE").is_some_and(|value| {
            let value = value.to_string_lossy();
            !value.is_empty() && value != "0"
        });
        if palette_qa {
            open_palette(&ui, &palette_state);
            if let Ok(query) = std::env::var("VIBEDLNA_RS_QA_PALETTE_QUERY") {
                if !query.is_empty() {
                    ui.global::<AppData>()
                        .set_palette_query(query.clone().into());
                    apply_palette_query(&ui, &palette_state, query);
                }
            }
        }
    }

    // Las capturas automáticas pueden abrir la ventana fuera de pantalla para no
    // interrumpir el escritorio. El snapshot de QA la aparta siempre. No afecta
    // al uso normal de la app.
    let snapshot_requested = cfg!(feature = "qa")
        && std::env::var_os("VIBEDLNA_RS_QA_SNAPSHOT").is_some_and(|value| !value.is_empty());
    if snapshot_requested || std::env::var_os("VIBEDLNA_RS_QA_OFFSCREEN").is_some() {
        ui.window()
            .set_position(slint::PhysicalPosition::new(-4000, 0));
    }

    #[cfg(feature = "qa")]
    schedule_qa_snapshot(&ui);

    let start_hidden = cli.minimized
        && tray_active
        && settings_state.borrow().start_minimized
        && settings_state.borrow().minimize_to_tray;
    if start_hidden {
        activity.record("La app quedó en el área de notificación.");
    }
    start_scan(
        &ui,
        initial_folders,
        initial_options,
        Arc::clone(&server_info),
        refresh_state,
        true,
    );
    let run_result = if start_hidden {
        let result = slint::run_event_loop();
        let _ = ui.hide();
        result
    } else {
        ui.run()
    };
    // Al cerrar la ventana se detiene el servidor de forma ordenada (byebye SSDP).
    let server = server_slot.borrow_mut().take();
    if let Some(mut server) = server {
        server.stop();
        activity.record("Servidor detenido.");
    }
    if keep_awake_active.get() && platform::set_keep_awake(false) {
        keep_awake_active.set(false);
        activity.record("El PC vuelve a seguir el plan de energía.");
    }
    let _ = tray_slot.borrow_mut().take();
    run_result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acepta_data_dir_y_varias_carpetas_media() {
        let cli = parse_args(
            [
                "--data-dir".to_string(),
                r"C:\Temp\datos".to_string(),
                "--media".to_string(),
                r"D:\Peliculas".to_string(),
                "--media".to_string(),
                r"D:\Series".to_string(),
            ]
            .into_iter(),
        )
        .unwrap();
        assert_eq!(cli.data_dir, Some(PathBuf::from(r"C:\Temp\datos")));
        assert_eq!(
            cli.media,
            vec![PathBuf::from(r"D:\Peliculas"), PathBuf::from(r"D:\Series")]
        );
    }

    #[test]
    fn sin_argumentos_usa_los_valores_por_defecto() {
        assert_eq!(parse_args(Vec::<String>::new()).unwrap(), Cli::default());
    }

    #[test]
    fn acepta_minimized() {
        let cli = parse_args(["--minimized".to_string()]).unwrap();
        assert!(cli.minimized);
        let cli = parse_args(
            [
                "--data-dir".to_string(),
                r"C:\Temp\datos".to_string(),
                "--minimized".to_string(),
            ]
            .into_iter(),
        )
        .unwrap();
        assert!(cli.minimized);
        assert_eq!(cli.data_dir, Some(PathBuf::from(r"C:\Temp\datos")));
    }

    #[test]
    fn rechaza_argumentos_incompletos_o_desconocidos() {
        assert!(parse_args(["--media".to_string()]).is_err());
        assert!(parse_args(["--data-dir".to_string()]).is_err());
        assert!(parse_args(["--otra".to_string()]).is_err());
    }

    #[test]
    fn media_de_sesion_reemplaza_las_carpetas_guardadas() {
        let mut settings = AppSettings::default();
        settings.media_folders = vec![PathBuf::from(r"D:\Guardada")];
        assert_eq!(
            current_folders(&settings, &[PathBuf::from(r"D:\Sesion")]),
            vec![PathBuf::from(r"D:\Sesion")]
        );
        assert_eq!(
            current_folders(&settings, &[]),
            vec![PathBuf::from(r"D:\Guardada")]
        );
        assert_eq!(
            current_folders(
                &settings,
                &[
                    PathBuf::from(r"D:\Sesion"),
                    PathBuf::from(r" d:\sesion "),
                    PathBuf::from(""),
                    PathBuf::from(r"D:\Otra"),
                ]
            ),
            vec![PathBuf::from(r"D:\Sesion"), PathBuf::from(r"D:\Otra")]
        );
    }

    #[test]
    fn convierte_conteos_sin_desbordar() {
        assert_eq!(count_to_int(0), 0);
        assert_eq!(count_to_int(12), 12);
        assert_eq!(count_to_int(usize::MAX), i32::MAX);
    }

    #[test]
    fn las_etiquetas_del_servidor_reflejan_su_estado_real() {
        let stopped = ServerInfo {
            active: false,
            address: String::new(),
            can_start: true,
        };
        assert_eq!(server_chip_label(&stopped), "SERVIDOR DETENIDO");
        assert_eq!(server_action_hint(&stopped), "PULSA INICIAR PARA COMPARTIR");
        assert_eq!(
            server_feedback(&stopped),
            ServerFeedback {
                active: false,
                address: None,
                can_start: true
            }
        );

        let active = ServerInfo {
            active: true,
            address: "http://192.168.1.20:8210".into(),
            can_start: true,
        };
        assert_eq!(server_chip_label(&active), "SERVIDOR EN LÍNEA");
        assert_eq!(server_action_hint(&active), "http://192.168.1.20:8210");
        assert_eq!(
            server_feedback(&active).address.as_deref(),
            Some("http://192.168.1.20:8210")
        );

        let no_folders = ServerInfo::default();
        assert_eq!(server_chip_label(&no_folders), "SIN SERVIDOR");
        assert_eq!(server_action_hint(&no_folders), "AÑADE CARPETAS PRIMERO");
        assert!(!server_feedback(&no_folders).can_start);
    }

    #[test]
    fn solo_se_inicia_con_carpetas_existentes() {
        let temp = tempfile::tempdir().unwrap();
        assert!(!folders_can_start(&[]));
        assert!(!folders_can_start(&[temp.path().join("no-existe")]));
        assert!(folders_can_start(&[temp.path().to_path_buf()]));
        assert!(folders_can_start(&[
            temp.path().join("no-existe"),
            temp.path().to_path_buf()
        ]));
    }

    #[test]
    fn espera_carpetas_solo_si_el_autoarranque_esta_activo_y_faltan_todas() {
        let temp = tempfile::tempdir().unwrap();
        let existente = temp.path().to_path_buf();
        let ausente = temp.path().join("no-existe");
        assert!(should_wait_for_folders(true, &[ausente.clone()]));
        assert!(should_wait_for_folders(
            true,
            &[ausente.clone(), temp.path().join("otra-ausente")]
        ));
        assert!(!should_wait_for_folders(false, &[ausente.clone()]));
        assert!(!should_wait_for_folders(true, &[existente.clone()]));
        assert!(!should_wait_for_folders(
            true,
            &[existente, ausente.clone()]
        ));
        assert!(!should_wait_for_folders(true, &[]));
    }

    #[test]
    fn ruta_del_registro_segun_la_carpeta_de_datos() {
        let dir = Path::new(r"D:\Datos");
        assert_eq!(
            activity_log_display(dir, true, false),
            r"D:\Datos\VibeDLNA.log"
        );
        assert_eq!(
            activity_log_display(dir, true, true),
            r"D:\Datos\VibeDLNA.log"
        );
        assert_eq!(
            activity_log_display(dir, false, false),
            r"%APPDATA%\VibeDLNA-rs\VibeDLNA.log"
        );
        assert_eq!(
            activity_log_display(dir, false, true),
            r"%APPDATA%\VibeDLNA-rs-dev\VibeDLNA.log"
        );
    }

    #[test]
    fn estado_de_actualizaciones_y_comprobacion_automatica() {
        assert_eq!(
            update_status_line("hay v0.2.0 disponible", "09:05"),
            "Revisado hoy a las 09:05 · hay v0.2.0 disponible"
        );
        assert!(auto_check_updates_wanted(false, false));
        assert!(auto_check_updates_wanted(false, true));
        assert!(auto_check_updates_wanted(true, true));
        assert!(!auto_check_updates_wanted(true, false));
        let state = UpdaterState::default();
        assert!(!state.busy);
        assert!(!state.available);
        assert_eq!(state.status, "Sin revisar todavía.");
    }
}
