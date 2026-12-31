//! Servidor DLNA/UPnP sobre HTTP + SSDP, con la misma superficie que
//! `DlnaServer.cs`: descripción, SCPD, ContentDirectory, ConnectionManager,
//! recursos con Range, miniaturas y landing page, además de vigilancia de
//! cambios para el auto-rescan. Los metadatos técnicos y la actividad se
//! integrarán sobre esta base.

use crate::catalog::{DlnaEntry, DlnaLibrary, ROOT_OBJECT_ID};
use crate::client_identity::ClientIdentity;
use crate::dlna_xml::{
    CONNECTION_MANAGER_SERVICE, CONTENT_DIRECTORY_SERVICE, build_didl, build_didl_with,
    connection_manager_scpd, content_directory_scpd, content_disposition, device_description,
    escape_xml_text, soap_fault, soap_response, source_protocol_info,
};
use crate::http::{
    HttpRequest, RangeRequestKind, parse_range, read_request, unescape_data_string, write_header,
    write_response,
};
use crate::library::ShareOptions;
use crate::media::MediaKind;
use crate::media_description::{MediaProbe, default_media_probe};
use crate::ssdp::{SsdpServer, local_ipv4};
use crate::thumbnail::{ThumbnailCache, ThumbnailProvider, default_thumbnail_provider};
use crate::viewing::{ActivitySnapshot, Clock, ViewingActivity};
use crate::warmup::{ThumbnailWarmup, WarmupFailureCallback};
use crate::watcher::{ChangeCallback, ChangeWatcher, WatchErrorCallback};
use std::fs;
use std::io::{self, Read, Seek, SeekFrom};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime};

pub type MessageCallback = Arc<dyn Fn(String) + Send + Sync>;
pub type LibraryChangedCallback = Arc<dyn Fn() + Send + Sync>;

#[derive(Clone)]
pub struct DlnaConfig {
    pub media_folders: Vec<PathBuf>,
    pub friendly_name: String,
    pub uuid: String,
    pub port: u16,
    pub share_videos: bool,
    pub share_audio: bool,
    pub share_images: bool,
    pub enable_ssdp: bool,
    /// Vigila las carpetas y relanza el escaneo DLNA cuando cambian archivos
    /// (`AutoRescanLibrary`). Desactivado por defecto en `DlnaConfig::new`;
    /// la app lo activa según los ajustes.
    pub auto_rescan: bool,
    /// Aviso opcional tras un auto-rescan aceptado, para refrescar la UI.
    pub on_library_changed: Option<LibraryChangedCallback>,
    /// Carpeta de la caché de miniaturas. `None` desactiva miniaturas y
    /// calentamiento; la app la activa con `%LOCALAPPDATA%\VibeDLNA-rs`.
    pub thumbnail_cache_dir: Option<PathBuf>,
    /// Proveedor de miniaturas inyectable; por defecto, el Shell de Windows.
    pub thumbnail_provider: Option<Arc<dyn ThumbnailProvider>>,
    /// Proveedor de metadatos técnicos; por defecto, el Shell de Windows.
    pub media_probe: Option<Arc<dyn MediaProbe>>,
    /// Carpeta de los JSON de actividad (`seguir-viendo.json`, `reproductores.json`).
    /// `None` mantiene la actividad solo en memoria (pruebas/embebido); la app usa
    /// su carpeta de datos (`%APPDATA%\VibeDLNA-rs` o `--data-dir`).
    pub activity_dir: Option<PathBuf>,
    /// Reloj inyectable para pruebas deterministas de las ventanas de actividad.
    /// `None` usa el reloj real (`SystemTime::now`).
    pub activity_clock: Option<Clock>,
    /// Solo para pruebas o usos incrustados; en producción se elige la IPv4 local.
    pub local_ip: Option<Ipv4Addr>,
    pub on_message: Option<MessageCallback>,
}

impl DlnaConfig {
    pub fn new(
        media_folders: Vec<PathBuf>,
        friendly_name: impl Into<String>,
        uuid: impl Into<String>,
        port: u16,
        options: ShareOptions,
    ) -> Self {
        Self {
            media_folders,
            friendly_name: friendly_name.into(),
            uuid: uuid.into(),
            port,
            share_videos: options.videos,
            share_audio: options.audio,
            share_images: options.images,
            enable_ssdp: true,
            auto_rescan: false,
            on_library_changed: None,
            thumbnail_cache_dir: None,
            thumbnail_provider: None,
            media_probe: None,
            activity_dir: None,
            activity_clock: None,
            local_ip: None,
            on_message: None,
        }
    }

