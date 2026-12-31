//! SSDP (UPnP discovery) IPv4 con multicast, portado del servidor WinForms:
//! NOTIFY alive cada 60 s, byebye al detener y respuestas M-SEARCH.

use socket2::{Domain, Protocol, Socket, Type};
use std::io;
use std::net::{Ipv4Addr, SocketAddr, SocketAddrV4, UdpSocket};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

pub const MULTICAST_ADDRESS: Ipv4Addr = Ipv4Addr::new(239, 255, 255, 250);
pub const MULTICAST_PORT: u16 = 1900;
pub const MAX_AGE_SECONDS: u32 = 1800;
/// En Windows 10 y 11, `Environment.OSVersion` informa 10.0.
pub const SSDP_SERVER_HEADER: &str = "Windows/10.0 UPnP/1.0 VibeDLNA/1.0";
const NOTIFY_INTERVAL: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotificationTarget {
    pub target: String,
    pub usn: String,
}

pub fn notification_targets(uuid: &str) -> Vec<NotificationTarget> {
    let udn = format!("uuid:{uuid}");
    vec![
        NotificationTarget {
            target: "upnp:rootdevice".to_string(),
            usn: format!("{udn}::upnp:rootdevice"),
        },
        NotificationTarget {
            target: udn.clone(),
            usn: udn.clone(),
        },
        NotificationTarget {
            target: "urn:schemas-upnp-org:device:MediaServer:1".to_string(),
            usn: format!("{udn}::urn:schemas-upnp-org:device:MediaServer:1"),
        },
        NotificationTarget {
            target: "urn:schemas-upnp-org:service:ContentDirectory:1".to_string(),
            usn: format!("{udn}::urn:schemas-upnp-org:service:ContentDirectory:1"),
        },
        NotificationTarget {
            target: "urn:schemas-upnp-org:service:ConnectionManager:1".to_string(),
            usn: format!("{udn}::urn:schemas-upnp-org:service:ConnectionManager:1"),
        },
    ]
}

/// Construye los cinco NOTIFY (alive o byebye) con las cabeceras exactas del
/// servidor WinForms. No incluye `DATE`.
pub fn build_notify_messages(
    uuid: &str,
    location: &str,
    notification_subtype: &str,
) -> Vec<String> {
    notification_targets(uuid)
        .into_iter()
        .map(|entry| {
            format!(
                "NOTIFY * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\nCACHE-CONTROL: max-age={MAX_AGE_SECONDS}\r\nLOCATION: {location}\r\nNT: {}\r\nNTS: {notification_subtype}\r\nSERVER: {SSDP_SERVER_HEADER}\r\nUSN: {}\r\nBOOTID.UPNP.ORG: 1\r\nCONFIGID.UPNP.ORG: 1\r\n\r\n",
                entry.target, entry.usn
            )
        })
        .collect()
}

/// Indica si un datagrama es un M-SEARCH de descubrimiento.
pub fn is_msearch_discover(request: &str) -> bool {
    request
        .get(..8)
        .is_some_and(|prefix| prefix.eq_ignore_ascii_case("M-SEARCH"))
        && request.to_ascii_lowercase().contains("ssdp:discover")
}

/// Extrae una cabecera SSDP (la primera que coincida, sin distinguir
/// mayúsculas). Acepta CRLF o LF.
pub fn extract_header(request: &str, header_name: &str) -> Option<String> {
    for line in request.split(['\r', '\n']).filter(|line| !line.is_empty()) {
        let Some(separator) = line.find(':') else {
            continue;
        };
        if separator == 0 {
            continue;
        }
        if line[..separator].trim().eq_ignore_ascii_case(header_name) {
            return Some(line[separator + 1..].trim().to_string());
        }
    }
    None
}

