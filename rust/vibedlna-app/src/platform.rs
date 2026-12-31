//! Pequeñas integraciones con Windows: tema del sistema, instancia única,
//! registro de inicio automático, mantener despierto y aviso de instancia
//! duplicada. En otras plataformas las funciones degradan sin efecto.

use std::path::Path;
use vibedlna_core::settings::ThemeChoice;

const REAL_RUN_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const QA_RUN_KEY: &str = r"Software\VibeDLNA-QA\Run";
const DEV_RUN_KEY: &str = r"Software\VibeDLNA-rs-dev\Run";
/// Valor propio en la clave Run. WinForms usa `VibeDLNA`; la app nativa usa
/// `VibeDLNA-rs` para no leer ni sobrescribir el inicio de la app operativa
/// mientras conviven.
const STARTUP_VALUE: &str = "VibeDLNA-rs";
const STARTUP_KEY_ENV: &str = "VIBEDLNA_RS_STARTUP_KEY";
const QA_THEME_KEY_ENV: &str = "VIBEDLNA_RS_QA_THEME_KEY";

pub fn initial_dark(theme: ThemeChoice) -> bool {
    match theme {
        ThemeChoice::Dark => true,
        ThemeChoice::Light => false,
        ThemeChoice::System => system_prefers_dark(),
    }
}

#[cfg(windows)]
pub fn system_prefers_dark() -> bool {
    use core::ffi::c_void;
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    let subkey_name = std::env::var(QA_THEME_KEY_ENV)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| {
            r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize".to_string()
        });
    let subkey = wide(&subkey_name);
    let value_name = wide("AppsUseLightTheme");
    let mut apps_use_light: u32 = 1;
    let mut size = std::mem::size_of::<u32>() as u32;
    let data: *mut c_void = (&mut apps_use_light as *mut u32).cast();
    // Si la lectura falla o la clave no existe, se conserva el aspecto oscuro
    // de la marca como opción segura; el usuario puede cambiarlo en la app.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            value_name.as_ptr(),
            RRF_RT_REG_DWORD,
            std::ptr::null_mut(),
            data,
            &mut size,
        )
    };
    if status == 0 {
        apps_use_light == 0
    } else {
        true
    }
}

#[cfg(not(windows))]
pub fn system_prefers_dark() -> bool {
    true
}

// ── Entorno de QA / desarrollo ───────────────────────────────────────────

fn env_present(name: &str) -> bool {
    std::env::var_os(name).is_some_and(|value| !value.is_empty())
}

fn env_flag(name: &str) -> bool {
    std::env::var_os(name).is_some_and(|value| {
        let value = value.to_string_lossy();
        !value.is_empty() && value != "0"
    })
}

/// ¿Se está ejecutando en un entorno de QA (capturas, pruebas automáticas)?
/// Las variables de QA desvían el registro y desactivan la bandeja salvo
/// petición explícita.
pub fn qa_environment() -> bool {
    [
        "VIBEDLNA_RS_QA_OFFSCREEN",
        "VIBEDLNA_RS_QA_SNAPSHOT",
        "VIBEDLNA_RS_QA_NO_SSDP",
        "VIBEDLNA_RS_QA_SECTION",
        "VIBEDLNA_RS_QA_PALETTE",
        "VIBEDLNA_RS_QA_TRAY",
        QA_THEME_KEY_ENV,
    ]
    .iter()
    .any(|name| env_present(name))
}

/// Clave del registro donde se guarda el inicio con Windows. En QA y en
/// desarrollo se usa una clave aislada para no tocar la instalación real.
pub fn startup_key_path() -> String {
    if let Some(value) = std::env::var_os(STARTUP_KEY_ENV).filter(|value| !value.is_empty()) {
        return value.to_string_lossy().into_owned();
    }
    if qa_environment() {
        return QA_RUN_KEY.to_string();
    }
    if env_flag("VIBEDLNA_RS_DEV") {
        return DEV_RUN_KEY.to_string();
    }
    REAL_RUN_KEY.to_string()
}