    /// Configuración de servidor para pruebas HTTP deterministas, sin SSDP.
    pub fn for_test(
        media_folders: Vec<PathBuf>,
        friendly_name: impl Into<String>,
        uuid: impl Into<String>,
    ) -> Self {
        let mut config = Self::new(
            media_folders,
            friendly_name,
            uuid,
            0,
            ShareOptions::default(),
        );
        config.enable_ssdp = false;
        config.local_ip = Some(Ipv4Addr::LOCALHOST);
        config
    }

    fn options(&self) -> ShareOptions {
        ShareOptions {
            videos: self.share_videos,
            audio: self.share_audio,
            images: self.share_images,
        }
    }
}

struct ServerState {
    config: DlnaConfig,
    options: ShareOptions,
    base_url: String,
    library: RwLock<DlnaLibrary>,
    system_update_id: AtomicU32,
    running: AtomicBool,
    count_generation: AtomicU64,
    last_rescan: Mutex<Option<Instant>>,
    thumbnails: Option<Arc<ThumbnailCache>>,
    warmup: Mutex<Option<ThumbnailWarmup>>,
    viewing: ViewingActivity,
}

impl ServerState {
    fn message(&self, text: impl Into<String>) {
        if let Some(callback) = &self.config.on_message {
            callback(text.into());
        }
    }
}

/// Servidor en ejecución. Al hacer `stop` (o `Drop`) anuncia `byebye`, cierra
/// el listener y espera al hilo de aceptación.
pub struct DlnaServer {
    state: Arc<ServerState>,
    stop: Arc<AtomicBool>,
    accept_thread: Option<JoinHandle<()>>,
    ssdp: Option<SsdpServer>,
    watchers: ChangeWatcher,
    port: u16,
    local_ip: Ipv4Addr,
}

