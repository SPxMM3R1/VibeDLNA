//! Metadatos técnicos y duración reales mediante el Shell de Windows
//! (`IPropertyStore`).
//!
//! Réplica de `ShellPropertyReader.cs`, `WindowsMediaTechnicalProvider.cs` y
//! `WindowsMediaDurationProvider.cs`: abre el property store del archivo una
//! sola vez y lee `System.Media.Duration` junto con `System.Video.*` y
//! `System.Audio.*`. Solo acepta el tipo exacto de cada propiedad (`VT_UI4`,
//! `VT_UI8`, `VT_LPWSTR`), igual que WinForms, y nunca entra en pánico:
//! cualquier HRESULT de error, tipo inesperado o texto inválido se traduce en
//! `None`/default.
//!
//! Solo se llama desde el calentamiento en segundo plano, nunca desde Browse.
//! En plataformas que no son Windows devuelve el resultado vacío.

use crate::media_description::{MediaProbe, MediaProbeOutcome};
use std::path::Path;

/// Implementación real del proveedor de metadatos de Windows.
pub struct WindowsMediaProbe;

impl MediaProbe for WindowsMediaProbe {
    #[cfg(windows)]
    fn probe(&self, path: &Path) -> MediaProbeOutcome {
        imp::probe(path)
    }

    #[cfg(not(windows))]
    fn probe(&self, _path: &Path) -> MediaProbeOutcome {
        MediaProbeOutcome::default()
    }
}

#[cfg(windows)]
mod imp {
    use super::*;
    use crate::media_description::{MediaTechnicalInfo, decode_fourcc};
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::Foundation::PROPERTYKEY;
    use windows::Win32::System::Com::StructuredStorage::{PROPVARIANT, PropVariantClear};
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
    use windows::Win32::System::Variant::{VARENUM, VT_LPWSTR, VT_UI4, VT_UI8};
    use windows::Win32::UI::Shell::PropertiesSystem::{
        GETPROPERTYSTOREFLAGS, IPropertyStore, SHGetPropertyStoreFromParsingName,
    };
    use windows::core::{GUID, PCWSTR};

    /// `System.Video.*`: 64440491-4C8B-11D1-8B70-080036B11A03.
    const FMTID_VIDEO: GUID = GUID::from_u128(0x64440491_4C8B_11D1_8B70_080036B11A03);
    /// `System.Audio.*` y `System.Media.Duration`:
    /// 64440490-4C8B-11D1-8B70-080036B11A03.
    const FMTID_AUDIO: GUID = GUID::from_u128(0x64440490_4C8B_11D1_8B70_080036B11A03);

    // Claves comprobadas con PSGetPropertyKeyFromName, igual que WinForms.
    const PKEY_FRAME_WIDTH: PROPERTYKEY = PROPERTYKEY {
        fmtid: FMTID_VIDEO,
        pid: 3,
    };
    const PKEY_FRAME_HEIGHT: PROPERTYKEY = PROPERTYKEY {
        fmtid: FMTID_VIDEO,
        pid: 4,
    };
    const PKEY_FRAME_RATE: PROPERTYKEY = PROPERTYKEY {
        fmtid: FMTID_VIDEO,
        pid: 6,
    };
    const PKEY_VIDEO_COMPRESSION: PROPERTYKEY = PROPERTYKEY {
        fmtid: FMTID_VIDEO,
        pid: 10,
    };
    const PKEY_TOTAL_BITRATE: PROPERTYKEY = PROPERTYKEY {
        fmtid: FMTID_VIDEO,
        pid: 43,
    };
    const PKEY_VIDEO_FOURCC: PROPERTYKEY = PROPERTYKEY {
        fmtid: FMTID_VIDEO,
        pid: 44,
    };
    const PKEY_AUDIO_FORMAT: PROPERTYKEY = PROPERTYKEY {
        fmtid: FMTID_AUDIO,
        pid: 2,
    };
    const PKEY_MEDIA_DURATION: PROPERTYKEY = PROPERTYKEY {
        fmtid: FMTID_AUDIO,
        pid: 3,
    };
    const PKEY_AUDIO_CHANNEL_COUNT: PROPERTYKEY = PROPERTYKEY {
        fmtid: FMTID_AUDIO,
        pid: 7,
    };

    /// Inicialización COM de la llamada actual. Solo se construye si
    /// `CoInitializeEx` tuvo éxito (`S_OK` o `S_FALSE`), de modo que su `Drop`
    /// empareja exactamente con un `CoUninitialize` pendiente.
    struct ComInit;

    impl Drop for ComInit {
        fn drop(&mut self) {
            // SAFETY: este guard solo existe tras un CoInitializeEx con éxito
            // en este mismo hilo; CoUninitialize se llama una única vez al
            // final del ámbito y después de soltar el property store.
            unsafe { CoUninitialize() };
        }
    }

