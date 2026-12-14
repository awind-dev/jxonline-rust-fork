use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use crate::ucl::nrv2b_decompress;

const SIGNATURE: &[u8; 4] = b"PACK";
const TYPE_NONE: u32 = 0x0000_0000;
const TYPE_UCL: u32 = 0x0100_0000;
const TYPE_UCL_NEW: u32 = 0x2000_0000;
const TYPE_FILTER: u32 = 0xff00_0000;
const TYPE_FRAME: u32 = 0x1000_0000;
const TYPE_METHOD: u32 = 0x2f00_0000;

#[derive(Debug)]
struct IndexEntry {
    id: u32,
    offset: u32,
    size: i32,
    compress_flag: u32,
}

pub struct PakFile {
    pub path: PathBuf,
    file: File,
    index: Vec<IndexEntry>,
}

impl PakFile {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, String> {
        let path = path.as_ref();
        let mut file = File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
        let mut header = [0u8; 32];
        file.read_exact(&mut header)
            .map_err(|e| format!("read header {}: {e}", path.display()))?;
        if &header[0..4] != SIGNATURE {
            return Err(format!("{} is not an XPack file", path.display()));
        }
        let count = u32::from_le_bytes(header[4..8].try_into().unwrap());
        let index_off = u32::from_le_bytes(header[8..12].try_into().unwrap());
        if count == 0 {
            return Err(format!("{} has an empty index", path.display()));
        }
        file.seek(SeekFrom::Start(index_off as u64))
            .map_err(|e| e.to_string())?;
        let mut blob = vec![0u8; count as usize * 16];
        file.read_exact(&mut blob)
            .map_err(|e| format!("read index {}: {e}", path.display()))?;
        let mut index = Vec::with_capacity(count as usize);
        for chunk in blob.chunks_exact(16) {
            index.push(IndexEntry {
                id: u32::from_le_bytes(chunk[0..4].try_into().unwrap()),
                offset: u32::from_le_bytes(chunk[4..8].try_into().unwrap()),
                size: i32::from_le_bytes(chunk[8..12].try_into().unwrap()),
                compress_flag: u32::from_le_bytes(chunk[12..16].try_into().unwrap()),
            });
        }
        index.sort_by_key(|entry| entry.id);
        Ok(Self {
            path: path.to_path_buf(),
            file,
            index,
        })
    }

    pub fn len(&self) -> usize {
        self.index.len()
    }

    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }

    pub fn entry_ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.index.iter().map(|e| e.id)
    }

    pub fn read_id(&mut self, id: u32) -> Result<Option<Vec<u8>>, String> {
        let Some(pos) = self.index.binary_search_by_key(&id, |e| e.id).ok() else {
            return Ok(None);
        };
        let entry = &self.index[pos];
        if entry.size < 0 {
            return Err(format!("negative size in {}", self.path.display()));
        }
        let raw_size = entry.size as usize;
        let method = entry.compress_flag & TYPE_FILTER;
        let stored = (entry.compress_flag & !TYPE_FILTER) as usize;
        self.file
            .seek(SeekFrom::Start(entry.offset as u64))
            .map_err(|e| e.to_string())?;
        let mut compressed = vec![0u8; stored];
        self.file
            .read_exact(&mut compressed)
            .map_err(|e| format!("read data {}: {e}", self.path.display()))?;
        if method & TYPE_FRAME != 0 {
            return unpack_frames(&compressed, method & TYPE_METHOD)
                .map(Some)
                .map_err(|e| format!("{e} in {}", self.path.display()));
        }
        match method {
            TYPE_NONE => {
                if stored != raw_size {
                    return Err(format!(
                        "uncompressed size {stored} != index size {raw_size} in {}",
                        self.path.display()
                    ));
                }
                Ok(Some(compressed))
            }
            TYPE_UCL | TYPE_UCL_NEW => nrv2b_decompress(&compressed, raw_size).map(Some),
            other => Err(format!(
                "unsupported compression {other:#x} in {}",
                self.path.display()
            )),
        }
    }
}

pub fn open_pak(path: impl AsRef<Path>) -> Result<PakFile, String> {
    PakFile::open(path)
}

#[derive(Debug)]
pub struct PackageList {
    pub source: PathBuf,
    pub files: Vec<PathBuf>,
}

