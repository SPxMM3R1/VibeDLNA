//! Actividad de reproducción (contrato DLNA §D): «viendo ahora», «seguir
//! viendo», reproductores vistos y frases del registro.
//!
//! Réplica de `ViewingActivity.cs` + `ViewingRules.cs` de WinForms. Todo es
//! aproximado: se deduce de los rangos HTTP, no de la posición real del
//! reproductor. El reloj y la carpeta de datos son inyectables para pruebas;
//! sin carpeta, la actividad vive solo en memoria.
//!
//! Persistencia (en la carpeta de datos propia de la app Rust):
//! - `seguir-viendo.json`: entradas de `ContinueWatchingEntry`.
//! - `reproductores.json`: reproductores vistos (`KnownPlayer`).
//! El formato y los nombres de campo son los de WinForms (PascalCase, fechas
//! ISO-8601 en UTC) para facilitar una futura importación.

use crate::client_identity::ClientIdentity;
use crate::media_description::{MediaTechnicalInfo, quality_label};
use chrono::{DateTime, Duration as ChronoDuration, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Un reproductor «está viendo» si pidió un rango de ese archivo en estos segundos.
pub const WATCHING_WINDOW_SECONDS: i64 = 15;
/// Pedidos del mismo archivo y reproductor dentro de esta ventana forman un solo grupo de registro.
pub const LOG_GROUP_WINDOW_SECONDS: i64 = 60;
/// «Seguir viendo» conserva entradas recientes durante este tiempo.
pub const CONTINUE_WATCHING_RETENTION_DAYS: i64 = 7;
/// Reproductores vistos se recuerdan durante este tiempo.
pub const KNOWN_PLAYER_RETENTION_DAYS: i64 = 30;
/// Máximo de entradas en «seguir viendo».
pub const CONTINUE_WATCHING_LIMIT: usize = 50;
/// Por encima de este porcentaje el vídeo se considera terminado y sale de «seguir viendo».
pub const FINISHED_PERCENT: f64 = 95.0;
/// Los reproductores se guardan como mucho cada 30 s (salvo el primero y Flush).
pub const PLAYERS_SAVE_INTERVAL_SECONDS: i64 = 30;

const CONTINUE_WATCHING_FILE: &str = "seguir-viendo.json";
const KNOWN_PLAYERS_FILE: &str = "reproductores.json";

pub type Clock = Arc<dyn Fn() -> DateTime<Utc> + Send + Sync>;

fn epoch() -> DateTime<Utc> {
    DateTime::from_timestamp(0, 0).expect("epoch válido")
}

/// Entrada de «seguir viendo» para un reproductor y un archivo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct ContinueWatchingEntry {
    pub player_id: String,
    pub player_name: String,
    pub file_path: String,
    pub title: String,
    /// Último porcentaje aproximado (0 a 100), redondeado a un decimal.
    pub percent: f64,
    pub position_ms: Option<i64>,
    pub duration_ms: Option<i64>,
    #[serde(default = "epoch")]
    pub updated_at: DateTime<Utc>,
}

impl Default for ContinueWatchingEntry {
    fn default() -> Self {
        Self {
            player_id: String::new(),
            player_name: String::new(),
            file_path: String::new(),
            title: String::new(),
            percent: 0.0,
            position_ms: None,
            duration_ms: None,
            updated_at: epoch(),
        }
    }
}

/// Reproductor visto en la red.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct KnownPlayer {
    pub key: String,
    pub kind: String,
    pub player_id: Option<String>,
    pub name: String,
    pub model: Option<String>,
    pub device_name: Option<String>,
    pub ip: String,
    #[serde(default = "epoch")]
    pub last_seen: DateTime<Utc>,
}

impl Default for KnownPlayer {
    fn default() -> Self {
        Self {
            key: String::new(),
            kind: String::new(),
            player_id: None,
            name: String::new(),
            model: None,
            device_name: None,
            ip: String::new(),
            last_seen: epoch(),
        }
    }
}

/// Vídeo que un reproductor está pidiendo ahora mismo.
#[derive(Debug, Clone, PartialEq)]
pub struct WatchingNow {
    pub client_name: String,
    pub client_key: String,
    pub client_display_name: String,
    pub file_path: String,
    pub title: String,
    pub position_ms: Option<i64>,
    pub duration_ms: Option<i64>,
    pub percent: f64,
    pub last_seen: DateTime<Utc>,
}

/// Instantánea de la actividad para la UI.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ActivitySnapshot {
    pub watching_now: Vec<WatchingNow>,
    pub continue_watching: Vec<ContinueWatchingEntry>,
    pub known_players: Vec<KnownPlayer>,
}

/// Carga la actividad guardada en `directory` sin escribir ni modificar los
/// JSON. Sirve para mostrar «seguir viendo» y reproductores vistos cuando el
/// servidor está detenido. Si la carpeta no existe o un archivo está corrupto,
/// devuelve lo que se pueda leer (posiblemente vacío).
pub fn load_saved_snapshot(directory: &Path) -> ActivitySnapshot {
    ViewingActivity::new(Some(directory.to_path_buf())).snapshot()
}

