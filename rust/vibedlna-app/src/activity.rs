//! Actividad de la app: sesión en memoria (500 líneas) + `VibeDLNA.log`.
//!
//! Réplica del comportamiento de `MainForm.AddLog`: cada mensaje se clasifica,
//! se escribe en el registro persistente y se inserta al principio de la lista
//! de la sesión. La pantalla de Actividad muestra esa lista; el archivo guarda
//! también sesiones anteriores.

use crate::view_model::SessionEntry;
use std::sync::{Arc, Mutex};
use vibedlna_core::activity_log::{
    ActivityFilter, ActivityKind, MAXIMUM_ENTRIES, classify, matches_filter,
};
use vibedlna_core::app_log::{AppLog, local_now};
use vibedlna_core::dlna_server::MessageCallback;

/// Registro en memoria de la sesión (más reciente primero, máximo 500).
#[derive(Debug, Clone, Default)]
pub struct ActivitySession {
    entries: Vec<SessionEntry>,
}

impl ActivitySession {
    pub fn push(&mut self, time: impl Into<String>, message: impl Into<String>) -> ActivityKind {
        let message = message.into();
        let kind = classify(&message);
        self.entries.insert(
            0,
            SessionEntry {
                time: time.into(),
                kind,
                message,
            },
        );
        if self.entries.len() > MAXIMUM_ENTRIES {
            self.entries.truncate(MAXIMUM_ENTRIES);
        }
        kind
    }

    #[cfg(test)]
    pub fn entries(&self) -> &[SessionEntry] {
        &self.entries
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Aplica filtro de tipo y búsqueda (sin distinguir mayúsculas, sin plegar
    /// acentos), igual que `ActivityLog.Apply` de WinForms.
    pub fn filtered(&self, filter: ActivityFilter, query: &str) -> Vec<SessionEntry> {
        self.entries
            .iter()
            .filter(|entry| matches_filter(entry.kind, &entry.message, filter, query))
            .cloned()
            .collect()
    }
}

/// Estado de los controles de la pantalla de Actividad.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityViewState {
    pub filter: ActivityFilter,
    pub query: String,
}

impl Default for ActivityViewState {
    fn default() -> Self {
        Self {
            filter: ActivityFilter::All,
            query: String::new(),
        }
    }
}

impl ActivityViewState {
    /// Índice de píldora (0 Todo, 1 Reproducción, 2 Navegación, 3 Servidor,
    /// 4 Errores) a filtro.
    pub fn set_filter_index(&mut self, index: i32) {
        self.filter = match index {
            1 => ActivityFilter::Play,
            2 => ActivityFilter::Nav,
            3 => ActivityFilter::Sys,
            4 => ActivityFilter::Err,
            _ => ActivityFilter::All,
        };
    }

    pub fn filter_index(&self) -> i32 {
        match self.filter {
            ActivityFilter::All => 0,
            ActivityFilter::Play => 1,
            ActivityFilter::Nav => 2,
            ActivityFilter::Sys => 3,
            ActivityFilter::Err => 4,
        }
    }
}

/// Punto único de registro de la app: archivo + sesión + aviso a la UI.
pub struct ActivitySink {
    log: Arc<AppLog>,
    session: Arc<Mutex<ActivitySession>>,
    notifier: Mutex<Option<Arc<dyn Fn() + Send + Sync>>>,
}

impl ActivitySink {
    pub fn new(log: Arc<AppLog>) -> Self {
        Self {
            log,
            session: Arc::new(Mutex::new(ActivitySession::default())),
            notifier: Mutex::new(None),
        }
    }

    /// Registra el aviso que se ejecuta tras cada línea (la app lo usa para
    /// refrescar la pantalla de Actividad en el bucle de eventos).
    pub fn set_notifier(&self, notifier: Arc<dyn Fn() + Send + Sync>) {
        *self
            .notifier
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(notifier);
    }

    pub fn session(&self) -> Arc<Mutex<ActivitySession>> {
        Arc::clone(&self.session)
    }

    #[cfg(test)]
    pub fn log_path(&self) -> std::path::PathBuf {
        self.log.path()
    }

    /// Clasifica, escribe en `VibeDLNA.log`, añade a la sesión y avisa a la UI.
    /// Un fallo de disco no afecta a la sesión ni a la app.
    pub fn record(&self, message: impl Into<String>) -> ActivityKind {
        let message = message.into();
        let now = local_now();
        let kind = {
            let mut session = self
                .session
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            session.push(now.time.clone(), message.clone())
        };
        let _ = self.log.write_at(&message, &now);
        if let Some(notifier) = self
            .notifier
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .as_ref()
            .cloned()
        {
            notifier();
        }
        kind
    }

    /// Callback para `DlnaConfig::on_message`: todos los mensajes del servidor
    /// pasan por el mismo registro que los de la app.
    pub fn message_callback(self: &Arc<Self>) -> MessageCallback {
        let sink = Arc::clone(self);
        Arc::new(move |message| {
            sink.record(message);
        })
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.session
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .len()
    }

    #[cfg(test)]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn sesion_mas_reciente_primero_tope_500_y_filtros() {
        let mut session = ActivitySession::default();
        assert!(session.is_empty());
        session.push("10:00:00", "Primera línea");
        session.push("10:00:01", "Ana reproduce Dune");
        assert_eq!(session.len(), 2);
        assert_eq!(session.entries()[0].message, "Ana reproduce Dune");
        assert_eq!(session.entries()[0].kind, ActivityKind::Play);
        assert_eq!(session.entries()[1].kind, ActivityKind::Sys);