    /// `PROPVARIANT` devuelto por `IPropertyStore::GetValue`: se limpia siempre
    /// con `PropVariantClear`, también cuando el tipo no es el esperado o el
    /// texto es inválido. `PropVariantClear` deja el valor en `VT_EMPTY`, por
    /// lo que soltarlo una sola vez es suficiente.
    struct PropVariantGuard(PROPVARIANT);

    impl Drop for PropVariantGuard {
        fn drop(&mut self) {
            // SAFETY: `self.0` es un PROPVARIANT inicializado (a cero por
            // windows-rs y rellenado por GetValue) que aún no se ha limpiado;
            // PropVariantClear libera la memoria que posea y lo deja vacío. Se
            // ignora el HRESULT porque no hay nada más que hacer con él.
            unsafe {
                let _ = PropVariantClear(&mut self.0);
            }
        }
    }

    /// Punto de entrada de la implementación Windows. Devuelve `default()` si
    /// el hilo no puede usar COM MTA o si el Shell no abre el property store.
    pub(super) fn probe(path: &Path) -> MediaProbeOutcome {
        // SAFETY: CoInitializeEx(NULL, COINIT_MULTITHREADED) inicializa COM en
        // el hilo actual. Si falla (p. ej. RPC_E_CHANGED_MODE porque el hilo ya
        // era STA), no se toca COM ni el Shell y se devuelve el resultado vacío.
        let init_result = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        if init_result.is_err() {
            return MediaProbeOutcome::default();
        }
        // Se declara antes que el property store para que, al salir, el store
        // (y cualquier PROPVARIANT) se libere antes de CoUninitialize.
        let _com = ComInit;

        let Some(store) = open_store(path) else {
            return MediaProbeOutcome::default();
        };

        // La duración y los datos técnicos salen del mismo store: una sola
        // apertura por archivo.
        let duration_ticks = read_u64(&store, &PKEY_MEDIA_DURATION).filter(|ticks| *ticks > 0);

        let four_cc = read_u32(&store, &PKEY_VIDEO_FOURCC).and_then(decode_fourcc);
        let technical = MediaTechnicalInfo {
            width: read_positive_u32(&store, &PKEY_FRAME_WIDTH),
            height: read_positive_u32(&store, &PKEY_FRAME_HEIGHT),
            total_bitrate_bits: read_u32(&store, &PKEY_TOTAL_BITRATE)
                .filter(|bits| *bits > 0)
                .map(u64::from),
            frame_rate_milli: read_positive_u32(&store, &PKEY_FRAME_RATE),
            video_four_cc: four_cc,
            video_compression: read_string(&store, &PKEY_VIDEO_COMPRESSION),
            audio_format: read_string(&store, &PKEY_AUDIO_FORMAT),
            audio_channels: read_positive_u32(&store, &PKEY_AUDIO_CHANNEL_COUNT),
        };

        MediaProbeOutcome {
            duration_ticks,
            technical,
        }
    }

    /// Abre el property store del archivo con `GPS_DEFAULT` (`0`), igual que
    /// `ShellPropertyReader.TryOpen`. `None` si el Shell no puede abrirlo.
    fn open_store(path: &Path) -> Option<IPropertyStore> {
        let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
        wide.push(0);
        // SAFETY: `wide` es la ruta UTF-16 terminada en NUL y sigue viva
        // durante la llamada; `None` como contexto de enlace es válido (no se
        // usa ninguno) y GPS_DEFAULT (0) es el mismo flag que WinForms.
        // SHGetPropertyStoreFromParsingName valida la salida, pide el IID de
        // IPropertyStore y devuelve un Result; si el archivo no existe o el
        // Shell no puede abrirlo, se convierte en None.
        unsafe {
            SHGetPropertyStoreFromParsingName::<_, _, IPropertyStore>(
                PCWSTR(wide.as_ptr()),
                None,
                GETPROPERTYSTOREFLAGS(0),
            )
        }
        .ok()
    }

    /// Lee una propiedad y entrega su `PROPVARIANT` ya protegido por el guard
    /// que lo limpia en todos los caminos. `None` si `GetValue` falla (la
    /// propiedad no existe o el handler devuelve error).
    fn get_value(store: &IPropertyStore, key: &PROPERTYKEY) -> Option<PropVariantGuard> {
        // SAFETY: `store` es una interfaz COM viva durante toda la llamada y
        // `key` apunta a una clave estática válida. windows-rs inicializa la
        // salida a cero y solo la devuelve si GetValue tuvo éxito (S_OK); el
        // valor se entrega inmediatamente al guard, que llama a
        // PropVariantClear. Un HRESULT de error se traduce en None.
        unsafe { store.GetValue(key) }.ok().map(PropVariantGuard)
    }