impl DlnaServer {
    pub fn start(config: DlnaConfig) -> io::Result<Self> {
        let options = config.options();

        let (listener, port) =
            match TcpListener::bind(SocketAddr::from((Ipv4Addr::UNSPECIFIED, config.port))) {
                Ok(listener) => {
                    let port = listener.local_addr()?.port();
                    (listener, port)
                }
                Err(error) if config.port != 0 => {
                    if let Some(callback) = &config.on_message {
                        callback(format!(
                            "El puerto {} no esta disponible ({}); se usara un puerto libre.",
                            config.port,
                            error.kind()
                        ));
                    }
                    let listener = TcpListener::bind(SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0)))?;
                    let port = listener.local_addr()?.port();
                    (listener, port)
                }
                Err(error) => return Err(error),
            };
        listener.set_nonblocking(true)?;
        let local_ip = config.local_ip.unwrap_or_else(local_ipv4);
        let base_url = format!("http://{local_ip}:{port}");

        let thumbnails = match config.thumbnail_cache_dir.clone() {
            Some(directory) => {
                let provider = config
                    .thumbnail_provider
                    .clone()
                    .unwrap_or_else(default_thumbnail_provider);
                let probe = config
                    .media_probe
                    .clone()
                    .unwrap_or_else(default_media_probe);
                match ThumbnailCache::new(directory, provider, probe) {
                    Ok(cache) => Some(Arc::new(cache)),
                    Err(error) => {
                        if let Some(callback) = &config.on_message {
                            callback(format!("No se pudieron preparar las miniaturas: {error}"));
                        }
                        None
                    }
                }
            }
            None => None,
        };
        let viewing = match config.activity_clock.clone() {
            Some(clock) => ViewingActivity::with_clock(config.activity_dir.clone(), clock),
            None => ViewingActivity::new(config.activity_dir.clone()),
        };

        let state = Arc::new(ServerState {
            config: config.clone(),
            options,
            base_url: base_url.clone(),
            // Biblioteca vacía hasta el escaneo inicial; así el vigilante
            // puede armarse antes de recorrer las carpetas.
            library: RwLock::new(DlnaLibrary::new(&[], options)),
            system_update_id: AtomicU32::new(1),
            running: AtomicBool::new(true),
            count_generation: AtomicU64::new(0),
            last_rescan: Mutex::new(None),
            thumbnails,
            warmup: Mutex::new(None),
            viewing,
        });

        let stop = Arc::new(AtomicBool::new(false));
        let initializing = Arc::new(AtomicBool::new(true));

        let mut watchers = if config.auto_rescan {
            let trigger_state = Arc::clone(&state);
            let initializing_watch = Arc::clone(&initializing);
            let on_change: ChangeCallback = Arc::new(move || {
                // Un aviso durante el escaneo inicial espera a que la
                // biblioteca esté publicada y entonces relanza el escaneo.
                while initializing_watch.load(Ordering::SeqCst) {
                    if !trigger_state.running.load(Ordering::SeqCst) {
                        return;
                    }
                    thread::sleep(Duration::from_millis(10));
                }
                // Si el primer aviso cae dentro del throttle de 500 ms, se
                // reintenta hasta capturar el estado final (copias grandes).
                for _ in 0..20 {
                    if !trigger_state.running.load(Ordering::SeqCst) {
                        return;
                    }
                    if rescan_state(&trigger_state) {
                        if let Some(callback) = &trigger_state.config.on_library_changed {
                            callback();
                        }
                        return;
                    }
                    thread::sleep(Duration::from_millis(50));
                }
            });
            let error_state = Arc::clone(&state);
            let on_error: WatchErrorCallback =
                Arc::new(move |message| error_state.message(message));
            // Se vigilan todas las raíces configuradas, también las ausentes:
            // el vigilante avisa cuando aparecen (USB/red) y rearma la
            // notificación nativa; las de red usan sondeo periódico.
            let watched: Vec<PathBuf> = config.media_folders.clone();
            ChangeWatcher::start(&watched, on_change, on_error)
        } else {
            ChangeWatcher::none()
        };

        // Escaneo inicial con el vigilante ya armado y su línea base tomada:
        // un cambio durante el escaneo no se pierde (queda encolado en
        // `on_change` hasta que la biblioteca esté publicada).
        {
            let library = DlnaLibrary::new(&config.media_folders, options);
            *state
                .library
                .write()
                .unwrap_or_else(|poisoned| poisoned.into_inner()) = library;
        }
        start_video_count(&state);

        let accept_state = Arc::clone(&state);
        let accept_stop = Arc::clone(&stop);
        let accept_thread = match thread::Builder::new()
            .name("vibedlna-http".to_string())
            .spawn(move || accept_loop(listener, accept_state, accept_stop))
        {
            Ok(handle) => handle,
            Err(error) => {
                // Desbloquea cualquier aviso que esté esperando a que termine
                // la inicialización antes de parar el vigilante.
                initializing.store(false, Ordering::SeqCst);
                state.running.store(false, Ordering::SeqCst);
                watchers.stop();
                return Err(error);
            }
        };

        restart_warmup(&state);
        initializing.store(false, Ordering::SeqCst);

        let mut ssdp = None;
        if config.enable_ssdp {
            let location = format!("{base_url}/description.xml");
            match SsdpServer::start(&config.uuid, local_ip, &location, config.on_message.clone()) {
                Ok(server) => ssdp = Some(server),
                Err(error) => state.message(format!(
                    "Servidor activo, pero el anuncio DLNA no pudo abrir el puerto SSDP: {error}"
                )),
            }
        }

        Ok(Self {
            state,
            stop,
            accept_thread: Some(accept_thread),
            ssdp,
            watchers,
            port,
            local_ip,
        })
    }

    pub fn port(&self) -> u16 {
        self.port
    }

    pub fn local_ip(&self) -> Ipv4Addr {
        self.local_ip
    }

    pub fn base_url(&self) -> String {
        self.state.base_url.clone()
    }

    pub fn description_url(&self) -> String {
        format!("{}/description.xml", self.state.base_url)
    }

    pub fn is_running(&self) -> bool {
        self.state.running.load(Ordering::SeqCst)
    }

    pub fn system_update_id(&self) -> u32 {
        self.state.system_update_id.load(Ordering::SeqCst)
    }

    pub fn library_snapshot(&self) -> DlnaLibrary {
        self.state
            .library
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    /// Fuerza el recuento de videos y lo publica en la descripción de la raíz.
    /// La producción lo hace en segundo plano; las pruebas pueden esperar con esto.
    pub fn count_videos_now(&self) -> usize {
        self.state.count_generation.fetch_add(1, Ordering::SeqCst);
        let count = self
            .state
            .library
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .compute_video_count();
        self.state
            .library
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .set_video_count(Some(count));
        count
    }

    /// Reconstruye la biblioteca, incrementa `SystemUpdateID` y relanza el
    /// recuento de videos. Como WinForms, ignora llamadas separadas menos de 500 ms.
    pub fn rescan(&self) -> bool {
        rescan_state(&self.state)
    }

    /// Instantánea de la actividad (viendo ahora, seguir viendo y reproductores
    /// vistos) para la UI. No mide ni modifica el estado.
    pub fn activity_snapshot(&self) -> ActivitySnapshot {
        self.state.viewing.snapshot()
    }

    /// Acceso de solo lectura al modelo de actividad (pruebas y UI).
    pub fn viewing_activity(&self) -> &ViewingActivity {
        &self.state.viewing
    }

    /// Detiene el servidor de forma ordenada. Es idempotente.
    pub fn stop(&mut self) {
        if !self.state.running.swap(false, Ordering::SeqCst) {
            return;
        }
        self.stop.store(true, Ordering::SeqCst);
        stop_warmup(&self.state);
        self.watchers.stop();
        if let Some(mut ssdp) = self.ssdp.take() {
            ssdp.stop();
        }
        if let Some(thread) = self.accept_thread.take() {
            let _ = thread.join();
        }
        self.state.viewing.flush();
    }
}