/// Comando que Windows ejecutará al iniciar sesión.
pub fn startup_command(executable: &Path, start_minimized: bool) -> String {
    let quoted = format!("\"{}\"", executable.display());
    if start_minimized {
        format!("{quoted} --minimized")
    } else {
        quoted
    }
}

#[cfg(windows)]
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(windows)]
fn registry_error(context: &str, status: u32) -> String {
    format!(
        "{context}: {}",
        std::io::Error::from_raw_os_error(status as i32)
    )
}

/// ¿Existe el valor de inicio con Windows en `subkey`?
#[cfg(windows)]
pub fn startup_enabled_at(subkey: &str, value: &str) -> bool {
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_SZ, RegGetValueW};

    let subkey = wide(subkey);
    let value = wide(value);
    let mut size = 0u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_SZ,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            &mut size,
        )
    };
    status == 0 && size > 2
}

#[cfg(not(windows))]
pub fn startup_enabled_at(_subkey: &str, _value: &str) -> bool {
    false
}

/// Escribe (`Some(command)`) o borra (`None`) el valor de inicio con Windows.
/// Borrar cuando la clave o el valor no existen es correcto y no genera error.
#[cfg(windows)]
pub fn sync_startup_at(subkey: &str, value: &str, command: Option<&str>) -> Result<(), String> {
    use windows_sys::Win32::Foundation::ERROR_FILE_NOT_FOUND;
    use windows_sys::Win32::System::Registry::{
        HKEY, HKEY_CURRENT_USER, KEY_SET_VALUE, REG_OPTION_NON_VOLATILE, REG_SZ, RegCloseKey,
        RegCreateKeyExW, RegDeleteValueW, RegOpenKeyExW, RegSetValueExW,
    };

    let subkey = wide(subkey);
    let value = wide(value);
    if let Some(command) = command {
        let mut key: HKEY = std::ptr::null_mut();
        let status = unsafe {
            RegCreateKeyExW(
                HKEY_CURRENT_USER,
                subkey.as_ptr(),
                0,
                std::ptr::null(),
                REG_OPTION_NON_VOLATILE,
                KEY_SET_VALUE,
                std::ptr::null(),
                &mut key,
                std::ptr::null_mut(),
            )
        };
        if status != 0 {
            return Err(registry_error(
                "no se pudo abrir la clave de inicio",
                status,
            ));
        }
        let data = wide(command);
        let bytes = u32::try_from(data.len() * 2).unwrap_or(u32::MAX);
        let status =
            unsafe { RegSetValueExW(key, value.as_ptr(), 0, REG_SZ, data.as_ptr().cast(), bytes) };
        unsafe {
            RegCloseKey(key);
        }
        if status != 0 {
            return Err(registry_error(
                "no se pudo escribir el inicio con Windows",
                status,
            ));
        }
        return Ok(());
    }

    let mut key: HKEY = std::ptr::null_mut();
    let status = unsafe {
        RegOpenKeyExW(
            HKEY_CURRENT_USER,
            subkey.as_ptr(),
            0,
            KEY_SET_VALUE,
            &mut key,
        )
    };
    if status == ERROR_FILE_NOT_FOUND {
        return Ok(());
    }
    if status != 0 {
        return Err(registry_error(
            "no se pudo abrir la clave de inicio",
            status,
        ));
    }
    let status = unsafe { RegDeleteValueW(key, value.as_ptr()) };
    unsafe {
        RegCloseKey(key);
    }
    if status != 0 && status != ERROR_FILE_NOT_FOUND {
        return Err(registry_error(
            "no se pudo borrar el inicio con Windows",
            status,
        ));
    }
    Ok(())
}

#[cfg(not(windows))]
pub fn sync_startup_at(_subkey: &str, _value: &str, _command: Option<&str>) -> Result<(), String> {
    Ok(())
}

/// Estado real del inicio con Windows según la clave activa.
pub fn startup_enabled() -> bool {
    startup_enabled_at(&startup_key_path(), STARTUP_VALUE)
}

