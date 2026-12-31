//! Pruebas HTTP de integración del servidor DLNA: descripción, SCPD,
//! ContentDirectory, ConnectionManager, medios con Range, fallback de puerto y
//! rescan. No abren ventanas ni tocan la red más allá de 127.0.0.1; SSDP se
//! desactiva en estas pruebas (sus mensajes se prueban en `ssdp.rs`).

use chrono::{TimeZone, Utc};
use std::fs;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicI64, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};
use vibedlna_core::catalog::ROOT_OBJECT_ID;
use vibedlna_core::dlna_server::{DlnaConfig, DlnaServer};
use vibedlna_core::dlna_xml::escape_data_string;
use vibedlna_core::library::{ShareOptions, encode_entry_id};
use vibedlna_core::media_description::{
    EmptyMediaProbe, MediaProbe, MediaProbeOutcome, MediaTechnicalInfo,
};
use vibedlna_core::thumbnail::{ThumbnailCache, ThumbnailProvider};
use vibedlna_core::viewing::Clock;

const CONTENT_DIRECTORY: &str = "urn:schemas-upnp-org:service:ContentDirectory:1";
const CONNECTION_MANAGER: &str = "urn:schemas-upnp-org:service:ConnectionManager:1";
const UUID: &str = "0f8fad5b-d9cb-469f-a165-70867728950e";

struct HttpResponse {
    status: u16,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl HttpResponse {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(name))
            .map(|(_, value)| value.as_str())
    }

    fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
}

fn request(
    port: u16,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: &[u8],
) -> HttpResponse {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).expect("conectar al servidor");
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    let mut head = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\nContent-Length: {}\r\n",
        body.len()
    );
    for (name, value) in headers {
        head.push_str(&format!("{name}: {value}\r\n"));
    }
    head.push_str("\r\n");
    stream.write_all(head.as_bytes()).unwrap();
    stream.write_all(body).unwrap();
    let mut raw = Vec::new();
    stream.read_to_end(&mut raw).unwrap();

    let split = raw
        .windows(4)
        .position(|window| window == b"\r\n\r\n")
        .expect("cabeceras HTTP completas");
    let head_text = String::from_utf8_lossy(&raw[..split]);
    let mut lines = head_text.split("\r\n");
    let status = lines
        .next()
        .and_then(|line| line.split_whitespace().nth(1))
        .and_then(|value| value.parse::<u16>().ok())
        .expect("línea de estado");
    let headers = lines
        .filter_map(|line| line.split_once(':'))
        .map(|(name, value)| (name.trim().to_string(), value.trim().to_string()))
        .collect();
    HttpResponse {
        status,
        headers,
        body: raw[split + 4..].to_vec(),
    }
}

fn get(port: u16, path: &str) -> HttpResponse {
    request(port, "GET", path, &[], &[])
}

fn head(port: u16, path: &str) -> HttpResponse {
    request(port, "HEAD", path, &[], &[])
}

fn soap_args(action: &str, service_type: &str, args: &str) -> String {
    format!(
        r#"<?xml version="1.0" encoding="utf-8"?><s:Envelope xmlns:s="http://schemas.xmlsoap.org/soap/envelope/" s:encodingStyle="http://schemas.xmlsoap.org/soap/encoding/"><s:Body><u:{action} xmlns:u="{service_type}">{args}</u:{action}></s:Body></s:Envelope>"#
    )
}

fn soap_call(port: u16, action: &str, service_type: &str, args: &str) -> HttpResponse {
    let path = if service_type == CONTENT_DIRECTORY {
        "/ContentDirectory/control"
    } else {
        "/ConnectionManager/control"
    };
    let body = soap_args(action, service_type, args);
    let soap_action = format!("\"{}#{action}\"", service_type);
    request(
        port,
        "POST",
        path,
        &[
            ("SOAPACTION", &soap_action),
            ("Content-Type", "text/xml; charset=utf-8"),
        ],
        body.as_bytes(),
    )
}

fn browse(port: u16, object_id: &str, flag: &str, start: u32, count: u32) -> HttpResponse {
    let args = format!(
        "<ObjectID>{object_id}</ObjectID><BrowseFlag>{flag}</BrowseFlag><Filter>*</Filter><StartingIndex>{start}</StartingIndex><RequestedCount>{count}</RequestedCount><SortCriteria></SortCriteria>"
    );
    soap_call(port, "Browse", CONTENT_DIRECTORY, &args)
}

fn xml_text(response: &HttpResponse, local_name: &str) -> String {
    let text = response.text();
    let document = roxmltree::Document::parse(&text).expect("XML de respuesta válido");
    document
        .descendants()
        .find(|node| node.is_element() && node.tag_name().name() == local_name)
        .map(|node| {
            node.descendants()
                .filter(|descendant| descendant.is_text())
                .filter_map(|descendant| descendant.text())
                .collect::<String>()
        })
        .unwrap_or_default()
}

fn write_file(path: &Path, bytes: &[u8]) {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).unwrap();
    }
    fs::write(path, bytes).unwrap();
}

fn setup() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let temp = tempfile::tempdir().unwrap();
    let movies = temp.path().join("Peliculas");
    let series = temp.path().join("Series");
    write_file(&movies.join("a.mp4"), b"0123456789");
    write_file(&movies.join("B.mkv"), b"abcdefghij");
    write_file(&movies.join("portada.jpg"), &[1, 2, 3]);
    write_file(&movies.join("notas.txt"), b"texto");
    write_file(&movies.join("video loco ñ.mp4"), b"ABCDEFGHIJKLMNOPQRST");
    write_file(&movies.join("Extras").join("extra.mp4"), b"EXTRA");
    write_file(&series.join("cap.mp4"), b"CAPITULO");
    (temp, movies, series)
}

fn start_server(movies: &Path, series: &Path) -> DlnaServer {
    let mut config = DlnaConfig::new(
        vec![movies.to_path_buf(), series.to_path_buf()],
        "VibeDLNA & Sala <1>",
        UUID,
        0,
        ShareOptions {
            videos: true,
            audio: false,
            images: true,
        },
    );
    config.enable_ssdp = false;
    config.local_ip = Some(std::net::Ipv4Addr::LOCALHOST);
    DlnaServer::start(config).expect("iniciar servidor")
}

fn parse_didl(result: &str) -> roxmltree::Document<'_> {
    roxmltree::Document::parse(result).expect("DIDL-Lite válido")
}

fn entry_id_by_title(library: &vibedlna_core::catalog::DlnaLibrary, title: &str) -> String {
    let root = library
        .get_children("0")
        .unwrap()
        .into_iter()
        .find(|entry| entry.title == "Peliculas")
        .unwrap();
    library
        .get_children(&root.id)
        .unwrap()
        .into_iter()
        .find(|entry| entry.title == title)
        .unwrap()
        .id
}