/// Reconstruye la biblioteca DLNA si el throttle de 500 ms lo permite.
/// Devuelve si el escaneo se aceptó; es la base de `rescan()` y del
/// auto-rescan por cambios en disco.
fn rescan_state(state: &Arc<ServerState>) -> bool {
    if !state.running.load(Ordering::SeqCst) {
        return false;
    }
    {
        let mut last = state
            .last_rescan
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(previous) = *last {
            if previous.elapsed() < Duration::from_millis(500) {
                return false;
            }
        }
        *last = Some(Instant::now());
    }
    if let Some(cache) = &state.thumbnails {
        cache.invalidate();
    }
    let previous_video_count = state
        .library
        .read()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .video_count();
    let mut rebuilt = DlnaLibrary::new(&state.config.media_folders, state.options);
    rebuilt.set_video_count(previous_video_count);
    *state
        .library
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner()) = rebuilt;
    state.system_update_id.fetch_add(1, Ordering::SeqCst);
    start_video_count(state);
    restart_warmup(state);
    state.message("Biblioteca DLNA actualizada.");
    true
}

/// Sustituye la pasada de calentamiento actual por una nueva. Serializa el
/// cambio con el mutex para que dos rescans simultáneos no dejen hilos sueltos.
fn restart_warmup(state: &Arc<ServerState>) {
    let mut slot = state
        .warmup
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(mut previous) = slot.take() {
        previous.stop();
    }
    if !state.running.load(Ordering::SeqCst) {
        return;
    }
    let Some(cache) = &state.thumbnails else {
        return;
    };
    let failure_state = Arc::clone(state);
    let on_failure: Option<WarmupFailureCallback> = Some(Arc::new(move |message| {
        failure_state.message(message);
    }));
    *slot = Some(ThumbnailWarmup::start(
        Arc::clone(cache),
        state.config.media_folders.clone(),
        state.options,
        on_failure,
    ));
}

fn stop_warmup(state: &ServerState) {
    let mut slot = state
        .warmup
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(mut warmup) = slot.take() {
        warmup.stop();
    }
}

impl Drop for DlnaServer {
    fn drop(&mut self) {
        self.stop();
    }
}

fn start_video_count(state: &Arc<ServerState>) {
    let generation = state.count_generation.fetch_add(1, Ordering::SeqCst) + 1;
    let state = Arc::clone(state);
    let _ = thread::Builder::new()
        .name("vibedlna-count".to_string())
        .spawn(move || {
            let count = state
                .library
                .read()
                .unwrap_or_else(|poisoned| poisoned.into_inner())
                .compute_video_count();
            if state.count_generation.load(Ordering::SeqCst) == generation {
                state
                    .library
                    .write()
                    .unwrap_or_else(|poisoned| poisoned.into_inner())
                    .set_video_count(Some(count));
            }
        });
}

fn accept_loop(listener: TcpListener, state: Arc<ServerState>, stop: Arc<AtomicBool>) {
    while !stop.load(Ordering::SeqCst) {
        match listener.accept() {
            Ok((stream, _)) => {
                let state = Arc::clone(&state);
                let _ = thread::Builder::new()
                    .name("vibedlna-client".to_string())
                    .spawn(move || {
                        handle_connection(state, stream);
                    });
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(10));
            }
            Err(_) => {
                if stop.load(Ordering::SeqCst) {
                    break;
                }
                thread::sleep(Duration::from_millis(10));
            }
        }
    }
}

