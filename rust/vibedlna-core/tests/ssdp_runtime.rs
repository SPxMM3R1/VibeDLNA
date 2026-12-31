//! Prueba de humo del socket SSDP real (multicast/UDP 1900). Está ignorada por
//! defecto porque abre el puerto SSDP y anuncia en la red local; se ejecuta a
//! mano con `cargo test -p vibedlna-core --test ssdp_runtime -- --ignored --nocapture`.

use std::net::{Ipv4Addr, SocketAddr, UdpSocket};
use std::time::{Duration, Instant};
use vibedlna_core::ssdp::{MULTICAST_ADDRESS, MULTICAST_PORT, SsdpServer, local_ipv4};

const UUID: &str = "0f8fad5b-d9cb-469f-a165-70867728950e";

#[test]
#[ignore = "abre el puerto UDP 1900 y anuncia en la red local; ejecutar con --ignored"]
fn ssdp_responde_msearch_y_se_detiene() {
    let local_ip = local_ipv4();
    if local_ip == Ipv4Addr::LOCALHOST {
        eprintln!("omitido: no hay una IPv4 de red local; no se prueba multicast en loopback");
        return;
    }
    let location = format!("http://{local_ip}:8210/description.xml");
    let mut server = SsdpServer::start(UUID, local_ip, &location, None).expect("abrir SSDP");

    let client = UdpSocket::bind("0.0.0.0:0").expect("socket cliente");
    client
        .set_read_timeout(Some(Duration::from_millis(300)))
        .unwrap();
    let _ = client.set_multicast_loop_v4(true);
    let _ = client.set_multicast_ttl_v4(1);
    let msearch = "M-SEARCH * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\nMAN: \"ssdp:discover\"\r\nMX: 1\r\nST: ssdp:all\r\n\r\n";
    // Se envía multicast, como hace un control point real en la red local.
    std::thread::sleep(Duration::from_millis(200));
    client
        .send_to(
            msearch.as_bytes(),
            SocketAddr::from((MULTICAST_ADDRESS, MULTICAST_PORT)),
        )
        .expect("enviar M-SEARCH");

    let deadline = Instant::now() + Duration::from_secs(2);
    let mut responses: Vec<String> = Vec::new();
    let mut buffer = [0u8; 4096];
    while Instant::now() < deadline && responses.len() < 5 {
        match client.recv_from(&mut buffer) {
            Ok((length, _)) => {
                responses.push(String::from_utf8_lossy(&buffer[..length]).into_owned());
            }
            Err(_) => {}
        }
    }
    assert_eq!(
        responses.len(),
        5,
        "ssdp:all debe producir cinco respuestas"
    );
    for response in &responses {
        assert!(response.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(response.contains("CACHE-CONTROL: max-age=1800\r\n"));
        assert!(response.contains(&format!("LOCATION: {location}\r\n")));
        assert!(response.contains("SERVER: Windows/10.0 UPnP/1.0 VibeDLNA/1.0\r\n"));
        assert!(response.contains("BOOTID.UPNP.ORG: 1\r\n"));
        assert!(response.contains("CONFIGID.UPNP.ORG: 1\r\n"));
        assert!(response.contains("EXT:\r\n"));
    }
    let st_values: Vec<String> = responses
        .iter()
        .filter_map(|response| {
            response
                .lines()
                .find(|line| line.starts_with("ST: "))
                .map(|line| line[4..].trim().to_string())
        })
        .collect();
    for expected in [
        "upnp:rootdevice",
        "urn:schemas-upnp-org:device:MediaServer:1",
        "urn:schemas-upnp-org:service:ContentDirectory:1",
        "urn:schemas-upnp-org:service:ConnectionManager:1",
    ] {
        assert!(
            st_values.iter().any(|value| value == expected),
            "falta ST {expected}"
        );
    }
    assert!(
        st_values
            .iter()
            .any(|value| value == &format!("uuid:{UUID}"))
    );

    server.stop();
    drop(server);
    // Vaciar respuestas pendientes (puede haber ecos de la propia búsqueda o de
    // otros equipos de la red) y comprobar que nuestro servidor ya no contesta.
    while client.recv_from(&mut buffer).is_ok() {}
    let _ = client.send_to(
        msearch.as_bytes(),
        SocketAddr::from((MULTICAST_ADDRESS, MULTICAST_PORT)),
    );
    std::thread::sleep(Duration::from_millis(600));
    let mut leftovers = Vec::new();
    while let Ok((length, _)) = client.recv_from(&mut buffer) {
        leftovers.push(String::from_utf8_lossy(&buffer[..length]).into_owned());
    }
    assert!(
        !leftovers
            .iter()
            .any(|response| response.contains(&location)),
        "el servidor detenido no debería responder"
    );
}