/// Progreso aproximado deducido de un rango.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlaybackProgress {
    pub percent: f64,
    pub position_ms: Option<i64>,
}

/// Posición aproximada = inicio del rango / tamaño × duración. Sin duración
/// medida solo hay porcentaje.
pub fn measure(range_start: u64, file_size: u64, duration_ticks: Option<u64>) -> PlaybackProgress {
    if file_size == 0 {
        return PlaybackProgress {
            percent: 0.0,
            position_ms: None,
        };
    }
    let fraction = (range_start as f64 / file_size as f64).clamp(0.0, 1.0);
    let position_ms = duration_ticks.filter(|ticks| *ticks > 0).map(|ticks| {
        // C#: TimeSpan.FromTicks((long)Math.Round(total.Ticks * fraction));
        // TotalMilliseconds trunca a milisegundos.
        let rounded = (ticks as f64 * fraction).round_ties_even() as i64;
        rounded / 10_000
    });
    PlaybackProgress {
        percent: fraction * 100.0,
        position_ms,
    }
}

/// Quita lo viejo (>7 días) y lo terminado (>95 %), ordena por lo más reciente
/// y deja como máximo 50 entradas.
pub fn prune_continue_watching(
    entries: Vec<ContinueWatchingEntry>,
    now: DateTime<Utc>,
) -> Vec<ContinueWatchingEntry> {
    let retention = ChronoDuration::days(CONTINUE_WATCHING_RETENTION_DAYS);
    let mut kept: Vec<ContinueWatchingEntry> = entries
        .into_iter()
        .filter(|entry| now.signed_duration_since(entry.updated_at) <= retention)
        .filter(|entry| entry.percent <= FINISHED_PERCENT)
        .collect();
    kept.sort_by(|left, right| right.updated_at.cmp(&left.updated_at));
    kept.truncate(CONTINUE_WATCHING_LIMIT);
    kept
}

/// Quita los reproductores que no se vieron en los últimos 30 días y ordena
/// del más reciente al más antiguo.
pub fn prune_players(players: Vec<KnownPlayer>, now: DateTime<Utc>) -> Vec<KnownPlayer> {
    let retention = ChronoDuration::days(KNOWN_PLAYER_RETENTION_DAYS);
    let mut kept: Vec<KnownPlayer> = players
        .into_iter()
        .filter(|player| now.signed_duration_since(player.last_seen) <= retention)
        .collect();
    kept.sort_by(|left, right| right.last_seen.cmp(&left.last_seen));
    kept
}

/// Frase del registro: «192.168.1.34 abrió D:\Películas (8 de 642)».
pub fn folder_opened(
    client_name: &str,
    folder_path: &str,
    returned: usize,
    total: usize,
) -> String {
    format!("{client_name} abrió {folder_path} ({returned} de {total})")
}

/// Frase del registro: «Pixel 8 pidió un rango fuera del archivo · Amor.mp4 (416)».
pub fn range_out_of_bounds(client_name: &str, file_name: &str) -> String {
    format!("{client_name} pidió un rango fuera del archivo · {file_name} (416)")
}

/// Frase del registro: «Hisense 65A6 reproduce Dune (2160p HEVC)».
pub fn video_started(client_name: &str, title: &str, quality: Option<&str>) -> String {
    match quality {
        Some(quality) => format!("{client_name} reproduce {title} ({quality})"),
        None => format!("{client_name} reproduce {title}"),
    }
}

#[derive(Debug, Clone)]
struct RangeState {
    client_name: String,
    client_key: String,
    client_display_name: String,
    file_path: String,
    title: String,
    duration_ms: Option<i64>,
    progress: PlaybackProgress,
    last_request: DateTime<Utc>,
}

#[derive(Default)]
struct Inner {
    recent: HashMap<String, RangeState>,
    players: HashMap<String, KnownPlayer>,
    continue_watching: Vec<ContinueWatchingEntry>,
    last_players_save: Option<DateTime<Utc>>,
    players_dirty: bool,
}

/// Estado de actividad de un servidor. Seguro para usarse desde varios hilos.
pub struct ViewingActivity {
    data_directory: Option<PathBuf>,
    clock: Clock,
    inner: Mutex<Inner>,
}

impl ViewingActivity {
    /// Crea la actividad con reloj real. `None` = solo memoria (pruebas/embebido).
    pub fn new(data_directory: Option<PathBuf>) -> Self {
        Self::with_clock(
            data_directory,
            Arc::new(|| DateTime::<Utc>::from(std::time::SystemTime::now())),
        )
    }