/// Escribe o borra el inicio con Windows usando el ejecutable actual.
/// `start_minimized` decide si el comando incluye `--minimized`.
pub fn sync_startup(enabled: bool, start_minimized: bool) -> Result<(), String> {
    let key = startup_key_path();
    if enabled {
        let executable = std::env::current_exe()
            .map_err(|error| format!("no se pudo obtener la ruta del ejecutable: {error}"))?;
        let command = startup_command(&executable, start_minimized);
        sync_startup_at(&key, STARTUP_VALUE, Some(&command))
    } else {
        sync_startup_at(&key, STARTUP_VALUE, None)
    }
}

/// Muestra el aviso de que ya hay una instancia abierta. En QA/desarrollo y
/// con `--minimized` no se llama (igual que WinForms).
pub fn show_already_running_message() {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{MB_ICONINFORMATION, MB_OK, MessageBoxW};
        let text = wide("VibeDLNA ya está abierto. Revisa el área de notificación.");
        let caption = wide("VibeDLNA");
        unsafe {
            MessageBoxW(
                std::ptr::null_mut(),
                text.as_ptr(),
                caption.as_ptr(),
                MB_OK | MB_ICONINFORMATION,
            );
        }
    }
}

// ── Instancia única ──────────────────────────────────────────────────────

/// Candado de instancia única por carpeta de datos. Se libera al soltar el
/// valor (o al terminar el proceso).
pub struct SingleInstanceGuard {
    #[cfg(windows)]
    handle: usize,
}

#[cfg(windows)]
impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
        if self.handle != 0 {
            unsafe {
                CloseHandle(self.handle as HANDLE);
            }
        }
    }
}

fn mutex_name(data_dir: &Path) -> String {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};

    let normalized = data_dir.to_string_lossy().replace('/', "\\").to_lowercase();
    let mut hasher = DefaultHasher::new();
    normalized.hash(&mut hasher);
    format!(r"Local\VibeDLNA-rs-{:016x}", hasher.finish())
}

/// Devuelve `None` si ya hay otra instancia usando la misma carpeta de datos.
/// Si el sistema no permite crear el mutex, deja arrancar la app.
#[cfg(windows)]
pub fn acquire_single_instance(data_dir: &Path) -> Option<SingleInstanceGuard> {
    use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError};
    use windows_sys::Win32::System::Threading::CreateMutexW;

    let name = wide(&mutex_name(data_dir));
    let handle = unsafe { CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
    if handle.is_null() {
        return Some(SingleInstanceGuard { handle: 0 });
    }
    if unsafe { GetLastError() } == ERROR_ALREADY_EXISTS {
        unsafe {
            CloseHandle(handle);
        }
        return None;
    }
    Some(SingleInstanceGuard {
        handle: handle as usize,
    })
}

#[cfg(not(windows))]
pub fn acquire_single_instance(_data_dir: &Path) -> Option<SingleInstanceGuard> {
    Some(SingleInstanceGuard {})
}

// ── Mantener despierto ───────────────────────────────────────────────────

/// Evita la suspensión (y el modo ausencia) solo mientras `enabled` es cierto.
/// Actúa sobre el hilo que llama; debe invocarse desde el hilo de interfaz.
/// Devuelve si Windows aceptó el cambio.
pub fn set_keep_awake(enabled: bool) -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::System::Power::{
            ES_AWAYMODE_REQUIRED, ES_CONTINUOUS, ES_SYSTEM_REQUIRED, SetThreadExecutionState,
        };
        let flags = if enabled {
            ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_AWAYMODE_REQUIRED
        } else {
            ES_CONTINUOUS
        };
        unsafe { SetThreadExecutionState(flags) != 0 }
    }
    #[cfg(not(windows))]
    {
        let _ = enabled;
        true
    }
}

