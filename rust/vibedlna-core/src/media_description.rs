//! Datos técnicos de video/audio y su traducción al contrato DLNA.
//!
//! `MediaTechnicalInfo` guarda lo que entrega Windows Shell tal cual (los
//! campos desconocidos son `None`); las funciones de este módulo son puras y
//! reproducen `MediaDescription.cs` para emitir `res@resolution`,
//! `res@bitrate`, `res@nrAudioChannels` y `dc:description` sin inventar datos.
//! La medición real vive en `windows_media.rs` y solo la llama el warmup.

use serde::{Deserialize, Serialize};
use std::path::Path;
use std::sync::Arc;

/// Datos técnicos crudos de un video o audio, con los nombres PascalCase del
/// índice de WinForms para que `index.json` sea compatible.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "PascalCase", default)]
pub struct MediaTechnicalInfo {
    /// `System.Video.FrameWidth`, en píxeles.
    pub width: Option<u32>,
    /// `System.Video.FrameHeight`, en píxeles.
    pub height: Option<u32>,
    /// `System.Video.TotalBitrate`, en bits por segundo.
    pub total_bitrate_bits: Option<u64>,
    /// `System.Video.FrameRate`, en milésimas de fps (se mide, no se emite).
    pub frame_rate_milli: Option<u32>,
    /// `System.Video.FourCC` decodificado (por ejemplo "H264" o "HEVC").
    pub video_four_cc: Option<String>,
    /// `System.Video.Compression` tal cual; suele ser un subtipo GUID.
    pub video_compression: Option<String>,
    /// `System.Audio.Format` tal cual; suele ser un subtipo WAVE/KS GUID.
    pub audio_format: Option<String>,
    /// `System.Audio.ChannelCount`.
    pub audio_channels: Option<u32>,
}

/// Lo que devuelve una medición: duración en ticks de 100 ns (formato de
/// `System.Media.Duration`) y datos técnicos. Un `Default` significa «medido
/// pero Windows no sabe nada»; los campos se omitirán del DIDL.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MediaProbeOutcome {
    pub duration_ticks: Option<u64>,
    pub technical: MediaTechnicalInfo,
}

/// Proveedor de metadatos técnicos. La app usa el Shell de Windows; en pruebas
/// se inyecta una implementación falsa. Solo se invoca desde el calentamiento.
pub trait MediaProbe: Send + Sync {
    fn probe(&self, path: &Path) -> MediaProbeOutcome;
}

/// Proveedor vacío para pruebas y plataformas sin Shell.
pub struct EmptyMediaProbe;

impl MediaProbe for EmptyMediaProbe {
    fn probe(&self, _path: &Path) -> MediaProbeOutcome {
        MediaProbeOutcome::default()
    }
}

/// Proveedor por defecto de la app.
pub fn default_media_probe() -> Arc<dyn MediaProbe> {
    Arc::new(crate::windows_media::WindowsMediaProbe)
}

const DOLBY_DIGITAL_PLUS_SUBTYPE: &str = "{A7FB87AF-2D02-42FB-A4D4-05CD93843BDD}";

/// Texto de `res@resolution` (`"1920x1080"`) o `None` si falta una dimensión.
pub fn resolution(info: &MediaTechnicalInfo) -> Option<String> {
    match (info.width, info.height) {
        (Some(width), Some(height)) if width > 0 && height > 0 => Some(format!("{width}x{height}")),
        _ => None,
    }
}

/// `res@bitrate` en bytes por segundo (UPnP): bits de Windows divididos entre 8.
pub fn bitrate_bytes_per_second(info: &MediaTechnicalInfo) -> Option<u64> {
    let bits = info.total_bitrate_bits.filter(|value| *value > 0)?;
    let bytes = bits / 8;
    (bytes > 0).then_some(bytes)
}

/// `res@nrAudioChannels`, o `None` si Windows no lo sabe.
pub fn audio_channel_count(info: &MediaTechnicalInfo) -> Option<u32> {
    info.audio_channels.filter(|value| *value > 0)
}

