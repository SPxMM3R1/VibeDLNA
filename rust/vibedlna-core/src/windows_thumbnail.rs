//! Miniatura real mediante Windows Shell (`IShellItemImageFactory`) + GDI.
//!
//! Réplica de `WindowsThumbnailProvider.cs`: pide al Shell una miniatura de
//! 640×360 con `SIIGBF_THUMBNAILONLY`, convierte el `HBITMAP` a RGB con GDI,
//! recorta a 16:9, escala a 320×180 y guarda un JPEG de calidad 86. En
//! plataformas que no son Windows devuelve `false`.
//!
//! El proveedor no abre ventanas ni usa la bomba de mensajes: la miniatura se
//! obtiene en el hilo que llama (el calentamiento de la caché lo hace en
//! segundo plano).

use crate::thumbnail::ThumbnailProvider;
use std::path::Path;

/// Implementación real del proveedor de miniaturas de Windows.
pub struct WindowsThumbnailProvider;

impl ThumbnailProvider for WindowsThumbnailProvider {
    #[cfg(windows)]
    fn try_save(&self, source: &Path, target: &Path) -> bool {
        imp::try_save(source, target)
    }

    #[cfg(not(windows))]
    fn try_save(&self, _source: &Path, _target: &Path) -> bool {
        false
    }
}

