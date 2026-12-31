//! Vista de biblioteca para el servidor DLNA: resuelve objetos, hijos y
//! metadatos usando los IDs del contrato. Mantiene la semántica de
//! `DlnaContentLibrary` de WinForms (orden estable, claves numéricas heredadas,
//! contención de rutas) sin depender de la interfaz.

use crate::library::{
    EntryId, ShareOptions, decode_entry_id, encode_entry_id, folder_name, is_link_or_reparse_dir,
    root_key, scan_library,
};
use crate::media::{MediaKind, MediaTypeInfo, media_type_for_path};
use std::fmt;
use std::fs;
use std::path::{Component, Path, PathBuf};

pub const ROOT_OBJECT_ID: &str = "0";
const CONTAINER_CLASS: &str = "object.container.storageFolder";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogError {
    InvalidObjectId,
    RootNotFound,
    DirectoryNotFound(String),
    FileNotFound(String),
    OutsideRoot,
}

impl fmt::Display for CatalogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidObjectId => write!(f, "ObjectID no valido."),
            Self::RootNotFound => write!(f, "Carpeta compartida no encontrada."),
            Self::DirectoryNotFound(path) | Self::FileNotFound(path) => write!(f, "{path}"),
            Self::OutsideRoot => write!(f, "La ruta queda fuera de la carpeta compartida."),
        }
    }
}

impl std::error::Error for CatalogError {}

#[derive(Debug, Clone)]
pub struct CatalogRoot {
    pub index: usize,
    pub key: String,
    pub path: PathBuf,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DlnaEntry {
    pub id: String,
    pub parent_id: String,
    pub title: String,
    pub full_path: PathBuf,
    pub relative_path: String,
    pub is_directory: bool,
    pub size: u64,
    pub child_count: usize,
    pub mime_type: String,
    pub upnp_class: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone)]
pub struct DlnaLibrary {
    roots: Vec<CatalogRoot>,
    options: ShareOptions,
    video_count: Option<usize>,
}

impl DlnaLibrary {
    /// Construye la vista con las carpetas que existan en este momento. Las
    /// rutas se deduplican sin distinguir mayúsculas y conservan el orden.
    pub fn new(folders: &[PathBuf], options: ShareOptions) -> Self {
        let mut roots: Vec<CatalogRoot> = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for folder in folders {
            if folder.as_os_str().is_empty() || !folder.is_dir() {
                continue;
            }
            let full = std::path::absolute(folder).unwrap_or_else(|_| folder.clone());
            let key_dedupe = full.to_string_lossy().to_lowercase();
            if !seen.insert(key_dedupe) {
                continue;
            }
            let key = root_key(&full);
            let name = folder_name(&full);
            let index = roots.len();
            roots.push(CatalogRoot {
                index,
                key,
                path: full,
                name,
            });
        }
        Self {
            roots,
            options,
            video_count: None,
        }
    }

    pub fn roots(&self) -> &[CatalogRoot] {
        &self.roots
    }

    pub fn options(&self) -> ShareOptions {
        self.options
    }

    pub fn video_count(&self) -> Option<usize> {
        self.video_count
    }

    pub fn set_video_count(&mut self, video_count: Option<usize>) {
        self.video_count = video_count;
    }

    /// Cuenta los videos compartidos recorriendo las carpetas sin modificar la
    /// vista; el llamante decide cuándo publicarlo.
    pub fn compute_video_count(&self) -> usize {
        if self.options.videos {
            let folders: Vec<PathBuf> = self.roots.iter().map(|root| root.path.clone()).collect();
            let scan = scan_library(
                &folders,
                ShareOptions {
                    videos: true,
                    audio: false,
                    images: false,
                },
            );
            scan.totals.videos
        } else {
            0
        }
    }

    /// Cuenta los videos compartidos recorriendo las carpetas. Equivale a
    /// `StartCountingVideos` de WinForms y actualiza la descripción de la raíz.
    pub fn refresh_video_count(&mut self) -> usize {
        let count = self.compute_video_count();
        self.video_count = Some(count);
        count
    }

    /// Texto de `dc:description` del objeto raíz (`N carpetas[ · M videos]`).
    pub fn root_description(&self) -> String {
        folder_summary(self.roots.len(), self.video_count)
    }

