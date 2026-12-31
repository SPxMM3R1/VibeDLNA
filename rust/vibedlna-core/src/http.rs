//! Lectura y escritura HTTP mínima para el servidor DLNA, con los mismos
//! límites y la misma interpretación de `Range` que el servidor WinForms.

use std::collections::HashMap;
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::time::{Duration, SystemTime};

pub const MAXIMUM_HEADER_BYTES: usize = 64 * 1024;
pub const MAXIMUM_BODY_BYTES: usize = 1024 * 1024;
pub const SERVER_HEADER: &str = "Windows UPnP/1.0 VibeDLNA/1.0";

#[derive(Debug, Clone)]
pub struct HttpRequest {
    pub method: String,
    pub target: String,
    pub version: String,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
    pub remote_address: String,
}

impl HttpRequest {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    pub fn body_text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }

    /// Ruta URI sin query ni fragmento, conservando el escapado original.
    pub fn path(&self) -> String {
        request_path(&self.target)
    }
}

/// Lee una petición HTTP/1.1 de un socket. Devuelve `None` si el cliente cerró
/// antes de enviar una línea de petición válida.
pub fn read_request(stream: &mut TcpStream) -> io::Result<Option<HttpRequest>> {
    let _ = stream.set_read_timeout(Some(Duration::from_millis(15_000)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(30_000)));

    let mut raw = Vec::with_capacity(8192);
    let mut buffer = [0u8; 8192];
    let mut header_end: Option<usize> = None;
    while header_end.is_none() {
        let read = stream.read(&mut buffer)?;
        if read == 0 {
            return Ok(None);
        }
        raw.extend_from_slice(&buffer[..read]);
        header_end = find_header_end(&raw);
        if raw.len() > MAXIMUM_HEADER_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "HTTP headers too large.",
            ));
        }
    }
    let header_end = header_end.expect("header end found");

    let header_text = String::from_utf8_lossy(&raw[..header_end]);
    let lines: Vec<&str> = header_text.split("\r\n").collect();
    if lines.is_empty() {
        return Ok(None);
    }
    let request_line_parts: Vec<&str> = lines[0]
        .split_whitespace()
        .filter(|part| !part.is_empty())
        .collect();
    if request_line_parts.len() < 3 {
        return Ok(None);
    }

    let mut headers = HashMap::new();
    for line in lines.iter().skip(1) {
        if let Some(separator) = line.find(':') {
            if separator == 0 {
                continue;
            }
            let name = line[..separator].trim().to_string();
            let value = line[separator + 1..].trim().to_string();
            headers.insert(name, value);
        }
    }

    let content_length = match headers
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case("Content-Length"))
        .map(|(_, value)| value.as_str())
    {
        Some(value) => match value.trim().parse::<i64>() {
            Ok(length) if (0..=MAXIMUM_BODY_BYTES as i64).contains(&length) => length as usize,
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "HTTP body too large or invalid.",
                ));
            }
        },
        None => 0,
    };

    let body_start = header_end + 4;
    let mut body = vec![0u8; content_length];
    let already_read = content_length.min(raw.len().saturating_sub(body_start));
    if already_read > 0 {
        body[..already_read].copy_from_slice(&raw[body_start..body_start + already_read]);
    }
    let mut filled = already_read;
    while filled < content_length {
        let read = stream.read(&mut body[filled..])?;
        if read == 0 {
            break;
        }
        filled += read;
    }

    Ok(Some(HttpRequest {
        method: request_line_parts[0].to_string(),
        target: request_line_parts[1].to_string(),
        version: request_line_parts[2].to_string(),
        headers,
        body,
        remote_address: String::new(),
    }))
}

fn find_header_end(buffer: &[u8]) -> Option<usize> {
    buffer.windows(4).position(|window| window == b"\r\n\r\n")
}

pub fn request_path(target: &str) -> String {
    let without_scheme = if let Some(rest) = target
        .strip_prefix("http://")
        .or_else(|| target.strip_prefix("https://"))
    {
        match rest.find('/') {
            Some(index) => &rest[index..],
            None => "/",
        }
    } else {
        target
    };
    let path = without_scheme
        .split(['?', '#'])
        .next()
        .unwrap_or(without_scheme);
    if path.is_empty() {
        "/".to_string()
    } else {
        path.to_string()
    }
}

pub fn write_header(
    stream: &mut impl Write,
    status: u16,
    reason: &str,
    content_type: &str,
    content_length: u64,
    extra_headers: &[(&str, &str)],
) -> io::Result<()> {
    let mut output = String::with_capacity(256);
    output.push_str(&format!("HTTP/1.1 {status} {reason}\r\n"));
    output.push_str(&format!(
        "Date: {}\r\n",
        httpdate::fmt_http_date(SystemTime::now())
    ));
    output.push_str(&format!("Server: {SERVER_HEADER}\r\n"));
    output.push_str("Connection: close\r\n");
    output.push_str(&format!("Content-Type: {content_type}\r\n"));
    output.push_str(&format!("Content-Length: {content_length}\r\n"));
    for (key, value) in extra_headers {
        output.push_str(key);
        output.push(':');
        if !value.is_empty() {
            output.push(' ');
            output.push_str(value);
        }
        output.push_str("\r\n");
    }
    output.push_str("\r\n");
    stream.write_all(output.as_bytes())
}