/// Respuestas para un M-SEARCH. `date` es la fecha RFC 1123 que se pondrá en
/// `DATE`; en producción se usa la hora UTC actual.
pub fn build_search_responses(
    uuid: &str,
    location: &str,
    search_target: &str,
    date: &str,
) -> Vec<String> {
    let targets = notification_targets(uuid);
    let selected: Vec<NotificationTarget> = if search_target.eq_ignore_ascii_case("ssdp:all") {
        targets
    } else {
        targets
            .into_iter()
            .filter(|entry| entry.target.eq_ignore_ascii_case(search_target))
            .collect()
    };
    selected
        .into_iter()
        .map(|entry| {
            format!(
                "HTTP/1.1 200 OK\r\nCACHE-CONTROL: max-age={MAX_AGE_SECONDS}\r\nDATE: {date}\r\nEXT:\r\nLOCATION: {location}\r\nSERVER: {SSDP_SERVER_HEADER}\r\nST: {}\r\nUSN: {}\r\nBOOTID.UPNP.ORG: 1\r\nCONFIGID.UPNP.ORG: 1\r\n\r\n",
                entry.target, entry.usn
            )
        })
        .collect()
}

/// Elige la IPv4 local como `NetworkHelper.GetLocalIPv4Address`: ruta por
/// defecto si existe; si no, 127.0.0.1.
pub fn local_ipv4() -> Ipv4Addr {
    let socket = match UdpSocket::bind("0.0.0.0:0") {
        Ok(socket) => socket,
        Err(_) => return Ipv4Addr::LOCALHOST,
    };
    if socket.connect("8.8.8.8:80").is_err() {
        return Ipv4Addr::LOCALHOST;
    }
    match socket.local_addr() {
        Ok(SocketAddr::V4(address))
            if !address.ip().is_loopback() && !address.ip().is_link_local() =>
        {
            *address.ip()
        }
        _ => Ipv4Addr::LOCALHOST,
    }
}

/// Servidor SSDP en ejecución. Mantiene el socket UDP ligado a 0.0.0.0:1900 y
/// los hilos de recepción y de anuncio periódico.
pub struct SsdpServer {
    uuid: String,
    location: String,
    socket: UdpSocket,
    stop: Arc<AtomicBool>,
    threads: Vec<JoinHandle<()>>,
}

impl SsdpServer {
    pub fn start(
        uuid: &str,
        local_ip: Ipv4Addr,
        location: &str,
        on_message: Option<Arc<dyn Fn(String) + Send + Sync>>,
    ) -> io::Result<Self> {
        let socket = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
        socket.set_reuse_address(true)?;
        socket.set_broadcast(true)?;
        socket.bind(&SocketAddrV4::new(Ipv4Addr::UNSPECIFIED, MULTICAST_PORT).into())?;
        socket.set_multicast_if_v4(&local_ip)?;
        socket.join_multicast_v4(&MULTICAST_ADDRESS, &local_ip)?;
        socket.set_multicast_ttl_v4(4)?;
        let socket: UdpSocket = socket.into();
        let _ = socket.set_read_timeout(Some(Duration::from_millis(350)));

        let stop = Arc::new(AtomicBool::new(false));
        let mut server = Self {
            uuid: uuid.to_string(),
            location: location.to_string(),
            socket,
            stop,
            threads: Vec::new(),
        };

        // Primer alive antes de devolver el control, como StartAsync de WinForms.
        server.send_notify("ssdp:alive")?;
        if let Some(callback) = on_message.clone() {
            callback("Anuncio DLNA enviado en la red local.".to_string());
        }

        let receive_socket = server.socket.try_clone()?;
        let receive_uuid = server.uuid.clone();
        let receive_location = server.location.clone();
        let receive_stop = Arc::clone(&server.stop);
        server.threads.push(thread::spawn(move || {
            receive_loop(
                &receive_socket,
                &receive_uuid,
                &receive_location,
                &receive_stop,
            );
        }));

        let notify_socket = server.socket.try_clone()?;
        let notify_uuid = server.uuid.clone();
        let notify_location = server.location.clone();
        let notify_stop = Arc::clone(&server.stop);
        let notify_callback = on_message.clone();
        server.threads.push(thread::spawn(move || {
            notify_loop(
                &notify_socket,
                &notify_uuid,
                &notify_location,
                &notify_stop,
                notify_callback,
            );
        }));
        Ok(server)
    }