#[cfg(windows)]
mod imp {
    use super::*;
    use image::RgbImage;
    use image::codecs::jpeg::JpegEncoder;
    use image::imageops::FilterType;
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStrExt;
    use windows::Win32::Foundation::SIZE;
    use windows::Win32::Graphics::Gdi::{
        BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC,
        DeleteObject, GetDIBits, GetObjectW, HBITMAP, HDC, HGDIOBJ,
    };
    use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize};
    use windows::Win32::UI::Shell::{
        IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF, SIIGBF_BIGGERSIZEOK,
        SIIGBF_THUMBNAILONLY,
    };
    use windows::core::PCWSTR;

    /// Tamaño que se pide al Shell, igual que en WinForms (`new ShellSize(640, 360)`).
    const SHELL_WIDTH: i32 = 640;
    const SHELL_HEIGHT: i32 = 360;
    /// Tamaño final de la miniatura DLNA.
    const THUMBNAIL_WIDTH: u32 = 320;
    const THUMBNAIL_HEIGHT: u32 = 180;
    /// Calidad de codificación JPEG, igual que `Encoder.Quality = 86L` en WinForms.
    const JPEG_QUALITY: u8 = 86;

    /// Inicialización COM de la llamada actual. Solo se construye si
    /// `CoInitializeEx` tuvo éxito (`S_OK` o `S_FALSE`), de modo que su `Drop`
    /// empareja exactamente con un `CoUninitialize` pendiente.
    struct ComInit;

    impl Drop for ComInit {
        fn drop(&mut self) {
            // SAFETY: este guard solo existe tras un CoInitializeEx con éxito
            // en este mismo hilo; CoUninitialize se llama una única vez al
            // final del ámbito y cuando ya se soltaron los objetos COM.
            unsafe { CoUninitialize() };
        }
    }

    /// `HBITMAP` devuelto por `GetImage`: se libera siempre con `DeleteObject`,
    /// salvo que el handle sea nulo o `-1` (inválido, nada que liberar).
    struct HBitmapGuard(HBITMAP);

    impl Drop for HBitmapGuard {
        fn drop(&mut self) {
            if !self.0.is_invalid() {
                // SAFETY: el handle procede de IShellItemImageFactory::GetImage
                // y solo se libera aquí; DeleteObject no falla con un HBITMAP
                // válido y no está seleccionado en ningún DC.
                unsafe {
                    let _ = DeleteObject(HGDIOBJ(self.0.0));
                }
            }
        }
    }

    /// `HDC` creado por `CreateCompatibleDC(None)`: se libera siempre con `DeleteDC`.
    struct HdcGuard(HDC);

    impl Drop for HdcGuard {
        fn drop(&mut self) {
            if !self.0.is_invalid() {
                // SAFETY: el DC se creó con CreateCompatibleDC en este mismo
                // ámbito, no se ha seleccionado ningún objeto en él y solo se
                // libera aquí con DeleteDC.
                unsafe {
                    let _ = DeleteDC(self.0);
                }
            }
        }
    }

    /// Punto de entrada de la implementación Windows. Nunca entra en pánico:
    /// cualquier fallo del Shell, de GDI, del recorte o de la escritura se
    /// traduce en `false`.
    pub(super) fn try_save(source: &Path, target: &Path) -> bool {
        if !source.is_file() {
            return false;
        }
        let Some(thumbnail) = shell_thumbnail(source).and_then(|image| compose_thumbnail(&image))
        else {
            return false;
        };
        write_jpeg(&thumbnail, target)
    }

    /// Obtiene la miniatura del Shell y la convierte a una imagen RGB en memoria.
    fn shell_thumbnail(source: &Path) -> Option<RgbImage> {
        // SAFETY: CoInitializeEx(NULL, COINIT_MULTITHREADED) inicializa COM en
        // el hilo actual. Si devuelve error (p. ej. RPC_E_CHANGED_MODE porque
        // el hilo ya era STA) no se toca COM en absoluto y se devuelve false.
        let init_result = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        if init_result.is_err() {
            return None;
        }
        // Se declara antes que la factoría COM para que, al salir, la factoría
        // (y sus referencias) se liberen antes de CoUninitialize.
        let _com = ComInit;

        let mut wide: Vec<u16> = source.as_os_str().encode_wide().collect();
        wide.push(0);

        // La interfaz tipada IShellItemImageFactory de windows-rs usa el IID
        // BCC18B79-BA16-442F-80C4-8A59C30C463B exigido por el contrato.
        // SAFETY: `wide` es una ruta UTF-16 terminada en NUL que sigue viva
        // durante la llamada; no hay contexto de enlace (NULL es válido).
        // SHCreateItemFromParsingName valida la salida y devuelve un Result.
        let factory: IShellItemImageFactory =
            unsafe { SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None) }.ok()?;

        // SIIGBF_THUMBNAILONLY (0x8) impide que el Shell devuelva el icono
        // genérico del tipo de archivo; SIIGBF_BIGGERSIZEOK (0x1) permite una
        // miniatura mayor que 640×360 si el proveedor la tiene en caché.
        let flags = SIIGBF(SIIGBF_THUMBNAILONLY.0 | SIIGBF_BIGGERSIZEOK.0);
        // SAFETY: `factory` es una interfaz COM válida y viva; `GetImage`
        // recibe SIZE y flags por valor y, si tiene éxito, transfiere un
        // HBITMAP que queda bajo nuestro control. El guard se crea antes de
        // cualquier retorno posterior para liberarlo siempre.
        let hbitmap = unsafe {
            factory.GetImage(
                SIZE {
                    cx: SHELL_WIDTH,
                    cy: SHELL_HEIGHT,
                },
                flags,
            )
        }
        .ok()?;
        if hbitmap.is_invalid() {
            return None;
        }
        let hbitmap = HBitmapGuard(hbitmap);

        let mut bitmap = BITMAP::default();
        // SAFETY: `hbitmap` es un HBITMAP válido; se pasa un puntero a un
        // BITMAP local con el tamaño exacto que GetObjectW copia para un
        // bitmap (si el handle no fuera un bitmap, devolvería 0 y salimos).
        let copied = unsafe {
            GetObjectW(
                HGDIOBJ(hbitmap.0.0),
                std::mem::size_of::<BITMAP>() as i32,
                Some((&mut bitmap as *mut BITMAP).cast::<c_void>()),
            )
        };
        if copied != std::mem::size_of::<BITMAP>() as i32 {
            return None;
        }
        // bmWidth/bmHeight deben ser positivos; u32::try_from rechaza negativos.
        let width = u32::try_from(bitmap.bmWidth).ok()?;
        let height = u32::try_from(bitmap.bmHeight).ok()?;
        if width == 0 || height == 0 || height > i32::MAX as u32 {
            return None;
        }

        // SAFETY: CreateCompatibleDC(NULL) crea un DC en memoria compatible con
        // la pantalla; no asocia ventana ni abre nada visible. El guard lo
        // libera con DeleteDC en todos los caminos.
        let hdc = unsafe { CreateCompatibleDC(None) };
        if hdc.is_invalid() {
            return None;
        }
        let hdc = HdcGuard(hdc);

        // BITMAPINFO para pedir la imagen como DIB top-down de 32 bpp sin
        // compresión: biHeight negativo indica filas de arriba abajo (la
        // primera fila del búfer es la de la pantalla). El Shell devuelve
        // píxeles BGRA/PARGB; el canal alfa se trata más abajo.
        let mut info = BITMAPINFO::default();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: bitmap.bmWidth,
            biHeight: -(height as i32),
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            biSizeImage: 0,
            biXPelsPerMeter: 0,
            biYPelsPerMeter: 0,
            biClrUsed: 0,
            biClrImportant: 0,
        };

        let pixel_count = (width as usize).checked_mul(height as usize)?;
        let byte_count = pixel_count.checked_mul(4)?;
        let mut bgra = vec![0u8; byte_count];

        // SAFETY: `hdc` es un DC compatible válido y `hbitmap` no está
        // seleccionado en ningún DC (requisito de GetDIBits). El búfer tiene
        // exactamente width × height × 4 bytes, `info` describe 32 bpp BI_RGB
        // top-down y start=0/clines=height cubre toda la imagen. GetDIBits no
        // conserva los punteros después de volver.
        let copied_lines = unsafe {
            GetDIBits(
                hdc.0,
                hbitmap.0,
                0,
                height,
                Some(bgra.as_mut_ptr().cast::<c_void>()),
                &mut info,
                DIB_RGB_COLORS,
            )
        };
        if copied_lines != height as i32 {
            return None;
        }

        // GDI entrega los bytes como B, G, R, A. Se descarta el alfa a
        // propósito: WinForms copiaba con CompositingMode.SourceCopy sobre un
        // bitmap de 24 bpp (sin mezclar), y una miniatura del Shell suele ser
        // PARGB; además algunos proveedores dejan alfa 0 aunque la imagen sea
        // opaca, así que usarlo como transparencia dejaría el JPG en blanco o
        // negro. Para medios opacos el resultado es idéntico al de WinForms.
        let mut rgb = Vec::with_capacity(pixel_count * 3);
        for pixel in bgra.chunks_exact(4) {
            rgb.extend_from_slice(&[pixel[2], pixel[1], pixel[0]]);
        }
        RgbImage::from_raw(width, height, rgb)
    }

    /// Recorta centrado a proporción 16:9 con las mismas fórmulas que WinForms
    /// y escala el resultado a 320×180 con interpolación bicúbica de alta calidad.
    fn compose_thumbnail(source: &RgbImage) -> Option<RgbImage> {
        let width = source.width();
        let height = source.height();
        if width == 0 || height == 0 {
            return None;
        }

        let source_ratio = width as f64 / height as f64;
        let target_ratio = THUMBNAIL_WIDTH as f64 / THUMBNAIL_HEIGHT as f64;
        let mut crop_width = width;
        let mut crop_height = height;
        let mut crop_x = 0u32;
        let mut crop_y = 0u32;

        if source_ratio > target_ratio {
            // (int)Math.Round(source.Height * targetRatio) con el redondeo
            // bancario (mitad a par) de Math.Round. round_ties_even reproduce
            // ese comportamiento; f64::round redondearía 22.5 a 23 y no a 22.
            crop_width = (height as f64 * target_ratio).round_ties_even() as u32;
            crop_width = crop_width.clamp(1, width);
            crop_x = (width - crop_width) / 2;
        } else if source_ratio < target_ratio {
            // (int)Math.Round(source.Width / targetRatio), igual que WinForms.
            crop_height = (width as f64 / target_ratio).round_ties_even() as u32;
            crop_height = crop_height.clamp(1, height);
            crop_y = (height - crop_height) / 2;
        }

        // Si la proporción ya es 16:9 no se recorta nada (crop = imagen completa).
        let cropped =
            image::imageops::crop_imm(source, crop_x, crop_y, crop_width, crop_height).to_image();
        // CatmullRom es el equivalente bicúbico de alta calidad de GDI+
        // (HighQualityBicubic) que usaba WinForms.
        Some(image::imageops::resize(
            &cropped,
            THUMBNAIL_WIDTH,
            THUMBNAIL_HEIGHT,
            FilterType::CatmullRom,
        ))
    }

    /// Codifica el JPEG en memoria y lo escribe en `target`. Si la escritura
    /// falla (incluso a medias), borra el archivo para no dejar un JPG inválido.
    fn write_jpeg(image: &RgbImage, target: &Path) -> bool {
        let mut bytes = Vec::new();
        let mut encoder = JpegEncoder::new_with_quality(&mut bytes, JPEG_QUALITY);
        if encoder.encode_image(image).is_err() {
            return false;
        }
        if std::fs::write(target, &bytes).is_err() {
            let _ = std::fs::remove_file(target);
            return false;
        }
        true
    }
}

#[cfg(all(test, windows))]
mod tests {
    use windows::Win32::UI::Shell::IShellItemImageFactory;
    use windows::core::{GUID, Interface};

    #[test]
    fn el_iid_de_la_factoria_es_el_del_contrato() {
        // WindowsThumbnailProvider.cs: BCC18B79-BA16-442F-80C4-8A59C30C463B.
        let esperado = GUID::from_u128(0xBCC18B79_BA16_442F_80C4_8A59C30C463B);
        assert_eq!(IShellItemImageFactory::IID, esperado);
    }
}
