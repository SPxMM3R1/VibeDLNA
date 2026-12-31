//! XML del servidor DLNA/UPnP: descripción, SCPD, DIDL-Lite y SOAP.
//! Reproduce las plantillas y el orden de atributos del servidor WinForms.

use crate::catalog::DlnaEntry;
use crate::media::all_media_types;
use std::fmt::Write as _;

pub const CONTENT_DIRECTORY_SERVICE: &str = "urn:schemas-upnp-org:service:ContentDirectory:1";
pub const CONNECTION_MANAGER_SERVICE: &str = "urn:schemas-upnp-org:service:ConnectionManager:1";
pub const DLNA_FLAGS: &str = "DLNA.ORG_OP=01;DLNA.ORG_FLAGS=01700000000000000000000000000000";

pub fn protocol_info_for_mime(mime_type: &str) -> String {
    format!("http-get:*:{mime_type}:{DLNA_FLAGS}")
}

/// Lista `SourceProtocolInfo` en el orden de declaración de `MediaTypes.cs`,
/// sin MIME repetidos y respetando los tipos activados.
pub fn source_protocol_info(videos: bool, audio: bool, images: bool) -> String {
    let mut seen = std::collections::HashSet::new();
    let mut result = Vec::new();
    for media in all_media_types() {
        let allowed = match media.kind {
            crate::media::MediaKind::Video => videos,
            crate::media::MediaKind::Audio => audio,
            crate::media::MediaKind::Image => images,
        };
        if allowed && seen.insert(media.mime_type.to_ascii_lowercase()) {
            result.push(protocol_info_for_mime(media.mime_type));
        }
    }
    result.join(",")
}

pub fn device_description(friendly_name: &str, uuid: &str) -> String {
    let escaped_name = escape_xml_text(friendly_name);
    let escaped_uuid = escape_xml_text(uuid);
    format!(
        r#"<?xml version="1.0"?>
<root xmlns="urn:schemas-upnp-org:device-1-0">
  <specVersion>
    <major>1</major>
    <minor>0</minor>
  </specVersion>
  <device>
    <deviceType>urn:schemas-upnp-org:device:MediaServer:1</deviceType>
    <friendlyName>{escaped_name}</friendlyName>
    <manufacturer>VibeDLNA</manufacturer>
    <manufacturerURL>https://openai.com</manufacturerURL>
    <modelDescription>Servidor DLNA local para una carpeta de Windows</modelDescription>
    <modelName>VibeDLNA Server</modelName>
    <modelNumber>1.0</modelNumber>
    <serialNumber>{escaped_uuid}</serialNumber>
    <UDN>uuid:{escaped_uuid}</UDN>
    <presentationURL>/</presentationURL>
    <serviceList>
      <service>
        <serviceType>{CONTENT_DIRECTORY_SERVICE}</serviceType>
        <serviceId>urn:upnp-org:serviceId:ContentDirectory</serviceId>
        <SCPDURL>/ContentDirectory/scpd.xml</SCPDURL>
        <controlURL>/ContentDirectory/control</controlURL>
        <eventSubURL>/ContentDirectory/event</eventSubURL>
      </service>
      <service>
        <serviceType>{CONNECTION_MANAGER_SERVICE}</serviceType>
        <serviceId>urn:upnp-org:serviceId:ConnectionManager</serviceId>
        <SCPDURL>/ConnectionManager/scpd.xml</SCPDURL>
        <controlURL>/ConnectionManager/control</controlURL>
        <eventSubURL>/ConnectionManager/event</eventSubURL>
      </service>
    </serviceList>
  </device>
</root>
"#
    )
}