/// Texto de `dc:description`: «códec video · códec audio canales».
/// Cada parte aparece solo si se conoce; `None` si no hay ninguna.
pub fn describe(info: &MediaTechnicalInfo) -> Option<String> {
    let video = video_codec_name(info);
    let audio = audio_codec_name(info);
    let audio_part = audio.map(
        |audio| match channel_layout(info.audio_channels.unwrap_or(0)) {
            Some(layout) => format!("{audio} {layout}"),
            None => audio,
        },
    );
    let mut parts = Vec::new();
    if let Some(video) = video {
        parts.push(video);
    }
    if let Some(audio) = audio_part {
        parts.push(audio);
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(" \u{00b7} "))
    }
}

/// Etiqueta corta de calidad para el registro: «2160p HEVC», «720p», «HEVC».
pub fn quality_label(info: &MediaTechnicalInfo) -> Option<String> {
    let mut parts = Vec::new();
    if let Some(height) = info.height.filter(|value| *value > 0) {
        parts.push(format!("{height}p"));
    }
    if let Some(video) = video_codec_name(info) {
        parts.push(video);
    }
    if parts.is_empty() {
        None
    } else {
        Some(parts.join(" "))
    }
}

/// Nombre del códec de video (H.264, HEVC, VP9, AV1, MPEG-2), o `None`.
pub fn video_codec_name(info: &MediaTechnicalInfo) -> Option<String> {
    if let Some(codec) = video_codec_from_text(info.video_four_cc.as_deref()) {
        return Some(codec);
    }
    let compression = fourcc_from_subtype(info.video_compression.as_deref()).or_else(|| match info
        .video_compression
        .as_deref()
    {
        Some(raw) if is_guid(raw) => None,
        other => other.map(str::to_string),
    });
    video_codec_from_text(compression.as_deref())
}

/// Nombre del códec de audio (AAC, AC3, E-AC3, DTS, TrueHD, FLAC, Opus, MP3).
pub fn audio_codec_name(info: &MediaTechnicalInfo) -> Option<String> {
    let raw = info.audio_format.as_deref()?.trim();
    if raw.is_empty() {
        return None;
    }
    if raw.eq_ignore_ascii_case(DOLBY_DIGITAL_PLUS_SUBTYPE) {
        return Some("E-AC3".to_string());
    }
    if let Some(tag) = wave_subtype_tag(raw) {
        return wave_format_name(tag).map(str::to_string);
    }
    if is_guid(raw) {
        return None;
    }
    audio_codec_from_text(raw).map(str::to_string)
}

/// Disposición de canales legible: 1.0, 2.0, 5.1, 7.1; `None` para otras.
pub fn channel_layout(channels: u32) -> Option<&'static str> {
    match channels {
        1 => Some("1.0"),
        2 => Some("2.0"),
        6 => Some("5.1"),
        8 => Some("7.1"),
        _ => None,
    }
}

/// Convierte un FourCC de 32 bits (orden little-endian) en texto ASCII
/// imprimible, o `None` si contiene bytes no imprimibles.
pub fn decode_fourcc(value: u32) -> Option<String> {
    let mut chars = String::with_capacity(4);
    for index in 0..4 {
        let byte = ((value >> (8 * index)) & 0xFF) as u8;
        if !(0x20..=0x7E).contains(&byte) {
            return None;
        }
        chars.push(byte as char);
    }
    Some(chars)
}

fn is_guid(raw: &str) -> bool {
    let raw = raw.trim();
    let bytes = raw.as_bytes();
    if bytes.len() != 38 || bytes[0] != b'{' || bytes[37] != b'}' {
        return false;
    }
    for (index, byte) in bytes.iter().enumerate() {
        match index {
            0 | 37 => {}
            9 | 14 | 19 | 24 => {
                if *byte != b'-' {
                    return false;
                }
            }
            _ => {
                if !byte.is_ascii_hexdigit() {
                    return false;
                }
            }
        }
    }
    true
}

/// Si `raw` es un subtipo WAVE (`{TAG-0000-0010-8000-00AA00389B71}`), devuelve
/// el tag de 32 bits.
fn wave_subtype_tag(raw: &str) -> Option<u32> {
    let raw = raw.trim();
    if !is_guid(raw) {
        return None;
    }
    let inner = &raw[1..raw.len() - 1];
    let parts: Vec<&str> = inner.split('-').collect();
    if parts.len() != 5
        || parts[1] != "0000"
        || parts[2] != "0010"
        || parts[3] != "8000"
        || !parts[4].eq_ignore_ascii_case("00AA00389B71")
    {
        return None;
    }
    u32::from_str_radix(parts[0], 16).ok()
}