fn handle_connection(state: Arc<ServerState>, mut stream: TcpStream) {
    let _ = stream.set_nonblocking(false);
    let remote_address = stream
        .peer_addr()
        .map(|address| address.ip().to_string())
        .unwrap_or_default();
    let request = match read_request(&mut stream) {
        Ok(Some(mut request)) => {
            request.remote_address = remote_address;
            request
        }
        _ => return,
    };

    // Los clientes DLNA cierran mientras sondean; los errores de una petición
    // no deben tumbar el servidor ni ensuciar la salida.
    let _ = route_request(&state, &request, &mut stream);
}

fn route_request(
    state: &Arc<ServerState>,
    request: &HttpRequest,
    stream: &mut TcpStream,
) -> io::Result<()> {
    let method = request.method.to_ascii_uppercase();
    let path = request.path();
    let path_lower = path.to_ascii_lowercase();

    if method == "OPTIONS" {
        return write_response(
            stream,
            &request.method,
            200,
            "OK",
            "text/plain",
            &[],
            &[("Allow", "GET, HEAD, POST, OPTIONS, SUBSCRIBE, UNSUBSCRIBE")],
        );
    }
    if method == "SUBSCRIBE" || method == "UNSUBSCRIBE" {
        let sid = format!("uuid:{}", uuid::Uuid::new_v4());
        return write_response(
            stream,
            &request.method,
            200,
            "OK",
            "text/plain",
            &[],
            &[("SID", &sid), ("TIMEOUT", "Second-1800")],
        );
    }

    if method == "GET" || method == "HEAD" {
        if path_lower == "/" {
            let body = build_landing_page(state);
            return write_response(
                stream,
                &request.method,
                200,
                "OK",
                "text/html; charset=utf-8",
                body.as_bytes(),
                &[],
            );
        }
        if path_lower == "/description.xml" || path_lower == "/rootdesc.xml" {
            let body = device_description(&state.config.friendly_name, &state.config.uuid);
            return write_response(
                stream,
                &request.method,
                200,
                "OK",
                "text/xml; charset=utf-8",
                body.as_bytes(),
                &[],
            );
        }
        if path_lower == "/contentdirectory/scpd.xml" {
            let body = content_directory_scpd();
            return write_response(
                stream,
                &request.method,
                200,
                "OK",
                "text/xml; charset=utf-8",
                body.as_bytes(),
                &[],
            );
        }
        if path_lower == "/connectionmanager/scpd.xml" {
            let body = connection_manager_scpd();
            return write_response(
                stream,
                &request.method,
                200,
                "OK",
                "text/xml; charset=utf-8",
                body.as_bytes(),
                &[],
            );
        }
        if path_lower.starts_with("/thumbnail/") {
            return write_thumbnail(state, request, stream, &path);
        }
        if path_lower.starts_with("/media/") {
            return write_media(state, request, stream, &path);
        }
    }

    if method == "POST" && path_lower == "/contentdirectory/control" {
        return handle_content_directory_control(state, request, stream);
    }
    if method == "POST" && path_lower == "/connectionmanager/control" {
        return handle_connection_manager_control(state, request, stream);
    }

    not_found(stream, request)
}

fn not_found(stream: &mut TcpStream, request: &HttpRequest) -> io::Result<()> {
    write_response(
        stream,
        &request.method,
        404,
        "Not Found",
        "text/plain; charset=utf-8",
        b"Not found",
        &[],
    )
}

fn not_found_plain(stream: &mut TcpStream, request: &HttpRequest) -> io::Result<()> {
    write_response(
        stream,
        &request.method,
        404,
        "Not Found",
        "text/plain",
        b"Not found",
        &[],
    )
}