const CONTENT_DIRECTORY_ACTIONS: &str = r#"    <action>
      <name>GetSearchCapabilities</name>
      <argumentList>
        <argument><name>SearchCaps</name><direction>out</direction><relatedStateVariable>SearchCapabilities</relatedStateVariable></argument>
      </argumentList>
    </action>
    <action>
      <name>GetSortCapabilities</name>
      <argumentList>
        <argument><name>SortCaps</name><direction>out</direction><relatedStateVariable>SortCapabilities</relatedStateVariable></argument>
      </argumentList>
    </action>
    <action>
      <name>GetSystemUpdateID</name>
      <argumentList>
        <argument><name>Id</name><direction>out</direction><relatedStateVariable>SystemUpdateID</relatedStateVariable></argument>
      </argumentList>
    </action>
    <action>
      <name>Browse</name>
      <argumentList>
        <argument><name>ObjectID</name><direction>in</direction><relatedStateVariable>A_ARG_TYPE_ObjectID</relatedStateVariable></argument>
        <argument><name>BrowseFlag</name><direction>in</direction><relatedStateVariable>A_ARG_TYPE_BrowseFlag</relatedStateVariable></argument>
        <argument><name>Filter</name><direction>in</direction><relatedStateVariable>A_ARG_TYPE_Filter</relatedStateVariable></argument>
        <argument><name>StartingIndex</name><direction>in</direction><relatedStateVariable>A_ARG_TYPE_Index</relatedStateVariable></argument>
        <argument><name>RequestedCount</name><direction>in</direction><relatedStateVariable>A_ARG_TYPE_Count</relatedStateVariable></argument>
        <argument><name>SortCriteria</name><direction>in</direction><relatedStateVariable>A_ARG_TYPE_SortCriteria</relatedStateVariable></argument>
        <argument><name>Result</name><direction>out</direction><relatedStateVariable>A_ARG_TYPE_Result</relatedStateVariable></argument>
        <argument><name>NumberReturned</name><direction>out</direction><relatedStateVariable>A_ARG_TYPE_Count</relatedStateVariable></argument>
        <argument><name>TotalMatches</name><direction>out</direction><relatedStateVariable>A_ARG_TYPE_Count</relatedStateVariable></argument>
        <argument><name>UpdateID</name><direction>out</direction><relatedStateVariable>A_ARG_TYPE_UpdateID</relatedStateVariable></argument>
      </argumentList>
    </action>"#;

pub fn content_directory_scpd() -> String {
    format!(
        r#"<?xml version="1.0"?>
<scpd xmlns="urn:schemas-upnp-org:service-1-0">
  <specVersion><major>1</major><minor>0</minor></specVersion>
  <actionList>
{CONTENT_DIRECTORY_ACTIONS}
  </actionList>
  <serviceStateTable>
    <stateVariable sendEvents="yes"><name>SystemUpdateID</name><dataType>ui4</dataType></stateVariable>
    <stateVariable sendEvents="no"><name>SearchCapabilities</name><dataType>string</dataType></stateVariable>
    <stateVariable sendEvents="no"><name>SortCapabilities</name><dataType>string</dataType></stateVariable>
    <stateVariable sendEvents="no"><name>A_ARG_TYPE_ObjectID</name><dataType>string</dataType></stateVariable>
    <stateVariable sendEvents="no"><name>A_ARG_TYPE_Result</name><dataType>string</dataType></stateVariable>
    <stateVariable sendEvents="no"><name>A_ARG_TYPE_SearchCriteria</name><dataType>string</dataType></stateVariable>
    <stateVariable sendEvents="no"><name>A_ARG_TYPE_BrowseFlag</name><dataType>string</dataType><allowedValueList><allowedValue>BrowseMetadata</allowedValue><allowedValue>BrowseDirectChildren</allowedValue></allowedValueList></stateVariable>
    <stateVariable sendEvents="no"><name>A_ARG_TYPE_Filter</name><dataType>string</dataType></stateVariable>
    <stateVariable sendEvents="no"><name>A_ARG_TYPE_SortCriteria</name><dataType>string</dataType></stateVariable>
    <stateVariable sendEvents="no"><name>A_ARG_TYPE_Index</name><dataType>ui4</dataType></stateVariable>
    <stateVariable sendEvents="no"><name>A_ARG_TYPE_Count</name><dataType>ui4</dataType></stateVariable>
    <stateVariable sendEvents="no"><name>A_ARG_TYPE_UpdateID</name><dataType>ui4</dataType></stateVariable>
  </serviceStateTable>
</scpd>
"#
    )
}