fn fourcc_from_subtype(raw: Option<&str>) -> Option<String> {
    raw.and_then(wave_subtype_tag).and_then(decode_fourcc)
}

fn video_codec_from_text(text: Option<&str>) -> Option<String> {
    let token = token(text);
    if token.is_empty() {
        return None;
    }
    if ["HEVC", "H265", "HEV1", "HVC1", "X265"]
        .iter()
        .any(|needle| token.contains(needle))
    {
        return Some("HEVC".to_string());
    }
    if ["H264", "AVC", "X264"]
        .iter()
        .any(|needle| token.contains(needle))
    {
        return Some("H.264".to_string());
    }
    if token.contains("VP9") {
        return Some("VP9".to_string());
    }
    if ["AV1", "AV01"].iter().any(|needle| token.contains(needle)) {
        return Some("AV1".to_string());
    }
    if ["MPEG2", "MP2V", "MPG2"]
        .iter()
        .any(|needle| token.contains(needle))
    {
        return Some("MPEG-2".to_string());
    }
    None
}

fn audio_codec_from_text(text: &str) -> Option<&'static str> {
    let token = token(Some(text));
    if ["EAC3", "DDPLUS", "DIGITALPLUS", "EC3"]
        .iter()
        .any(|needle| token.contains(needle))
    {
        return Some("E-AC3");
    }
    if ["AC3", "DOLBYDIGITAL"]
        .iter()
        .any(|needle| token.contains(needle))
    {
        return Some("AC3");
    }
    if ["TRUEHD", "MLP"]
        .iter()
        .any(|needle| token.contains(needle))
    {
        return Some("TrueHD");
    }
    if token.contains("DTS") {
        return Some("DTS");
    }
    if token.contains("FLAC") {
        return Some("FLAC");
    }
    if token.contains("OPUS") {
        return Some("Opus");
    }
    if token.contains("AAC") || token.starts_with("MP4A") {
        return Some("AAC");
    }
    if token.contains("MP3") || token.contains("MPEGLAYER3") {
        return Some("MP3");
    }
    None
}

fn wave_format_name(tag: u32) -> Option<&'static str> {
    match tag {
        0x00FF | 0x1600 | 0x1601 | 0x1610 => Some("AAC"),
        0x0055 => Some("MP3"),
        0x2000 | 0x0092 => Some("AC3"),
        0x2001 => Some("DTS"),
        0xF1AC => Some("FLAC"),
        0x704F => Some("Opus"),
        _ => None,
    }
}

