use std::cell::RefCell;
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::text::decode_text_utf8_first;

#[derive(Debug)]
pub enum DataError {
    Io(io::Error),
    Missing(String),
}

impl std::fmt::Display for DataError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DataError::Io(err) => write!(f, "{err}"),
            DataError::Missing(path) => write!(f, "missing {path}"),
        }
    }
}

impl std::error::Error for DataError {}

impl From<io::Error> for DataError {
    fn from(err: io::Error) -> Self {
        DataError::Io(err)
    }
}

/// Loose GameServer tree. A file is opened when something asks for it.
/// Startup does not walk `\maps`, so the region grid is not scanned up front.
/// Lookup matches Windows: `\` and `/` are the same, and ASCII case does not matter.
#[derive(Debug)]
pub struct DataRoot {
    root: PathBuf,
    cache: RefCell<HashMap<String, Option<PathBuf>>>,
}

impl DataRoot {
    pub fn open(root: impl Into<PathBuf>) -> Result<Self, DataError> {
        let root = root.into();
        if !root.is_dir() {
            return Err(DataError::Io(io::Error::new(
                io::ErrorKind::NotFound,
                format!("data root {} is not a directory", root.display()),
            )));
        }
        Ok(Self {
            root,
            cache: RefCell::new(HashMap::new()),
        })
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn exists(&self, virtual_path: &str) -> bool {
        self.resolve(virtual_path).is_some()
    }

    /// Filesystem path for a virtual file, after the case-insensitive lookup.
    pub fn path(&self, virtual_path: &str) -> Option<PathBuf> {
        self.resolve(virtual_path)
    }

    pub fn read(&self, virtual_path: &str) -> Result<Vec<u8>, DataError> {
        let path = self
            .resolve(virtual_path)
            .ok_or_else(|| DataError::Missing(virtual_path.to_string()))?;
        Ok(fs::read(path)?)
    }

    pub fn read_text(&self, virtual_path: &str) -> Result<String, DataError> {
        Ok(decode_text_utf8_first(&self.read(virtual_path)?))
    }

    /// Relative paths under `prefix`, using `/`, lowercase. Walks only that folder.
    pub fn list_under(&self, prefix: &str) -> Vec<String> {
        let prefix = normalize(prefix);
        let Some(dir) = self.resolve_dir(&prefix) else {
            return Vec::new();
        };
        let mut found = Vec::new();
        let _ = walk_files(&dir, &prefix, &mut found);
        found.sort_unstable();
        found
    }

    fn resolve(&self, virtual_path: &str) -> Option<PathBuf> {
        let key = normalize(virtual_path);
        if let Some(hit) = self.cache.borrow().get(&key) {
            return hit.clone();
        }
        let mut current = self.root.clone();
        for part in key.split('/').filter(|part| !part.is_empty()) {
            if part == "." || part == ".." {
                self.cache.borrow_mut().insert(key, None);
                return None;
            }
            current = match find_child(&current, part) {
                Some(next) => next,
                None => {
                    self.cache.borrow_mut().insert(key, None);
                    return None;
                }
            };
        }
        let found = if current.is_file() { Some(current) } else { None };
        self.cache.borrow_mut().insert(key, found.clone());
        found
    }

    fn resolve_dir(&self, key: &str) -> Option<PathBuf> {
        let mut current = self.root.clone();
        for part in key.split('/').filter(|part| !part.is_empty()) {
            if part == "." || part == ".." {
                return None;
            }
            current = find_child(&current, part)?;
            if !current.is_dir() {
                return None;
            }
        }
        Some(current)
    }
}

fn find_child(dir: &Path, name: &str) -> Option<PathBuf> {
    let direct = dir.join(name);
    if direct.exists() {
        return Some(direct);
    }
    let entries = fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().eq_ignore_ascii_case(name) {
            return Some(entry.path());
        }
    }
    None
}

fn walk_files(dir: &Path, prefix: &str, found: &mut Vec<String>) -> io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        if path.is_dir() {
            let next = if prefix.is_empty() {
                name
            } else {
                format!("{prefix}/{name}")
            };
            walk_files(&path, &next, found)?;
            continue;
        }
        if path.is_file() {
            let key = if prefix.is_empty() {
                name
            } else {
                format!("{prefix}/{name}")
            };
            found.push(key);
        }
    }
    Ok(())
}

pub fn normalize(virtual_path: &str) -> String {
    virtual_path
        .trim()
        .trim_matches(['\\', '/'])
        .replace('\\', "/")
        .to_ascii_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_path_traversal() {
        let dir = std::env::temp_dir().join(format!("jx-data-vfs-trav-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("settings")).unwrap();
        fs::write(dir.join("secret.txt"), b"secret").unwrap();
        let root = DataRoot::open(&dir).unwrap();
        assert!(!root.exists(r"..\secret.txt"));
        assert!(!root.exists(r"settings\..\..\secret.txt"));
        assert!(root.read_text(r"..\secret.txt").is_err());
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn ascii_case_and_slashes() {
        let dir = std::env::temp_dir().join(format!("jx-data-vfs-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("Settings")).unwrap();
        fs::write(dir.join("Settings/Skills.txt"), b"SkillId\n1\n").unwrap();

        let root = DataRoot::open(&dir).unwrap();
        assert!(root.exists(r"\settings\skills.txt"));
        assert_eq!(root.read_text(r"/Settings/Skills.txt").unwrap(), "SkillId\n1\n");
        assert!(!root.exists(r"\settings\missing.txt"));
        let _ = fs::remove_dir_all(&dir);
    }
    #[test]
    fn reads_utf8_bom_and_gbk_fallback() {
        let dir = std::env::temp_dir().join(format!("jx-data-vfs-enc-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("settings")).unwrap();
        let mut utf8_bom = vec![0xEF, 0xBB, 0xBF];
        utf8_bom.extend_from_slice("Thiên Hoàng Long Khí".as_bytes());
        fs::write(dir.join("settings/utf8.txt"), utf8_bom).unwrap();
        let (gbk, _, _) = encoding_rs::GBK.encode("两湖区");
        fs::write(dir.join("settings/gbk.txt"), gbk.as_ref()).unwrap();

        let root = DataRoot::open(&dir).unwrap();
        assert_eq!(root.read_text(r"\settings\utf8.txt").unwrap(), "Thiên Hoàng Long Khí");
        assert_eq!(root.read_text(r"\settings\gbk.txt").unwrap(), "两湖区");
        let _ = fs::remove_dir_all(&dir);
    }
}
