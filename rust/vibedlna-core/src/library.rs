//! Biblioteca de medios: escaneo de solo lectura, recuentos e identificadores
//! estables compatibles con el contrato DLNA/UPnP.
//!
//! Los IDs siguen el contrato del reproductor:
//! - `0`: raíz virtual «Bibliotecas».
//! - `R:<key>`: carpeta compartida.
//! - `D:<base64url>` / `F:<base64url>`: carpeta/archivo con `{rootKey}|{ruta relativa}`.
//! - `rootKey`: SHA-256 de la ruta completa normalizada en mayúsculas, primeros
//!   8 bytes en hexadecimal minúscula (16 caracteres).

use crate::media::{MediaKind, media_type_for_path};
use crate::settings::AppSettings;
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use sha2::{Digest, Sha256};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShareOptions {
    pub videos: bool,
    pub audio: bool,
    pub images: bool,
}

impl Default for ShareOptions {
    fn default() -> Self {
        Self {
            videos: true,
            audio: true,
            images: true,
        }
    }
}

impl ShareOptions {
    pub fn from_settings(settings: &AppSettings) -> Self {
        Self {
            videos: settings.share_videos,
            audio: settings.share_audio,
            images: settings.share_images,
        }
    }

    pub fn allows(&self, kind: MediaKind) -> bool {
        match kind {
            MediaKind::Video => self.videos,
            MediaKind::Audio => self.audio,
            MediaKind::Image => self.images,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LibraryCounts {
    pub videos: usize,
    pub audio: usize,
    pub images: usize,
    pub bytes: u64,
    /// Subcarpetas o entradas que no se pudieron leer. Se informa para no
    /// presentar un recuento parcial como si fuera completo.
    pub skipped: usize,
}

impl LibraryCounts {
    pub fn total_items(&self) -> usize {
        self.videos + self.audio + self.images
    }

    pub fn add(&mut self, other: &Self) {
        self.videos += other.videos;
        self.audio += other.audio;
        self.images += other.images;
        self.bytes = self.bytes.saturating_add(other.bytes);
        self.skipped += other.skipped;
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FolderScan {
    pub path: PathBuf,
    pub key: String,
    pub name: String,
    pub available: bool,
    pub counts: LibraryCounts,
    pub issue: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LibraryScan {
    pub folders: Vec<FolderScan>,
    pub totals: LibraryCounts,
}

impl LibraryScan {
    pub fn shared_folder_count(&self) -> usize {
        self.folders.len()
    }

    pub fn available_folder_count(&self) -> usize {
        self.folders
            .iter()
            .filter(|folder| folder.available)
            .count()
    }
}

/// Escanea todas las carpetas configuradas. Nunca abre archivos de medios: solo
/// lista directorios y consulta metadatos para el tamaño.
pub fn scan_library(folders: &[PathBuf], options: ShareOptions) -> LibraryScan {
    let mut scans = Vec::with_capacity(folders.len());
    let mut totals = LibraryCounts::default();
    for folder in folders {
        let scan = scan_folder(folder, options);
        totals.add(&scan.counts);
        scans.push(scan);
    }
    LibraryScan {
        folders: scans,
        totals,
    }
}

/// Escanea una carpeta compartida recursivamente, sin seguir enlaces ni puntos
/// de unión para evitar bucles. Las carpetas ilegibles se omiten y se cuentan.
pub fn scan_folder(folder: &Path, options: ShareOptions) -> FolderScan {
    let name = folder_name(folder);
    let key = root_key(folder);
    let mut scan = FolderScan {
        path: folder.to_path_buf(),
        key,
        name,
        available: false,
        counts: LibraryCounts::default(),
        issue: None,
    };

    if folder.as_os_str().is_empty() {
        scan.issue = Some("Ruta vacía".into());
        return scan;
    }

    match fs::metadata(folder) {
        Ok(metadata) if metadata.is_dir() => {}
        Ok(_) => {
            scan.issue = Some("No es una carpeta".into());
            return scan;
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            scan.issue = Some("No se encontró la carpeta".into());
            return scan;
        }
        Err(error) if error.kind() == std::io::ErrorKind::PermissionDenied => {
            scan.issue = Some("Sin permiso para leer la carpeta".into());
            return scan;
        }
        Err(_) => {
            scan.issue = Some("No se pudo leer la carpeta".into());
            return scan;
        }
    }

    let root_entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(error) => {
            scan.issue = Some(read_error_message(&error));
            return scan;
        }
    };

    scan.available = true;
    let mut stack = vec![root_entries];
    while let Some(entries) = stack.pop() {
        for entry in entries {
            let entry = match entry {
                Ok(entry) => entry,
                Err(_) => {
                    scan.counts.skipped += 1;
                    continue;
                }
            };
            let path = entry.path();
            let metadata = match fs::symlink_metadata(&path) {
                Ok(metadata) => metadata,
                Err(_) => {
                    scan.counts.skipped += 1;
                    continue;
                }
            };
            let file_type = metadata.file_type();
            if file_type.is_dir() {
                if is_link_or_reparse_dir(&metadata) {
                    continue;
                }
                match fs::read_dir(&path) {
                    Ok(entries) => stack.push(entries),
                    Err(_) => scan.counts.skipped += 1,
                }
            } else if file_type.is_file() {
                // Los archivos con atributo reparse (por ejemplo, marcadores de
                // OneDrive Files On-Demand) se cuentan: no son enlaces. Los
                // enlaces simbólicos de archivo no entran aquí porque
                // `is_file()` es falso para ellos.
                if let Some(media) = media_type_for_path(&path) {
                    if options.allows(media.kind) {
                        match media.kind {
                            MediaKind::Video => scan.counts.videos += 1,
                            MediaKind::Audio => scan.counts.audio += 1,
                            MediaKind::Image => scan.counts.images += 1,
                        }
                        scan.counts.bytes = scan.counts.bytes.saturating_add(metadata.len());
                    }
                }
            }
        }
    }
    scan
}

pub(crate) fn folder_name(folder: &Path) -> String {
    folder
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| folder.to_string_lossy().into_owned())
}

fn read_error_message(error: &std::io::Error) -> String {
    match error.kind() {
        std::io::ErrorKind::NotFound => "No se encontró la carpeta".to_string(),
        std::io::ErrorKind::PermissionDenied => "Sin permiso para leer la carpeta".to_string(),
        _ => "No se pudo leer la carpeta".to_string(),
    }
}

/// Solo se omiten enlaces y directorios con punto de reparse (symlinks,
/// junctions y uniones). Los archivos con reparse (OneDrive) sí se cuentan.
pub(crate) fn is_link_or_reparse_dir(metadata: &fs::Metadata) -> bool {
    if metadata.file_type().is_symlink() {
        return true;
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x0400;
        if metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return true;
        }
    }
    false
}

/// Normaliza la ruta como lo hace el contrato: ruta absoluta, sin `\\?\`,
/// separadores `\`, sin separador final salvo en una raíz, y en mayúsculas.
pub fn normalize_root_path(path: &Path) -> String {
    let absolute = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
    let text = absolute.to_string_lossy();
    let mut normalized = strip_verbatim_prefix(&text).replace('/', "\\");
    while normalized.ends_with('\\') && !is_filesystem_root(&normalized) {
        normalized.pop();
    }
    normalized.to_uppercase()
}

fn strip_verbatim_prefix(path: &str) -> String {
    if let Some(rest) = path.strip_prefix(r"\\?\UNC\") {
        format!(r"\\{rest}")
    } else if let Some(rest) = path.strip_prefix(r"\\?\") {
        rest.to_string()
    } else {
        path.to_string()
    }
}

fn is_filesystem_root(path: &str) -> bool {
    let bytes = path.as_bytes();
    if bytes.len() == 3 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' && bytes[2] == b'\\' {
        return true;
    }
    // UNC: \\servidor\recurso (sin componentes adicionales).
    if let Some(rest) = path.strip_prefix(r"\\") {
        let mut parts = rest.split('\\');
        let server = parts.next().unwrap_or_default();
        let share = parts.next().unwrap_or_default();
        return parts.next().is_none() && !server.is_empty() && !share.is_empty();
    }
    false
}

/// Primera mitad de SHA-256 (8 bytes) de la ruta normalizada, en hex minúscula.
pub fn root_key(path: &Path) -> String {
    let normalized = normalize_root_path(path);
    let digest = Sha256::digest(normalized.as_bytes());
    let mut key = String::with_capacity(16);
    for byte in &digest[..8] {
        let _ = write!(key, "{byte:02x}");
    }
    key
}

pub fn root_object_id(key: &str) -> String {
    format!("R:{key}")
}

/// Codifica una carpeta o archivo. La ruta relativa se guarda tal cual (en
/// Windows, con `\`), separada de la clave de raíz por `|`.
pub fn encode_entry_id(is_directory: bool, root_key: &str, relative_path: &str) -> String {
    let payload = format!("{root_key}|{relative_path}");
    let encoded = URL_SAFE_NO_PAD.encode(payload.as_bytes());
    if is_directory {
        format!("D:{encoded}")
    } else {
        format!("F:{encoded}")
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryId {
    Root {
        key: String,
    },
    Directory {
        root_key: String,
        relative_path: String,
    },
    File {
        root_key: String,
        relative_path: String,
    },
}

impl EntryId {
    pub fn root_key(&self) -> Option<&str> {
        match self {
            Self::Root { key } => Some(key),
            Self::Directory { root_key, .. } | Self::File { root_key, .. } => Some(root_key),
        }
    }

    pub fn relative_path(&self) -> Option<&str> {
        match self {
            Self::Root { .. } => None,
            Self::Directory { relative_path, .. } | Self::File { relative_path, .. } => {
                Some(relative_path)
            }
        }
    }
}

pub fn decode_entry_id(object_id: &str) -> Option<EntryId> {
    if let Some(key) = object_id.strip_prefix("R:") {
        if key.is_empty() {
            return None;
        }
        return Some(EntryId::Root {
            key: key.to_string(),
        });
    }

    let (prefix, encoded) = object_id.split_once(':')?;
    let is_directory = match prefix {
        "D" => true,
        "F" => false,
        _ => return None,
    };
    let bytes = URL_SAFE_NO_PAD.decode(encoded).ok()?;
    let payload = String::from_utf8(bytes).ok()?;
    let (root_key, relative_path) = payload.split_once('|')?;
    if root_key.is_empty() || relative_path.is_empty() {
        return None;
    }
    if is_directory {
        Some(EntryId::Directory {
            root_key: root_key.to_string(),
            relative_path: relative_path.to_string(),
        })
    } else {
        Some(EntryId::File {
            root_key: root_key.to_string(),
            relative_path: relative_path.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write as _;

    fn write_file(path: &Path, contents: &[u8]) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        let mut file = fs::File::create(path).unwrap();
        file.write_all(contents).unwrap();
    }

    #[test]
    fn clave_de_raiz_coincide_con_el_vector_del_contrato() {
        // SHA-256("D:\\MULTIMEDIA")[..8] en hex.
        assert_eq!(root_key(Path::new(r"D:\MULTIMEDIA")), "8369d9d881bdf505");
        assert_eq!(root_key(Path::new("d:/multimedia/")), "8369d9d881bdf505");
        assert_eq!(
            normalize_root_path(Path::new(r"D:\MULTIMEDIA\")),
            r"D:\MULTIMEDIA"
        );
        assert_eq!(normalize_root_path(Path::new(r"D:\")), r"D:\");
    }

    #[test]
    fn ids_coinciden_con_el_contrato_y_hacen_ida_y_vuelta() {
        let key = "0123456789abcdef";
        let file = encode_entry_id(false, key, r"Videos\demo.mp4");
        assert_eq!(file, "F:MDEyMzQ1Njc4OWFiY2RlZnxWaWRlb3NcZGVtby5tcDQ");
        assert_eq!(
            decode_entry_id(&file),
            Some(EntryId::File {
                root_key: key.into(),
                relative_path: r"Videos\demo.mp4".into()
            })
        );

        let directory = encode_entry_id(true, key, r"Videos\Series");
        assert_eq!(
            decode_entry_id(&directory),
            Some(EntryId::Directory {
                root_key: key.into(),
                relative_path: r"Videos\Series".into()
            })
        );
        assert_eq!(root_object_id(key), "R:0123456789abcdef");
        assert_eq!(
            decode_entry_id("R:0123456789abcdef"),
            Some(EntryId::Root { key: key.into() })
        );
    }

    #[test]
    fn rechaza_ids_invalidos() {
        for invalid in ["", "0", "R:", "X:abc", "D:", "F:@@@", "D:bm9waXBl"] {
            assert!(
                decode_entry_id(invalid).is_none(),
                "debería rechazar {invalid:?}"
            );
        }
    }

    #[test]
    fn acepta_las_claves_numericas_heredadas() {
        // El contrato exige que R:0 y 0|ruta sigan resolviendo mientras la lista no cambie.
        // El decodificador conserva la clave tal cual; la resolución a la raíz actual se hará
        // en el servidor de la fase 2.
        assert_eq!(
            decode_entry_id("R:0"),
            Some(EntryId::Root { key: "0".into() })
        );
        let legacy = URL_SAFE_NO_PAD.encode(r"0|Videos\demo.mp4");
        assert_eq!(
            decode_entry_id(&format!("F:{legacy}")),
            Some(EntryId::File {
                root_key: "0".into(),
                relative_path: r"Videos\demo.mp4".into()
            })
        );
    }

    #[test]
    fn escanea_recursivo_y_cuenta_por_tipo() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("Media");
        write_file(&root.join("a.mp4"), b"12345");
        write_file(&root.join("b.MKV"), b"123");
        write_file(&root.join("c.mp3"), b"1234567");
        write_file(&root.join("d.jpg"), b"12");
        write_file(&root.join("notas.txt"), b"ignorado");
        write_file(&root.join(r"Series\ep1.mkv"), b"1234");
        write_file(&root.join(r"Series\cover.png"), b"1");

        let scan = scan_folder(&root, ShareOptions::default());
        assert!(scan.available);
        assert_eq!(scan.issue, None);
        assert_eq!(scan.name, "Media");
        assert_eq!(scan.key, root_key(&root));
        assert_eq!(scan.counts.videos, 3);
        assert_eq!(scan.counts.audio, 1);
        assert_eq!(scan.counts.images, 2);
        assert_eq!(scan.counts.skipped, 0);
        assert_eq!(scan.counts.total_items(), 6);
        assert_eq!(scan.counts.bytes, 5 + 3 + 7 + 2 + 4 + 1);
        assert_eq!(
            scan.counts.videos + scan.counts.audio + scan.counts.images,
            6
        );
    }

    #[test]
    fn respeta_los_filtros_de_tipo() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("Media");
        write_file(&root.join("a.mp4"), b"1");
        write_file(&root.join("c.mp3"), b"1");
        write_file(&root.join("d.jpg"), b"1");

        let only_video = ShareOptions {
            videos: true,
            audio: false,
            images: false,
        };
        let scan = scan_folder(&root, only_video);
        assert_eq!(scan.counts.videos, 1);
        assert_eq!(scan.counts.audio, 0);
        assert_eq!(scan.counts.images, 0);
        assert_eq!(scan.counts.bytes, 1);
        assert_eq!(scan.counts.total_items(), 1);
        assert!(
            !ShareOptions::from_settings(&AppSettings {
                share_audio: false,
                ..AppSettings::default()
            })
            .allows(MediaKind::Audio)
        );
    }

    #[test]
    fn agrega_varias_carpetas_y_marca_las_ausentes() {
        let temp = tempfile::tempdir().unwrap();
        let first = temp.path().join("Peliculas");
        let second = temp.path().join("Musica");
        write_file(&first.join("uno.mp4"), b"12");
        write_file(&second.join("dos.flac"), b"3456");
        let missing = temp.path().join("NoExiste");
        let library = scan_library(
            &[first.clone(), missing.clone(), second.clone()],
            ShareOptions::default(),
        );

        assert_eq!(library.shared_folder_count(), 3);
        assert_eq!(library.available_folder_count(), 2);
        assert_eq!(library.totals.videos, 1);
        assert_eq!(library.totals.audio, 1);
        assert_eq!(library.totals.total_items(), 2);
        assert_eq!(library.totals.bytes, 6);

        assert_eq!(library.folders[0].name, "Peliculas");
        assert!(library.folders[0].available);
        assert_eq!(library.folders[1].name, "NoExiste");
        assert!(!library.folders[1].available);
        assert!(library.folders[1].issue.is_some());
        assert_eq!(library.folders[1].counts, LibraryCounts::default());
        assert_eq!(library.folders[2].name, "Musica");
    }

    #[test]
    fn una_carpeta_inexistente_no_es_un_error_fatal() {
        let temp = tempfile::tempdir().unwrap();
        let missing = temp.path().join("NoExiste");
        let scan = scan_folder(&missing, ShareOptions::default());
        assert!(!scan.available);
        assert_eq!(scan.issue.as_deref(), Some("No se encontró la carpeta"));
        assert_eq!(scan.counts.total_items(), 0);
        assert_eq!(scan.key, root_key(&missing));
    }

    #[test]
    fn no_sigue_enlaces_de_carpeta() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().join("Media");
        write_file(&root.join("real.mp4"), b"1");
        let outside = temp.path().join("Fuera");
        write_file(&outside.join("ajeno.mp4"), b"1");
        let link = root.join("enlace");

        #[cfg(windows)]
        let linked = {
            // Sin privilegios de desarrollador los symlinks pueden fallar, pero
            // los puntos de unión (junctions) se pueden crear sin elevación.
            let mut created = std::os::windows::fs::symlink_dir(&outside, &link).is_ok();
            if !created {
                created = std::process::Command::new("cmd")
                    .args(["/C", "mklink", "/J"])
                    .arg(&link)
                    .arg(&outside)
                    .output()
                    .is_ok_and(|output| output.status.success());
            }
            created
        };
        #[cfg(not(windows))]
        let linked = std::os::unix::fs::symlink(&outside, &link).is_ok();

        let scan = scan_folder(&root, ShareOptions::default());
        assert!(scan.available);
        assert_eq!(scan.counts.videos, 1);
        if linked {
            assert_eq!(scan.counts.skipped, 0);
            assert!(link.exists());
        }
    }

    #[test]
    fn un_archivo_como_raiz_no_es_una_carpeta() {
        let temp = tempfile::tempdir().unwrap();
        let file = temp.path().join("archivo.mp4");
        write_file(&file, b"1");
        let scan = scan_folder(&file, ShareOptions::default());
        assert!(!scan.available);
        assert_eq!(scan.issue.as_deref(), Some("No es una carpeta"));
        assert_eq!(scan.counts.total_items(), 0);
    }

    #[test]
    fn clasifica_errores_de_lectura_de_raiz() {
        use std::io::{Error, ErrorKind};
        assert_eq!(
            read_error_message(&Error::from(ErrorKind::NotFound)),
            "No se encontró la carpeta"
        );
        assert_eq!(
            read_error_message(&Error::from(ErrorKind::PermissionDenied)),
            "Sin permiso para leer la carpeta"
        );
        assert_eq!(
            read_error_message(&Error::other("boom")),
            "No se pudo leer la carpeta"
        );
    }

    #[test]
    fn biblioteca_vacia_es_valida() {
        let library = scan_library(&[], ShareOptions::default());
        assert!(library.folders.is_empty());
        assert_eq!(library.totals, LibraryCounts::default());
    }
}