fn write_media(
    state: &ServerState,
    request: &HttpRequest,
    stream: &mut TcpStream,
    path: &str,
) -> io::Result<()> {
    let segments: Vec<&str> = path
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();
    if segments.len() < 2 {
        return not_found_plain(stream, request);
    }
    let object_id = unescape_data_string(segments[1]);
    let Some((file_path, media)) = ({
        let library = state
            .library
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        library.try_get_file(&object_id)
    }) else {
        return not_found_plain(stream, request);
    };

    let metadata = match fs::metadata(&file_path) {
        Ok(metadata) => metadata,
        Err(_) => return not_found_plain(stream, request),
    };
    let file_length = metadata.len() as i64;
    let mut start = 0i64;
    let mut end = file_length - 1;
    let mut is_partial = false;
    if let Some(range_header) = request.header("Range") {
        let parsed = parse_range(range_header, file_length);
        match parsed.kind {
            RangeRequestKind::Partial => {
                start = parsed.start;
                end = parsed.end;
                is_partial = true;
            }
            RangeRequestKind::Unsatisfiable => {
                let client = client_of(request);
                let message = state
                    .viewing
                    .record_range_out_of_bounds(&client, &file_path);
                state.message(message);
                let content_range = format!("bytes */{file_length}");
                return write_response(
                    stream,
                    &request.method,
                    416,
                    "Range Not Satisfiable",
                    "text/plain",
                    &[],
                    &[("Content-Range", &content_range)],
                );
            }
            RangeRequestKind::None => {}
        }
    }

    // Actividad (§D): solo pedidos GET de video que se van a servir; el resto
    // (HEAD, audio, imágenes) solo actualiza el reproductor visto.
    let client = client_of(request);
    if media.kind == MediaKind::Video && request.method.eq_ignore_ascii_case("GET") {
        let duration_ticks = state
            .thumbnails
            .as_ref()
            .and_then(|cache| cache.try_get_cached_duration_ticks(&file_path));
        let technical = state
            .thumbnails
            .as_ref()
            .and_then(|cache| cache.try_get_cached_technical(&file_path));
        if let Some(message) = state.viewing.record_video_range(
            &client,
            &file_path,
            start.max(0) as u64,
            file_length.max(0) as u64,
            duration_ticks,
            technical.as_ref(),
        ) {
            state.message(message);
        }
    } else {
        state.viewing.note_client(&client);
    }

    let content_length = (end - start + 1).max(0) as u64;
    let file_name = file_path
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default();
    let disposition = content_disposition(&file_name);
    let last_modified = metadata
        .modified()
        .map(httpdate::fmt_http_date)
        .unwrap_or_else(|_| httpdate::fmt_http_date(SystemTime::now()));
    let mut extra_headers: Vec<(&str, &str)> = vec![
        ("Accept-Ranges", "bytes"),
        ("Content-Disposition", &disposition),
        ("Last-Modified", &last_modified),
        ("transferMode.dlna.org", "Streaming"),
        (
            "contentFeatures.dlna.org",
            "DLNA.ORG_OP=01;DLNA.ORG_FLAGS=01700000000000000000000000000000",
        ),
    ];
    let content_range;
    if is_partial {
        content_range = format!("bytes {start}-{end}/{file_length}");
        extra_headers.push(("Content-Range", &content_range));
    }

    write_header(
        stream,
        if is_partial { 206 } else { 200 },
        if is_partial { "Partial Content" } else { "OK" },
        media.mime_type,
        content_length,
        &extra_headers,
    )?;
    if request.method.eq_ignore_ascii_case("HEAD") {
        return Ok(());
    }

    let mut file = fs::File::open(&file_path)?;
    file.seek(SeekFrom::Start(start.max(0) as u64))?;
    let mut limited = file.take(content_length);
    io::copy(&mut limited, stream)?;
    Ok(())
}

/// Sirve un JPG ya preparado por el calentamiento. Nunca genera miniaturas ni
/// lee el medio original; el checksum debe ser SHA-256 de 64 hex y el archivo
/// `<checksum>.jpg` debe existir y no estar vacío.
fn write_thumbnail(
    state: &ServerState,
    request: &HttpRequest,
    stream: &mut TcpStream,
    path: &str,
) -> io::Result<()> {
    let Some(cache) = &state.thumbnails else {
        return not_found_plain(stream, request);
    };
    let segments: Vec<&str> = path
        .split('/')
        .filter(|segment| !segment.is_empty())
        .collect();
    if segments.len() != 2 {
        return not_found_plain(stream, request);
    }
    let name = segments[1];
    let name_bytes = name.as_bytes();
    if name_bytes.len() <= 4 || !name_bytes[name_bytes.len() - 4..].eq_ignore_ascii_case(b".jpg") {
        return not_found_plain(stream, request);
    }
    let checksum = &name[..name.len() - 4];
    let Some(thumbnail_path) = cache.thumbnail_path(checksum) else {
        return not_found_plain(stream, request);
    };
    let bytes = match fs::read(&thumbnail_path) {
        Ok(bytes) if !bytes.is_empty() => bytes,
        _ => return not_found_plain(stream, request),
    };
    let last_modified = fs::metadata(&thumbnail_path)
        .ok()
        .and_then(|metadata| metadata.modified().ok())
        .map(httpdate::fmt_http_date)
        .unwrap_or_else(|| httpdate::fmt_http_date(SystemTime::now()));
    write_response(
        stream,
        &request.method,
        200,
        "OK",
        "image/jpeg",
        &bytes,
        &[
            ("Cache-Control", "public, max-age=31536000, immutable"),
            ("Content-Disposition", "inline; filename=\"thumbnail.jpg\""),
            ("Last-Modified", &last_modified),
        ],
    )
}