#[allow(clippy::too_many_arguments)]
pub fn write_response(
    stream: &mut impl Write,
    request_method: &str,
    status: u16,
    reason: &str,
    content_type: &str,
    body: &[u8],
    extra_headers: &[(&str, &str)],
) -> io::Result<()> {
    write_header(
        stream,
        status,
        reason,
        content_type,
        body.len() as u64,
        extra_headers,
    )?;
    if !request_method.eq_ignore_ascii_case("HEAD") && !body.is_empty() {
        stream.write_all(body)?;
    }
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RangeRequestKind {
    None,
    Partial,
    Unsatisfiable,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParsedRange {
    pub kind: RangeRequestKind,
    pub start: i64,
    pub end: i64,
}

/// Interpreta una cabecera `Range` de un solo tramo con la misma lógica que
/// `DlnaServer.ParseRange` de WinForms.
pub fn parse_range(range_header: &str, file_length: i64) -> ParsedRange {
    let mut result = ParsedRange {
        kind: RangeRequestKind::None,
        start: 0,
        end: file_length - 1,
    };
    if !range_header
        .get(..6)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("bytes="))
    {
        return result;
    }
    let range = range_header[6..]
        .split(',')
        .next()
        .unwrap_or_default()
        .trim();
    let Some((first_part, last_part)) = range.split_once('-') else {
        return result;
    };

    if first_part.trim().is_empty() {
        let Ok(suffix_length) = last_part.trim().parse::<i64>() else {
            return result;
        };
        if suffix_length <= 0 {
            return result;
        }
        if file_length <= 0 {
            result.kind = RangeRequestKind::Unsatisfiable;
            return result;
        }
        result.start = 0.max(file_length - suffix_length);
        result.end = file_length - 1;
        result.kind = RangeRequestKind::Partial;
        return result;
    }

    let Ok(first) = first_part.trim().parse::<i64>() else {
        return result;
    };
    if first < 0 {
        return result;
    }
    if first >= file_length {
        result.start = first;
        result.kind = RangeRequestKind::Unsatisfiable;
        return result;
    }
    let mut last = file_length - 1;
    if !last_part.trim().is_empty() {
        let Ok(parsed_end) = last_part.trim().parse::<i64>() else {
            // .NET ignora un final no numérico y sirve hasta el final.
            result.start = first;
            result.end = last;
            result.kind = RangeRequestKind::Partial;
            return result;
        };
        if parsed_end < first {
            return result;
        }
        last = parsed_end.min(file_length - 1);
    }
    result.start = first;
    result.end = last;
    result.kind = RangeRequestKind::Partial;
    result
}

pub fn unescape_data_string(value: &str) -> String {
    percent_encoding::percent_decode_str(value)
        .decode_utf8_lossy()
        .into_owned()
}

/// Cabecera `Last-Modified`/`Date` en formato HTTP (RFC 1123 GMT).
pub fn format_http_date(time: SystemTime) -> String {
    httpdate::fmt_http_date(time)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parsed(range: &str, file_length: i64) -> ParsedRange {
        parse_range(range, file_length)
    }

    #[test]
    fn rangos_parciales_y_sufijos() {
        assert_eq!(
            parsed("bytes=0-99", 1000),
            ParsedRange {
                kind: RangeRequestKind::Partial,
                start: 0,
                end: 99
            }
        );
        assert_eq!(
            parsed("bytes=500-", 1000),
            ParsedRange {
                kind: RangeRequestKind::Partial,
                start: 500,
                end: 999
            }
        );
        assert_eq!(
            parsed("bytes=-200", 1000),
            ParsedRange {
                kind: RangeRequestKind::Partial,
                start: 800,
                end: 999
            }
        );
        assert_eq!(
            parsed("bytes=-5000", 1000),
            ParsedRange {
                kind: RangeRequestKind::Partial,
                start: 0,
                end: 999
            }
        );
        assert_eq!(
            parsed("bytes=0-99999", 1000),
            ParsedRange {
                kind: RangeRequestKind::Partial,
                start: 0,
                end: 999
            }
        );
        // Varios tramos: solo se atiende el primero.
        assert_eq!(
            parsed("bytes=10-19, 30-39", 1000),
            ParsedRange {
                kind: RangeRequestKind::Partial,
                start: 10,
                end: 19
            }
        );
    }

    #[test]
    fn rangos_invalidos_se_ignoran_o_son_insatisfactorios() {
        for header in [
            "items=0-10",
            "bytes=abc-def",
            "bytes=10-5",
            "bytes=-0",
            "bytes=-",
            "bytes=--",
            "bytes=  -abc",
        ] {
            assert_eq!(
                parsed(header, 1000).kind,
                RangeRequestKind::None,
                "{header}"
            );
        }
        for header in ["bytes=1000-", "bytes=5000-6000"] {
            assert_eq!(
                parsed(header, 1000).kind,
                RangeRequestKind::Unsatisfiable,
                "{header}"
            );
        }
        assert_eq!(parsed("bytes=-10", 0).kind, RangeRequestKind::Unsatisfiable);
        // Un final no numérico se trata como abierto hasta el final.
        assert_eq!(
            parsed("bytes=10-final", 1000),
            ParsedRange {
                kind: RangeRequestKind::Partial,
                start: 10,
                end: 999
            }
        );
    }

    #[test]
    fn extrae_rutas_de_targets_absolutos_y_relativos() {
        assert_eq!(request_path("/description.xml"), "/description.xml");
        assert_eq!(request_path("/media/x?y=1"), "/media/x");
        assert_eq!(
            request_path("http://192.168.1.10:8210/ContentDirectory/control"),
            "/ContentDirectory/control"
        );
        assert_eq!(request_path("http://host"), "/");
        assert_eq!(request_path(""), "/");
    }
}
