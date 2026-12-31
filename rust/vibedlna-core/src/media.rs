//! Tipos de medios aceptados, alineados con el contrato del reproductor.

use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MediaKind {
    Video,
    Audio,
    Image,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MediaTypeInfo {
    pub mime_type: &'static str,
    pub upnp_class: &'static str,
    pub kind: MediaKind,
}

impl MediaTypeInfo {
    const fn new(mime_type: &'static str, upnp_class: &'static str, kind: MediaKind) -> Self {
        Self {
            mime_type,
            upnp_class,
            kind,
        }
    }
}

const VIDEO: &str = "object.item.videoItem";
const AUDIO: &str = "object.item.audioItem.musicTrack";
const IMAGE: &str = "object.item.imageItem.photo";

const TYPES: &[(&str, MediaTypeInfo)] = &[
    (
        "3gp",
        MediaTypeInfo::new("video/3gpp", VIDEO, MediaKind::Video),
    ),
    (
        "avi",
        MediaTypeInfo::new("video/x-msvideo", VIDEO, MediaKind::Video),
    ),
    (
        "m2ts",
        MediaTypeInfo::new("video/mp2t", VIDEO, MediaKind::Video),
    ),
    (
        "m4v",
        MediaTypeInfo::new("video/mp4", VIDEO, MediaKind::Video),
    ),
    (
        "mkv",
        MediaTypeInfo::new("video/x-matroska", VIDEO, MediaKind::Video),
    ),
    (
        "mov",
        MediaTypeInfo::new("video/quicktime", VIDEO, MediaKind::Video),
    ),
    (
        "mp4",
        MediaTypeInfo::new("video/mp4", VIDEO, MediaKind::Video),
    ),
    (
        "mpeg",
        MediaTypeInfo::new("video/mpeg", VIDEO, MediaKind::Video),
    ),
    (
        "mpg",
        MediaTypeInfo::new("video/mpeg", VIDEO, MediaKind::Video),
    ),
    (
        "ts",
        MediaTypeInfo::new("video/mp2t", VIDEO, MediaKind::Video),
    ),
    (
        "webm",
        MediaTypeInfo::new("video/webm", VIDEO, MediaKind::Video),
    ),
    (
        "wmv",
        MediaTypeInfo::new("video/x-ms-wmv", VIDEO, MediaKind::Video),
    ),
    (
        "aac",
        MediaTypeInfo::new("audio/aac", AUDIO, MediaKind::Audio),
    ),
    (
        "aiff",
        MediaTypeInfo::new("audio/aiff", AUDIO, MediaKind::Audio),
    ),
    (
        "alac",
        MediaTypeInfo::new("audio/mp4", AUDIO, MediaKind::Audio),
    ),
    (
        "flac",
        MediaTypeInfo::new("audio/flac", AUDIO, MediaKind::Audio),
    ),
    (
        "m4a",
        MediaTypeInfo::new("audio/mp4", AUDIO, MediaKind::Audio),
    ),
    (
        "mp3",
        MediaTypeInfo::new("audio/mpeg", AUDIO, MediaKind::Audio),
    ),
    (
        "ogg",
        MediaTypeInfo::new("audio/ogg", AUDIO, MediaKind::Audio),
    ),
    (
        "wav",
        MediaTypeInfo::new("audio/wav", AUDIO, MediaKind::Audio),
    ),
    (
        "wma",
        MediaTypeInfo::new("audio/x-ms-wma", AUDIO, MediaKind::Audio),
    ),
    (
        "bmp",
        MediaTypeInfo::new("image/bmp", IMAGE, MediaKind::Image),
    ),
    (
        "gif",
        MediaTypeInfo::new("image/gif", IMAGE, MediaKind::Image),
    ),
    (
        "jpeg",
        MediaTypeInfo::new("image/jpeg", IMAGE, MediaKind::Image),
    ),
    (
        "jpg",
        MediaTypeInfo::new("image/jpeg", IMAGE, MediaKind::Image),
    ),
    (
        "png",
        MediaTypeInfo::new("image/png", IMAGE, MediaKind::Image),
    ),
    (
        "tif",
        MediaTypeInfo::new("image/tiff", IMAGE, MediaKind::Image),
    ),
    (
        "tiff",
        MediaTypeInfo::new("image/tiff", IMAGE, MediaKind::Image),
    ),
    (
        "webp",
        MediaTypeInfo::new("image/webp", IMAGE, MediaKind::Image),
    ),
];

/// Devuelve el tipo de medio por la extensión, sin distinguir mayúsculas.
pub fn media_type_for_path(path: &Path) -> Option<MediaTypeInfo> {
    let extension = path.extension()?.to_str()?;
    TYPES
        .iter()
        .find(|(candidate, _)| candidate.eq_ignore_ascii_case(extension))
        .map(|(_, info)| *info)
}

/// Todos los tipos del contrato, para generar `sourceProtocolInfo` más adelante.
pub fn all_media_types() -> impl Iterator<Item = MediaTypeInfo> {
    TYPES.iter().map(|(_, info)| *info)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconoce_extensiones_sin_distinguir_mayusculas() {
        let video = media_type_for_path(Path::new(r"D:\Media\Pelicula.MKV")).unwrap();
        assert_eq!(
            video,
            MediaTypeInfo::new("video/x-matroska", VIDEO, MediaKind::Video)
        );
        let audio = media_type_for_path(Path::new("tema.flac")).unwrap();
        assert_eq!(audio.mime_type, "audio/flac");
        assert_eq!(audio.upnp_class, AUDIO);
        assert_eq!(audio.kind, MediaKind::Audio);
        let image = media_type_for_path(Path::new("foto.JPEG")).unwrap();
        assert_eq!(image.mime_type, "image/jpeg");
        assert_eq!(image.kind, MediaKind::Image);
    }

    #[test]
    fn ignora_extensiones_ajenas_y_archivos_sin_extension() {
        assert!(media_type_for_path(Path::new("notas.txt")).is_none());
        assert!(media_type_for_path(Path::new("LEEME")).is_none());
    }

    #[test]
    fn conserva_el_catalogo_completo_del_contrato() {
        let types: Vec<_> = all_media_types().collect();
        assert_eq!(types.len(), 29);
        let mimes: std::collections::HashSet<_> = types.iter().map(|t| t.mime_type).collect();
        assert_eq!(mimes.len(), 23);
        for expected in ["video/3gpp", "video/x-msvideo", "audio/mpeg", "image/webp"] {
            assert!(mimes.contains(expected), "falta {expected}");
        }
    }
}
