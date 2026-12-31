//! Registro de actividad de la sesión: clasificación y filtros.
//!
//! Réplica pura de `ActivityLog.cs`: el tipo de cada línea se deduce de su
//! frase (reproduce / abrió / error / resto) y la pantalla Actividad filtra por
//! tipo y texto. La ventana conserva como máximo 500 líneas, de la más reciente
//! a la más antigua. El archivo `VibeDLNA.log` y los mensajes propios de la app
//! viven en `app_log` y en la app nativa.

use chrono::{DateTime, Utc};

/// Máximo de líneas que guarda la ventana en memoria.
pub const MAXIMUM_ENTRIES: usize = 500;

/// Tipo de línea del registro.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActivityKind {
    /// Un reproductor empezó a ver un vídeo.
    Play,
    /// Un reproductor abrió una carpeta.
    Nav,
    /// Estado del servidor, miniaturas, carpetas, actualizaciones.
    Sys,
    /// Algo falló o pidió algo imposible.
    Err,
}

impl ActivityKind {
    /// Etiqueta de la columna «tipo» del registro.
    pub fn label(self) -> &'static str {
        match self {
            Self::Play => "Reproduce",
            Self::Nav => "Navega",
            Self::Sys => "Servidor",
            Self::Err => "Error",
        }
    }
}

/// Filtro de la pantalla Actividad (píldoras).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivityFilter {
    All,
    Play,
    Nav,
    Sys,
    Err,
}

impl ActivityFilter {
    /// `true` si una línea de tipo `kind` pasa el filtro.
    pub fn matches(self, kind: ActivityKind) -> bool {
        match self {
            Self::All => true,
            Self::Play => kind == ActivityKind::Play,
            Self::Nav => kind == ActivityKind::Nav,
            Self::Sys => kind == ActivityKind::Sys,
            Self::Err => kind == ActivityKind::Err,
        }
    }
}

/// Una línea del registro de la sesión.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActivityEntry {
    pub time: DateTime<Utc>,
    pub kind: ActivityKind,
    pub message: String,
}

impl ActivityEntry {
    pub fn new(time: DateTime<Utc>, message: impl Into<String>) -> Self {
        let message = message.into();
        let kind = classify(&message);
        Self {
            time,
            kind,
            message,
        }
    }
}

/// Decide el tipo de una línea a partir de su frase, con el mismo orden que
/// `ActivityLog.Classify` de WinForms.
pub fn classify(message: &str) -> ActivityKind {
    let text = message.to_lowercase();
    if text.contains(" reproduce ") {
        return ActivityKind::Play;
    }
    if text.contains(" abrió ") {
        return ActivityKind::Nav;
    }
    if text.starts_with("error")
        || text.contains("fuera del archivo")
        || text.contains("no se pudo")
        || text.contains("no esta disponible")
        || text.contains("no está disponible")
    {
        return ActivityKind::Err;
    }
    ActivityKind::Sys
}

/// `true` si una línea de tipo `kind` y texto `message` pasa el filtro de tipo
/// y la búsqueda (sin distinguir mayúsculas; no pliega acentos).
pub fn matches_filter(
    kind: ActivityKind,
    message: &str,
    filter: ActivityFilter,
    query: &str,
) -> bool {
    if !filter.matches(kind) {
        return false;
    }
    let needle = query.trim().to_lowercase();
    needle.is_empty() || message.to_lowercase().contains(&needle)
}

/// Filtra por tipo y, si hay texto, por coincidencia en el mensaje sin
/// distinguir mayúsculas. Devuelve una lista nueva en el mismo orden.
pub fn apply(entries: &[ActivityEntry], filter: ActivityFilter, query: &str) -> Vec<ActivityEntry> {
    entries
        .iter()
        .filter(|entry| matches_filter(entry.kind, &entry.message, filter, query))
        .cloned()
        .collect()
}

/// Etiqueta legible de un tipo de línea.
pub fn kind_label(kind: ActivityKind) -> &'static str {
    kind.label()
}

/// Registro en memoria de la sesión, con la línea más reciente primero y un
/// máximo de 500 entradas.
#[derive(Debug, Clone, Default)]
pub struct ActivityLog {
    entries: Vec<ActivityEntry>,
}

impl ActivityLog {
    pub fn new() -> Self {
        Self::default()
    }

    /// Añade una línea al principio, clasificándola por su frase. Si se supera
    /// el máximo se descarta la más antigua.
    pub fn push(&mut self, time: DateTime<Utc>, message: impl Into<String>) -> ActivityKind {
        let entry = ActivityEntry::new(time, message);
        let kind = entry.kind;
        self.entries.insert(0, entry);
        if self.entries.len() > MAXIMUM_ENTRIES {
            self.entries.truncate(MAXIMUM_ENTRIES);
        }
        kind
    }