    fn send_notify(&self, subtype: &str) -> io::Result<()> {
        let destination = SocketAddr::from((MULTICAST_ADDRESS, MULTICAST_PORT));
        for message in build_notify_messages(&self.uuid, &self.location, subtype) {
            self.socket.send_to(message.as_bytes(), destination)?;
        }
        Ok(())
    }

    /// Anuncia `byebye`, detiene los hilos y libera el socket.
    pub fn stop(&mut self) {
        let _ = self.send_notify("ssdp:byebye");
        self.stop.store(true, Ordering::SeqCst);
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

impl Drop for SsdpServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        for thread in self.threads.drain(..) {
            let _ = thread.join();
        }
    }
}

fn receive_loop(socket: &UdpSocket, uuid: &str, location: &str, stop: &AtomicBool) {
    let mut buffer = [0u8; 8192];
    while !stop.load(Ordering::SeqCst) {
        let (length, remote) = match socket.recv_from(&mut buffer) {
            Ok(result) => result,
            Err(error)
                if matches!(
                    error.kind(),
                    io::ErrorKind::WouldBlock
                        | io::ErrorKind::TimedOut
                        | io::ErrorKind::Interrupted
                ) =>
            {
                continue;
            }
            Err(_) => {
                if stop.load(Ordering::SeqCst) {
                    break;
                }
                continue;
            }
        };
        let request = String::from_utf8_lossy(&buffer[..length]);
        if !is_msearch_discover(&request) {
            continue;
        }
        let search_target = extract_header(&request, "ST").unwrap_or_default();
        if search_target.trim().is_empty() {
            continue;
        }
        let date = httpdate::fmt_http_date(std::time::SystemTime::now());
        for response in build_search_responses(uuid, location, &search_target, &date) {
            let _ = socket.send_to(response.as_bytes(), remote);
        }
    }
}