/// Texto en mayúsculas sin signos: «H.264» → «H264», «E-AC3» → «EAC3».
fn token(text: Option<&str>) -> String {
    text.unwrap_or_default()
        .chars()
        .filter(|character| character.is_alphanumeric())
        .flat_map(char::to_uppercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info() -> MediaTechnicalInfo {
        MediaTechnicalInfo::default()
    }

    fn video(codec: &str) -> MediaTechnicalInfo {
        MediaTechnicalInfo {
            video_four_cc: Some(codec.to_string()),
            ..info()
        }
    }

    #[test]
    fn describe_reproduce_los_vectores_de_winforms() {
        let hevc = MediaTechnicalInfo {
            video_four_cc: Some("HEVC".into()),
            audio_format: Some(DOLBY_DIGITAL_PLUS_SUBTYPE.into()),
            audio_channels: Some(6),
            ..info()
        };
        assert_eq!(describe(&hevc).as_deref(), Some("HEVC · E-AC3 5.1"));

        let h264 = MediaTechnicalInfo {
            video_four_cc: Some("H264".into()),
            audio_format: Some("AAC".into()),
            audio_channels: Some(2),
            ..info()
        };
        assert_eq!(describe(&h264).as_deref(), Some("H.264 · AAC 2.0"));
        assert_eq!(describe(&video("H264")).as_deref(), Some("H.264"));

        let ac3 = MediaTechnicalInfo {
            audio_format: Some("AC3".into()),
            audio_channels: Some(6),
            ..info()
        };
        assert_eq!(describe(&ac3).as_deref(), Some("AC3 5.1"));

        let compression = MediaTechnicalInfo {
            video_compression: Some("{34363248-0000-0010-8000-00AA00389B71}".into()),
            audio_format: Some("AAC".into()),
            audio_channels: Some(8),
            ..info()
        };
        assert_eq!(describe(&compression).as_deref(), Some("H.264 · AAC 7.1"));
        assert_eq!(
            describe(&MediaTechnicalInfo {
                video_four_cc: Some("WVC1".into()),
                audio_format: Some("{00000000-0000-0000-0000-000000000000}".into()),
                ..info()
            }),
            None
        );
        assert_eq!(
            describe(&MediaTechnicalInfo {
                video_four_cc: Some("H264".into()),
                audio_format: Some("{11111111-2222-3333-4444-555555555555}".into()),
                ..info()
            })
            .as_deref(),
            Some("H.264")
        );
    }

    #[test]
    fn describe_y_quality_cubren_los_demas_codecs() {
        for (fourcc, expected) in [
            ("HEVC", "HEVC"),
            ("H265", "HEVC"),
            ("hvc1", "HEVC"),
            ("H264", "H.264"),
            ("AVC", "H.264"),
            ("X264", "H.264"),
            ("VP9", "VP9"),
            ("AV1", "AV1"),
            ("AV01", "AV1"),
            ("MPEG2", "MPEG-2"),
            ("mp2v", "MPEG-2"),
            ("MPG2", "MPEG-2"),
            ("H.264", "H.264"),
        ] {
            // Para los FourCC con puntos, usa el campo de compresión de texto
            // (el FourCC de Shell son 4 bytes ASCII sin signos).
            let info = if fourcc.contains('.') {
                MediaTechnicalInfo {
                    video_compression: Some(fourcc.into()),
                    ..info()
                }
            } else {
                video(fourcc)
            };
            assert_eq!(
                video_codec_name(&info).as_deref(),
                Some(expected),
                "{fourcc}"
            );
        }
        assert_eq!(video_codec_name(&video("WVC1")), None);
        assert_eq!(
            video_codec_name(&MediaTechnicalInfo {
                video_compression: Some("WVC1".into()),
                ..info()
            }),
            None
        );
    }

    #[test]
    fn audio_reconoce_formatos_texto_wave_y_guids() {
        for (raw, expected) in [
            ("AAC", Some("AAC")),
            ("MP4A", Some("AAC")),
            ("MPEGLAYER3", Some("MP3")),
            ("MP3", Some("MP3")),
            ("E-AC3", Some("E-AC3")),
            ("Dolby Digital Plus", Some("E-AC3")),
            ("DDPLUS", Some("E-AC3")),
            ("EC3", Some("E-AC3")),
            ("AC3", Some("AC3")),
            ("Dolby Digital", Some("AC3")),
            ("TRUEHD", Some("TrueHD")),
            ("MLP", Some("TrueHD")),
            ("DTS", Some("DTS")),
            ("FLAC", Some("FLAC")),
            ("Opus", Some("Opus")),
            ("{A7FB87AF-2D02-42FB-A4D4-05CD93843BDD}", Some("E-AC3")),
            ("{000000FF-0000-0010-8000-00AA00389B71}", Some("AAC")),
            ("{00001600-0000-0010-8000-00AA00389B71}", Some("AAC")),
            ("{00001610-0000-0010-8000-00AA00389B71}", Some("AAC")),
            ("{00000055-0000-0010-8000-00AA00389B71}", Some("MP3")),
            ("{00002000-0000-0010-8000-00AA00389B71}", Some("AC3")),
            ("{00000092-0000-0010-8000-00AA00389B71}", Some("AC3")),
            ("{00002001-0000-0010-8000-00AA00389B71}", Some("DTS")),
            ("{0000F1AC-0000-0010-8000-00AA00389B71}", Some("FLAC")),
            ("{0000704F-0000-0010-8000-00AA00389B71}", Some("Opus")),
            ("{11111111-2222-3333-4444-555555555555}", None),
            ("{0000FFFF-0000-0010-8000-00AA00389B71}", None),
            ("", None),
        ] {
            let info = MediaTechnicalInfo {
                audio_format: Some(raw.into()),
                ..info()
            };
            assert_eq!(audio_codec_name(&info).as_deref(), expected, "{raw}");
        }
    }

    #[test]
    fn bitrate_resolucion_canales_y_etiqueta_de_calidad() {
        let full = MediaTechnicalInfo {
            width: Some(1920),
            height: Some(1080),
            total_bitrate_bits: Some(8_000_000),
            audio_channels: Some(6),
            video_four_cc: Some("HEVC".into()),
            ..info()
        };
        assert_eq!(resolution(&full).as_deref(), Some("1920x1080"));
        assert_eq!(bitrate_bytes_per_second(&full), Some(1_000_000));
        assert_eq!(audio_channel_count(&full), Some(6));
        assert_eq!(quality_label(&full).as_deref(), Some("1080p HEVC"));

        assert_eq!(
            resolution(&MediaTechnicalInfo {
                width: Some(1920),
                ..info()
            }),
            None
        );
        assert_eq!(
            resolution(&MediaTechnicalInfo {
                width: Some(0),
                height: Some(10),
                ..info()
            }),
            None
        );
        assert_eq!(
            bitrate_bytes_per_second(&MediaTechnicalInfo {
                total_bitrate_bits: Some(12),
                ..info()
            }),
            Some(1)
        );
        assert_eq!(
            bitrate_bytes_per_second(&MediaTechnicalInfo {
                total_bitrate_bits: Some(7),
                ..info()
            }),
            None
        );
        assert_eq!(
            bitrate_bytes_per_second(&MediaTechnicalInfo {
                total_bitrate_bits: Some(0),
                ..info()
            }),
            None
        );
        assert_eq!(
            audio_channel_count(&MediaTechnicalInfo {
                audio_channels: Some(0),
                ..info()
            }),
            None
        );

        assert_eq!(
            quality_label(&MediaTechnicalInfo {
                height: Some(720),
                ..info()
            })
            .as_deref(),
            Some("720p")
        );
        assert_eq!(quality_label(&video("HEVC")).as_deref(), Some("HEVC"));
        assert_eq!(quality_label(&info()), None);

        for (channels, layout) in [
            (1, Some("1.0")),
            (2, Some("2.0")),
            (6, Some("5.1")),
            (8, Some("7.1")),
            (3, None),
        ] {
            assert_eq!(channel_layout(channels), layout, "{channels}");
        }
    }

    #[test]
    fn fourcc_y_tokens_se_decodifican_como_en_winforms() {
        assert_eq!(decode_fourcc(0x34363248).as_deref(), Some("H264"));
        assert_eq!(decode_fourcc(0x43564548).as_deref(), Some("HEVC"));
        assert_eq!(decode_fourcc(0x00000000), None);
        assert_eq!(decode_fourcc(0x7F363248), None);
        assert_eq!(token(Some("H.264")), "H264");
        assert_eq!(token(Some("E-AC3")), "EAC3");
        assert_eq!(token(Some("Dolby Digital Plus")), "DOLBYDIGITALPLUS");
        assert_eq!(token(None), "");
        assert!(is_guid("{34363248-0000-0010-8000-00AA00389B71}"));
        assert!(!is_guid("{34363248-0000-0010-8000-00AA00389B7}"));
        assert!(!is_guid("H264"));
    }

    #[test]
    fn media_technical_info_se_serializa_con_nombres_pascal_case() {
        let info = MediaTechnicalInfo {
            width: Some(3840),
            height: Some(2160),
            total_bitrate_bits: Some(40_000_000),
            frame_rate_milli: Some(60000),
            video_four_cc: Some("HEVC".into()),
            video_compression: None,
            audio_format: Some("EAC3".into()),
            audio_channels: Some(6),
        };
        let json = serde_json::to_string(&info).unwrap();
        assert!(json.contains("\"Width\":3840"));
        assert!(json.contains("\"Height\":2160"));
        assert!(json.contains("\"TotalBitrateBits\":40000000"));
        assert!(json.contains("\"FrameRateMilli\":60000"));
        assert!(json.contains("\"VideoFourCc\":\"HEVC\""));
        assert!(json.contains("\"AudioFormat\":\"EAC3\""));
        assert!(json.contains("\"AudioChannels\":6"));
        let back: MediaTechnicalInfo = serde_json::from_str(&json).unwrap();
        assert_eq!(back, info);
        assert_eq!(MediaTechnicalInfo::default(), info_from_default());
    }

    fn info_from_default() -> MediaTechnicalInfo {
        MediaTechnicalInfo::default()
    }
}
