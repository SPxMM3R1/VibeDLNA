//! Selector nativo de carpetas (`IFileOpenDialog` con `FOS_PICKFOLDERS`).
//!
//! Solo se abre cuando el usuario pulsa «Añadir carpeta» en la pantalla de Carpetas.
//! En Windows usa el diálogo moderno del Shell; en otras plataformas (o si el
//! diálogo falla o se cancela) devuelve `None`.

use std::path::PathBuf;

/// Muestra el diálogo de selección de carpeta. Devuelve la ruta elegida o
/// `None` si se cancela o no está disponible. Bloquea hasta que el usuario
/// elige o cierra el diálogo; debe llamarse desde el hilo de interfaz.
#[cfg(windows)]
pub fn pick_folder() -> Option<PathBuf> {
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
        CoTaskMemFree, CoUninitialize,
    };
    use windows::Win32::UI::Shell::{
        FOS_FORCEFILESYSTEM, FOS_PATHMUSTEXIST, FOS_PICKFOLDERS, FileOpenDialog, IFileOpenDialog,
        SIGDN_FILESYSPATH,
    };
    use windows::core::PCWSTR;

    // SAFETY: todas las llamadas COM se hacen en este hilo; los punteros
    // devueltos por el Shell se liberan con CoTaskMemFree antes de salir.
    unsafe {
        let initialized = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let should_uninitialize = initialized.is_ok();
        let result = (|| -> windows::core::Result<PathBuf> {
            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            let options = dialog.GetOptions()?;
            dialog
                .SetOptions(options | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST)?;
            let title: Vec<u16> = "Selecciona una carpeta para compartir por DLNA"
                .encode_utf16()
                .chain(std::iter::once(0))
                .collect();
            dialog.SetTitle(PCWSTR::from_raw(title.as_ptr()))?;
            // Un fallo aquí suele ser HRESULT_FROM_WIN32(ERROR_CANCELLED).
            dialog.Show(None)?;
            let item = dialog.GetResult()?;
            let display_name = item.GetDisplayName(SIGDN_FILESYSPATH)?;
            let path = display_name.to_string().ok().map(PathBuf::from);
            CoTaskMemFree(Some(display_name.0 as *const core::ffi::c_void));
            path.ok_or_else(|| windows::core::Error::from(windows::Win32::Foundation::E_FAIL))
        })();
        if should_uninitialize {
            CoUninitialize();
        }
        result.ok()
    }
}

#[cfg(not(windows))]
pub fn pick_folder() -> Option<PathBuf> {
    None
}