/// Copia texto al portapapeles de Windows como `CF_UNICODETEXT`. Reintenta
/// brevemente si otro proceso lo tiene abierto. Devuelve si Windows aceptó el
/// dato; no lee ni modifica nada más del portapapeles.
pub fn copy_text_to_clipboard(text: &str) -> bool {
    // En QA se puede desviar la copia a un archivo para comprobar el comando
    // sin tocar el portapapeles real del usuario.
    if let Some(path) =
        std::env::var_os("VIBEDLNA_RS_QA_CLIPBOARD_FILE").filter(|value| !value.is_empty())
    {
        return std::fs::write(Path::new(&path), text).is_ok();
    }
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::GlobalFree;
        use windows_sys::Win32::System::DataExchange::{
            CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData,
        };
        use windows_sys::Win32::System::Memory::{
            GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock,
        };
        use windows_sys::Win32::System::Ole::CF_UNICODETEXT;

        let mut opened = false;
        for _ in 0..10 {
            if unsafe { OpenClipboard(std::ptr::null_mut()) } != 0 {
                opened = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        if !opened {
            return false;
        }
        let result = (|| -> bool {
            if unsafe { EmptyClipboard() } == 0 {
                return false;
            }
            let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
            let bytes = wide.len() * std::mem::size_of::<u16>();
            let handle = unsafe { GlobalAlloc(GMEM_MOVEABLE, bytes) };
            if handle.is_null() {
                return false;
            }
            let locked = unsafe { GlobalLock(handle) } as *mut u16;
            if locked.is_null() {
                unsafe {
                    let _ = GlobalFree(handle);
                }
                return false;
            }
            unsafe {
                std::ptr::copy_nonoverlapping(wide.as_ptr(), locked, wide.len());
                let _ = GlobalUnlock(handle);
                if SetClipboardData(u32::from(CF_UNICODETEXT), handle).is_null() {
                    let _ = GlobalFree(handle);
                    return false;
                }
            }
            true
        })();
        unsafe {
            let _ = CloseClipboard();
        }
        result
    }
    #[cfg(not(windows))]
    {
        let _ = text;
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn respeta_los_temas_explicitos() {
        assert!(initial_dark(ThemeChoice::Dark));
        assert!(!initial_dark(ThemeChoice::Light));
    }

    #[test]
    fn comando_de_inicio_cita_la_ruta_y_anade_minimizado() {
        let exe = Path::new(r"C:\Program Files\VibeDLNA\vibedlna.exe");
        assert_eq!(
            startup_command(exe, false),
            r#""C:\Program Files\VibeDLNA\vibedlna.exe""#
        );
        assert_eq!(
            startup_command(exe, true),
            r#""C:\Program Files\VibeDLNA\vibedlna.exe" --minimized"#
        );
    }

    #[cfg(windows)]
    #[test]
    fn inicio_con_windows_escribe_lee_y_borra_su_valor() {
        use std::time::{SystemTime, UNIX_EPOCH};
        use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RegDeleteTreeW};

        let unique = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|elapsed| elapsed.as_nanos())
            .unwrap_or(0);
        let subkey = format!(
            r"Software\VibeDLNA-QA-Tests\startup-{}-{unique}",
            std::process::id()
        );
        let exe = Path::new(r"C:\Program Files\VibeDLNA\vibedlna.exe");
        let command = startup_command(exe, true);
        sync_startup_at(&subkey, STARTUP_VALUE, Some(&command)).unwrap();
        assert!(startup_enabled_at(&subkey, STARTUP_VALUE));
        sync_startup_at(&subkey, STARTUP_VALUE, None).unwrap();
        assert!(!startup_enabled_at(&subkey, STARTUP_VALUE));
        sync_startup_at(&subkey, STARTUP_VALUE, None).unwrap();
        let wide_key = wide(&subkey);
        unsafe {
            RegDeleteTreeW(HKEY_CURRENT_USER, wide_key.as_ptr());
        }
    }

    #[cfg(windows)]
    #[test]
    fn instancia_unica_rechaza_la_segunda_y_libera_al_soltar() {
        let temp = tempfile::tempdir().unwrap();
        let first = acquire_single_instance(temp.path()).expect("primera instancia");
        assert!(
            acquire_single_instance(temp.path()).is_none(),
            "la segunda instancia debe rechazarse"
        );
        drop(first);
        assert!(
            acquire_single_instance(temp.path()).is_some(),
            "al soltar el candado debe poder arrancarse otra vez"
        );
    }

    #[cfg(windows)]
    #[test]
    fn api_de_energia_acepta_activar_y_restaurar() {
        assert!(set_keep_awake(true));
        assert!(set_keep_awake(false));
    }
}