/// `[Package]` from `package.ini` / `packagexp.ini` / `config.ini`.
/// Numeric keys are read in order. A missing pak file is skipped, matching
/// `KPakList::Open`, which drops a pak that fails to open.
pub fn read_package_list(game_root: &Path, list_file: &Path) -> Result<PackageList, String> {
    let text = std::fs::read_to_string(list_file)
        .map_err(|e| format!("read {}: {e}", list_file.display()))?;
    let mut in_package = false;
    let mut path_value = String::from("data");
    let mut names: Vec<(u32, String)> = Vec::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_package = line.eq_ignore_ascii_case("[Package]");
            continue;
        }
        if !in_package {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        if key.eq_ignore_ascii_case("Path") {
            path_value = value.trim_matches(['\\', '/']).to_string();
            continue;
        }
        if let Ok(index) = key.parse::<u32>() {
            if !value.is_empty() {
                names.push((index, value.to_string()));
            }
        }
    }
    names.sort_by_key(|(index, _)| *index);
    let dir = if path_value.is_empty() {
        game_root.to_path_buf()
    } else {
        resolve_ignore_case(game_root, &path_value)
    };
    // package.ini uses Windows names (`Update01.pak`). The data dir on Linux
    // stores them in lowercase, and the filesystem is case-sensitive.
    let mut files = Vec::new();
    for (_, name) in names {
        if let Some(path) = find_file_ignore_case(&dir, &name) {
            files.push(path);
        }
    }
    if files.is_empty() {
        return Err(format!("no pak files from {}", list_file.display()));
    }
    Ok(PackageList {
        source: list_file.to_path_buf(),
        files,
    })
}

/// `package.ini` says `Path=\\data`. This tree stores that folder as `Data`.
fn resolve_ignore_case(root: &Path, rel: &str) -> PathBuf {
    let mut current = root.to_path_buf();
    for part in rel.split(['\\', '/']).filter(|s| !s.is_empty()) {
        match find_child_ignore_case(&current, part) {
            Some(next) => current = next,
            None => return current.join(part),
        }
    }
    current
}

fn find_child_ignore_case(dir: &Path, name: &str) -> Option<PathBuf> {
    let direct = dir.join(name);
    if direct.exists() {
        return Some(direct);
    }
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        if entry.file_name().to_string_lossy().eq_ignore_ascii_case(name) {
            return Some(entry.path());
        }
    }
    None
}

/// First pak in the list that contains `id` wins, same as `KPakList::FindElemFile`.
fn find_file_ignore_case(dir: &Path, name: &str) -> Option<PathBuf> {
    let direct = dir.join(name);
    if direct.is_file() {
        return Some(direct);
    }
    let entries = std::fs::read_dir(dir).ok()?;
    for entry in entries.flatten() {
        let file_name = entry.file_name();
        if file_name.to_string_lossy().eq_ignore_ascii_case(name) && entry.path().is_file() {
            return Some(entry.path());
        }
    }
    None
}

pub fn read_first(list: &PackageList, id: u32) -> Result<(PathBuf, Vec<u8>), String> {
    for path in &list.files {
        let mut pak = PakFile::open(path)?;
        if let Some(bytes) = pak.read_id(id)? {
            return Ok((path.clone(), bytes));
        }
    }
    Err(format!("id {id:#x} not found in {}", list.source.display()))
}


/// TYPE_FRAME sprites: header, palette, (csize,size) per frame, then each frame
/// stored/compressed on its own. Rebuild a plain SPR with an (offset,len) table.
/// A negative `size` means the frame is stored raw with `-size` bytes.
fn unpack_frames(src: &[u8], method: u32) -> Result<Vec<u8>, String> {
    let rd = |p: usize| -> Result<i32, String> {
        src.get(p..p + 4)
            .map(|b| i32::from_le_bytes(b.try_into().unwrap()))
            .ok_or_else(|| "truncated frame spr".to_string())
    };
    if src.len() < 32 || &src[0..3] != b"SPR" {
        return Err("bad frame spr".into());
    }
    let frames = u16::from_le_bytes([src[12], src[13]]) as usize;
    let colors = u16::from_le_bytes([src[14], src[15]]) as usize;
    let list = 32 + colors * 3;
    let mut pos = list + frames * 8;
    let mut out = src[..list].to_vec();
    let mut table = Vec::new();
    let mut body: Vec<u8> = Vec::new();
    for f in 0..frames {
        let csize = rd(list + f * 8)? as usize;
        let size = rd(list + f * 8 + 4)?;
        let chunk = src.get(pos..pos + csize).ok_or("truncated frame data")?;
        pos += csize;
        let data = if size < 0 {
            chunk.to_vec()
        } else if method == TYPE_UCL || method == TYPE_UCL_NEW {
            nrv2b_decompress(chunk, size as usize)?
        } else if method == TYPE_NONE {
            chunk.to_vec()
        } else {
            return Err(format!("unsupported frame method {method:#x}"));
        };
        table.extend_from_slice(&(body.len() as u32).to_le_bytes());
        table.extend_from_slice(&(data.len() as u32).to_le_bytes());
        body.extend_from_slice(&data);
    }
    out.extend_from_slice(&table);
    out.extend_from_slice(&body);
    Ok(out)
}