const CONNECTION_MANAGER_ACTIONS: &str = r#"    <action>
      <name>GetProtocolInfo</name>
      <argumentList>
        <argument><name>Source</name><direction>out</direction><relatedStateVariable>SourceProtocolInfo</relatedStateVariable></argument>
        <argument><name>Sink</name><direction>out</direction><relatedStateVariable>SinkProtocolInfo</relatedStateVariable></argument>
      </argumentList>
    </action>
    <action>
      <name>GetCurrentConnectionIDs</name>
      <argumentList>
        <argument><name>ConnectionIDs</name><direction>out</direction><relatedStateVariable>CurrentConnectionIDs</relatedStateVariable></argument>
      </argumentList>
    </action>
    <action>
      <name>GetCurrentConnectionInfo</name>
      <argumentList>
        <argument><name>ConnectionID</name><direction>in</direction><relatedStateVariable>A_ARG_TYPE_ConnectionID</relatedStateVariable></argument>
        <argument><name>RcsID</name><direction>out</direction><relatedStateVariable>A_ARG_TYPE_RcsID</relatedStateVariable></argument>
        <argument><name>AVTransportID</name><direction>out</direction><relatedStateVariable>A_ARG_TYPE_AVTransportID</relatedStateVariable></argument>
        <argument><name>ProtocolInfo</name><direction>out</direction><relatedStateVariable>A_ARG_TYPE_ProtocolInfo</relatedStateVariable></argument>
        <argument><name>PeerConnectionManager</name><direction>out</direction><relatedStateVariable>A_ARG_TYPE_ConnectionManager</relatedStateVariable></argument>
        <argument><name>PeerConnectionID</name><direction>out</direction><relatedStateVariable>A_ARG_TYPE_ConnectionID</relatedStateVariable></argument>
        <argument><name>Direction</name><direction>out</direction><relatedStateVariable>A_ARG_TYPE_Direction</relatedStateVariable></argument>
        <argument><name>Status</name><direction>out</direction><relatedStateVariable>A_ARG_TYPE_ConnectionStatus</relatedStateVariable></argument>
      </argumentList>
    </action>"#;

pub fn connection_manager_scpd() -> String {
    format!(
        r#"<?xml version="1.0"?>
<scpd xmlns="urn:schemas-upnp-org:service-1-0">
  <specVersion><major>1</major><minor>0</minor></specVersion>
  <actionList>
{CONNECTION_MANAGER_ACTIONS}
  </actionList>
  <serviceStateTable>
    <stateVariable sendEvents="yes"><name>SourceProtocolInfo</name><dataType>string</dataType></stateVariable>
    <stateVariable sendEvents="yes"><name>SinkProtocolInfo</name><dataType>string</dataType></stateVariable>
    <stateVariable sendEvents="yes"><name>CurrentConnectionIDs</name><dataType>string</dataType></stateVariable>
    <stateVariable sendEvents="no"><name>A_ARG_TYPE_ConnectionStatus</name><dataType>string</dataType><allowedValueList><allowedValue>OK</allowedValue><allowedValue>ContentFormatMismatch</allowedValue><allowedValue>InsufficientBandwidth</allowedValue><allowedValue>UnreliableChannel</allowedValue><allowedValue>Unknown</allowedValue></allowedValueList></stateVariable>
    <stateVariable sendEvents="no"><name>A_ARG_TYPE_ConnectionManager</name><dataType>string</dataType></stateVariable>
    <stateVariable sendEvents="no"><name>A_ARG_TYPE_Direction</name><dataType>string</dataType><allowedValueList><allowedValue>Input</allowedValue><allowedValue>Output</allowedValue></allowedValueList></stateVariable>
    <stateVariable sendEvents="no"><name>A_ARG_TYPE_ProtocolInfo</name><dataType>string</dataType></stateVariable>
    <stateVariable sendEvents="no"><name>A_ARG_TYPE_ConnectionID</name><dataType>i4</dataType></stateVariable>
    <stateVariable sendEvents="no"><name>A_ARG_TYPE_AVTransportID</name><dataType>i4</dataType></stateVariable>
    <stateVariable sendEvents="no"><name>A_ARG_TYPE_RcsID</name><dataType>i4</dataType></stateVariable>
  </serviceStateTable>
</scpd>
"#
    )
}

/// Datos opcionales que el calentamiento/actividad pueda conocer de un medio.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DidlExtras {
    pub duration_millis: Option<u64>,
    pub resolution_width: Option<u32>,
    pub resolution_height: Option<u32>,
    pub bitrate_bytes_per_second: Option<u64>,
    pub audio_channels: Option<u32>,
    pub description: Option<String>,
    pub thumbnail_key: Option<String>,
}

/// Fuente de datos técnicos y miniaturas para `build_didl_with`. El servidor
/// básico usa `NoExtras`, que omite todo lo opcional.
pub trait DidlMetadata {
    fn extras(&self, entry: &DlnaEntry) -> DidlExtras;
}

pub struct NoExtras;

impl DidlMetadata for NoExtras {
    fn extras(&self, _entry: &DlnaEntry) -> DidlExtras {
        DidlExtras::default()
    }
}

pub fn build_didl(entries: &[DlnaEntry], base_url: &str) -> String {
    build_didl_with(entries, base_url, &NoExtras)
}