    /// Crea la actividad con reloj inyectable (pruebas deterministas).
    pub fn with_clock(data_directory: Option<PathBuf>, clock: Clock) -> Self {
        let now = clock();
        let mut inner = Inner::default();
        if let Some(directory) = &data_directory {
            let stored: Vec<ContinueWatchingEntry> = read_json(directory, CONTINUE_WATCHING_FILE);
            inner.continue_watching = prune_continue_watching(stored, now);
            let players: Vec<KnownPlayer> = read_json(directory, KNOWN_PLAYERS_FILE);
            for player in prune_players(players, now) {
                inner.players.insert(player.key.clone(), player);
            }
        }
        Self {
            data_directory,
            clock,
            inner: Mutex::new(inner),
        }
    }

    fn now(&self) -> DateTime<Utc> {
        (self.clock)()
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Inner> {
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    /// Registra que un cliente hizo un pedido (reproductores vistos).
    pub fn note_client(&self, client: &ClientIdentity) {
        let now = self.now();
        let mut inner = self.lock();
        self.note_client_locked(&mut inner, client, now);
    }

    /// Registra que un cliente abrió una carpeta (solo la primera página) y
    /// devuelve la frase para el registro.
    pub fn record_folder_opened(
        &self,
        client: &ClientIdentity,
        folder_path: &str,
        returned: usize,
        total: usize,
    ) -> String {
        let now = self.now();
        {
            let mut inner = self.lock();
            self.note_client_locked(&mut inner, client, now);
        }
        folder_opened(&client.name(), folder_path, returned, total)
    }

    /// Registra un rango fuera del archivo (HTTP 416) y devuelve la frase.
    pub fn record_range_out_of_bounds(&self, client: &ClientIdentity, file_path: &Path) -> String {
        let now = self.now();
        {
            let mut inner = self.lock();
            self.note_client_locked(&mut inner, client, now);
        }
        let file_name = file_path
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        range_out_of_bounds(&client.name(), &file_name)
    }

    /// Registra un rango de vídeo (GET servido). Marca «viendo» 15 s, actualiza
    /// «seguir viendo» si el cliente es el Player y devuelve la frase de inicio
    /// solo cuando empieza un grupo nuevo (60 s) para el mismo archivo y cliente.
    pub fn record_video_range(
        &self,
        client: &ClientIdentity,
        file_path: &Path,
        range_start: u64,
        file_size: u64,
        duration_ticks: Option<u64>,
        technical: Option<&MediaTechnicalInfo>,
    ) -> Option<String> {
        let now = self.now();
        let mut message = None;
        {
            let mut inner = self.lock();
            self.note_client_locked(&mut inner, client, now);
            prune_recent_locked(&mut inner, now);

            let file_path_text = file_path.to_string_lossy().into_owned();
            let title = file_path
                .file_stem()
                .map(|stem| stem.to_string_lossy().into_owned())
                .unwrap_or_default();
            let progress = measure(range_start, file_size, duration_ticks);
            let duration_ms = duration_ticks
                .filter(|ticks| *ticks > 0)
                .map(|ticks| (ticks / 10_000) as i64);
            let key = format!("{}|{}", client.key(), file_path_text).to_lowercase();
            let starts_group = !inner.recent.contains_key(&key);
            inner.recent.insert(
                key,
                RangeState {
                    client_name: client.name(),
                    client_key: client.key(),
                    client_display_name: client.display_name(),
                    file_path: file_path_text.clone(),
                    title: title.clone(),
                    duration_ms,
                    progress,
                    last_request: now,
                },
            );
            if starts_group {
                let quality = technical.and_then(quality_label);
                message = Some(video_started(&client.name(), &title, quality.as_deref()));
            }
            if client.player_id().is_some() {
                self.update_continue_watching_locked(
                    &mut inner,
                    client,
                    &file_path_text,
                    &title,
                    progress,
                    duration_ms,
                    now,
                );
            }
        }
        message
    }

    /// Vídeos pedidos en los últimos 15 segundos, del más reciente al más antiguo.
    pub fn watching_now(&self) -> Vec<WatchingNow> {
        let now = self.now();
        let mut inner = self.lock();
        prune_recent_locked(&mut inner, now);
        let window = ChronoDuration::seconds(WATCHING_WINDOW_SECONDS);
        let mut listed: Vec<WatchingNow> = inner
            .recent
            .values()
            .filter(|state| now.signed_duration_since(state.last_request) <= window)
            .map(|state| WatchingNow {
                client_name: state.client_name.clone(),
                client_key: state.client_key.clone(),
                client_display_name: state.client_display_name.clone(),
                file_path: state.file_path.clone(),
                title: state.title.clone(),
                position_ms: state.progress.position_ms,
                duration_ms: state.duration_ms,
                percent: state.progress.percent,
                last_seen: state.last_request,
            })
            .collect();
        listed.sort_by(|left, right| right.last_seen.cmp(&left.last_seen));
        listed
    }

    /// «Seguir viendo» vigente (7 días, máximo 50, sin lo terminado).
    pub fn continue_watching(&self) -> Vec<ContinueWatchingEntry> {
        let now = self.now();
        let mut inner = self.lock();
        inner.continue_watching =
            prune_continue_watching(std::mem::take(&mut inner.continue_watching), now);
        inner.continue_watching.clone()
    }

    /// Reproductores vistos en los últimos 30 días, del más reciente al más antiguo.
    pub fn known_players(&self) -> Vec<KnownPlayer> {
        let now = self.now();
        let inner = self.lock();
        prune_players(inner.players.values().cloned().collect(), now)
    }

    /// Instantánea conjunta para la UI.
    pub fn snapshot(&self) -> ActivitySnapshot {
        ActivitySnapshot {
            watching_now: self.watching_now(),
            continue_watching: self.continue_watching(),
            known_players: self.known_players(),
        }
    }

    /// Guarda los reproductores pendientes. El servidor lo llama al detenerse.
    pub fn flush(&self) {
        let now = self.now();
        let mut inner = self.lock();
        if inner.players_dirty {
            save_players_locked(&mut inner, self.data_directory.as_deref(), now);
        }
    }

    fn note_client_locked(&self, inner: &mut Inner, client: &ClientIdentity, now: DateTime<Utc>) {
        let key = client.key();
        let is_new = !inner.players.contains_key(&key);
        inner.players.insert(
            key.clone(),
            KnownPlayer {
                key,
                kind: client.kind().wire().to_string(),
                player_id: client.player_id().map(str::to_string),
                name: client.display_name(),
                model: client.model().map(str::to_string),
                device_name: client.device_name().map(str::to_string),
                ip: client.remote_address().to_string(),
                last_seen: now,
            },
        );
        inner.players_dirty = true;
        let due = match inner.last_players_save {
            None => true,
            Some(last) => {
                now.signed_duration_since(last)
                    >= ChronoDuration::seconds(PLAYERS_SAVE_INTERVAL_SECONDS)
            }
        };
        if is_new || due {
            save_players_locked(inner, self.data_directory.as_deref(), now);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn update_continue_watching_locked(
        &self,
        inner: &mut Inner,
        client: &ClientIdentity,
        file_path: &str,
        title: &str,
        progress: PlaybackProgress,
        duration_ms: Option<i64>,
        now: DateTime<Utc>,
    ) {
        let Some(player_id) = client.player_id() else {
            return;
        };
        inner.continue_watching.retain(|entry| {
            !(entry.player_id == player_id && entry.file_path.eq_ignore_ascii_case(file_path))
        });
        if progress.percent <= FINISHED_PERCENT {
            let percent = (progress.percent * 10.0).round_ties_even() / 10.0;
            inner.continue_watching.push(ContinueWatchingEntry {
                player_id: player_id.to_string(),
                player_name: client.name(),
                file_path: file_path.to_string(),
                title: title.to_string(),
                percent,
                position_ms: progress.position_ms,
                duration_ms,
                updated_at: now,
            });
        }
        inner.continue_watching =
            prune_continue_watching(std::mem::take(&mut inner.continue_watching), now);
        write_json(
            self.data_directory.as_deref(),
            CONTINUE_WATCHING_FILE,
            &inner.continue_watching,
        );
    }
}

fn prune_recent_locked(inner: &mut Inner, now: DateTime<Utc>) {
    let window = ChronoDuration::seconds(LOG_GROUP_WINDOW_SECONDS);
    inner
        .recent
        .retain(|_, state| now.signed_duration_since(state.last_request) <= window);
}

fn save_players_locked(inner: &mut Inner, directory: Option<&Path>, now: DateTime<Utc>) {
    let kept = prune_players(inner.players.values().cloned().collect(), now);
    inner.players.clear();
    for player in &kept {
        inner.players.insert(player.key.clone(), player.clone());
    }
    write_json(directory, KNOWN_PLAYERS_FILE, &kept);
    inner.players_dirty = false;
    inner.last_players_save = Some(now);
}

fn read_json<T: serde::de::DeserializeOwned + Default>(
    directory: &Path,
    file_name: &str,
) -> Vec<T> {
    let path = directory.join(file_name);
    let Ok(text) = fs::read_to_string(path) else {
        return Vec::new();
    };
    serde_json::from_str::<Vec<T>>(&text).unwrap_or_default()
}

fn write_json<T: Serialize>(directory: Option<&Path>, file_name: &str, items: &[T]) {
    let Some(directory) = directory else {
        return;
    };
    let result = (|| -> std::io::Result<()> {
        fs::create_dir_all(directory)?;
        let path = directory.join(file_name);
        let temporary = directory.join(format!("{file_name}.tmp"));
        let json = serde_json::to_string_pretty(items)
            .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))?;
        fs::write(&temporary, json)?;
        fs::rename(&temporary, &path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(directory.join(format!("{file_name}.tmp")));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use std::sync::atomic::{AtomicI64, Ordering};

    fn dt(seconds: i64) -> DateTime<Utc> {
        Utc.timestamp_opt(1_800_000_000 + seconds, 0)
            .single()
            .unwrap()
    }

    fn fake_clock(start: i64) -> (Arc<AtomicI64>, Clock) {
        let seconds = Arc::new(AtomicI64::new(start));
        let clock_seconds = Arc::clone(&seconds);
        let clock: Clock = Arc::new(move || dt(clock_seconds.load(Ordering::SeqCst)));
        (seconds, clock)
    }

    fn player(id: &str) -> ClientIdentity {
        ClientIdentity::parse(
            Some(&format!(
                "VibeDLNA-Player/2.0 (Hisense 65A6; Living; id={id})"
            )),
            "192.168.1.34",
        )
    }

    fn vlc() -> ClientIdentity {
        ClientIdentity::parse(Some("VLC/3.0.18 LibVLC/3.0.18"), "192.168.1.52")
    }

    fn hevc() -> MediaTechnicalInfo {
        MediaTechnicalInfo {
            width: Some(1920),
            height: Some(1080),
            video_four_cc: Some("HEVC".into()),
            audio_format: Some("{A7FB87AF-2D02-42FB-A4D4-05CD93843BDD}".into()),
            audio_channels: Some(6),
            ..MediaTechnicalInfo::default()
        }
    }

    #[test]
    fn mide_el_progreso_con_rango_y_duracion() {
        let start = measure(0, 1000, Some(1_000_000_000)); // 100 s
        assert_eq!(start.percent, 0.0);
        assert_eq!(start.position_ms, Some(0));
        let half = measure(500, 1000, Some(1_000_000_000));
        assert_eq!(half.percent, 50.0);
        assert_eq!(half.position_ms, Some(50_000));
        let end = measure(1000, 1000, Some(1_000_000_000));
        assert_eq!(end.percent, 100.0);
        assert_eq!(end.position_ms, Some(100_000));
        let beyond = measure(1500, 1000, Some(1_000_000_000));
        assert_eq!(beyond.percent, 100.0);
        assert_eq!(beyond.position_ms, Some(100_000));
        let no_duration = measure(250, 1000, None);
        assert_eq!(no_duration.percent, 25.0);
        assert_eq!(no_duration.position_ms, None);
        let empty = measure(100, 0, Some(1_000_000_000));
        assert_eq!(empty.percent, 0.0);
        assert_eq!(empty.position_ms, None);
        // 1/3 de 100 s -> 33333.33 ms
        let third = measure(1000, 3000, Some(1_000_000_000));
        assert_eq!(third.position_ms, Some(33_333));
    }

    #[test]
    fn poda_seguir_viendo_con_7_dias_95_por_ciento_y_50() {
        let now = dt(0);
        let day = 86_400;
        let entry = |title: &str, percent: f64, age_seconds: i64| ContinueWatchingEntry {
            title: title.into(),
            percent,
            updated_at: dt(-age_seconds),
            ..ContinueWatchingEntry::default()
        };
        let kept = prune_continue_watching(
            vec![
                entry("justo-7-dias", 10.0, 7 * day),
                entry("mas-de-7-dias", 10.0, 7 * day + 1),
                entry("95", 95.0, 10),
                entry("95.1", 95.1, 10),
                entry("futuro", 20.0, -60),
            ],
            now,
        );
        let titles: Vec<&str> = kept.iter().map(|entry| entry.title.as_str()).collect();
        assert!(titles.contains(&"justo-7-dias"));
        assert!(!titles.contains(&"mas-de-7-dias"));
        assert!(titles.contains(&"95"));
        assert!(!titles.contains(&"95.1"));
        assert_eq!(titles[0], "futuro");
        assert_eq!(kept.len(), 3);

        let many: Vec<ContinueWatchingEntry> = (0..60)
            .map(|index| entry(&format!("v{index}"), 10.0, index))
            .collect();
        let pruned = prune_continue_watching(many, now);
        assert_eq!(pruned.len(), CONTINUE_WATCHING_LIMIT);
        assert_eq!(pruned[0].title, "v0");
        assert_eq!(pruned[49].title, "v49");
    }

    #[test]
    fn poda_reproductores_con_30_dias_y_orden() {
        let now = dt(0);
        let day = 86_400;
        let player = |key: &str, age: i64| KnownPlayer {
            key: key.into(),
            last_seen: dt(-age),
            ..KnownPlayer::default()
        };
        let kept = prune_players(
            vec![
                player("a", 10),
                player("b", 30 * day),
                player("c", 30 * day + 1),
                player("d", -5),
            ],
            now,
        );
        let keys: Vec<&str> = kept.iter().map(|p| p.key.as_str()).collect();
        assert_eq!(keys, vec!["d", "a", "b"]);
    }

    #[test]
    fn frases_del_registro_igual_que_winforms() {
        assert_eq!(
            folder_opened("192.168.1.34", r"D:\Películas", 8, 642),
            r"192.168.1.34 abrió D:\Películas (8 de 642)"
        );
        assert_eq!(
            range_out_of_bounds("Pixel 8", "Amor.mp4"),
            "Pixel 8 pidió un rango fuera del archivo · Amor.mp4 (416)"
        );
        assert_eq!(
            video_started("Hisense 65A6", "Dune", Some("2160p HEVC")),
            "Hisense 65A6 reproduce Dune (2160p HEVC)"
        );
        assert_eq!(video_started("VLC", "Dune", None), "VLC reproduce Dune");
    }

    #[test]
    fn viendo_ahora_seguir_viendo_y_grupos_de_registro() {
        let (clock_seconds, clock) = fake_clock(0);
        let activity = ViewingActivity::with_clock(None, clock);
        let file = Path::new(r"D:\Peliculas\Dune.mkv");

        // Primer rango: 0 %.
        let first = activity.record_video_range(
            &player("4f1c0a92"),
            file,
            0,
            1000,
            Some(100_000_000), // 10 s en ticks
            Some(&hevc()),
        );
        assert_eq!(
            first.as_deref(),
            Some("Hisense 65A6 reproduce Dune (1080p HEVC)")
        );
        let watching = activity.watching_now();
        assert_eq!(watching.len(), 1);
        assert_eq!(watching[0].client_name, "Hisense 65A6");
        assert_eq!(
            watching[0].client_display_name,
            "VibeDLNA Player · Hisense 65A6"
        );
        assert_eq!(watching[0].percent, 0.0);
        assert_eq!(watching[0].position_ms, Some(0));
        assert_eq!(watching[0].duration_ms, Some(10_000));
        let continue_entries = activity.continue_watching();
        assert_eq!(continue_entries.len(), 1);
        assert_eq!(continue_entries[0].percent, 0.0);
        assert_eq!(continue_entries[0].position_ms, Some(0));
        assert_eq!(continue_entries[0].duration_ms, Some(10_000));
        assert_eq!(continue_entries[0].player_id, "4f1c0a92");

        // Mismo grupo (5 s): actualiza sin nueva frase.
        clock_seconds.store(5, Ordering::SeqCst);
        let second = activity.record_video_range(
            &player("4f1c0a92"),
            file,
            500,
            1000,
            Some(100_000_000),
            Some(&hevc()),
        );
        assert_eq!(second, None);
        let watching = activity.watching_now();
        assert_eq!(watching[0].percent, 50.0);
        assert_eq!(watching[0].position_ms, Some(5_000));
        let continue_entries = activity.continue_watching();
        assert_eq!(continue_entries.len(), 1);
        assert_eq!(continue_entries[0].percent, 50.0);
        assert_eq!(continue_entries[0].position_ms, Some(5_000));

        // 96 %: el grupo ya caducó (>60 s) -> nueva frase; sale de seguir viendo.
        clock_seconds.store(70, Ordering::SeqCst);
        let third = activity.record_video_range(
            &player("4f1c0a92"),
            file,
            960,
            1000,
            Some(100_000_000),
            None,
        );
        assert_eq!(third.as_deref(), Some("Hisense 65A6 reproduce Dune"));
        assert_eq!(activity.continue_watching().len(), 0);
        assert_eq!(activity.watching_now().len(), 1);

        // A los 15 s exactos sigue "viendo"; a los 15 s + 1 ms ya no.
        clock_seconds.store(85, Ordering::SeqCst);
        assert_eq!(activity.watching_now().len(), 1);
        clock_seconds.store(86, Ordering::SeqCst);
        assert!(activity.watching_now().is_empty());
        // Los 60 s del grupo también caducan (último aviso en t=70): un nuevo
        // rango en t=131 vuelve a avisar.
        clock_seconds.store(131, Ordering::SeqCst);
        let fourth = activity.record_video_range(&player("4f1c0a92"), file, 0, 1000, None, None);
        assert_eq!(fourth.as_deref(), Some("Hisense 65A6 reproduce Dune"));
        assert_eq!(activity.continue_watching()[0].duration_ms, None);
        assert_eq!(activity.continue_watching()[0].position_ms, None);
    }

    #[test]
    fn vlc_y_desconocidos_no_entran_en_seguir_viendo() {
        let (_seconds, clock) = fake_clock(0);
        let activity = ViewingActivity::with_clock(None, clock);
        let file = Path::new(r"D:\Peliculas\Dune.mkv");
        let vlc_message = activity.record_video_range(&vlc(), file, 0, 1000, None, None);
        assert_eq!(vlc_message.as_deref(), Some("VLC reproduce Dune"));
        assert!(activity.continue_watching().is_empty());
        assert_eq!(activity.watching_now().len(), 1);

        let unknown = ClientIdentity::parse(Some("Mozilla/5.0"), "192.168.1.80");
        let unknown_message = activity.record_video_range(&unknown, file, 100, 1000, None, None);
        assert_eq!(
            unknown_message.as_deref(),
            Some("192.168.1.80 reproduce Dune")
        );
        assert!(activity.continue_watching().is_empty());
        assert_eq!(activity.watching_now().len(), 2);

        let players = activity.known_players();
        assert_eq!(players.len(), 2);
        let kinds: Vec<&str> = players.iter().map(|p| p.kind.as_str()).collect();
        assert!(kinds.contains(&"Vlc"));
        assert!(kinds.contains(&"Desconocido"));
    }

    #[test]
    fn carpetas_416_y_reproductores_vistos() {
        let (_seconds, clock) = fake_clock(0);
        let activity = ViewingActivity::with_clock(None, clock);
        let p = player("4f1c0a92");
        let folder = activity.record_folder_opened(&p, r"D:\Películas", 8, 642);
        assert_eq!(folder, r"Hisense 65A6 abrió D:\Películas (8 de 642)");
        let range = activity.record_range_out_of_bounds(&p, Path::new(r"D:\Peliculas\Amor.mp4"));
        assert_eq!(
            range,
            "Hisense 65A6 pidió un rango fuera del archivo · Amor.mp4 (416)"
        );

        let players = activity.known_players();
        assert_eq!(players.len(), 1);
        assert_eq!(players[0].key, "player|4f1c0a92");
        assert_eq!(players[0].player_id.as_deref(), Some("4f1c0a92"));
        assert_eq!(players[0].model.as_deref(), Some("Hisense 65A6"));
        assert_eq!(players[0].device_name.as_deref(), Some("Living"));
        assert_eq!(players[0].ip, "192.168.1.34");
        assert_eq!(players[0].name, "VibeDLNA Player · Hisense 65A6");
        assert_eq!(players[0].kind, "VibeDlnaPlayer");

        // Un cliente desconocido se agrupa por IP.
        let unknown = ClientIdentity::parse(None, "192.168.1.80");
        activity.note_client(&unknown);
        let players = activity.known_players();
        assert_eq!(players.len(), 2);
        let unknown = players.iter().find(|p| p.kind == "Desconocido").unwrap();
        assert_eq!(unknown.key, "Desconocido|192.168.1.80");
        assert_eq!(unknown.name, "Reproductor en 192.168.1.80");
        assert_eq!(unknown.player_id, None);
        assert_eq!(unknown.ip, "192.168.1.80");
    }

    #[test]
    fn persiste_y_recarga_seguir_viendo_y_reproductores() {
        let temp = tempfile::tempdir().unwrap();
        let (clock_seconds, clock) = fake_clock(0);
        let directory = Some(temp.path().to_path_buf());
        {
            let activity = ViewingActivity::with_clock(directory.clone(), clock);
            let p = player("4f1c0a92");
            activity.record_folder_opened(&p, r"D:\Películas", 8, 642);
            activity.record_video_range(
                &p,
                Path::new(r"D:\Peliculas\Dune.mkv"),
                500,
                1000,
                Some(100_000_000),
                Some(&hevc()),
            );
            activity.flush();
        }
        let continue_path = temp.path().join("seguir-viendo.json");
        let players_path = temp.path().join("reproductores.json");
        assert!(continue_path.is_file());
        assert!(players_path.is_file());
        let continue_text = fs::read_to_string(&continue_path).unwrap();
        assert!(continue_text.contains("\"PlayerId\": \"4f1c0a92\""));
        assert!(continue_text.contains("\"Title\": \"Dune\""));
        assert!(continue_text.contains("\"Percent\": 50.0"));
        assert!(continue_text.contains("\"PositionMs\": 5000"));
        assert!(continue_text.contains("\"DurationMs\": 10000"));
        assert!(continue_text.contains("\"UpdatedAt\""));
        let players_text = fs::read_to_string(&players_path).unwrap();
        assert!(players_text.contains("\"Key\": \"player|4f1c0a92\""));
        assert!(players_text.contains("\"Kind\": \"VibeDlnaPlayer\""));
        assert!(players_text.contains("\"Model\": \"Hisense 65A6\""));
        assert!(players_text.contains("\"LastSeen\""));

        // Otra instancia (reinicio) con el reloj 10 s después y otro reloj inyectado.
        clock_seconds.store(10, Ordering::SeqCst);
        let (_seconds2, clock2) = fake_clock(10);
        let reloaded = ViewingActivity::with_clock(directory.clone(), clock2);
        assert!(reloaded.watching_now().is_empty());
        let continue_entries = reloaded.continue_watching();
        assert_eq!(continue_entries.len(), 1);
        assert_eq!(continue_entries[0].title, "Dune");
        assert_eq!(continue_entries[0].percent, 50.0);
        assert_eq!(continue_entries[0].position_ms, Some(5_000));
        let players = reloaded.known_players();
        assert_eq!(players.len(), 1);
        assert_eq!(players[0].name, "VibeDLNA Player · Hisense 65A6");
    }

    #[test]
    fn archivos_danados_se_ignoran_y_el_cierre_guarda_reproductores() {
        let temp = tempfile::tempdir().unwrap();
        fs::write(temp.path().join("seguir-viendo.json"), "{ no es json").unwrap();
        fs::write(temp.path().join("reproductores.json"), "[no es json").unwrap();
        let (clock_seconds, clock) = fake_clock(0);
        let activity = ViewingActivity::with_clock(Some(temp.path().to_path_buf()), clock);
        assert!(activity.continue_watching().is_empty());
        assert!(activity.known_players().is_empty());

        // Primer reproductor: se guarda por ser nuevo.
        activity.note_client(&player("4f1c0a92"));
        clock_seconds.store(5, Ordering::SeqCst);
        activity.note_client(&vlc());
        let players_text = fs::read_to_string(temp.path().join("reproductores.json")).unwrap();
        assert!(players_text.contains("Vlc|192.168.1.52"));

        // Repetir un reproductor ya conocido dentro de 30 s no escribe aún;
        // flush() debe persistir el LastSeen nuevo.
        let before = fs::read_to_string(temp.path().join("reproductores.json")).unwrap();
        clock_seconds.store(10, Ordering::SeqCst);
        activity.note_client(&player("4f1c0a92"));
        let after_note = fs::read_to_string(temp.path().join("reproductores.json")).unwrap();
        assert_eq!(before, after_note, "no debe escribir antes de 30 s");
        activity.flush();
        let after_flush = fs::read_to_string(temp.path().join("reproductores.json")).unwrap();
        assert_ne!(before, after_flush);

        // Al cargar, los archivos corruptos no impiden arrancar.
        let (_seconds2, clock2) = fake_clock(100);
        let reloaded = ViewingActivity::with_clock(Some(temp.path().to_path_buf()), clock2);
        let players = reloaded.known_players();
        assert_eq!(players.len(), 2);
        assert_eq!(players[0].key, "player|4f1c0a92");
        assert_eq!(players[1].key, "Vlc|192.168.1.52");
    }

    #[test]
    fn los_datos_sobreviven_a_un_archivo_corrupto() {
        let temp = tempfile::tempdir().unwrap();
        fs::write(
            temp.path().join("seguir-viendo.json"),
            "[{\"PlayerId\": 5}]",
        )
        .unwrap();
        let (_s, clock) = fake_clock(0);
        let activity = ViewingActivity::with_clock(Some(temp.path().to_path_buf()), clock);
        assert!(activity.continue_watching().is_empty());
        assert_eq!(activity.snapshot(), ActivitySnapshot::default());
    }

    #[test]
    fn la_instantanea_guardada_se_lee_sin_escribir_ni_modificar_los_json() {
        let temp = tempfile::tempdir().unwrap();
        let now_seconds = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs() as i64;
        let (_seconds, clock) = fake_clock(now_seconds - 30);
        {
            let activity = ViewingActivity::with_clock(Some(temp.path().to_path_buf()), clock);
            activity.record_video_range(
                &player("4f1c0a92"),
                Path::new(r"D:\Peliculas\Dune.mkv"),
                500,
                1000,
                Some(100_000_000),
                None,
            );
            activity.flush();
        }
        let continue_path = temp.path().join("seguir-viendo.json");
        let players_path = temp.path().join("reproductores.json");
        let before_continue = fs::read(&continue_path).unwrap();
        let before_players = fs::read(&players_path).unwrap();
        let modified_continue = fs::metadata(&continue_path).unwrap().modified().unwrap();
        let modified_players = fs::metadata(&players_path).unwrap().modified().unwrap();

        let snapshot = load_saved_snapshot(temp.path());
        assert!(snapshot.watching_now.is_empty());
        assert_eq!(snapshot.continue_watching.len(), 1);
        assert_eq!(snapshot.continue_watching[0].title, "Dune");
        assert_eq!(snapshot.continue_watching[0].percent, 50.0);
        assert_eq!(snapshot.known_players.len(), 1);
        assert_eq!(snapshot.known_players[0].key, "player|4f1c0a92");

        // Leer no altera los archivos ni crea temporales.
        assert_eq!(fs::read(&continue_path).unwrap(), before_continue);
        assert_eq!(fs::read(&players_path).unwrap(), before_players);
        assert_eq!(
            fs::metadata(&continue_path).unwrap().modified().unwrap(),
            modified_continue
        );
        assert_eq!(
            fs::metadata(&players_path).unwrap().modified().unwrap(),
            modified_players
        );
        assert!(!temp.path().join("seguir-viendo.json.tmp").exists());
        assert!(!temp.path().join("reproductores.json.tmp").exists());

        // Una carpeta inexistente o vacía da una instantánea vacía.
        let empty = load_saved_snapshot(&temp.path().join("no-existe"));
        assert_eq!(empty, ActivitySnapshot::default());
    }
}