    fn resolve_root(&self, key: &str) -> Result<&CatalogRoot, CatalogError> {
        // Claves heredadas: índice numérico de la carpeta mientras no cambie la lista.
        if let Ok(index) = key.trim().parse::<i32>() {
            if index < 0 {
                return Err(CatalogError::RootNotFound);
            }
            return self
                .roots
                .get(index as usize)
                .ok_or(CatalogError::RootNotFound);
        }
        self.roots
            .iter()
            .find(|root| root.key == key)
            .ok_or(CatalogError::RootNotFound)
    }

    fn root_entry(&self, root: &CatalogRoot) -> DlnaEntry {
        DlnaEntry {
            id: format!("R:{}", root.key),
            parent_id: ROOT_OBJECT_ID.to_string(),
            title: root.name.clone(),
            full_path: root.path.clone(),
            relative_path: String::new(),
            is_directory: true,
            size: 0,
            child_count: self.count_children(&root.path),
            mime_type: String::new(),
            upnp_class: CONTAINER_CLASS.to_string(),
            description: None,
        }
    }

    pub fn get_metadata(&self, object_id: &str) -> Result<DlnaEntry, CatalogError> {
        if object_id == ROOT_OBJECT_ID {
            return Ok(DlnaEntry {
                id: ROOT_OBJECT_ID.to_string(),
                parent_id: "-1".to_string(),
                title: "Bibliotecas".to_string(),
                full_path: PathBuf::new(),
                relative_path: String::new(),
                is_directory: true,
                size: 0,
                child_count: self.roots.len(),
                mime_type: String::new(),
                upnp_class: CONTAINER_CLASS.to_string(),
                description: Some(self.root_description()),
            });
        }

        if let Some(key) = object_id.strip_prefix("R:") {
            let root = self.resolve_root(key)?;
            return Ok(DlnaEntry {
                id: object_id.to_string(),
                parent_id: ROOT_OBJECT_ID.to_string(),
                title: root.name.clone(),
                full_path: root.path.clone(),
                relative_path: String::new(),
                is_directory: true,
                size: 0,
                child_count: self.count_children(&root.path),
                mime_type: String::new(),
                upnp_class: CONTAINER_CLASS.to_string(),
                description: None,
            });
        }

        let is_directory = object_id.starts_with("D:");
        let is_file = object_id.starts_with("F:");
        if !is_directory && !is_file {
            return Err(CatalogError::InvalidObjectId);
        }

        let decoded = decode_entry_id(object_id).ok_or(CatalogError::InvalidObjectId)?;
        let (root_key, relative_path) = match decoded {
            EntryId::Directory {
                root_key,
                relative_path,
            }
            | EntryId::File {
                root_key,
                relative_path,
            } => (root_key, relative_path),
            EntryId::Root { .. } => return Err(CatalogError::InvalidObjectId),
        };
        let root = self.resolve_root(&root_key)?;
        let full_path =
            resolve_under_root(&root.path, &relative_path).ok_or(CatalogError::OutsideRoot)?;

        if is_directory {
            let metadata = fs::metadata(&full_path)
                .map_err(|_| CatalogError::DirectoryNotFound(full_path.display().to_string()))?;
            if !metadata.is_dir() {
                return Err(CatalogError::DirectoryNotFound(
                    full_path.display().to_string(),
                ));
            }
            return Ok(DlnaEntry {
                id: object_id.to_string(),
                parent_id: parent_id_for(root, &relative_path),
                title: folder_name(&full_path),
                full_path: full_path.clone(),
                relative_path,
                is_directory: true,
                size: 0,
                child_count: self.count_children(&full_path),
                mime_type: String::new(),
                upnp_class: CONTAINER_CLASS.to_string(),
                description: None,
            });
        }

        let metadata = fs::metadata(&full_path)
            .map_err(|_| CatalogError::FileNotFound(full_path.display().to_string()))?;
        if !metadata.is_file() {
            return Err(CatalogError::FileNotFound(full_path.display().to_string()));
        }
        let media = media_type_for_path(&full_path)
            .filter(|media| self.options.allows(media.kind))
            .ok_or_else(|| CatalogError::FileNotFound(full_path.display().to_string()))?;
        let title = full_path
            .file_stem()
            .map(|name| name.to_string_lossy().into_owned())
            .unwrap_or_default();
        Ok(DlnaEntry {
            id: object_id.to_string(),
            parent_id: parent_id_for(root, &relative_path),
            title,
            full_path,
            relative_path,
            is_directory: false,
            size: metadata.len(),
            child_count: 0,
            mime_type: media.mime_type.to_string(),
            upnp_class: media.upnp_class.to_string(),
            description: None,
        })
    }

