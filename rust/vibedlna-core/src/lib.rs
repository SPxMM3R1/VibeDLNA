//! Núcleo sin interfaz de VibeDLNA.
//!
//! Esta primera fase concentra lo que puede probarse sin ventana ni red:
//! configuración local, tipos de medios admitidos, escaneo de la biblioteca
//! e identificadores estables del contrato DLNA/UPnP.

pub mod activity_log;
pub mod app_log;
pub mod catalog;
pub mod client_identity;
pub mod dlna_server;
pub mod dlna_xml;
pub mod http;
pub mod library;
pub mod media;
pub mod media_description;
pub mod settings;
pub mod ssdp;
pub mod thumbnail;
pub mod viewing;
pub mod warmup;
pub mod watcher;
pub mod windows_media;
pub mod windows_thumbnail;