fn handle_content_directory_control(
    state: &Arc<ServerState>,
    request: &HttpRequest,
    stream: &mut TcpStream,
) -> io::Result<()> {
    let action = soap_action(request);
    let body = request.body_text();
    let document = match roxmltree::Document::parse(&body) {
        Ok(document) => document,
        Err(error) => {
            let fault = soap_fault(501, &error.to_string());
            return write_response(
                stream,
                &request.method,
                500,
                "Internal Server Error",
                "text/xml; charset=utf-8",
                fault.as_bytes(),
                &[],
            );
        }
    };

    let client = client_of(request);
    state.viewing.note_client(&client);

    let result: Result<String, String> = (|| {
        if action == "Browse" {
            let object_id = xml_value(&document, "ObjectID", ROOT_OBJECT_ID);
            let browse_flag = xml_value(&document, "BrowseFlag", "BrowseDirectChildren");
            let starting_index = xml_uint(&document, "StartingIndex") as usize;
            let requested_count = xml_uint(&document, "RequestedCount") as usize;
            let (entries, total_matches) = {
                let library = state
                    .library
                    .read()
                    .unwrap_or_else(|poisoned| poisoned.into_inner());
                if browse_flag.eq_ignore_ascii_case("BrowseMetadata") {
                    let entry = library
                        .get_metadata(&object_id)
                        .map_err(|e| e.to_string())?;
                    (vec![entry], 1usize)
                } else {
                    let entries = library
                        .get_children(&object_id)
                        .map_err(|e| e.to_string())?;
                    let total = entries.len();
                    (entries, total)
                }
            };
            let paged: Vec<DlnaEntry> = if requested_count == 0 {
                entries.into_iter().skip(starting_index).collect()
            } else {
                entries
                    .into_iter()
                    .skip(starting_index)
                    .take(requested_count)
                    .collect()
            };
            // «Abrió una carpeta»: solo la primera página de una carpeta, no
            // cada página ni la raíz (igual que WinForms).
            if browse_flag.eq_ignore_ascii_case("BrowseDirectChildren")
                && starting_index == 0
                && object_id != ROOT_OBJECT_ID
            {
                let folder_path = {
                    let library = state
                        .library
                        .read()
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    library
                        .get_metadata(&object_id)
                        .ok()
                        .map(|entry| entry.full_path.to_string_lossy().into_owned())
                };
                if let Some(folder_path) = folder_path {
                    let message = state.viewing.record_folder_opened(
                        &client,
                        &folder_path,
                        paged.len(),
                        total_matches,
                    );
                    state.message(message);
                }
            }
            let didl = match &state.thumbnails {
                Some(cache) => build_didl_with(&paged, &state.base_url, cache.as_ref()),
                None => build_didl(&paged, &state.base_url),
            };
            let update_id = state.system_update_id.load(Ordering::SeqCst);
            Ok(soap_response(
                CONTENT_DIRECTORY_SERVICE,
                "Browse",
                &[
                    ("Result", didl),
                    ("NumberReturned", paged.len().to_string()),
                    ("TotalMatches", total_matches.to_string()),
                    ("UpdateID", update_id.to_string()),
                ],
            ))
        } else if action == "GetSystemUpdateID" {
            let update_id = state.system_update_id.load(Ordering::SeqCst);
            Ok(soap_response(
                CONTENT_DIRECTORY_SERVICE,
                "GetSystemUpdateID",
                &[("Id", update_id.to_string())],
            ))
        } else if action == "GetSearchCapabilities" {
            Ok(soap_response(
                CONTENT_DIRECTORY_SERVICE,
                "GetSearchCapabilities",
                &[("SearchCaps", String::new())],
            ))
        } else if action == "GetSortCapabilities" {
            Ok(soap_response(
                CONTENT_DIRECTORY_SERVICE,
                "GetSortCapabilities",
                &[("SortCaps", "dc:title".to_string())],
            ))
        } else {
            Ok(soap_fault(401, "Invalid Action"))
        }
    })();

    match result {
        Ok(response) => write_response(
            stream,
            &request.method,
            200,
            "OK",
            "text/xml; charset=utf-8",
            response.as_bytes(),
            &[("EXT", "")],
        ),
        Err(message) => {
            let fault = soap_fault(501, &message);
            write_response(
                stream,
                &request.method,
                500,
                "Internal Server Error",
                "text/xml; charset=utf-8",
                fault.as_bytes(),
                &[],
            )
        }
    }
}

