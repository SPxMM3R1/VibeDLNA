//! Registro persistente `VibeDLNA.log` (réplica de `AppLog.cs`).
//!
//! Cada línea lleva la fecha y hora **local** con el formato de WinForms
//! (`yyyy-MM-dd HH:mm:ss`) seguida de dos espacios y el mensaje. Al alcanzar
//! 1 MiB, el archivo se rota a `VibeDLNA.previous.log` (sustituyendo al
//! anterior) antes de escribir la línea nueva. Un fallo de disco nunca
//! interrumpe la app: `write` ignora el error.
//! Los saltos de línea son LF (`\n`); WinForms escribía CRLF.
//!
//! La fecha local se obtiene de `GetLocalTime` en Windows (misma zona horaria
//! que `DateTime.Now`); en otras plataformas se usa UTC como reserva.

use std::fmt;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// Tamaño a partir del cual se rota el registro (1 MiB, como WinForms).
pub const MAXIMUM_LOG_BYTES: u64 = 1024 * 1024;
pub const LOG_FILE_NAME: &str = "VibeDLNA.log";
pub const PREVIOUS_LOG_FILE_NAME: &str = "VibeDLNA.previous.log";

/// Fecha y hora local descompuestas para el registro y la sesión de actividad.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LocalTimestamp {
    /// `YYYY-MM-DD`.
    pub date: String,
    /// `HH:MM:SS`.
    pub time: String,
}

impl fmt::Display for LocalTimestamp {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} {}", self.date, self.time)
    }
}

/// Fecha y hora locales actuales. Usa `GetLocalTime` en Windows para coincidir
/// con la zona horaria de `DateTime.Now` de WinForms.
pub fn local_now() -> LocalTimestamp {
    #[cfg(windows)]
    {
        use windows::Win32::System::SystemInformation::GetLocalTime;

        // SAFETY: `GetLocalTime` escribe un `SYSTEMTIME` en la pila y no falla.
        let now = unsafe { GetLocalTime() };
        LocalTimestamp {
            date: format!("{:04}-{:02}-{:02}", now.wYear, now.wMonth, now.wDay),
            time: format!("{:02}:{:02}:{:02}", now.wHour, now.wMinute, now.wSecond),
        }
    }
    #[cfg(not(windows))]
    {
        use std::time::{SystemTime, UNIX_EPOCH};

        let seconds = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_secs() as i64)
            .unwrap_or(0);
        let now = chrono::DateTime::<chrono::Utc>::from_timestamp(seconds, 0)
            .unwrap_or_else(|| chrono::DateTime::<chrono::Utc>::from_timestamp(0, 0).unwrap());
        LocalTimestamp {
            date: now.format("%Y-%m-%d").to_string(),
            time: now.format("%H:%M:%S").to_string(),
        }
    }
}

/// Escritor de `VibeDLNA.log` seguro para varios hilos.
#[derive(Debug)]
pub struct AppLog {
    directory: PathBuf,
    max_bytes: u64,
    lock: Mutex<()>,
}

impl AppLog {
    /// Registro en `directory` con rotación a 1 MiB. No toca el disco hasta la
    /// primera escritura.
    pub fn new(directory: impl Into<PathBuf>) -> Self {
        Self::with_limit(directory, MAXIMUM_LOG_BYTES)
    }

    /// Como [`AppLog::new`], con un límite de rotación explícito (pruebas o
    /// usos incrustados).
    pub fn with_limit(directory: impl Into<PathBuf>, max_bytes: u64) -> Self {
        Self {
            directory: directory.into(),
            max_bytes,
            lock: Mutex::new(()),
        }
    }

    pub fn directory(&self) -> &Path {
        &self.directory
    }

    pub fn path(&self) -> PathBuf {
        self.directory.join(LOG_FILE_NAME)
    }

    pub fn previous_path(&self) -> PathBuf {
        self.directory.join(PREVIOUS_LOG_FILE_NAME)
    }

    /// Escribe una línea con la hora local actual. Un fallo de disco se ignora
    /// (el registro nunca interrumpe la app, como en WinForms).
    pub fn write(&self, message: &str) {
        let _ = self.try_write(message);
    }