        assert_eq!(session.filtered(ActivityFilter::Play, "").len(), 1);
        assert_eq!(session.filtered(ActivityFilter::All, "  DUNE ").len(), 1);
        assert_eq!(session.filtered(ActivityFilter::Nav, "").len(), 0);
        assert_eq!(session.filtered(ActivityFilter::All, "dune").len(), 1);

        for index in 0..MAXIMUM_ENTRIES + 12 {
            session.push("10:01:00", format!("Error {index}"));
        }
        assert_eq!(session.len(), MAXIMUM_ENTRIES);
        assert_eq!(session.entries()[0].message, "Error 511");
        assert_eq!(
            session.entries().last().unwrap().message,
            "Error 12".to_string()
        );
        assert_eq!(session.entries()[0].kind, ActivityKind::Err);
        assert_eq!(session.filtered(ActivityFilter::Err, "Error 511").len(), 1);
        assert_eq!(session.filtered(ActivityFilter::Play, "").len(), 0);
    }

    #[test]
    fn estado_de_vista_mapea_las_cinco_pildoras() {
        let mut state = ActivityViewState::default();
        assert_eq!(state.filter, ActivityFilter::All);
        assert_eq!(state.filter_index(), 0);
        for (index, expected) in [
            (1, ActivityFilter::Play),
            (2, ActivityFilter::Nav),
            (3, ActivityFilter::Sys),
            (4, ActivityFilter::Err),
            (0, ActivityFilter::All),
            (99, ActivityFilter::All),
            (-3, ActivityFilter::All),
        ] {
            state.set_filter_index(index);
            assert_eq!(state.filter, expected);
        }
        state.query = "Dune".into();
        assert_eq!(state.query, "Dune");
    }

    #[test]
    fn record_escribe_log_sesion_y_avisa() {
        let temp = tempfile::tempdir().unwrap();
        let log = Arc::new(AppLog::new(temp.path().join("datos")));
        let sink = Arc::new(ActivitySink::new(Arc::clone(&log)));
        let notifications = Arc::new(AtomicUsize::new(0));
        let counter = Arc::clone(&notifications);
        sink.set_notifier(Arc::new(move || {
            counter.fetch_add(1, Ordering::SeqCst);
        }));

        assert_eq!(
            sink.record("Ana reproduce Dune (1080p HEVC)"),
            ActivityKind::Play
        );
        sink.record("Error al iniciar: puerto ocupado");
        assert_eq!(sink.len(), 2);
        assert_eq!(notifications.load(Ordering::SeqCst), 2);

        let entries = sink.session().lock().unwrap().entries().to_vec();
        assert_eq!(entries[0].message, "Error al iniciar: puerto ocupado");
        assert_eq!(entries[0].kind, ActivityKind::Err);
        assert_eq!(entries[1].kind, ActivityKind::Play);
        assert_eq!(entries[1].message, "Ana reproduce Dune (1080p HEVC)");
        assert_eq!(entries[1].time.len(), 8);
        assert_eq!(&entries[1].time[2..3], ":");
        assert_eq!(&entries[1].time[5..6], ":");

        let text = std::fs::read_to_string(sink.log_path()).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].ends_with("  Ana reproduce Dune (1080p HEVC)"));
        assert!(lines[1].ends_with("  Error al iniciar: puerto ocupado"));
        // Marca de tiempo local `YYYY-MM-DD HH:MM:SS` + dos espacios.
        assert_eq!(lines[0].as_bytes().get(4), Some(&b'-'));
        assert_eq!(lines[0].as_bytes().get(10), Some(&b' '));
        assert_eq!(lines[0].as_bytes().get(13), Some(&b':'));
        assert_eq!(lines[0].as_bytes().get(16), Some(&b':'));
        assert_eq!(lines[0].as_bytes().get(19), Some(&b' '));
        assert_eq!(lines[0].as_bytes().get(20), Some(&b' '));
    }

    #[test]
    fn el_callback_de_mensajes_del_servidor_usa_el_mismo_registro() {
        let temp = tempfile::tempdir().unwrap();
        let log = Arc::new(AppLog::new(temp.path().join("datos")));
        let sink = Arc::new(ActivitySink::new(Arc::clone(&log)));
        let callback = sink.message_callback();
        callback("192.168.1.34 abrió D:\\Películas (8 de 642)".to_string());
        callback("Biblioteca DLNA actualizada.".to_string());
        let entries = sink.session().lock().unwrap().entries().to_vec();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].kind, ActivityKind::Sys);
        assert_eq!(entries[1].kind, ActivityKind::Nav);
        let text = std::fs::read_to_string(sink.log_path()).unwrap();
        assert!(text.contains("abrió D:\\Películas (8 de 642)"));
        assert!(text.contains("Biblioteca DLNA actualizada."));
    }

    #[test]
    fn el_historial_no_se_carga_en_la_sesion_nueva() {
        let temp = tempfile::tempdir().unwrap();
        let log = Arc::new(AppLog::new(temp.path().join("datos")));
        log.write("Línea de una sesión anterior");
        let sink = ActivitySink::new(Arc::clone(&log));
        assert!(sink.is_empty());
        sink.record("Línea nueva");
        assert_eq!(sink.len(), 1);
        let text = std::fs::read_to_string(sink.log_path()).unwrap();
        assert!(text.contains("Línea de una sesión anterior"));
        assert!(text.contains("Línea nueva"));
    }
}