    pub fn get_children(&self, object_id: &str) -> Result<Vec<DlnaEntry>, CatalogError> {
        if object_id == ROOT_OBJECT_ID {
            return Ok(self
                .roots
                .iter()
                .map(|root| self.root_entry(root))
                .collect());
        }

        let parent = self.get_metadata(object_id)?;
        if !parent.is_directory {
            return Ok(Vec::new());
        }

        let root = if let Some(key) = object_id.strip_prefix("R:") {
            self.resolve_root(key)?
        } else {
            let decoded = decode_entry_id(object_id).ok_or(CatalogError::InvalidObjectId)?;
            let key = decoded.root_key().ok_or(CatalogError::InvalidObjectId)?;
            self.resolve_root(key)?
        };

        let mut directories: Vec<(String, PathBuf)> = Vec::new();
        let mut files: Vec<(String, PathBuf, MediaTypeInfo)> = Vec::new();
        if let Ok(entries) = fs::read_dir(&parent.full_path) {
            for entry in entries.flatten() {
                let path = entry.path();
                let file_type = match entry.file_type() {
                    Ok(file_type) => file_type,
                    Err(_) => continue,
                };
                if file_type.is_dir() {
                    let metadata = match fs::symlink_metadata(&path) {
                        Ok(metadata) => metadata,
                        Err(_) => continue,
                    };
                    if is_link_or_reparse_dir(&metadata) {
                        continue;
                    }
                    let name = entry.file_name().to_string_lossy().into_owned();
                    directories.push((name, path));
                } else if file_type.is_file() {
                    let Some(media) = media_type_for_path(&path) else {
                        continue;
                    };
                    if !self.options.allows(media.kind) {
                        continue;
                    }
                    let name = entry.file_name().to_string_lossy().into_owned();
                    files.push((name, path, media));
                }
            }
        }
        directories.sort_by(|a, b| name_sort_key(&a.0).cmp(&name_sort_key(&b.0)));
        files.sort_by(|a, b| name_sort_key(&a.0).cmp(&name_sort_key(&b.0)));

        let mut result = Vec::with_capacity(directories.len() + files.len());
        for (_, path) in directories {
            let relative_path = relative_from_root(root, &path);
            let id = encode_entry_id(true, &root.key, &relative_path);
            let child_count = self.count_children(&path);
            result.push(DlnaEntry {
                id,
                parent_id: parent.id.clone(),
                title: folder_name(&path),
                full_path: path.clone(),
                relative_path,
                is_directory: true,
                size: 0,
                child_count,
                mime_type: String::new(),
                upnp_class: CONTAINER_CLASS.to_string(),
                description: None,
            });
        }
        for (_, path, media) in files {
            let relative_path = relative_from_root(root, &path);
            let id = encode_entry_id(false, &root.key, &relative_path);
            let size = fs::metadata(&path)
                .map(|metadata| metadata.len())
                .unwrap_or(0);
            let title = path
                .file_stem()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            result.push(DlnaEntry {
                id,
                parent_id: parent.id.clone(),
                title,
                full_path: path,
                relative_path,
                is_directory: false,
                size,
                child_count: 0,
                mime_type: media.mime_type.to_string(),
                upnp_class: media.upnp_class.to_string(),
                description: None,
            });
        }
        Ok(result)
    }

    pub fn try_get_file(&self, object_id: &str) -> Option<(PathBuf, MediaTypeInfo)> {
        let entry = self.get_metadata(object_id).ok()?;
        if entry.is_directory
            || !self
                .options
                .allows(media_type_for_path(&entry.full_path)?.kind)
        {
            return None;
        }
        let media = media_type_for_path(&entry.full_path)?;
        if !entry.full_path.is_file() {
            return None;
        }
        Some((entry.full_path, media))
    }

    fn count_children(&self, directory: &Path) -> usize {
        let mut count = 0;
        if let Ok(entries) = fs::read_dir(directory) {
            for entry in entries.flatten() {
                let path = entry.path();
                let file_type = match entry.file_type() {
                    Ok(file_type) => file_type,
                    Err(_) => continue,
                };
                if file_type.is_dir() {
                    if let Ok(metadata) = fs::symlink_metadata(&path) {
                        if !is_link_or_reparse_dir(&metadata) {
                            count += 1;
                        }
                    }
                } else if file_type.is_file() {
                    if media_type_for_path(&path)
                        .is_some_and(|media| self.options.allows(media.kind))
                    {
                        count += 1;
                    }
                }
            }
        }
        count
    }
}