/// Construye el documento DIDL-Lite con el mismo orden de atributos que LINQ
/// to XML en WinForms (sin formato, una sola línea).
pub fn build_didl_with(
    entries: &[DlnaEntry],
    base_url: &str,
    metadata: &dyn DidlMetadata,
) -> String {
    let mut xml = String::from(
        r#"<DIDL-Lite xmlns="urn:schemas-upnp-org:metadata-1-0/DIDL-Lite/" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:upnp="urn:schemas-upnp-org:metadata-1-0/upnp/">"#,
    );
    for entry in entries {
        if entry.is_directory {
            let _ = write!(
                xml,
                r#"<container id="{}" parentID="{}" restricted="1" searchable="0" childCount="{}"><dc:title>{}</dc:title><upnp:class>{}</upnp:class>"#,
                escape_xml_attr(&entry.id),
                escape_xml_attr(&entry.parent_id),
                entry.child_count,
                escape_xml_text(&entry.title),
                escape_xml_text(&entry.upnp_class)
            );
            if let Some(description) = entry.description.as_deref().filter(|d| !d.is_empty()) {
                let _ = write!(
                    xml,
                    "<dc:description>{}</dc:description>",
                    escape_xml_text(description)
                );
            }
            xml.push_str("</container>");
        } else {
            let extras = metadata.extras(entry);
            let file_name = entry
                .full_path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            let media_url = format!(
                "{base_url}/media/{}/{}",
                escape_data_string(&entry.id),
                escape_data_string(&file_name)
            );
            let protocol_info = protocol_info_for_mime(&entry.mime_type);
            let _ = write!(
                xml,
                r#"<item id="{}" parentID="{}" restricted="1"><dc:title>{}</dc:title><upnp:class>{}</upnp:class><res protocolInfo="{}" size="{}""#,
                escape_xml_attr(&entry.id),
                escape_xml_attr(&entry.parent_id),
                escape_xml_text(&entry.title),
                escape_xml_text(&entry.upnp_class),
                escape_xml_attr(&protocol_info),
                entry.size
            );
            if let Some(duration) = extras.duration_millis {
                let _ = write!(xml, r#" duration="{}""#, format_duration_millis(duration));
            }
            if let (Some(width), Some(height)) = (extras.resolution_width, extras.resolution_height)
            {
                if width > 0 && height > 0 {
                    let _ = write!(xml, r#" resolution="{width}x{height}""#);
                }
            }
            if let Some(bitrate) = extras.bitrate_bytes_per_second.filter(|value| *value > 0) {
                let _ = write!(xml, r#" bitrate="{bitrate}""#);
            }
            if let Some(channels) = extras.audio_channels.filter(|value| *value > 0) {
                let _ = write!(xml, r#" nrAudioChannels="{channels}""#);
            }
            let _ = write!(xml, ">{}</res>", escape_xml_text(&media_url));
            if let Some(description) = extras.description.as_deref().filter(|d| !d.is_empty()) {
                let _ = write!(
                    xml,
                    "<dc:description>{}</dc:description>",
                    escape_xml_text(description)
                );
            }
            if let Some(key) = extras
                .thumbnail_key
                .as_deref()
                .filter(|key| !key.is_empty())
            {
                let _ = write!(
                    xml,
                    "<upnp:albumArtURI>{}/thumbnail/{}.jpg</upnp:albumArtURI>",
                    escape_xml_text(base_url),
                    escape_xml_text(key)
                );
            }
            xml.push_str("</item>");
        }
    }
    xml.push_str("</DIDL-Lite>");
    xml
}

/// Formato UPnP `H:MM:SS.mmm`.
pub fn format_duration_millis(total_millis: u64) -> String {
    let hours = total_millis / 3_600_000;
    let minutes = (total_millis / 60_000) % 60;
    let seconds = (total_millis / 1_000) % 60;
    let millis = total_millis % 1_000;
    format!("{hours}:{minutes:02}:{seconds:02}.{millis:03}")
}

pub fn soap_response(service_type: &str, action_name: &str, values: &[(&str, String)]) -> String {
    let mut xml = format!(
        r#"<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/"><s:Body><u:{action_name}Response xmlns:u="{service_type}">"#
    );
    for (name, value) in values {
        let _ = write!(xml, "<{name}>{}</{name}>", escape_xml_text(value));
    }
    let _ = write!(xml, "</u:{action_name}Response></s:Body></s:Envelope>");
    xml
}

pub fn soap_fault(code: u16, description: &str) -> String {
    format!(
        r#"<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/"><s:Body><s:Fault><faultcode>s:Client</faultcode><faultstring>UPnPError</faultstring><detail><UPnPError xmlns:u="urn:schemas-upnp-org:control-1-0"><errorCode>{code}</errorCode><errorDescription>{}</errorDescription></UPnPError></detail></s:Fault></s:Body></s:Envelope>"#,
        escape_xml_text(description)
    )
}

pub fn escape_xml_text(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            _ => output.push(ch),
        }
    }
    output
}

pub fn escape_xml_attr(value: &str) -> String {
    let mut output = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            '"' => output.push_str("&quot;"),
            _ => output.push(ch),
        }
    }
    output
}