#[test]
fn descripcion_scpd_landing_y_metodos_basicos() {
    let (_temp, movies, series) = setup();
    let server = start_server(&movies, &series);
    let port = server.port();
    assert!(server.is_running());
    assert_eq!(server.base_url(), format!("http://127.0.0.1:{port}"));
    assert_eq!(
        server.description_url(),
        format!("http://127.0.0.1:{port}/description.xml")
    );

    let response = get(port, "/description.xml");
    assert_eq!(response.status, 200);
    assert_eq!(
        response.header("Content-Type"),
        Some("text/xml; charset=utf-8")
    );
    assert_eq!(
        response.header("Server"),
        Some("Windows UPnP/1.0 VibeDLNA/1.0")
    );
    assert_eq!(response.header("Connection"), Some("close"));
    assert!(response.header("Date").is_some());
    let body = response.text();
    assert!(body.contains("<friendlyName>VibeDLNA &amp; Sala &lt;1&gt;</friendlyName>"));
    assert!(body.contains("<UDN>uuid:0f8fad5b-d9cb-469f-a165-70867728950e</UDN>"));
    assert!(body.contains("urn:schemas-upnp-org:device:MediaServer:1"));
    assert!(body.contains("<controlURL>/ContentDirectory/control</controlURL>"));
    assert!(body.contains("<controlURL>/ConnectionManager/control</controlURL>"));
    assert_eq!(get(port, "/rootDesc.xml").text(), body);

    let cds = get(port, "/ContentDirectory/scpd.xml");
    assert_eq!(cds.status, 200);
    assert!(cds.text().contains("<name>Browse</name>"));
    assert!(cds.text().contains("<name>GetSystemUpdateID</name>"));
    let cms = get(port, "/ConnectionManager/scpd.xml");
    assert!(cms.text().contains("<name>GetProtocolInfo</name>"));

    let landing = get(port, "/");
    assert_eq!(landing.status, 200);
    assert_eq!(
        landing.header("Content-Type"),
        Some("text/html; charset=utf-8")
    );
    let landing_text = landing.text();
    assert!(landing_text.contains("<h1>VibeDLNA &amp; Sala &lt;1&gt;</h1>"));
    assert!(landing_text.contains("Servidor DLNA activo."));
    assert!(landing_text.contains(&movies.display().to_string()));
    assert!(landing_text.contains(r#"<a href="/description.xml">description.xml</a>"#));

    let missing = get(port, "/no-existe");
    assert_eq!(missing.status, 404);
    assert_eq!(missing.text(), "Not found");
    assert_eq!(
        missing.header("Content-Type"),
        Some("text/plain; charset=utf-8")
    );

    let options = request(port, "OPTIONS", "/ContentDirectory/control", &[], &[]);
    assert_eq!(options.status, 200);
    assert_eq!(
        options.header("Allow"),
        Some("GET, HEAD, POST, OPTIONS, SUBSCRIBE, UNSUBSCRIBE")
    );
    assert_eq!(options.header("Content-Length"), Some("0"));
    assert!(options.body.is_empty());

    let subscribe = request(port, "SUBSCRIBE", "/ContentDirectory/event", &[], &[]);
    assert_eq!(subscribe.status, 200);
    assert!(subscribe.header("SID").unwrap().starts_with("uuid:"));
    assert_eq!(subscribe.header("TIMEOUT"), Some("Second-1800"));
    let unsubscribe = request(port, "UNSUBSCRIBE", "/ContentDirectory/event", &[], &[]);
    assert_eq!(unsubscribe.status, 200);
}

#[test]
fn browse_root_paginas_metadata_y_didl() {
    let (_temp, movies, series) = setup();
    let server = start_server(&movies, &series);
    let port = server.port();
    assert_eq!(server.count_videos_now(), 5);

    let root = browse(port, ROOT_OBJECT_ID, "BrowseDirectChildren", 0, 0);
    assert_eq!(root.status, 200);
    assert_eq!(root.header("Content-Type"), Some("text/xml; charset=utf-8"));
    assert_eq!(root.header("EXT"), Some(""));
    let result = xml_text(&root, "Result");
    assert_eq!(xml_text(&root, "NumberReturned"), "2");
    assert_eq!(xml_text(&root, "TotalMatches"), "2");
    assert_eq!(xml_text(&root, "UpdateID"), "1");
    assert!(result.starts_with(r#"<DIDL-Lite xmlns="urn:schemas-upnp-org:metadata-1-0/DIDL-Lite/" xmlns:dc="http://purl.org/dc/elements/1.1/" xmlns:upnp="urn:schemas-upnp-org:metadata-1-0/upnp/">"#));
    let didl = parse_didl(&result);
    let containers: Vec<_> = didl
        .descendants()
        .filter(|node| node.is_element() && node.tag_name().name() == "container")
        .collect();
    assert_eq!(containers.len(), 2);
    assert_eq!(containers[0].attribute("parentID"), Some("0"));
    assert_eq!(containers[0].attribute("restricted"), Some("1"));
    assert_eq!(containers[0].attribute("searchable"), Some("0"));
    assert_eq!(containers[0].attribute("childCount"), Some("5"));
    let titles: Vec<String> = containers
        .iter()
        .map(|node| {
            node.children()
                .find(|child| child.has_tag_name(("http://purl.org/dc/elements/1.1/", "title")))
                .unwrap()
                .text()
                .unwrap()
                .to_string()
        })
        .collect();
    assert_eq!(titles, vec!["Peliculas", "Series"]);
    for container in &containers {
        let id = container.attribute("id").unwrap();
        assert!(id.starts_with("R:"));
        assert_eq!(id.len(), 18);
        assert!(
            container
                .children()
                .any(|child| child
                    .has_tag_name(("urn:schemas-upnp-org:metadata-1-0/upnp/", "class"))),
            "clase UPnP del contenedor"
        );
    }
    assert!(
        !result.contains("<dc:description>"),
        "los hijos de la raíz no llevan descripción"
    );

    let root_meta = browse(port, ROOT_OBJECT_ID, "BrowseMetadata", 0, 0);
    let root_xml = xml_text(&root_meta, "Result");
    let root_didl = parse_didl(&root_xml);
    let root_container = root_didl
        .descendants()
        .find(|node| node.is_element() && node.tag_name().name() == "container")
        .unwrap();
    assert_eq!(root_container.attribute("id"), Some("0"));
    assert_eq!(root_container.attribute("parentID"), Some("-1"));
    assert_eq!(root_container.attribute("childCount"), Some("2"));
    assert_eq!(
        root_container
            .children()
            .find(|child| child.has_tag_name(("http://purl.org/dc/elements/1.1/", "description")))
            .unwrap()
            .text(),
        Some("2 carpetas · 5 videos")
    );
    assert_eq!(xml_text(&root_meta, "TotalMatches"), "1");

    // Página 1 de Peliculas: carpeta Extras, luego a.mp4, B.mkv...
    let peliculas_id = containers[0].attribute("id").unwrap().to_string();
    let page1 = browse(port, &peliculas_id, "BrowseDirectChildren", 0, 2);
    assert_eq!(xml_text(&page1, "NumberReturned"), "2");
    assert_eq!(xml_text(&page1, "TotalMatches"), "5");
    let page1_xml = xml_text(&page1, "Result");
    let didl1 = parse_didl(&page1_xml);
    let children1: Vec<_> = didl1
        .descendants()
        .filter(|node| node.is_element() && matches!(node.tag_name().name(), "container" | "item"))
        .collect();
    assert_eq!(children1.len(), 2);
    assert_eq!(children1[0].tag_name().name(), "container");
    assert_eq!(
        children1[0].attribute("childCount"),
        Some("1"),
        "Extras contiene extra.mp4"
    );
    assert_eq!(children1[1].tag_name().name(), "item");
    assert_eq!(
        children1[1].attribute("parentID"),
        Some(peliculas_id.as_str())
    );
    let item_title = |node: &roxmltree::Node| {
        node.children()
            .find(|child| child.has_tag_name(("http://purl.org/dc/elements/1.1/", "title")))
            .unwrap()
            .text()
            .unwrap()
            .to_string()
    };
    assert_eq!(item_title(&children1[0]), "Extras");
    assert_eq!(item_title(&children1[1]), "a");
    let a_item = children1[1];
    assert!(a_item.attribute("id").unwrap().starts_with("F:"));
    let resource = a_item
        .children()
        .find(|child| child.has_tag_name(("urn:schemas-upnp-org:metadata-1-0/DIDL-Lite/", "res")))
        .unwrap();
    assert_eq!(
        resource.attribute("protocolInfo"),
        Some("http-get:*:video/mp4:DLNA.ORG_OP=01;DLNA.ORG_FLAGS=01700000000000000000000000000000")
    );
    assert_eq!(resource.attribute("size"), Some("10"));
    assert_eq!(
        resource.text(),
        Some(
            format!(
                "http://127.0.0.1:{port}/media/{}/a.mp4",
                escape_data_string(a_item.attribute("id").unwrap())
            )
            .as_str()
        )
    );
    assert!(a_item.children().any(|child| {
        child.has_tag_name(("urn:schemas-upnp-org:metadata-1-0/upnp/", "class"))
            && child.text() == Some("object.item.videoItem")
    }));

    let page2 = browse(port, &peliculas_id, "BrowseDirectChildren", 2, 2);
    assert_eq!(xml_text(&page2, "NumberReturned"), "2");
    assert_eq!(xml_text(&page2, "TotalMatches"), "5");
    let page2_xml = xml_text(&page2, "Result");
    let didl2 = parse_didl(&page2_xml);
    let titles2: Vec<String> = didl2
        .descendants()
        .filter(|node| node.is_element() && node.tag_name().name() == "item")
        .map(|node| item_title(&node))
        .collect();
    assert_eq!(titles2, vec!["B", "portada"]);
    let image = didl2
        .descendants()
        .filter(|node| node.is_element() && node.tag_name().name() == "item")
        .last()
        .unwrap();
    assert!(
        image
            .children()
            .any(|child| child.text() == Some("object.item.imageItem.photo"))
    );
    assert!(image.children().any(|child| {
        child
            .attribute("protocolInfo")
            .is_some_and(|value| value.contains("image/jpeg"))
    }));
    let _ = image;

    // Tercera página: el archivo con espacios y eñe.
    let page3 = browse(port, &peliculas_id, "BrowseDirectChildren", 4, 2);
    assert_eq!(xml_text(&page3, "NumberReturned"), "1");
    let page3_xml = xml_text(&page3, "Result");
    let didl3 = parse_didl(&page3_xml);
    let last = didl3
        .descendants()
        .find(|node| node.is_element() && node.tag_name().name() == "item")
        .unwrap();
    assert_eq!(item_title(&last), "video loco ñ");
    let res_url = last
        .children()
        .find(|child| child.has_tag_name(("urn:schemas-upnp-org:metadata-1-0/DIDL-Lite/", "res")))
        .unwrap()
        .text()
        .unwrap();
    assert!(res_url.ends_with(&format!(
        "/{}/{}",
        escape_data_string(last.attribute("id").unwrap()),
        escape_data_string("video loco ñ.mp4")
    )));
    assert!(res_url.contains("%20") && res_url.contains("%C3%B1"));

    let metadata = browse(port, last.attribute("id").unwrap(), "BrowseMetadata", 0, 0);
    let metadata_xml = xml_text(&metadata, "Result");
    let didl_meta = parse_didl(&metadata_xml);
    let item = didl_meta
        .descendants()
        .find(|node| node.is_element() && node.tag_name().name() == "item")
        .unwrap();
    assert_eq!(item.attribute("parentID"), Some(peliculas_id.as_str()));
    assert_eq!(xml_text(&metadata, "TotalMatches"), "1");
    let file_children = browse(
        port,
        item.attribute("id").unwrap(),
        "BrowseDirectChildren",
        0,
        0,
    );
    assert_eq!(xml_text(&file_children, "NumberReturned"), "0");
    assert_eq!(xml_text(&file_children, "TotalMatches"), "0");
}

#[test]
fn browse_acciones_soap_y_errores() {
    let (_temp, movies, series) = setup();
    let server = start_server(&movies, &series);
    let port = server.port();
    let get_update = soap_call(port, "GetSystemUpdateID", CONTENT_DIRECTORY, "");
    assert_eq!(get_update.status, 200);
    assert_eq!(xml_text(&get_update, "Id"), "1");
    assert_eq!(
        xml_text(
            &soap_call(port, "GetSearchCapabilities", CONTENT_DIRECTORY, ""),
            "SearchCaps"
        ),
        ""
    );
    assert_eq!(
        xml_text(
            &soap_call(port, "GetSortCapabilities", CONTENT_DIRECTORY, ""),
            "SortCaps"
        ),
        "dc:title"
    );

    let unknown = soap_call(port, "NoExiste", CONTENT_DIRECTORY, "");
    assert_eq!(unknown.status, 200);
    assert_eq!(xml_text(&unknown, "errorCode"), "401");
    assert_eq!(xml_text(&unknown, "errorDescription"), "Invalid Action");

    // Acción sin cabecera SOAPACTION: se deduce del cuerpo.
    let body = soap_args("GetSystemUpdateID", CONTENT_DIRECTORY, "");
    let no_header = request(
        port,
        "POST",
        "/ContentDirectory/control",
        &[("Content-Type", "text/xml; charset=utf-8")],
        body.as_bytes(),
    );
    assert_eq!(no_header.status, 200);
    assert_eq!(xml_text(&no_header, "Id"), "1");

    // XML inválido → 500 con SOAP Fault 501.
    let invalid_xml = request(
        port,
        "POST",
        "/ContentDirectory/control",
        &[
            ("SOAPACTION", &format!("\"{CONTENT_DIRECTORY}#Browse\"")),
            ("Content-Type", "text/xml"),
        ],
        b"<no-es-xml",
    );
    assert_eq!(invalid_xml.status, 500);
    assert_eq!(xml_text(&invalid_xml, "errorCode"), "501");

    // ObjectID inexistente → 500 con fault.
    let bad_object = browse(port, "F:no-existe", "BrowseDirectChildren", 0, 0);
    assert_eq!(bad_object.status, 500);
    assert_eq!(xml_text(&bad_object, "errorCode"), "501");

    // StartingIndex más allá del final: página vacía pero TotalMatches real.
    let beyond = browse(port, "0", "BrowseDirectChildren", 99, 10);
    assert_eq!(beyond.status, 200);
    assert_eq!(xml_text(&beyond, "NumberReturned"), "0");
    assert_eq!(xml_text(&beyond, "TotalMatches"), "2");

    // Clave de raíz heredada numérica.
    let legacy = browse(port, "R:0", "BrowseMetadata", 0, 0);
    assert_eq!(legacy.status, 200);
    let legacy_xml = xml_text(&legacy, "Result");
    let didl = parse_didl(&legacy_xml);
    let container = didl
        .descendants()
        .find(|node| node.is_element() && node.tag_name().name() == "container")
        .unwrap();
    assert_eq!(container.attribute("id"), Some("R:0"));
    assert_eq!(container.attribute("parentID"), Some("0"));
    assert_eq!(xml_text(&legacy, "TotalMatches"), "1");
}

#[test]
fn connection_manager_responde_protocolos_y_conexiones() {
    let (_temp, movies, series) = setup();
    let server = start_server(&movies, &series);
    let port = server.port();

    let info = soap_call(port, "GetProtocolInfo", CONNECTION_MANAGER, "");
    assert_eq!(info.status, 200);
    let source = xml_text(&info, "Source");
    assert!(source.starts_with("http-get:*:video/3gpp:DLNA.ORG_OP=01;"));
    assert!(source.contains("http-get:*:video/mp4:"));
    assert!(source.contains("http-get:*:image/jpeg:"));
    assert!(
        !source.contains("audio/mpeg"),
        "audio desactivado en esta configuración"
    );
    let mut unique = source.split(',').collect::<Vec<_>>();
    unique.sort();
    unique.dedup();
    assert_eq!(
        unique.len(),
        source.split(',').count(),
        "sin MIME duplicados"
    );
    assert_eq!(xml_text(&info, "Sink"), "");

    let ids = soap_call(port, "GetCurrentConnectionIDs", CONNECTION_MANAGER, "");
    assert_eq!(xml_text(&ids, "ConnectionIDs"), "0");
    let conn = soap_call(port, "GetCurrentConnectionInfo", CONNECTION_MANAGER, "");
    assert_eq!(xml_text(&conn, "RcsID"), "-1");
    assert_eq!(xml_text(&conn, "AVTransportID"), "-1");
    assert_eq!(xml_text(&conn, "ProtocolInfo"), "");
    assert_eq!(xml_text(&conn, "PeerConnectionManager"), "");
    assert_eq!(xml_text(&conn, "PeerConnectionID"), "-1");
    assert_eq!(xml_text(&conn, "Direction"), "Output");
    assert_eq!(xml_text(&conn, "Status"), "OK");
    let unknown = soap_call(port, "NoExiste", CONNECTION_MANAGER, "");
    assert_eq!(unknown.status, 200);
    assert_eq!(xml_text(&unknown, "errorCode"), "401");
}

#[test]
fn media_completo_rangos_head_y_seguridad() {
    let (_temp, movies, series) = setup();
    let server = start_server(&movies, &series);
    let port = server.port();
    let library = server.library_snapshot();
    let a_id = entry_id_by_title(&library, "a");
    let image_id = entry_id_by_title(&library, "portada");
    let video_url = format!("/media/{}/a.mp4", escape_data_string(&a_id));

    let full = get(port, &video_url);
    assert_eq!(full.status, 200);
    assert_eq!(full.body, b"0123456789");
    assert_eq!(full.header("Content-Type"), Some("video/mp4"));
    assert_eq!(full.header("Content-Length"), Some("10"));
    assert_eq!(full.header("Accept-Ranges"), Some("bytes"));
    assert_eq!(full.header("transferMode.dlna.org"), Some("Streaming"));
    assert_eq!(
        full.header("contentFeatures.dlna.org"),
        Some("DLNA.ORG_OP=01;DLNA.ORG_FLAGS=01700000000000000000000000000000")
    );
    assert_eq!(
        full.header("Content-Disposition"),
        Some("inline; filename=\"a.mp4\"; filename*=UTF-8''a.mp4")
    );
    assert!(full.header("Last-Modified").is_some());
    assert!(full.header("Content-Range").is_none());

    let partial = request(port, "GET", &video_url, &[("Range", "bytes=2-5")], &[]);
    assert_eq!(partial.status, 206);
    assert_eq!(partial.body, b"2345");
    assert_eq!(partial.header("Content-Range"), Some("bytes 2-5/10"));
    assert_eq!(partial.header("Content-Length"), Some("4"));
    let suffix = request(port, "GET", &video_url, &[("Range", "bytes=-3")], &[]);
    assert_eq!(suffix.status, 206);
    assert_eq!(suffix.body, b"789");
    assert_eq!(suffix.header("Content-Range"), Some("bytes 7-9/10"));
    let open = request(port, "GET", &video_url, &[("Range", "bytes=7-")], &[]);
    assert_eq!(open.status, 206);
    assert_eq!(open.body, b"789");
    let multi = request(port, "GET", &video_url, &[("Range", "bytes=2-3, 7-8")], &[]);
    assert_eq!(multi.status, 206);
    assert_eq!(multi.body, b"23");
    let unsat = request(port, "GET", &video_url, &[("Range", "bytes=10-12")], &[]);
    assert_eq!(unsat.status, 416);
    assert_eq!(unsat.header("Content-Range"), Some("bytes */10"));
    assert!(unsat.body.is_empty());
    let invalid = request(port, "GET", &video_url, &[("Range", "bytes=abc-def")], &[]);
    assert_eq!(invalid.status, 200);
    assert_eq!(invalid.body, b"0123456789");

    let head_full = head(port, &video_url);
    assert_eq!(head_full.status, 200);
    assert_eq!(head_full.header("Content-Length"), Some("10"));
    assert!(head_full.body.is_empty());
    let head_range = request(port, "HEAD", &video_url, &[("Range", "bytes=0-3")], &[]);
    assert_eq!(head_range.status, 206);
    assert_eq!(head_range.header("Content-Length"), Some("4"));
    assert_eq!(head_range.header("Content-Range"), Some("bytes 0-3/10"));
    assert!(head_range.body.is_empty());

    // El nombre de la URL se ignora; el id manda.
    let ignored_name = get(
        port,
        &format!("/media/{}/cualquier-nombre.mp4", escape_data_string(&a_id)),
    );
    assert_eq!(ignored_name.status, 200);
    assert_eq!(ignored_name.body, b"0123456789");

    // Archivo con espacios y eñe: URL escapada y Content-Disposition legible + UTF-8.
    let loco_id = entry_id_by_title(&library, "video loco ñ");
    let loco = get(
        port,
        &format!(
            "/media/{}/{}",
            escape_data_string(&loco_id),
            escape_data_string("video loco ñ.mp4")
        ),
    );
    assert_eq!(loco.status, 200);
    assert_eq!(
        loco.header("Content-Disposition"),
        Some("inline; filename=\"video loco _.mp4\"; filename*=UTF-8''video%20loco%20%C3%B1.mp4")
    );

    let image = get(
        port,
        &format!("/media/{}/portada.jpg", escape_data_string(&image_id)),
    );
    assert_eq!(image.status, 200);
    assert_eq!(image.header("Content-Type"), Some("image/jpeg"));
    assert_eq!(image.body, vec![1, 2, 3]);

    // Texto no admitido, id inexistente y ruta fuera de la raíz: 404.
    let root_id = library.get_children("0").unwrap()[0].id.clone();
    let text_url = format!(
        "/media/{}/notas.txt",
        escape_data_string(&encode_entry_id(false, &root_id[2..], "notas.txt"))
    );
    assert_eq!(get(port, &text_url).status, 404);
    assert_eq!(get(port, "/media/F:no-existe/x.mp4").status, 404);
    let outside_id = encode_entry_id(false, &root_id[2..], r"..\outside.mp4");
    let outside = get(
        port,
        &format!("/media/{}/outside.mp4", escape_data_string(&outside_id)),
    );
    assert_eq!(outside.status, 404);
    // Ruta de miniaturas no expuesta (aún sin caché): 404.
    assert_eq!(
        get(port, "/thumbnail/request/not-an-object.jpg").status,
        404
    );
    assert_eq!(get(port, "/thumbnail/abc.jpg").status, 404);
}

#[test]
fn puerto_ocupado_usa_otro_y_avisa() {
    let (_temp, movies, series) = setup();
    let blocker = TcpListener::bind(("0.0.0.0", 0)).unwrap();
    let busy_port = blocker.local_addr().unwrap().port();
    let messages: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let collector = Arc::clone(&messages);
    let mut config = DlnaConfig::new(
        vec![movies.clone(), series.clone()],
        "VibeDLNA Test",
        UUID,
        busy_port,
        ShareOptions::default(),
    );
    config.enable_ssdp = false;
    config.local_ip = Some(std::net::Ipv4Addr::LOCALHOST);
    config.on_message = Some(Arc::new(move |message| {
        collector.lock().unwrap().push(message);
    }));
    let server = DlnaServer::start(config).expect("iniciar con puerto ocupado");
    assert_ne!(server.port(), busy_port);
    assert!(server.is_running());
    assert_eq!(get(server.port(), "/description.xml").status, 200);
    let captured = messages.lock().unwrap().clone();
    assert!(
        captured
            .iter()
            .any(|message| message.contains(&busy_port.to_string())),
        "mensajes: {captured:?}"
    );
    drop(server);
    // El puerto ocupado sigue perteneciendo al blocker; el libre se liberó.
    assert_eq!(blocker.local_addr().unwrap().port(), busy_port);
}

#[test]
fn rescan_incrementa_update_id_y_actualiza_la_biblioteca() {
    let (_temp, movies, series) = setup();
    let server = start_server(&movies, &series);
    let port = server.port();
    assert_eq!(server.system_update_id(), 1);
    let library = server.library_snapshot();
    let root_id = library.get_children("0").unwrap()[0].id.clone();
    let original_ids: Vec<String> = library
        .get_children(&root_id)
        .unwrap()
        .into_iter()
        .map(|entry| entry.id)
        .collect();

    write_file(&movies.join("nuevo.mp4"), b"NUEVO");
    assert!(server.rescan());
    assert!(
        !server.rescan(),
        "el segundo rescan inmediato se ignora (500 ms)"
    );
    assert_eq!(server.system_update_id(), 2);
    let updated = browse(port, &root_id, "BrowseDirectChildren", 0, 0);
    assert_eq!(xml_text(&updated, "TotalMatches"), "6");
    assert_eq!(xml_text(&updated, "UpdateID"), "2");
    let updated_xml = xml_text(&updated, "Result");
    let didl = parse_didl(&updated_xml);
    let ids: Vec<String> = didl
        .descendants()
        .filter(|node| node.is_element() && matches!(node.tag_name().name(), "container" | "item"))
        .map(|node| node.attribute("id").unwrap().to_string())
        .collect();
    for previous in &original_ids {
        assert!(
            ids.contains(previous),
            "el id {previous} debe permanecer estable"
        );
    }
    let titles: Vec<String> = didl
        .descendants()
        .filter(|node| node.is_element() && node.tag_name().name() == "item")
        .filter_map(|node| {
            node.children()
                .find(|child| child.has_tag_name(("http://purl.org/dc/elements/1.1/", "title")))
                .and_then(|child| child.text())
                .map(|title| title.to_string())
        })
        .collect();
    assert!(titles.contains(&"nuevo".to_string()));
    let system = soap_call(port, "GetSystemUpdateID", CONTENT_DIRECTORY, "");
    assert_eq!(xml_text(&system, "Id"), "2");
}

fn start_server_watching(movies: &Path, series: &Path) -> DlnaServer {
    let mut config = DlnaConfig::new(
        vec![movies.to_path_buf(), series.to_path_buf()],
        "VibeDLNA AutoRescan",
        UUID,
        0,
        ShareOptions::default(),
    );
    config.enable_ssdp = false;
    config.local_ip = Some(std::net::Ipv4Addr::LOCALHOST);
    config.auto_rescan = true;
    DlnaServer::start(config).expect("iniciar servidor con auto-rescan")
}

fn wait_for_update(server: &DlnaServer, previous: u32, timeout: Duration) -> bool {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if server.system_update_id() != previous {
            return true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    false
}

#[test]
fn auto_rescan_detecta_un_archivo_nuevo() {
    let (_temp, movies, series) = setup();
    let server = start_server_watching(&movies, &series);
    let before = server.system_update_id();

    write_file(&movies.join("aparece.mp4"), b"NUEVO");
    assert!(
        wait_for_update(&server, before, Duration::from_secs(6)),
        "el watcher debe relanzar el escaneo al crear un archivo"
    );

    let library = server.library_snapshot();
    let root = library
        .get_children(ROOT_OBJECT_ID)
        .unwrap()
        .into_iter()
        .find(|entry| entry.title == "Peliculas")
        .unwrap();
    let children = library.get_children(&root.id).unwrap();
    assert!(
        children.iter().any(|entry| entry.title == "aparece"),
        "el archivo nuevo debe aparecer en la biblioteca DLNA"
    );

    let stopped_at = Instant::now();
    drop(server);
    assert!(
        stopped_at.elapsed() < Duration::from_secs(2),
        "la vigilancia debe detenerse junto al servidor"
    );
}

#[test]
fn auto_rescan_reintenta_si_el_aviso_cae_en_el_throttle() {
    let (_temp, movies, series) = setup();
    let server = start_server_watching(&movies, &series);
    assert!(server.rescan());
    let after_manual = server.system_update_id();

    // El aviso del watcher llega enseguida, dentro de los 500 ms del throttle;
    // debe reintentarse para no perder el estado final.
    write_file(&movies.join("tardio.mp4"), b"TARDIO");
    assert!(
        wait_for_update(&server, after_manual, Duration::from_secs(4)),
        "el auto-rescan debe reintentar tras el throttle"
    );
}

#[test]
fn sin_auto_rescan_no_se_relanza_solo() {
    let (_temp, movies, series) = setup();
    let server = start_server(&movies, &series);
    let before = server.system_update_id();
    write_file(&movies.join("silencioso.mp4"), b"NUEVO");
    std::thread::sleep(Duration::from_millis(800));
    assert_eq!(
        server.system_update_id(),
        before,
        "sin auto_rescan el servidor no debe escanear por su cuenta"
    );
    assert!(server.rescan());
    assert_eq!(server.system_update_id(), before + 1);
}

#[test]
fn auto_rescan_avisa_a_la_ui_tras_un_cambio() {
    let (_temp, movies, series) = setup();
    let notifications = Arc::new(AtomicUsize::new(0));
    let notify = Arc::clone(&notifications);
    let messages: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let collector = Arc::clone(&messages);
    let mut config = DlnaConfig::new(
        vec![movies.clone(), series.clone()],
        "VibeDLNA Aviso",
        UUID,
        0,
        ShareOptions::default(),
    );
    config.enable_ssdp = false;
    config.local_ip = Some(std::net::Ipv4Addr::LOCALHOST);
    config.auto_rescan = true;
    config.on_library_changed = Some(Arc::new(move || {
        notify.fetch_add(1, Ordering::SeqCst);
    }));
    config.on_message = Some(Arc::new(move |message| {
        collector.lock().unwrap().push(message);
    }));
    let server = DlnaServer::start(config).expect("iniciar servidor con aviso");
    let before = server.system_update_id();
    write_file(&movies.join("aviso.mp4"), b"AVISO");
    assert!(wait_for_update(&server, before, Duration::from_secs(6)));
    assert!(wait_until(Duration::from_secs(2), || {
        notifications.load(Ordering::SeqCst) >= 1
    }));
    // Deja que se estabilicen posibles avisos repetidos de la misma escritura.
    std::thread::sleep(Duration::from_millis(700));
    assert!(
        messages
            .lock()
            .unwrap()
            .iter()
            .any(|message| message == "Biblioteca DLNA actualizada.")
    );
    assert_eq!(notifications.load(Ordering::SeqCst), 1);
}

fn root_titles(library: &vibedlna_core::catalog::DlnaLibrary) -> Vec<String> {
    library
        .get_children(ROOT_OBJECT_ID)
        .unwrap()
        .into_iter()
        .map(|entry| entry.title)
        .collect()
}

fn titles_inside(library: &vibedlna_core::catalog::DlnaLibrary, folder_title: &str) -> Vec<String> {
    let Some(folder) = library
        .get_children(ROOT_OBJECT_ID)
        .unwrap()
        .into_iter()
        .find(|entry| entry.title == folder_title)
    else {
        return Vec::new();
    };
    library
        .get_children(&folder.id)
        .unwrap()
        .into_iter()
        .map(|entry| entry.title)
        .collect()
}

#[test]
fn auto_rescan_arranca_cuando_aparece_una_carpeta_ausente() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("USB");
    let notifications = Arc::new(AtomicUsize::new(0));
    let notify = Arc::clone(&notifications);
    let messages: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let collector = Arc::clone(&messages);
    let mut config = DlnaConfig::new(
        vec![root.clone()],
        "VibeDLNA USB",
        UUID,
        0,
        ShareOptions::default(),
    );
    config.enable_ssdp = false;
    config.local_ip = Some(std::net::Ipv4Addr::LOCALHOST);
    config.auto_rescan = true;
    config.on_library_changed = Some(Arc::new(move || {
        notify.fetch_add(1, Ordering::SeqCst);
    }));
    config.on_message = Some(Arc::new(move |message| {
        collector.lock().unwrap().push(message);
    }));

    let server = DlnaServer::start(config).expect("servidor con raíz todavía ausente");
    assert!(
        root_titles(&server.library_snapshot()).is_empty(),
        "sin la carpeta, la raíz DLNA está vacía"
    );
    assert!(!root.is_dir());

    fs::create_dir_all(&root).unwrap();
    write_file(&root.join("aparece.mp4"), b"VIDEO");

    assert!(
        wait_until(Duration::from_secs(8), || {
            titles_inside(&server.library_snapshot(), "USB").contains(&"aparece".to_string())
        }),
        "al aparecer la carpeta debe entrar en la biblioteca con su contenido; mensajes: {:?}",
        messages.lock().unwrap()
    );
    assert!(
        wait_until(Duration::from_secs(3), || {
            notifications.load(Ordering::SeqCst) >= 1
        }),
        "la UI debe recibir el aviso del auto-rescan"
    );

    // Sigue vigilada tras aparecer: un archivo nuevo también se detecta.
    write_file(&root.join("tarde.mp4"), b"TARDE");
    assert!(
        wait_until(Duration::from_secs(8), || {
            titles_inside(&server.library_snapshot(), "USB").contains(&"tarde".to_string())
        }),
        "la vigilancia debe quedar armada sobre la raíz aparecida"
    );
}

#[test]
fn auto_rescan_retira_y_readmite_una_raiz_borrada() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path().join("USB");
    write_file(&root.join("uno.mp4"), b"UNO");
    let messages: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let collector = Arc::clone(&messages);
    let mut config = DlnaConfig::new(
        vec![root.clone()],
        "VibeDLNA USB",
        UUID,
        0,
        ShareOptions::default(),
    );
    config.enable_ssdp = false;
    config.local_ip = Some(std::net::Ipv4Addr::LOCALHOST);
    config.auto_rescan = true;
    config.on_message = Some(Arc::new(move |message| {
        collector.lock().unwrap().push(message);
    }));

    let server = DlnaServer::start(config).expect("servidor con raíz presente");
    assert!(titles_inside(&server.library_snapshot(), "USB").contains(&"uno".to_string()));

    fs::remove_dir_all(&root).unwrap();
    assert!(
        wait_until(Duration::from_secs(8), || {
            root_titles(&server.library_snapshot()).is_empty()
        }),
        "al desaparecer la raíz debe retirarse de la biblioteca; mensajes: {:?}",
        messages.lock().unwrap()
    );

    fs::create_dir_all(&root).unwrap();
    write_file(&root.join("dos.mp4"), b"DOS");
    assert!(
        wait_until(Duration::from_secs(10), || {
            let library = server.library_snapshot();
            root_titles(&library).contains(&"USB".to_string())
                && titles_inside(&library, "USB").contains(&"dos".to_string())
        }),
        "al volver la raíz debe rearmarse la vigilancia y reescanearse"
    );

    let library = server.library_snapshot();
    let inside = titles_inside(&library, "USB");
    assert!(inside.contains(&"dos".to_string()));
    assert!(
        !inside.contains(&"uno".to_string()),
        "el contenido antiguo no debe reaparecer: {inside:?}"
    );
}

struct ImmediateThumbProvider {
    calls: AtomicUsize,
}

impl ThumbnailProvider for ImmediateThumbProvider {
    fn try_save(&self, _source: &Path, target: &Path) -> bool {
        self.calls.fetch_add(1, Ordering::SeqCst);
        fs::write(target, b"fake-jpeg").is_ok()
    }
}

struct GatedThumbProvider {
    calls: AtomicUsize,
    started: AtomicUsize,
    gate: Arc<(Mutex<bool>, Condvar)>,
}

impl GatedThumbProvider {
    fn open(&self) {
        let (lock, condvar) = &*self.gate;
        *lock.lock().unwrap() = true;
        condvar.notify_all();
    }
}

impl ThumbnailProvider for GatedThumbProvider {
    fn try_save(&self, _source: &Path, target: &Path) -> bool {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.started.fetch_add(1, Ordering::SeqCst);
        let (lock, condvar) = &*self.gate;
        let mut open = lock.lock().unwrap();
        let deadline = Instant::now() + Duration::from_secs(5);
        while !*open {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                break;
            }
            let (guard, _) = condvar.wait_timeout(open, remaining).unwrap();
            open = guard;
        }
        drop(open);
        fs::write(target, b"fake-jpeg").is_ok()
    }
}

fn wait_until(timeout: Duration, mut condition: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + timeout;
    loop {
        if condition() {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(Duration::from_millis(25));
    }
}

fn start_server_with_thumbs(
    media: &Path,
    cache_dir: &Path,
    provider: Arc<dyn ThumbnailProvider>,
) -> DlnaServer {
    start_server_configured(
        media,
        cache_dir,
        provider,
        Arc::new(EmptyMediaProbe) as Arc<dyn MediaProbe>,
    )
}

fn start_server_configured(
    media: &Path,
    cache_dir: &Path,
    provider: Arc<dyn ThumbnailProvider>,
    probe: Arc<dyn MediaProbe>,
) -> DlnaServer {
    let mut config = DlnaConfig::new(
        vec![media.to_path_buf()],
        "VibeDLNA Thumbs",
        UUID,
        0,
        ShareOptions::default(),
    );
    config.enable_ssdp = false;
    config.local_ip = Some(std::net::Ipv4Addr::LOCALHOST);
    config.thumbnail_cache_dir = Some(cache_dir.to_path_buf());
    config.thumbnail_provider = Some(provider);
    config.media_probe = Some(probe);
    DlnaServer::start(config).expect("iniciar servidor con miniaturas")
}

fn album_art_by_title(result: &str) -> Vec<(String, String)> {
    let document = parse_didl(result);
    document
        .descendants()
        .filter(|node| node.is_element() && node.tag_name().name() == "item")
        .filter_map(|item| {
            let title = item
                .children()
                .find(|child| child.has_tag_name(("http://purl.org/dc/elements/1.1/", "title")))
                .and_then(|child| child.text())?
                .to_string();
            let art = item
                .children()
                .find(|child| {
                    child.has_tag_name(("urn:schemas-upnp-org:metadata-1-0/upnp/", "albumArtURI"))
                })
                .and_then(|child| child.text())?
                .to_string();
            Some((title, art))
        })
        .collect()
}

#[derive(Debug, Default, PartialEq, Eq)]
struct ItemFacts {
    duration: Option<String>,
    resolution: Option<String>,
    bitrate: Option<String>,
    channels: Option<String>,
    description: Option<String>,
    artwork: Option<String>,
}

fn item_facts(result: &str, title: &str) -> Option<ItemFacts> {
    let document = parse_didl(result);
    let item = document
        .descendants()
        .filter(|node| node.is_element() && node.tag_name().name() == "item")
        .find(|item| {
            item.children()
                .find(|child| child.has_tag_name(("http://purl.org/dc/elements/1.1/", "title")))
                .and_then(|child| child.text())
                == Some(title)
        })?;
    let resource = item.children().find(|child| child.has_tag_name("res"))?;
    Some(ItemFacts {
        duration: resource.attribute("duration").map(str::to_string),
        resolution: resource.attribute("resolution").map(str::to_string),
        bitrate: resource.attribute("bitrate").map(str::to_string),
        channels: resource.attribute("nrAudioChannels").map(str::to_string),
        description: item
            .children()
            .find(|child| child.has_tag_name(("http://purl.org/dc/elements/1.1/", "description")))
            .and_then(|child| child.text())
            .map(str::to_string),
        artwork: item
            .children()
            .find(|child| {
                child.has_tag_name(("urn:schemas-upnp-org:metadata-1-0/upnp/", "albumArtURI"))
            })
            .and_then(|child| child.text())
            .map(str::to_string),
    })
}

struct FixedProbe {
    calls: AtomicUsize,
    outcome: MediaProbeOutcome,
}

impl MediaProbe for FixedProbe {
    fn probe(&self, _path: &Path) -> MediaProbeOutcome {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.outcome.clone()
    }
}

fn hevc_probe() -> MediaProbeOutcome {
    MediaProbeOutcome {
        duration_ticks: Some(37_234_500_000), // 1:02:03.450
        technical: MediaTechnicalInfo {
            width: Some(1920),
            height: Some(1080),
            total_bitrate_bits: Some(8_000_000),
            frame_rate_milli: Some(30_000),
            video_four_cc: Some("HEVC".into()),
            video_compression: None,
            audio_format: Some("{A7FB87AF-2D02-42FB-A4D4-05CD93843BDD}".into()),
            audio_channels: Some(6),
        },
    }
}

#[test]
fn miniaturas_http_didl_y_cabeceras() {
    let temp = tempfile::tempdir().unwrap();
    let media = temp.path().join("Peliculas");
    write_file(&media.join("clip.mp4"), &[0x0a, 0x14, 0x1e]);
    write_file(&media.join("foto.jpg"), b"imagen");
    write_file(&media.join("notas.txt"), b"texto");
    let cache_dir = temp.path().join("cache");
    let provider = Arc::new(ImmediateThumbProvider {
        calls: AtomicUsize::new(0),
    });
    let server = start_server_with_thumbs(&media, &cache_dir, provider.clone());
    let port = server.port();
    let library = server.library_snapshot();
    let root_id = library
        .get_children(ROOT_OBJECT_ID)
        .unwrap()
        .into_iter()
        .find(|entry| entry.title == "Peliculas")
        .unwrap()
        .id;
    let clip_hash = ThumbnailCache::compute_checksum(&media.join("clip.mp4")).unwrap();
    let foto_hash = ThumbnailCache::compute_checksum(&media.join("foto.jpg")).unwrap();
    assert!(
        wait_until(Duration::from_secs(6), || {
            cache_dir.join(format!("{clip_hash}.jpg")).is_file()
                && cache_dir.join(format!("{foto_hash}.jpg")).is_file()
        }),
        "el calentamiento debe preparar las dos miniaturas"
    );
    assert_eq!(
        provider.calls.load(Ordering::SeqCst),
        2,
        "solo los dos medios"
    );

    let browse_response = browse(port, &root_id, "BrowseDirectChildren", 0, 0);
    assert_eq!(browse_response.status, 200);
    let arts = album_art_by_title(&xml_text(&browse_response, "Result"));
    assert_eq!(
        arts,
        vec![
            (
                "clip".to_string(),
                format!("http://127.0.0.1:{port}/thumbnail/{clip_hash}.jpg")
            ),
            (
                "foto".to_string(),
                format!("http://127.0.0.1:{port}/thumbnail/{foto_hash}.jpg")
            ),
        ]
    );

    let path = format!("/thumbnail/{clip_hash}.jpg");
    let response = get(port, &path);
    assert_eq!(response.status, 200);
    assert_eq!(response.body, b"fake-jpeg");
    assert_eq!(response.header("Content-Type"), Some("image/jpeg"));
    assert_eq!(
        response.header("Cache-Control"),
        Some("public, max-age=31536000, immutable")
    );
    assert_eq!(
        response.header("Content-Disposition"),
        Some("inline; filename=\"thumbnail.jpg\"")
    );
    assert!(response.header("Last-Modified").is_some());
    assert_eq!(response.header("Content-Length"), Some("9"));
    assert_eq!(response.header("Accept-Ranges"), None);
    assert_eq!(response.header("ETag"), None);

    let head_response = head(port, &path);
    assert_eq!(head_response.status, 200);
    assert!(head_response.body.is_empty());
    assert_eq!(head_response.header("Content-Type"), Some("image/jpeg"));
    assert_eq!(head_response.header("Content-Length"), Some("9"));
    assert_eq!(
        head_response.header("Cache-Control"),
        Some("public, max-age=31536000, immutable")
    );

    let ranged = request(port, "GET", &path, &[("Range", "bytes=0-1")], &[]);
    assert_eq!(ranged.status, 200, "las miniaturas ignoran Range");
    assert_eq!(ranged.body, b"fake-jpeg");
    assert_eq!(ranged.header("Content-Range"), None);

    let upper = get(
        port,
        &format!("/thumbnail/{}.JPG", clip_hash.to_uppercase()),
    );
    assert_eq!(upper.status, 200, "se aceptan mayúsculas y .JPG");
    let with_query = get(port, &format!("{path}?w=320"));
    assert_eq!(with_query.status, 200, "la query se ignora");

    for invalid in [
        format!("/thumbnail/{}.jpeg", clip_hash),
        "/thumbnail/request/abcd".to_string(),
        "/thumbnail/short.jpg".to_string(),
        format!("/thumbnail/{}.jpg", "0".repeat(64)),
        format!("/thumbnail/{clip_hash}.jpg/extra"),
        format!("/thumbnail/{clip_hash}"),
    ] {
        let not_found = get(port, &invalid);
        assert_eq!(not_found.status, 404, "debe ser 404: {invalid}");
        assert_eq!(not_found.header("Content-Type"), Some("text/plain"));
        assert_eq!(not_found.body, b"Not found");
    }

    let before_browse = provider.calls.load(Ordering::SeqCst);
    for _ in 0..3 {
        assert_eq!(
            browse(port, &root_id, "BrowseDirectChildren", 0, 0).status,
            200
        );
        assert_eq!(get(port, &path).status, 200);
    }
    assert_eq!(
        provider.calls.load(Ordering::SeqCst),
        before_browse,
        "Browse y /thumbnail nunca deben generar miniaturas"
    );
}

#[test]
fn browse_no_anuncia_album_art_hasta_que_el_jpg_esta_listo() {
    let temp = tempfile::tempdir().unwrap();
    let media = temp.path().join("Peliculas");
    write_file(&media.join("clip.mp4"), &[0x0a, 0x14, 0x1e]);
    let cache_dir = temp.path().join("cache");
    let provider = Arc::new(GatedThumbProvider {
        calls: AtomicUsize::new(0),
        started: AtomicUsize::new(0),
        gate: Arc::new((Mutex::new(false), Condvar::new())),
    });
    let probe = Arc::new(FixedProbe {
        calls: AtomicUsize::new(0),
        outcome: hevc_probe(),
    });
    let server = start_server_configured(&media, &cache_dir, provider.clone(), probe.clone());
    let port = server.port();
    let clip_hash = ThumbnailCache::compute_checksum(&media.join("clip.mp4")).unwrap();
    let library = server.library_snapshot();
    let root_id = library
        .get_children(ROOT_OBJECT_ID)
        .unwrap()
        .into_iter()
        .find(|entry| entry.title == "Peliculas")
        .unwrap()
        .id;

    assert!(
        wait_until(Duration::from_secs(4), || {
            provider.started.load(Ordering::SeqCst) > 0
        }),
        "el calentamiento debe haber empezado"
    );
    let before = browse(port, &root_id, "BrowseDirectChildren", 0, 0);
    assert_eq!(before.status, 200);
    assert!(
        album_art_by_title(&xml_text(&before, "Result")).is_empty(),
        "sin JPG listo no se anuncia albumArtURI"
    );
    // Los metadatos técnicos se miden antes que la miniatura y ya están en el
    // índice aunque el proveedor de imagen siga bloqueado.
    let before_facts = item_facts(&xml_text(&before, "Result"), "clip").unwrap();
    assert_eq!(before_facts.artwork, None);
    assert_eq!(before_facts.duration.as_deref(), Some("1:02:03.450"));
    assert_eq!(before_facts.resolution.as_deref(), Some("1920x1080"));
    assert_eq!(before_facts.bitrate.as_deref(), Some("1000000"));
    assert_eq!(before_facts.channels.as_deref(), Some("6"));
    assert_eq!(
        before_facts.description.as_deref(),
        Some("HEVC · E-AC3 5.1")
    );
    assert_eq!(probe.calls.load(Ordering::SeqCst), 1);
    let thumbnail_path = format!("/thumbnail/{clip_hash}.jpg");
    assert_eq!(get(port, &thumbnail_path).status, 404);

    provider.open();
    assert!(
        wait_until(Duration::from_secs(6), || {
            cache_dir.join(format!("{clip_hash}.jpg")).is_file()
        }),
        "tras abrir la puerta debe generarse el JPG"
    );
    let after = browse(port, &root_id, "BrowseDirectChildren", 0, 0);
    let arts = album_art_by_title(&xml_text(&after, "Result"));
    assert_eq!(
        arts,
        vec![(
            "clip".to_string(),
            format!("http://127.0.0.1:{port}/thumbnail/{clip_hash}.jpg")
        )]
    );
    let after_facts = item_facts(&xml_text(&after, "Result"), "clip").unwrap();
    assert_eq!(
        after_facts.artwork.as_deref(),
        Some(format!("http://127.0.0.1:{port}/thumbnail/{clip_hash}.jpg").as_str())
    );
    assert_eq!(after_facts.description.as_deref(), Some("HEVC · E-AC3 5.1"));
    let calls = provider.calls.load(Ordering::SeqCst);
    for _ in 0..2 {
        assert_eq!(
            browse(port, &root_id, "BrowseDirectChildren", 0, 0).status,
            200
        );
        assert_eq!(get(port, &thumbnail_path).status, 200);
    }
    assert_eq!(
        provider.calls.load(Ordering::SeqCst),
        calls,
        "servir el artwork no debe llamar al proveedor"
    );
    assert_eq!(
        probe.calls.load(Ordering::SeqCst),
        1,
        "Browse y HTTP no deben volver a medir metadatos"
    );
}

#[test]
fn didl_emite_duracion_resolucion_bitrate_canales_y_descripcion() {
    let temp = tempfile::tempdir().unwrap();
    let media = temp.path().join("Peliculas");
    write_file(&media.join("clip.mp4"), b"datos-de-video");
    write_file(&media.join("foto.jpg"), b"imagen");
    let cache_dir = temp.path().join("cache");
    let provider = Arc::new(ImmediateThumbProvider {
        calls: AtomicUsize::new(0),
    });
    let probe = Arc::new(FixedProbe {
        calls: AtomicUsize::new(0),
        outcome: hevc_probe(),
    });
    let server = start_server_configured(&media, &cache_dir, provider.clone(), probe.clone());
    let port = server.port();
    let library = server.library_snapshot();
    let root_id = library
        .get_children(ROOT_OBJECT_ID)
        .unwrap()
        .into_iter()
        .find(|entry| entry.title == "Peliculas")
        .unwrap()
        .id;
    let clip_hash = ThumbnailCache::compute_checksum(&media.join("clip.mp4")).unwrap();
    assert!(
        wait_until(Duration::from_secs(6), || {
            cache_dir.join(format!("{clip_hash}.jpg")).is_file()
        }),
        "el calentamiento debe terminar"
    );
    let response = browse(port, &root_id, "BrowseDirectChildren", 0, 0);
    assert_eq!(response.status, 200);
    let result = xml_text(&response, "Result");
    let clip = item_facts(&result, "clip").unwrap();
    assert_eq!(clip.duration.as_deref(), Some("1:02:03.450"));
    assert_eq!(clip.resolution.as_deref(), Some("1920x1080"));
    assert_eq!(clip.bitrate.as_deref(), Some("1000000"));
    assert_eq!(clip.channels.as_deref(), Some("6"));
    assert_eq!(clip.description.as_deref(), Some("HEVC · E-AC3 5.1"));
    assert_eq!(
        clip.artwork.as_deref(),
        Some(format!("http://127.0.0.1:{port}/thumbnail/{clip_hash}.jpg").as_str())
    );
    let photo = item_facts(&result, "foto").unwrap();
    assert_eq!(photo.duration, None);
    assert_eq!(photo.resolution, None);
    assert_eq!(photo.bitrate, None);
    assert_eq!(photo.channels, None);
    assert_eq!(photo.description, None);
    assert!(photo.artwork.is_some());

    // Las imágenes no pasan por el probe; solo el video se mide.
    assert_eq!(probe.calls.load(Ordering::SeqCst), 1);
    for _ in 0..3 {
        let again = browse(port, &root_id, "BrowseDirectChildren", 0, 0);
        assert_eq!(again.status, 200);
    }
    assert_eq!(
        probe.calls.load(Ordering::SeqCst),
        1,
        "Browse nunca debe medir metadatos"
    );
}

#[test]
fn rescan_recalienta_solo_lo_nuevo_y_conserva_el_artwork() {
    let temp = tempfile::tempdir().unwrap();
    let media = temp.path().join("Peliculas");
    write_file(&media.join("clip.mp4"), b"contenido-uno");
    let cache_dir = temp.path().join("cache");
    let provider = Arc::new(ImmediateThumbProvider {
        calls: AtomicUsize::new(0),
    });
    let server = start_server_with_thumbs(&media, &cache_dir, provider.clone());
    let port = server.port();
    let old_hash = ThumbnailCache::compute_checksum(&media.join("clip.mp4")).unwrap();
    assert!(
        wait_until(Duration::from_secs(6), || {
            cache_dir.join(format!("{old_hash}.jpg")).is_file()
        }),
        "el primer archivo debe tener miniatura"
    );
    assert_eq!(provider.calls.load(Ordering::SeqCst), 1);

    write_file(&media.join("nuevo.mp4"), b"contenido-nuevo");
    let new_hash = ThumbnailCache::compute_checksum(&media.join("nuevo.mp4")).unwrap();
    assert!(server.rescan(), "el primer rescan debe aceptarse");
    assert!(
        wait_until(Duration::from_secs(6), || {
            cache_dir.join(format!("{new_hash}.jpg")).is_file()
        }),
        "el rescan debe calentar el archivo nuevo"
    );
    assert_eq!(
        provider.calls.load(Ordering::SeqCst),
        2,
        "el archivo ya listo no se regenera"
    );
    assert!(cache_dir.join(format!("{old_hash}.jpg")).is_file());

    let library = server.library_snapshot();
    let root_id = library
        .get_children(ROOT_OBJECT_ID)
        .unwrap()
        .into_iter()
        .find(|entry| entry.title == "Peliculas")
        .unwrap()
        .id;
    let response = browse(port, &root_id, "BrowseDirectChildren", 0, 0);
    let arts = album_art_by_title(&xml_text(&response, "Result"));
    assert!(arts.contains(&(
        "clip".to_string(),
        format!("http://127.0.0.1:{port}/thumbnail/{old_hash}.jpg")
    )));
    assert!(arts.contains(&(
        "nuevo".to_string(),
        format!("http://127.0.0.1:{port}/thumbnail/{new_hash}.jpg")
    )));
}

// ── Actividad 1.1.0 ────────────────────────────────────────────────────────

const PLAYER_UA: &str = "VibeDLNA-Player/2.0 (Hisense 65A6; Living; id=4F1CA92E)";
const VLC_UA: &str = "VLC/3.0.18 LibVLC/3.0.18";

fn fake_clock(start_seconds: i64) -> (Arc<AtomicI64>, Clock) {
    let seconds = Arc::new(AtomicI64::new(start_seconds));
    let handle = Arc::clone(&seconds);
    let clock: Clock = Arc::new(move || {
        Utc.timestamp_opt(handle.load(Ordering::SeqCst), 0)
            .single()
            .expect("timestamp válido")
    });
    (seconds, clock)
}

fn activity_server(
    media: &[PathBuf],
    activity_dir: &Path,
    clock: Clock,
    messages: &Arc<Mutex<Vec<String>>>,
) -> DlnaServer {
    let mut config = DlnaConfig::new(
        media.to_vec(),
        "VibeDLNA Actividad",
        UUID,
        0,
        ShareOptions::default(),
    );
    config.enable_ssdp = false;
    config.local_ip = Some(std::net::Ipv4Addr::LOCALHOST);
    config.activity_dir = Some(activity_dir.to_path_buf());
    config.activity_clock = Some(clock);
    let collector = Arc::clone(messages);
    config.on_message = Some(Arc::new(move |message| {
        collector.lock().unwrap().push(message);
    }));
    DlnaServer::start(config).expect("iniciar servidor de actividad")
}

fn soap_with_agent(
    port: u16,
    path: &str,
    action: &str,
    service: &str,
    args: &str,
    user_agent: &str,
) -> HttpResponse {
    let body = soap_args(action, service, args);
    let action_header = format!("\"{service}#{action}\"");
    request(
        port,
        "POST",
        path,
        &[
            ("SOAPACTION", &action_header),
            ("Content-Type", "text/xml; charset=utf-8"),
            ("User-Agent", user_agent),
        ],
        body.as_bytes(),
    )
}

fn browse_as(
    port: u16,
    object_id: &str,
    flag: &str,
    starting_index: u32,
    user_agent: &str,
) -> HttpResponse {
    soap_with_agent(
        port,
        "/ContentDirectory/control",
        "Browse",
        CONTENT_DIRECTORY,
        &format!(
            "<ObjectID>{object_id}</ObjectID><BrowseFlag>{flag}</BrowseFlag><Filter>*</Filter><StartingIndex>{starting_index}</StartingIndex><RequestedCount>0</RequestedCount><SortCriteria></SortCriteria>"
        ),
        user_agent,
    )
}

fn messages_of(messages: &Arc<Mutex<Vec<String>>>) -> Vec<String> {
    messages.lock().unwrap().clone()
}

#[test]
fn actividad_browse_registra_carpeta_y_reproductor() {
    let temp = tempfile::tempdir().unwrap();
    let media = temp.path().join("Peliculas");
    write_file(&media.join("Dune.mp4"), &vec![7u8; 1000]);
    write_file(&media.join("song.mp3"), b"audio");
    write_file(&media.join("cover.jpg"), b"imagen");
    let activity_dir = temp.path().join("activity");
    let messages: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let (_seconds, clock) = fake_clock(1_800_000_000);
    let server = activity_server(
        std::slice::from_ref(&media),
        &activity_dir,
        clock,
        &messages,
    );
    let port = server.port();
    let root_id = server
        .library_snapshot()
        .get_children(ROOT_OBJECT_ID)
        .unwrap()
        .into_iter()
        .find(|entry| entry.title == "Peliculas")
        .unwrap()
        .id;

    // Primera página de la carpeta con un Player conocido.
    let first = browse_as(port, &root_id, "BrowseDirectChildren", 0, PLAYER_UA);
    assert_eq!(first.status, 200);
    let folder_message = format!("Hisense 65A6 abrió {} (3 de 3)", media.to_string_lossy());
    assert!(
        messages_of(&messages).contains(&folder_message),
        "mensajes: {:?}",
        messages_of(&messages)
    );
    let snapshot = server.activity_snapshot();
    assert!(snapshot.watching_now.is_empty());
    assert!(snapshot.continue_watching.is_empty());
    assert_eq!(snapshot.known_players.len(), 1);
    let player = &snapshot.known_players[0];
    assert_eq!(player.key, "player|4f1ca92e");
    assert_eq!(player.kind, "VibeDlnaPlayer");
    assert_eq!(player.player_id.as_deref(), Some("4f1ca92e"));
    assert_eq!(player.name, "VibeDLNA Player · Hisense 65A6");
    assert_eq!(player.model.as_deref(), Some("Hisense 65A6"));
    assert_eq!(player.device_name.as_deref(), Some("Living"));
    assert_eq!(player.ip, "127.0.0.1");
    assert_eq!(
        player.last_seen,
        Utc.timestamp_opt(1_800_000_000, 0).unwrap()
    );

    let folder_count = || {
        messages_of(&messages)
            .iter()
            .filter(|message| message.contains(" abrió "))
            .count()
    };
    assert_eq!(folder_count(), 1);

    // Página 2, metadata, raíz y acciones sin Browse no generan frase de carpeta.
    assert_eq!(
        browse_as(port, &root_id, "BrowseDirectChildren", 1, PLAYER_UA).status,
        200
    );
    assert_eq!(
        browse_as(port, &root_id, "BrowseMetadata", 0, PLAYER_UA).status,
        200
    );
    assert_eq!(
        browse_as(port, ROOT_OBJECT_ID, "BrowseDirectChildren", 0, PLAYER_UA).status,
        200
    );
    assert_eq!(folder_count(), 1);
    assert_eq!(server.activity_snapshot().known_players.len(), 1);

    // Otra acción SOAP (GetSystemUpdateID) con VLC: nota al reproductor, sin frase.
    let system = soap_with_agent(
        port,
        "/ContentDirectory/control",
        "GetSystemUpdateID",
        CONTENT_DIRECTORY,
        "",
        VLC_UA,
    );
    assert_eq!(system.status, 200);
    assert_eq!(folder_count(), 1);
    let players = server.activity_snapshot().known_players;
    assert_eq!(players.len(), 2);
    assert!(
        players
            .iter()
            .any(|player| player.key == "Vlc|127.0.0.1" && player.name == "VLC 3.0.18")
    );

    // ConnectionManager no alimenta reproductores ni el registro.
    let message_count = messages_of(&messages).len();
    let cm = soap_with_agent(
        port,
        "/ConnectionManager/control",
        "GetProtocolInfo",
        CONNECTION_MANAGER,
        "",
        "Mozilla/5.0",
    );
    assert_eq!(cm.status, 200);
    assert_eq!(server.activity_snapshot().known_players.len(), 2);
    assert_eq!(messages_of(&messages).len(), message_count);

    // XML inválido: HTTP 500 + SOAP 501; no se registra identidad ni mensaje.
    let invalid_agent = "VibeDLNA-Player/2.0 (Bad; X; id=00000000)";
    let invalid = request(
        port,
        "POST",
        "/ContentDirectory/control",
        &[
            (
                "SOAPACTION",
                "\"urn:schemas-upnp-org:service:ContentDirectory:1#Browse\"",
            ),
            ("Content-Type", "text/xml; charset=utf-8"),
            ("User-Agent", invalid_agent),
        ],
        b"<no-es-xml",
    );
    assert_eq!(invalid.status, 500);
    assert_eq!(server.activity_snapshot().known_players.len(), 2);
    assert_eq!(messages_of(&messages).len(), message_count);
}

#[test]
fn actividad_video_viendo_seguir_viendo_416_y_persistencia() {
    let temp = tempfile::tempdir().unwrap();
    let media = temp.path().join("Peliculas");
    write_file(&media.join("Dune.mp4"), &vec![9u8; 1000]);
    write_file(&media.join("song.mp3"), &vec![3u8; 100]);
    write_file(&media.join("cover.jpg"), b"imagen");
    let activity_dir = temp.path().join("activity");
    let messages: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let (clock_seconds, clock) = fake_clock(1_800_000_000);
    let mut server = activity_server(
        std::slice::from_ref(&media),
        &activity_dir,
        clock,
        &messages,
    );
    let port = server.port();
    let library = server.library_snapshot();
    let dune_id = entry_id_by_title(&library, "Dune");
    let song_id = entry_id_by_title(&library, "song");
    let cover_id = entry_id_by_title(&library, "cover");
    let dune_path = media.join("Dune.mp4");
    let dune_url = format!("/media/{}/Dune.mp4", escape_data_string(&dune_id));
    let t0 = Utc.timestamp_opt(1_800_000_000, 0).unwrap();

    let response = request(
        port,
        "GET",
        &dune_url,
        &[("User-Agent", PLAYER_UA), ("Range", "bytes=500-999")],
        &[],
    );
    assert_eq!(response.status, 206);
    let snapshot = server.activity_snapshot();
    assert_eq!(snapshot.known_players.len(), 1);
    let watching = &snapshot.watching_now;
    assert_eq!(watching.len(), 1);
    assert_eq!(watching[0].client_name, "Hisense 65A6");
    assert_eq!(watching[0].client_key, "player|4f1ca92e");
    assert_eq!(
        watching[0].client_display_name,
        "VibeDLNA Player · Hisense 65A6"
    );
    assert_eq!(watching[0].file_path, dune_path.to_string_lossy());
    assert_eq!(watching[0].title, "Dune");
    assert_eq!(watching[0].percent, 50.0);
    assert_eq!(watching[0].position_ms, None);
    assert_eq!(watching[0].duration_ms, None);
    assert_eq!(watching[0].last_seen, t0);
    let resume = &snapshot.continue_watching;
    assert_eq!(resume.len(), 1);
    assert_eq!(resume[0].player_id, "4f1ca92e");
    assert_eq!(resume[0].player_name, "Hisense 65A6");
    assert_eq!(resume[0].file_path, dune_path.to_string_lossy());
    assert_eq!(resume[0].title, "Dune");
    assert_eq!(resume[0].percent, 50.0);
    assert_eq!(resume[0].position_ms, None);
    assert_eq!(resume[0].duration_ms, None);
    assert_eq!(resume[0].updated_at, t0);
    assert!(activity_dir.join("seguir-viendo.json").is_file());
    assert!(activity_dir.join("reproductores.json").is_file());
    assert!(
        messages_of(&messages)
            .iter()
            .any(|message| message == "Hisense 65A6 reproduce Dune")
    );

    let reproduce_count = || {
        messages_of(&messages)
            .iter()
            .filter(|message| message.contains(" reproduce "))
            .count()
    };
    assert_eq!(reproduce_count(), 1);

    // Dentro de los 60 s no se repite la frase; un GET sin rango vuelve al 0 %.
    clock_seconds.store(1_800_000_005, Ordering::SeqCst);
    let second = request(
        port,
        "GET",
        &dune_url,
        &[("User-Agent", PLAYER_UA), ("Range", "bytes=0-99")],
        &[],
    );
    assert_eq!(second.status, 206);
    let snapshot = server.activity_snapshot();
    assert_eq!(snapshot.watching_now[0].percent, 0.0);
    assert_eq!(snapshot.continue_watching[0].percent, 0.0);
    assert_eq!(reproduce_count(), 1);

    // A los 16 s del último GET ya no está "viendo"; a los 61 s se abre grupo nuevo.
    clock_seconds.store(1_800_000_021, Ordering::SeqCst);
    assert!(server.activity_snapshot().watching_now.is_empty());
    assert_eq!(server.activity_snapshot().continue_watching.len(), 1);
    clock_seconds.store(1_800_000_066, Ordering::SeqCst);
    let third = request(
        port,
        "GET",
        &dune_url,
        &[("User-Agent", PLAYER_UA), ("Range", "bytes=960-999")],
        &[],
    );
    assert_eq!(third.status, 206);
    let snapshot = server.activity_snapshot();
    assert_eq!(reproduce_count(), 2);
    assert_eq!(snapshot.watching_now.len(), 1);
    assert_eq!(snapshot.watching_now[0].percent, 96.0);
    assert_eq!(
        snapshot.watching_now[0].last_seen,
        Utc.timestamp_opt(1_800_000_066, 0).unwrap()
    );
    assert!(
        snapshot.continue_watching.is_empty(),
        "más del 95 % quita la entrada de seguir viendo"
    );
    let resume_text = fs::read_to_string(activity_dir.join("seguir-viendo.json")).unwrap();
    assert_eq!(
        serde_json::from_str::<Vec<serde_json::Value>>(&resume_text)
            .unwrap()
            .len(),
        0
    );

    // 416: frase y reproductor actualizado, sin tocar "viendo" ni "seguir viendo".
    clock_seconds.store(1_800_000_067, Ordering::SeqCst);
    let out_of_range = request(
        port,
        "GET",
        &dune_url,
        &[("User-Agent", PLAYER_UA), ("Range", "bytes=5000-6000")],
        &[],
    );
    assert_eq!(out_of_range.status, 416);
    assert!(
        messages_of(&messages)
            .iter()
            .any(|message| message
                == "Hisense 65A6 pidió un rango fuera del archivo · Dune.mp4 (416)")
    );
    let snapshot = server.activity_snapshot();
    assert_eq!(snapshot.watching_now.len(), 1);
    assert_eq!(snapshot.watching_now[0].percent, 96.0);
    assert_eq!(
        snapshot.watching_now[0].last_seen,
        Utc.timestamp_opt(1_800_000_066, 0).unwrap()
    );
    assert_eq!(
        snapshot.known_players[0].last_seen,
        Utc.timestamp_opt(1_800_000_067, 0).unwrap()
    );

    // HEAD de vídeo, GET de audio y GET de imagen solo actualizan el reproductor.
    let head = request(port, "HEAD", &dune_url, &[("User-Agent", PLAYER_UA)], &[]);
    assert_eq!(head.status, 200);
    clock_seconds.store(1_800_000_068, Ordering::SeqCst);
    let audio = request(
        port,
        "GET",
        &format!("/media/{}/song.mp3", escape_data_string(&song_id)),
        &[("User-Agent", PLAYER_UA), ("Range", "bytes=0-9")],
        &[],
    );
    assert_eq!(audio.status, 206);
    clock_seconds.store(1_800_000_069, Ordering::SeqCst);
    let image = request(
        port,
        "GET",
        &format!("/media/{}/cover.jpg", escape_data_string(&cover_id)),
        &[("User-Agent", PLAYER_UA)],
        &[],
    );
    assert_eq!(image.status, 200);
    let snapshot = server.activity_snapshot();
    assert_eq!(snapshot.watching_now.len(), 1);
    assert_eq!(snapshot.watching_now[0].title, "Dune");
    assert_eq!(
        snapshot.watching_now[0].last_seen,
        Utc.timestamp_opt(1_800_000_066, 0).unwrap()
    );
    assert!(snapshot.continue_watching.is_empty());

    // VLC y un cliente sin UA entran en "viendo" y en reproductores, no en seguir viendo.
    clock_seconds.store(1_800_000_070, Ordering::SeqCst);
    let vlc = request(
        port,
        "GET",
        &dune_url,
        &[("User-Agent", VLC_UA), ("Range", "bytes=100-199")],
        &[],
    );
    assert_eq!(vlc.status, 206);
    clock_seconds.store(1_800_000_071, Ordering::SeqCst);
    let anonymous = request(port, "GET", &dune_url, &[("Range", "bytes=0-99")], &[]);
    assert_eq!(anonymous.status, 206);
    let snapshot = server.activity_snapshot();
    assert_eq!(snapshot.watching_now.len(), 3);
    assert_eq!(snapshot.watching_now[0].client_key, "Desconocido|127.0.0.1");
    assert_eq!(snapshot.watching_now[0].client_name, "127.0.0.1");
    assert_eq!(
        snapshot.watching_now[0].client_display_name,
        "Reproductor en 127.0.0.1"
    );
    assert_eq!(snapshot.watching_now[1].client_name, "VLC");
    assert_eq!(snapshot.watching_now[1].client_key, "Vlc|127.0.0.1");
    assert_eq!(snapshot.watching_now[1].client_display_name, "VLC 3.0.18");
    assert_eq!(snapshot.watching_now[1].percent, 10.0);
    assert!(snapshot.continue_watching.is_empty());
    let all_messages = messages_of(&messages);
    assert!(all_messages.iter().any(|m| m == "VLC reproduce Dune"));
    assert!(all_messages.iter().any(|m| m == "127.0.0.1 reproduce Dune"));
    assert_eq!(snapshot.known_players.len(), 3);
    let kinds: Vec<&str> = snapshot
        .known_players
        .iter()
        .map(|player| player.kind.as_str())
        .collect();
    assert!(kinds.contains(&"Desconocido"));
    assert!(kinds.contains(&"Vlc"));
    assert!(kinds.contains(&"VibeDlnaPlayer"));

    // Parada: se guardan reproductores (con LastSeen actualizado) y seguir viendo.
    server.stop();
    let players_text = fs::read_to_string(activity_dir.join("reproductores.json")).unwrap();
    let stored: Vec<serde_json::Value> = serde_json::from_str(&players_text).unwrap();
    assert_eq!(stored.len(), 3);
    let stored_player = stored
        .iter()
        .find(|value| value["Key"] == "player|4f1ca92e")
        .expect("player persistido");
    assert_eq!(stored_player["Kind"], "VibeDlnaPlayer");
    assert_eq!(stored_player["Ip"], "127.0.0.1");
    assert!(
        stored_player["LastSeen"]
            .as_str()
            .unwrap()
            .starts_with("2027-01-15T08:01:09")
    );
    assert!(
        stored
            .iter()
            .any(|value| value["Key"] == "Vlc|127.0.0.1" && value["PlayerId"].is_null())
    );
    assert!(
        stored
            .iter()
            .any(|value| value["Key"] == "Desconocido|127.0.0.1" && value["Kind"] == "Desconocido")
    );
    let resume_text = fs::read_to_string(activity_dir.join("seguir-viendo.json")).unwrap();
    assert!(
        serde_json::from_str::<Vec<serde_json::Value>>(&resume_text)
            .unwrap()
            .is_empty()
    );

    // Un servidor nuevo sobre la misma carpeta conserva reproductores, no "viendo".
    let (_seconds2, clock2) = fake_clock(1_800_000_100);
    let restarted_messages: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let mut restarted = activity_server(
        std::slice::from_ref(&media),
        &activity_dir,
        clock2,
        &restarted_messages,
    );
    let snapshot = restarted.activity_snapshot();
    assert!(snapshot.watching_now.is_empty());
    assert!(snapshot.continue_watching.is_empty());
    assert_eq!(snapshot.known_players.len(), 3);
    restarted.stop();
}

#[test]
fn actividad_persiste_seguir_viendo_entre_arranques() {
    let temp = tempfile::tempdir().unwrap();
    let media = temp.path().join("Peliculas");
    write_file(&media.join("Dune.mp4"), &vec![5u8; 1000]);
    let activity_dir = temp.path().join("activity");
    let messages: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let (_seconds, clock) = fake_clock(1_800_000_000);
    let mut server = activity_server(
        std::slice::from_ref(&media),
        &activity_dir,
        clock,
        &messages,
    );
    let port = server.port();
    let dune_id = entry_id_by_title(&server.library_snapshot(), "Dune");
    let response = request(
        port,
        "GET",
        &format!("/media/{}/Dune.mp4", escape_data_string(&dune_id)),
        &[("User-Agent", PLAYER_UA), ("Range", "bytes=500-999")],
        &[],
    );
    assert_eq!(response.status, 206);
    server.stop();

    let resume_text = fs::read_to_string(activity_dir.join("seguir-viendo.json")).unwrap();
    assert!(resume_text.contains("\"PlayerId\": \"4f1ca92e\""));
    assert!(resume_text.contains("\"Percent\": 50.0"));

    let (_seconds2, clock2) = fake_clock(1_800_000_010);
    let messages2: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let mut restarted = activity_server(
        std::slice::from_ref(&media),
        &activity_dir,
        clock2,
        &messages2,
    );
    let snapshot = restarted.activity_snapshot();
    assert!(snapshot.watching_now.is_empty());
    assert_eq!(snapshot.continue_watching.len(), 1);
    assert_eq!(snapshot.continue_watching[0].title, "Dune");
    assert_eq!(snapshot.continue_watching[0].percent, 50.0);
    assert_eq!(snapshot.known_players.len(), 1);
    restarted.stop();
}

#[test]
fn actividad_usa_duracion_y_calidad_de_la_cache_sin_medir_en_la_peticion() {
    let temp = tempfile::tempdir().unwrap();
    let media = temp.path().join("Peliculas");
    write_file(&media.join("Dune.mp4"), &vec![1u8; 1000]);
    let cache_dir = temp.path().join("cache");
    let activity_dir = temp.path().join("activity");
    let provider = Arc::new(ImmediateThumbProvider {
        calls: AtomicUsize::new(0),
    });
    let probe = Arc::new(FixedProbe {
        calls: AtomicUsize::new(0),
        outcome: hevc_probe(),
    });
    let messages: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let collector = Arc::clone(&messages);
    let (_seconds, clock) = fake_clock(1_800_000_000);
    let mut config = DlnaConfig::new(
        vec![media.clone()],
        "VibeDLNA Actividad Caché",
        UUID,
        0,
        ShareOptions::default(),
    );
    config.enable_ssdp = false;
    config.local_ip = Some(std::net::Ipv4Addr::LOCALHOST);
    config.thumbnail_cache_dir = Some(cache_dir.clone());
    config.thumbnail_provider = Some(provider.clone());
    config.media_probe = Some(probe.clone());
    config.activity_dir = Some(activity_dir.clone());
    config.activity_clock = Some(clock);
    config.on_message = Some(Arc::new(move |message| {
        collector.lock().unwrap().push(message);
    }));
    let mut server = DlnaServer::start(config).expect("servidor con caché y actividad");
    let port = server.port();
    let dune_id = entry_id_by_title(&server.library_snapshot(), "Dune");
    let dune_hash = ThumbnailCache::compute_checksum(&media.join("Dune.mp4")).unwrap();
    assert!(
        wait_until(Duration::from_secs(6), || {
            cache_dir.join(format!("{dune_hash}.jpg")).is_file()
        }),
        "el calentamiento debe medir antes de generar el JPG"
    );
    assert_eq!(probe.calls.load(Ordering::SeqCst), 1);

    let response = request(
        port,
        "GET",
        &format!("/media/{}/Dune.mp4", escape_data_string(&dune_id)),
        &[("User-Agent", PLAYER_UA), ("Range", "bytes=500-999")],
        &[],
    );
    assert_eq!(response.status, 206);
    let snapshot = server.activity_snapshot();
    let watching = &snapshot.watching_now[0];
    assert_eq!(watching.percent, 50.0);
    assert_eq!(watching.position_ms, Some(1_861_725));
    assert_eq!(watching.duration_ms, Some(3_723_450));
    let resume = &snapshot.continue_watching[0];
    assert_eq!(resume.percent, 50.0);
    assert_eq!(resume.position_ms, Some(1_861_725));
    assert_eq!(resume.duration_ms, Some(3_723_450));
    assert!(
        messages_of(&messages)
            .iter()
            .any(|message| message == "Hisense 65A6 reproduce Dune (1080p HEVC)")
    );
    assert_eq!(
        probe.calls.load(Ordering::SeqCst),
        1,
        "la petición HTTP usa la caché y no vuelve a medir"
    );
    assert_eq!(
        provider.calls.load(Ordering::SeqCst),
        1,
        "la petición HTTP no regenera la miniatura"
    );
    server.stop();
}