    /// Escribe una línea con la hora local actual y devuelve el error si el
    /// disco falla.
    pub fn try_write(&self, message: &str) -> io::Result<()> {
        let now = local_now();
        self.write_at(message, &now)
    }

    /// Escribe una línea con una marca de tiempo concreta (pruebas).
    pub fn write_at(&self, message: &str, timestamp: &LocalTimestamp) -> io::Result<()> {
        let _guard = self
            .lock
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        fs::create_dir_all(&self.directory)?;
        let path = self.path();
        rotate_if_needed(&path, &self.previous_path(), self.max_bytes)?;
        let mut file = OpenOptions::new().create(true).append(true).open(&path)?;
        writeln!(file, "{timestamp}  {message}")?;
        Ok(())
    }
}

fn rotate_if_needed(path: &Path, previous: &Path, max_bytes: u64) -> io::Result<()> {
    let Ok(metadata) = fs::metadata(path) else {
        return Ok(());
    };
    if metadata.len() < max_bytes {
        return Ok(());
    }
    if previous.exists() {
        fs::remove_file(previous)?;
    }
    fs::rename(path, previous)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stamp(date: &str, time: &str) -> LocalTimestamp {
        LocalTimestamp {
            date: date.to_string(),
            time: time.to_string(),
        }
    }

    #[test]
    fn escribe_lineas_con_formato_de_winforms_y_crea_la_carpeta() {
        let temp = tempfile::tempdir().unwrap();
        let directory = temp.path().join("datos");
        let log = AppLog::new(&directory);
        assert!(!directory.exists(), "el constructor no escribe en disco");

        let timestamp = stamp("2026-12-30", "21:05:09");
        log.write_at("App lista.", &timestamp).unwrap();
        log.write_at("Servidor iniciado en http://192.168.1.20:8210.", &timestamp)
            .unwrap();

        let content = fs::read_to_string(log.path()).unwrap();
        assert_eq!(
            content,
            "2026-12-30 21:05:09  App lista.\n\
             2026-12-30 21:05:09  Servidor iniciado en http://192.168.1.20:8210.\n"
        );
        assert_eq!(log.previous_path(), directory.join(PREVIOUS_LOG_FILE_NAME));
        assert!(!log.previous_path().exists());
    }

    #[test]
    fn rota_al_alcanzar_el_limite_y_sustituye_el_anterior() {
        let temp = tempfile::tempdir().unwrap();
        let log = AppLog::with_limit(temp.path(), 40);
        let timestamp = stamp("2026-12-30", "10:00:00");

        // Cada línea ocupa 22 + longitud + 1 = 23 bytes con mensajes de una letra.
        for message in ["a", "b", "c", "d", "e"] {
            log.write_at(message, &timestamp).unwrap();
        }

        let current = fs::read_to_string(log.path()).unwrap();
        let previous = fs::read_to_string(log.previous_path()).unwrap();
        assert_eq!(current, "2026-12-30 10:00:00  e\n");
        assert_eq!(previous, "2026-12-30 10:00:00  c\n2026-12-30 10:00:00  d\n");
    }

    #[test]
    fn un_fallo_de_disco_no_interrumpe_la_app() {
        let temp = tempfile::tempdir().unwrap();
        let occupied = temp.path().join("no-es-carpeta");
        fs::write(&occupied, b"archivo").unwrap();
        let log = AppLog::new(occupied.join("sub"));
        assert!(log.try_write("no debería escribirse").is_err());
        // `write` traga el error y no entra en pánico.
        log.write("tampoco");
    }

    #[test]
    fn la_hora_local_tiene_el_formato_esperado() {
        let now = local_now();
        assert_eq!(now.date.len(), 10, "fecha: {}", now.date);
        assert_eq!(now.time.len(), 8, "hora: {}", now.time);
        assert_eq!(
            now.date.as_bytes()[4],
            b'-',
            "fecha YYYY-MM-DD: {}",
            now.date
        );
        assert_eq!(now.time.as_bytes()[2], b':', "hora HH:MM:SS: {}", now.time);
        assert_eq!(format!("{now}"), format!("{} {}", now.date, now.time));
    }
}