/// Equivalente a `Uri.EscapeDataString`: deja solo los caracteres no
/// reservados RFC 3986 sin escapar y codifica el resto en UTF-8 con hex
/// mayúscula.
pub fn escape_data_string(value: &str) -> String {
    const HEX: &[u8; 16] = b"0123456789ABCDEF";
    let mut output = String::with_capacity(value.len());
    for byte in value.as_bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            output.push(*byte as char);
        } else {
            output.push('%');
            output.push(HEX[(byte >> 4) as usize] as char);
            output.push(HEX[(byte & 0x0F) as usize] as char);
        }
    }
    output
}

/// Cabecera `Content-Disposition` de WinForms: nombre ASCII legible y nombre
/// UTF-8 codificado.
pub fn content_disposition(file_name: &str) -> String {
    let ascii_name: String = file_name
        .chars()
        .map(|ch| {
            if (' '..='~').contains(&ch) && ch != '"' && ch != '\\' {
                ch
            } else {
                '_'
            }
        })
        .collect();
    format!(
        "inline; filename=\"{ascii_name}\"; filename*=UTF-8''{}",
        escape_data_string(file_name)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn descripcion_escapa_el_nombre_y_mantiene_el_tipo() {
        let xml = device_description("TV & Sala <1>", "0f8fad5b-d9cb-469f-a165-70867728950e");
        assert!(xml.contains("TV &amp; Sala &lt;1&gt;"));
        assert!(xml.contains("urn:schemas-upnp-org:device:MediaServer:1"));
        assert!(xml.contains("<UDN>uuid:0f8fad5b-d9cb-469f-a165-70867728950e</UDN>"));
    }

    #[test]
    fn content_disposition_coincide_con_winforms() {
        assert_eq!(
            content_disposition("video loco ñ.mp4"),
            "inline; filename=\"video loco _.mp4\"; filename*=UTF-8''video%20loco%20%C3%B1.mp4"
        );
    }

    #[test]
    fn duracion_usa_formato_upnp() {
        assert_eq!(format_duration_millis(0), "0:00:00.000");
        assert_eq!(format_duration_millis(3_723_004), "1:02:03.004");
        assert_eq!(format_duration_millis(36_000_000), "10:00:00.000");
    }

    #[test]
    fn protocol_info_respeta_tipos_y_orden() {
        let all = source_protocol_info(true, true, true);
        assert!(all.starts_with("http-get:*:video/3gpp:DLNA.ORG_OP=01;DLNA.ORG_FLAGS=0170"));
        assert!(all.contains("http-get:*:video/x-matroska:"));
        assert!(all.contains("http-get:*:audio/flac:"));
        assert!(all.contains("http-get:*:image/webp:"));
        assert_eq!(
            all.split(',').count(),
            23,
            "debe deduplicar MIME (video/mp4, audio/mp4, image/jpeg...)"
        );
        let only_audio = source_protocol_info(false, true, false);
        assert!(only_audio.contains("audio/mpeg"));
        assert!(!only_audio.contains("video/mp4"));
        assert!(!only_audio.contains("image/jpeg"));
    }

    #[test]
    fn soap_escapa_valores_y_usa_los_namespaces() {
        let response = soap_response(
            CONTENT_DIRECTORY_SERVICE,
            "Browse",
            &[
                ("Result", "<DIDL-Lite>&\"'".to_string()),
                ("NumberReturned", "2".to_string()),
            ],
        );
        assert!(response.starts_with(r#"<s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/"><s:Body><u:BrowseResponse xmlns:u="urn:schemas-upnp-org:service:ContentDirectory:1">"#));
        assert!(response.contains("<Result>&lt;DIDL-Lite&gt;&amp;\"'</Result>"));
        assert!(response.contains("<NumberReturned>2</NumberReturned>"));
        assert!(response.ends_with("</u:BrowseResponse></s:Body></s:Envelope>"));
        let fault = soap_fault(401, "Invalid Action");
        assert!(fault.contains("<errorCode>401</errorCode>"));
        assert!(fault.contains("<errorDescription>Invalid Action</errorDescription>"));
    }
}