fn name_sort_key(name: &str) -> (String, String) {
    (name.to_lowercase(), name.to_string())
}

fn parent_id_for(root: &CatalogRoot, relative_path: &str) -> String {
    match Path::new(relative_path).parent() {
        Some(parent) if !parent.as_os_str().is_empty() => {
            encode_entry_id(true, &root.key, &parent.to_string_lossy())
        }
        _ => format!("R:{}", root.key),
    }
}

fn relative_from_root(root: &CatalogRoot, path: &Path) -> String {
    path.strip_prefix(&root.path)
        .unwrap_or(path)
        .to_string_lossy()
        .into_owned()
}

/// Resuelve una ruta relativa bajo la carpeta compartida, normalizando `..` y
/// rechazando rutas absolutas o que escapen de la raíz.
fn resolve_under_root(root: &Path, relative: &str) -> Option<PathBuf> {
    if relative.is_empty() {
        return None;
    }
    let relative_path = Path::new(relative);
    if relative_path.is_absolute()
        || relative_path
            .components()
            .any(|component| matches!(component, Component::Prefix(_) | Component::RootDir))
    {
        return None;
    }

    let mut normalized = PathBuf::new();
    for component in root.join(relative_path).components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !normalized.pop() {
                    return None;
                }
            }
            other => normalized.push(other.as_os_str()),
        }
    }
    if path_is_within(&normalized, root) {
        Some(normalized)
    } else {
        None
    }
}

fn path_is_within(candidate: &Path, root: &Path) -> bool {
    let candidate = candidate.to_string_lossy().to_lowercase();
    let root = root.to_string_lossy().to_lowercase();
    let root = root.trim_end_matches(['\\', '/']);
    if candidate == root {
        return true;
    }
    let prefix = if root.ends_with('\\') || root.ends_with('/') {
        root.to_string()
    } else {
        format!("{root}\\")
    };
    candidate.starts_with(&prefix)
}

/// Resumen de la raíz: `N carpetas` o `N carpetas · M videos`, con punto de
/// miles y singular/plural como el contrato.
pub fn folder_summary(folders: usize, videos: Option<usize>) -> String {
    let folders_text = format!(
        "{} {}",
        format_thousands(folders),
        if folders == 1 { "carpeta" } else { "carpetas" }
    );
    match videos {
        None => folders_text,
        Some(videos) => format!(
            "{folders_text} · {} {}",
            format_thousands(videos),
            if videos == 1 { "video" } else { "videos" }
        ),
    }
}

fn format_thousands(value: usize) -> String {
    let digits = value.to_string();
    let mut output = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, ch) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            output.push('.');
        }
        output.push(ch);
    }
    output
}