fn notify_loop(
    socket: &UdpSocket,
    uuid: &str,
    location: &str,
    stop: &AtomicBool,
    on_message: Option<Arc<dyn Fn(String) + Send + Sync>>,
) {
    let destination = SocketAddr::from((MULTICAST_ADDRESS, MULTICAST_PORT));
    let mut last_alive = Instant::now();
    while !stop.load(Ordering::SeqCst) {
        thread::sleep(Duration::from_millis(250));
        if stop.load(Ordering::SeqCst) {
            break;
        }
        if last_alive.elapsed() >= NOTIFY_INTERVAL {
            for message in build_notify_messages(uuid, location, "ssdp:alive") {
                let _ = socket.send_to(message.as_bytes(), destination);
            }
            if let Some(callback) = &on_message {
                callback("Anuncio DLNA enviado en la red local.".to_string());
            }
            last_alive = Instant::now();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UUID: &str = "0f8fad5b-d9cb-469f-a165-70867728950e";
    const LOCATION: &str = "http://192.168.1.10:8210/description.xml";

    #[test]
    fn objetivos_y_usn_en_el_orden_del_contrato() {
        let targets = notification_targets(UUID);
        let pairs: Vec<(&str, String)> = targets
            .iter()
            .map(|entry| (entry.target.as_str(), entry.usn.clone()))
            .collect();
        assert_eq!(
            pairs,
            vec![
                ("upnp:rootdevice", format!("uuid:{UUID}::upnp:rootdevice")),
                (
                    "uuid:0f8fad5b-d9cb-469f-a165-70867728950e",
                    format!("uuid:{UUID}")
                ),
                (
                    "urn:schemas-upnp-org:device:MediaServer:1",
                    format!("uuid:{UUID}::urn:schemas-upnp-org:device:MediaServer:1")
                ),
                (
                    "urn:schemas-upnp-org:service:ContentDirectory:1",
                    format!("uuid:{UUID}::urn:schemas-upnp-org:service:ContentDirectory:1")
                ),
                (
                    "urn:schemas-upnp-org:service:ConnectionManager:1",
                    format!("uuid:{UUID}::urn:schemas-upnp-org:service:ConnectionManager:1")
                ),
            ]
        );
    }

    #[test]
    fn notify_alive_y_byebye_comparten_cabeceras() {
        let alive = build_notify_messages(UUID, LOCATION, "ssdp:alive");
        let byebye = build_notify_messages(UUID, LOCATION, "ssdp:byebye");
        assert_eq!(alive.len(), 5);
        assert_eq!(byebye.len(), 5);
        assert!(alive[0].starts_with(
            "NOTIFY * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\nCACHE-CONTROL: max-age=1800\r\n"
        ));
        assert!(alive[0].contains("NTS: ssdp:alive\r\n"));
        assert!(byebye[0].contains("NTS: ssdp:byebye\r\n"));
        assert!(!alive[0].contains("DATE:"));
        assert_eq!(alive[0].replace("ssdp:alive", "ssdp:byebye"), byebye[0]);
        assert!(alive[0].ends_with("CONFIGID.UPNP.ORG: 1\r\n\r\n"));
        assert!(alive[0].contains("SERVER: Windows/10.0 UPnP/1.0 VibeDLNA/1.0\r\n"));
    }

    #[test]
    fn msearch_ssdp_all_devuelve_cinco_y_especifico_una() {
        let date = "Mon, 30 Nov 2026 12:00:00 GMT";
        let all = build_search_responses(UUID, LOCATION, "ssdp:all", date);
        assert_eq!(all.len(), 5);
        assert!(all[0].starts_with("HTTP/1.1 200 OK\r\nCACHE-CONTROL: max-age=1800\r\nDATE: Mon, 30 Nov 2026 12:00:00 GMT\r\nEXT:\r\n"));
        assert!(all[0].contains("ST: upnp:rootdevice\r\n"));
        let one = build_search_responses(
            UUID,
            LOCATION,
            "urn:schemas-upnp-org:device:MediaServer:1",
            date,
        );
        assert_eq!(one.len(), 1);
        assert!(one[0].contains("ST: urn:schemas-upnp-org:device:MediaServer:1\r\n"));
        assert!(one[0].contains(&format!(
            "USN: uuid:{UUID}::urn:schemas-upnp-org:device:MediaServer:1\r\n"
        )));
        let case_insensitive = build_search_responses(UUID, LOCATION, "SSDP:ALL", date);
        assert_eq!(case_insensitive.len(), 5);
        assert!(build_search_responses(UUID, LOCATION, "urn:otro", date).is_empty());
    }

    #[test]
    fn detecta_msearch_y_extrae_st() {
        let packet = "M-SEARCH * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\nMAN: \"ssdp:discover\"\r\nMX: 3\r\nST: ssdp:all\r\n\r\n";
        assert!(is_msearch_discover(packet));
        assert_eq!(extract_header(packet, "st").as_deref(), Some("ssdp:all"));
        assert_eq!(extract_header(packet, "MX").as_deref(), Some("3"));
        assert!(!is_msearch_discover(
            "NOTIFY * HTTP/1.1\r\nST: ssdp:all\r\n"
        ));
        assert!(!is_msearch_discover(
            "M-SEARCH * HTTP/1.1\r\nST: ssdp:all\r\n"
        ));
        let lf = "m-search * http/1.1\nman: \"ssdp:discover\"\nst:  SSDP:All  \n\n";
        assert!(is_msearch_discover(lf));
        assert_eq!(extract_header(lf, "ST").as_deref(), Some("SSDP:All"));
        assert!(extract_header("M-SEARCH * HTTP/1.1\r\nST:\r\n", "ST").is_some());
        assert_eq!(extract_header("", "ST"), None);
    }
}