    /// `vt` exacto del `PROPVARIANT`. No se hace ninguna conversión de tipos.
    ///
    /// # Safety
    /// `value` debe ser un `PROPVARIANT` válido (inicializado por COM).
    unsafe fn variant_type(value: &PROPVARIANT) -> VARENUM {
        // SAFETY: el contrato exige un PROPVARIANT válido; `vt` es el primer
        // campo de la estructura y leerlo no toca la unión de datos.
        unsafe { value.Anonymous.Anonymous.vt }
    }

    /// Lee un `VT_UI4` (32 bits sin signo) sin coerción. Otro tipo → `None`.
    fn read_u32(store: &IPropertyStore, key: &PROPERTYKEY) -> Option<u32> {
        let value = get_value(store, key)?;
        // SAFETY: `value.0` es un PROPVARIANT válido; `variant_type` solo lee
        // el `vt`. El guard sigue vivo y lo limpia al salir.
        if unsafe { variant_type(&value.0) } != VT_UI4 {
            return None;
        }
        // SAFETY: el `vt` comprobado es exactamente VT_UI4, así que la unión
        // contiene un `ulVal` u32 válido. El guard lo limpiará al salir.
        Some(unsafe { value.0.Anonymous.Anonymous.Anonymous.ulVal })
    }

    /// Lee un `VT_UI8` (64 bits sin signo) sin coerción. Otro tipo → `None`.
    fn read_u64(store: &IPropertyStore, key: &PROPERTYKEY) -> Option<u64> {
        let value = get_value(store, key)?;
        // SAFETY: igual que en `read_u32`: solo se lee el `vt` del
        // PROPVARIANT vivo antes de tocar la unión.
        if unsafe { variant_type(&value.0) } != VT_UI8 {
            return None;
        }
        // SAFETY: el `vt` comprobado es exactamente VT_UI8, así que la unión
        // contiene un `uhVal` u64 válido. El guard lo limpiará al salir.
        Some(unsafe { value.0.Anonymous.Anonymous.Anonymous.uhVal })
    }

    /// Lee un `VT_LPWSTR` tal cual, sin coerción. Otro tipo, puntero nulo o
    /// UTF-16 inválido → `None`.
    fn read_string(store: &IPropertyStore, key: &PROPERTYKEY) -> Option<String> {
        let value = get_value(store, key)?;
        // SAFETY: igual que en `read_u32`: solo se lee el `vt` del
        // PROPVARIANT vivo antes de tocar la unión.
        if unsafe { variant_type(&value.0) } != VT_LPWSTR {
            return None;
        }
        // SAFETY: el `vt` comprobado es exactamente VT_LPWSTR, así que la
        // unión contiene un `pwszVal` propiedad del PROPVARIANT. Se copia a
        // String antes de que el guard llame a PropVariantClear. Se comprueba
        // el puntero nulo antes de recorrer la cadena (algunos handlers lo
        // dejan así) y un UTF-16 inválido se traduce en None, nunca en pánico.
        unsafe {
            let pointer = value.0.Anonymous.Anonymous.Anonymous.pwszVal;
            if pointer.is_null() {
                return None;
            }
            pointer.to_string().ok()
        }
    }

    /// Entero positivo que cabe en `i32` (regla de WinForms para
    /// Width/Height/FrameRateMilli/AudioChannels).
    fn read_positive_u32(store: &IPropertyStore, key: &PROPERTYKEY) -> Option<u32> {
        read_u32(store, key).filter(|value| *value > 0 && *value <= i32::MAX as u32)
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use windows::Win32::System::Variant::VT_EMPTY;

        #[test]
        fn las_claves_coinciden_con_las_de_winforms() {
            // System.Video.* (64440491-4C8B-11D1-8B70-080036B11A03).
            for (key, pid) in [
                (PKEY_FRAME_WIDTH, 3),
                (PKEY_FRAME_HEIGHT, 4),
                (PKEY_FRAME_RATE, 6),
                (PKEY_VIDEO_COMPRESSION, 10),
                (PKEY_TOTAL_BITRATE, 43),
                (PKEY_VIDEO_FOURCC, 44),
            ] {
                assert_eq!(key.fmtid, FMTID_VIDEO);
                assert_eq!(key.pid, pid);
            }
            // System.Audio.* y System.Media.Duration (64440490-...).
            for (key, pid) in [
                (PKEY_AUDIO_FORMAT, 2),
                (PKEY_MEDIA_DURATION, 3),
                (PKEY_AUDIO_CHANNEL_COUNT, 7),
            ] {
                assert_eq!(key.fmtid, FMTID_AUDIO);
                assert_eq!(key.pid, pid);
            }
        }

        #[test]
        fn un_propvariant_vacio_tiene_vt_empty() {
            let value = PROPVARIANT::default();
            // SAFETY: PROPVARIANT::default() es un valor válido inicializado a cero.
            assert_eq!(unsafe { variant_type(&value) }, VT_EMPTY);
            assert_ne!(unsafe { variant_type(&value) }, VT_UI4);
        }
    }
}