/// `true` si la extensión es de video y está permitida (para contadores).
pub fn is_video_allowed(path: &Path, options: ShareOptions) -> bool {
    options.videos && media_type_for_path(path).is_some_and(|media| media.kind == MediaKind::Video)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write as _;

    fn write_file(path: &Path, bytes: &[u8]) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        let mut file = fs::File::create(path).unwrap();
        file.write_all(bytes).unwrap();
    }

    fn fixture() -> (tempfile::TempDir, PathBuf, PathBuf) {
        let temp = tempfile::tempdir().unwrap();
        let movies = temp.path().join("Movies");
        let series = temp.path().join("Series");
        write_file(&movies.join("z.mp4"), b"12345");
        write_file(&movies.join("a.mkv"), b"123");
        write_file(&movies.join("sub").join("inside.mp4"), b"12");
        write_file(&movies.join("cover.jpg"), b"1");
        write_file(&movies.join("audio.mp3"), b"1");
        write_file(&movies.join("notes.txt"), b"1");
        write_file(&series.join("Season 1").join("episode.mp4"), b"1234");
        (temp, movies, series)
    }

    #[test]
    fn resumen_de_raiz_usa_singular_plural_y_miles() {
        assert_eq!(folder_summary(3, Some(1284)), "3 carpetas · 1.284 videos");
        assert_eq!(folder_summary(1, Some(1)), "1 carpeta · 1 video");
        assert_eq!(folder_summary(2, None), "2 carpetas");
        assert_eq!(folder_summary(0, Some(0)), "0 carpetas · 0 videos");
        assert_eq!(folder_summary(1, Some(0)), "1 carpeta · 0 videos");
    }

    #[test]
    fn biblioteca_filtra_ordena_y_cuenta_como_el_contrato() {
        let (_temp, movies, series) = fixture();
        let options = ShareOptions {
            videos: true,
            audio: false,
            images: false,
        };
        let mut library = DlnaLibrary::new(&[movies.clone(), series.clone()], options);
        assert_eq!(library.roots().len(), 2);
        assert_eq!(library.roots()[0].name, "Movies");
        assert_eq!(library.roots()[1].name, "Series");
        assert!(library.roots()[0].key.len() == 16);
        assert!(
            library.roots()[0]
                .key
                .chars()
                .all(|ch| ch.is_ascii_hexdigit() && !ch.is_ascii_uppercase())
        );
        assert_eq!(
            library.get_metadata("0").unwrap().description.as_deref(),
            Some("2 carpetas")
        );

        let count = library.refresh_video_count();
        assert_eq!(count, 4);
        let root_meta = library.get_metadata("0").unwrap();
        assert_eq!(root_meta.title, "Bibliotecas");
        assert_eq!(root_meta.parent_id, "-1");
        assert_eq!(
            root_meta.description.as_deref(),
            Some("2 carpetas · 4 videos")
        );
        assert_eq!(root_meta.child_count, 2);

        let roots = library.get_children("0").unwrap();
        assert_eq!(roots.len(), 2);
        assert_eq!(roots[0].title, "Movies");
        assert_eq!(roots[0].id, format!("R:{}", library.roots()[0].key));
        assert_eq!(roots[0].parent_id, "0");
        assert_eq!(roots[0].child_count, 3, "sub + a.mkv + z.mp4");
        assert_eq!(roots[1].child_count, 1);

        let children = library.get_children(&roots[0].id).unwrap();
        let titles: Vec<&str> = children.iter().map(|entry| entry.title.as_str()).collect();
        assert_eq!(
            titles,
            vec!["sub", "a", "z"],
            "carpetas primero y luego archivos por nombre"
        );
        assert!(children[0].is_directory);
        assert_eq!(children[0].child_count, 1);
        assert!(!children[1].is_directory);
        assert_eq!(children[1].mime_type, "video/x-matroska");
        assert_eq!(children[1].upnp_class, "object.item.videoItem");
        assert_eq!(children[1].size, 3);
        assert_eq!(children[1].parent_id, roots[0].id);
        assert_eq!(children[1].relative_path, r"a.mkv");
        assert_eq!(children[2].title, "z");
        assert_eq!(children[2].size, 5);
    }

    #[test]
    fn ids_estables_al_reordenar_o_quitar_raices() {
        let (_temp, movies, series) = fixture();
        let options = ShareOptions::default();
        let ids_for = |library: &DlnaLibrary, title: &str| {
            let root = library
                .get_children("0")
                .unwrap()
                .into_iter()
                .find(|entry| entry.title == title)
                .unwrap();
            let season = library
                .get_children(&root.id)
                .unwrap()
                .into_iter()
                .find(|entry| entry.is_directory)
                .unwrap();
            let episode = library
                .get_children(&season.id)
                .unwrap()
                .into_iter()
                .find(|entry| !entry.is_directory)
                .unwrap();
            (root.id, season.id, episode.id)
        };
        let before = ids_for(
            &DlnaLibrary::new(&[movies.clone(), series.clone()], options),
            "Series",
        );
        let reordered = ids_for(
            &DlnaLibrary::new(&[series.clone(), movies.clone()], options),
            "Series",
        );
        let removed = ids_for(&DlnaLibrary::new(&[series.clone()], options), "Series");
        assert_eq!(before, reordered);
        assert_eq!(before, removed);
        assert!(before.0.starts_with("R:"));
        assert!(before.1.starts_with("D:"));
        assert!(before.2.starts_with("F:"));

        let reopened = DlnaLibrary::new(&[series.clone()], options);
        let metadata = reopened.get_metadata(&before.2).unwrap();
        assert_eq!(metadata.parent_id, before.1);
        assert_eq!(metadata.title, "episode");
    }

    #[test]
    fn acepta_claves_numericas_heredadas() {
        let (_temp, movies, series) = fixture();
        let library = DlnaLibrary::new(&[movies.clone(), series.clone()], ShareOptions::default());
        let legacy_root = library.get_metadata("R:0").unwrap();
        assert_eq!(legacy_root.id, "R:0");
        assert_eq!(legacy_root.title, "Movies");
        let children = library.get_children("R:0").unwrap();
        assert!(children.iter().all(|entry| entry.parent_id == "R:0"));
        assert!(children.iter().any(|entry| entry.title == "a"));
        let legacy_file = encode_entry_id(false, "0", r"a.mkv");
        let metadata = library.get_metadata(&legacy_file).unwrap();
        assert_eq!(metadata.id, legacy_file);
        assert_eq!(metadata.title, "a");
        assert_eq!(metadata.parent_id, format!("R:{}", library.roots()[0].key));
        assert_eq!(library.get_metadata("R:1").unwrap().title, "Series");
        assert!(matches!(
            library.get_metadata("R:2"),
            Err(CatalogError::RootNotFound)
        ));
    }

    #[test]
    fn rechaza_rutas_que_escapan_de_la_raiz() {
        let (_temp, movies, _series) = fixture();
        let library = DlnaLibrary::new(&[movies.clone()], ShareOptions::default());
        let key = &library.roots()[0].key;
        for relative in [
            r"..\outside.mp4",
            r"sub\..\..\outside.mp4",
            r"C:\Windows\win.ini",
        ] {
            let id = encode_entry_id(false, key, relative);
            assert!(
                matches!(library.get_metadata(&id), Err(CatalogError::OutsideRoot)),
                "{relative}"
            );
        }
        let missing = library.get_metadata("R:0123456789abcdef").unwrap_err();
        assert!(matches!(missing, CatalogError::RootNotFound));
        let invalid = library.get_metadata("F:@@@").unwrap_err();
        assert!(matches!(invalid, CatalogError::InvalidObjectId));
        assert!(matches!(
            library.get_metadata("X:abc"),
            Err(CatalogError::InvalidObjectId)
        ));

        let file = library
            .get_children("0")
            .unwrap()
            .into_iter()
            .next()
            .unwrap();
        let file_id = library
            .get_children(&format!("R:{}", library.roots()[0].key))
            .unwrap()
            .into_iter()
            .find(|entry| !entry.is_directory)
            .unwrap()
            .id;
        let _ = file;
        assert!(library.get_children(&file_id).unwrap().is_empty());
    }

    #[test]
    fn respeta_los_tipos_compartidos() {
        let (_temp, movies, _series) = fixture();
        let audio_images = ShareOptions {
            videos: false,
            audio: true,
            images: true,
        };
        let mut library = DlnaLibrary::new(&[movies.clone()], audio_images);
        assert_eq!(library.refresh_video_count(), 0);
        assert_eq!(
            library.get_metadata("0").unwrap().description.as_deref(),
            Some("1 carpeta · 0 videos")
        );
        let root = &library.get_children("0").unwrap()[0];
        let titles: Vec<String> = library
            .get_children(&root.id)
            .unwrap()
            .into_iter()
            .filter(|entry| !entry.is_directory)
            .map(|entry| entry.title)
            .collect();
        assert_eq!(titles, vec!["audio", "cover"]);
        assert_eq!(root.child_count, 3, "sub + audio + cover");
        assert!(
            library
                .try_get_file(&format!("R:{}", library.roots()[0].key))
                .is_none()
        );
    }

    #[test]
    fn archivo_servible_y_archivo_inexistente() {
        let (_temp, movies, _series) = fixture();
        let library = DlnaLibrary::new(&[movies.clone()], ShareOptions::default());
        let root_id = library.get_children("0").unwrap()[0].id.clone();
        let file = library
            .get_children(&root_id)
            .unwrap()
            .into_iter()
            .find(|entry| entry.title == "a")
            .unwrap();
        let (path, media) = library.try_get_file(&file.id).unwrap();
        assert_eq!(path, movies.join("a.mkv"));
        assert_eq!(media.mime_type, "video/x-matroska");
        let (_, metadata_only) = (
            library.try_get_file(&root_id),
            library.get_metadata(&file.id).unwrap(),
        );
        assert!(metadata_only.full_path.ends_with("a.mkv"));
        assert!(matches!(library.get_metadata(&root_id), Ok(entry) if entry.is_directory));
    }
}