fn handle_connection_manager_control(
    state: &ServerState,
    request: &HttpRequest,
    stream: &mut TcpStream,
) -> io::Result<()> {
    let action = soap_action(request);
    let response = if action == "GetProtocolInfo" {
        soap_response(
            CONNECTION_MANAGER_SERVICE,
            "GetProtocolInfo",
            &[
                (
                    "Source",
                    source_protocol_info(
                        state.config.share_videos,
                        state.config.share_audio,
                        state.config.share_images,
                    ),
                ),
                ("Sink", String::new()),
            ],
        )
    } else if action == "GetCurrentConnectionIDs" {
        soap_response(
            CONNECTION_MANAGER_SERVICE,
            "GetCurrentConnectionIDs",
            &[("ConnectionIDs", "0".to_string())],
        )
    } else if action == "GetCurrentConnectionInfo" {
        soap_response(
            CONNECTION_MANAGER_SERVICE,
            "GetCurrentConnectionInfo",
            &[
                ("RcsID", "-1".to_string()),
                ("AVTransportID", "-1".to_string()),
                ("ProtocolInfo", String::new()),
                ("PeerConnectionManager", String::new()),
                ("PeerConnectionID", "-1".to_string()),
                ("Direction", "Output".to_string()),
                ("Status", "OK".to_string()),
            ],
        )
    } else {
        soap_fault(401, "Invalid Action")
    };
    write_response(
        stream,
        &request.method,
        200,
        "OK",
        "text/xml; charset=utf-8",
        response.as_bytes(),
        &[("EXT", "")],
    )
}

/// Identidad del cliente a partir del `User-Agent` y la IP remota.
fn client_of(request: &HttpRequest) -> ClientIdentity {
    ClientIdentity::parse(request.header("User-Agent"), &request.remote_address)
}

fn soap_action(request: &HttpRequest) -> String {
    if let Some(soap_action) = request.header("SOAPACTION") {
        if let Some((_, action)) = soap_action.split_once('#') {
            return action.trim_matches('"').to_string();
        }
    }
    let body = request.body_text();
    let Ok(document) = roxmltree::Document::parse(&body) else {
        return String::new();
    };
    document
        .descendants()
        .find(|node| {
            node.is_element()
                && node
                    .parent_element()
                    .is_some_and(|parent| parent.tag_name().name() == "Body")
        })
        .map(|node| node.tag_name().name().to_string())
        .unwrap_or_default()
}

fn xml_value(document: &roxmltree::Document<'_>, local_name: &str, fallback: &str) -> String {
    document
        .descendants()
        .find(|node| node.is_element() && node.tag_name().name() == local_name)
        .map(|node| {
            node.descendants()
                .filter(|descendant| descendant.is_text())
                .filter_map(|descendant| descendant.text())
                .collect::<String>()
        })
        .unwrap_or_else(|| fallback.to_string())
}

fn xml_uint(document: &roxmltree::Document<'_>, local_name: &str) -> u32 {
    xml_value(document, local_name, "0")
        .trim()
        .parse::<u32>()
        .unwrap_or(0)
}

fn build_landing_page(state: &ServerState) -> String {
    let name = escape_xml_text(&state.config.friendly_name);
    let folders = {
        let library = state
            .library
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        library
            .roots()
            .iter()
            .map(|root| root.path.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join(", ")
    };
    let folders = escape_xml_text(&folders);
    format!(
        r#"<!doctype html>
<html lang="es">
<head>
  <meta charset="utf-8">
  <title>{name}</title>
  <style>
    body {{ font-family: Segoe UI, Arial, sans-serif; margin: 32px; color: #202124; }}
    code {{ background: #f2f2f2; padding: 2px 5px; border-radius: 4px; }}
  </style>
</head>
<body>
  <h1>{name}</h1>
  <p>Servidor DLNA activo.</p>
  <p>Carpeta compartida: <code>{folders}</code></p>
  <p>Descripcion UPnP: <a href="/description.xml">description.xml</a></p>
</body>
</html>
"#
    )
}