    /// Líneas de la más reciente a la más antigua.
    pub fn entries(&self) -> &[ActivityEntry] {
        &self.entries
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Aplica el filtro de tipo y la búsqueda de texto.
    pub fn filtered(&self, filter: ActivityFilter, query: &str) -> Vec<ActivityEntry> {
        apply(&self.entries, filter, query)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(seconds: i64) -> DateTime<Utc> {
        DateTime::from_timestamp(seconds, 0).unwrap()
    }

    #[test]
    fn clasifica_las_frases_igual_que_winforms() {
        assert_eq!(
            classify("Hisense 65A6 reproduce Dune (2160p HEVC)"),
            ActivityKind::Play
        );
        assert_eq!(
            classify("192.168.1.34 abrió D:\\Películas (8 de 642)"),
            ActivityKind::Nav
        );
        assert_eq!(
            classify("Pixel 8 pidió un rango fuera del archivo · Amor.mp4 (416)"),
            ActivityKind::Err
        );
        assert_eq!(
            classify("No se pudo vigilar D:\\Pelis: acceso denegado"),
            ActivityKind::Err
        );
        assert_eq!(
            classify("Error al iniciar: puerto ocupado"),
            ActivityKind::Err
        );
        assert_eq!(
            classify("El puerto 8210 no esta disponible (AddressInUse)"),
            ActivityKind::Err
        );
        assert_eq!(
            classify("El puerto 8210 no está disponible"),
            ActivityKind::Err
        );
        assert_eq!(classify("Biblioteca DLNA actualizada."), ActivityKind::Sys);
        assert_eq!(
            classify("Servidor iniciado en http://192.168.1.20:8210"),
            ActivityKind::Sys
        );
        assert_eq!(classify("App lista."), ActivityKind::Sys);
        // Mismas prioridades que WinForms: Play gana a Err si aparece "reproduce".
        assert_eq!(
            classify("Foo reproduce algo; no se pudo guardar"),
            ActivityKind::Play
        );
        assert_eq!(classify("ERROR: no se pudo guardar"), ActivityKind::Err);
        assert_eq!(classify(""), ActivityKind::Sys);
    }

    #[test]
    fn etiquetas_de_tipo() {
        assert_eq!(kind_label(ActivityKind::Play), "Reproduce");
        assert_eq!(kind_label(ActivityKind::Nav), "Navega");
        assert_eq!(kind_label(ActivityKind::Sys), "Servidor");
        assert_eq!(kind_label(ActivityKind::Err), "Error");
    }

    #[test]
    fn filtros_por_tipo_y_texto() {
        let t = at(1_800_000_000);
        let entries = vec![
            ActivityEntry::new(t, "Ana reproduce Dune (1080p H.264)"),
            ActivityEntry::new(t, "192.168.1.34 abrió D:\\Películas (8 de 642)"),
            ActivityEntry::new(t, "Error al iniciar: ocupado"),
            ActivityEntry::new(t, "Biblioteca DLNA actualizada."),
            ActivityEntry::new(t, "VLC 3.0.18 reproduce Dune"),
        ];
        let play = apply(&entries, ActivityFilter::Play, "");
        assert_eq!(play.len(), 2);
        let nav = apply(&entries, ActivityFilter::Nav, "");
        assert_eq!(nav.len(), 1);
        assert!(nav[0].message.contains("abrió"));
        let sys = apply(&entries, ActivityFilter::Sys, "");
        assert_eq!(sys.len(), 1);
        let err = apply(&entries, ActivityFilter::Err, "");
        assert_eq!(err.len(), 1);
        assert_eq!(apply(&entries, ActivityFilter::All, "").len(), 5);

        let dune = apply(&entries, ActivityFilter::All, "  DUNE ");
        assert_eq!(dune.len(), 2);
        let none = apply(&entries, ActivityFilter::Play, "películas");
        assert!(none.is_empty());
        // La búsqueda no distingue mayúsculas.
        assert_eq!(apply(&entries, ActivityFilter::All, "dlna").len(), 1);
        assert!(matches_filter(
            ActivityKind::Play,
            "Ana reproduce Dune",
            ActivityFilter::Play,
            "dune"
        ));
        assert!(!matches_filter(
            ActivityKind::Sys,
            "Biblioteca DLNA actualizada.",
            ActivityFilter::Play,
            ""
        ));
        assert!(!matches_filter(
            ActivityKind::Play,
            "Ana reproduce Dune",
            ActivityFilter::All,
            "películas"
        ));
    }

    #[test]
    fn registro_en_memoria_mas_reciente_primero_y_maximo_500() {
        let mut log = ActivityLog::new();
        assert!(log.is_empty());
        let t0 = at(1_700_000_000);
        log.push(t0, "Primera línea");
        log.push(t0 + chrono::Duration::seconds(1), "Segunda línea");
        assert_eq!(log.len(), 2);
        assert_eq!(log.entries()[0].message, "Segunda línea");
        assert_eq!(log.entries()[1].message, "Primera línea");
        assert_eq!(log.entries()[1].kind, ActivityKind::Sys);

        for index in 0..MAXIMUM_ENTRIES + 20 {
            log.push(
                t0 + chrono::Duration::seconds(index as i64),
                format!("Error {index}"),
            );
        }
        assert_eq!(log.len(), MAXIMUM_ENTRIES);
        assert_eq!(log.entries()[0].message, "Error 519");
        assert_eq!(log.entries().last().unwrap().message, "Error 20");
        assert_eq!(log.entries()[0].kind, ActivityKind::Err);
        assert_eq!(log.filtered(ActivityFilter::Err, "Error 519").len(), 1);
        assert_eq!(log.filtered(ActivityFilter::Play, "").len(), 0);
    }
}
