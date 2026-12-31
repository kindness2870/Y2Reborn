//! A package: a gzip-compressed tar of plain files. Read strictly: anything a skin (or an app) doesn't
//! need refuses it.
use crate::catalog::UNPACKED_MAX;
use std::{
    collections::{BTreeMap, HashSet},
    fs,
    io::{Read, Write},
    os::unix::fs::OpenOptionsExt,
    path::Path,
};

/// What a kind of package may hold.
pub struct Kind {
    pub name: &'static str,
    /// How many files.
    pub files: usize,
    pub valid: fn(&str) -> bool,
    /// The one it can't be without.
    pub needed: &'static str,
}

/// 64 pictures, 8 fonts, licences.
pub const SKIN: Kind = Kind {
    name: "a skin",
    files: 100,
    valid: valid_name,
    needed: "skin.json",
};
const KINDS: &[&str] = &["png", "jpg", "jpeg", "webp", "ttf", "otf", "txt"];

/// A file's name inside a skin: at most two folders deep, names of plain letters, one of the
/// kinds a skin uses, and `skin.json` alone as JSON.
pub fn valid_name(name: &str) -> bool {
    if name == "skin.json" {
        return true;
    }
    let parts: Vec<&str> = name.split('/').collect();
    let kind = name.rsplit_once('.').map(|(_, k)| k.to_ascii_lowercase());
    name.len() <= 120
        && parts.len() <= 3
        && parts.iter().all(|part| {
            !part.is_empty()
                && !part.starts_with(['.', ' '])
                && !part.ends_with(['.', ' '])
                && part
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b' ' | b'.' | b'_' | b'-'))
        })
        && kind.is_some_and(|k| KINDS.contains(&k.as_str()))
}

/// Unpack `gzip` into the empty folder `into`: at most `unpacked` bytes. Returns every file with
/// its SHA-256.
pub fn unpack(
    kind: &Kind,
    gzip: &[u8],
    unpacked: u64,
    into: &Path,
) -> Result<BTreeMap<String, String>, String> {
    let limit = unpacked.min(UNPACKED_MAX);
    // Headers and padding on top of the files' own bytes.
    let stream = flate2::read::GzDecoder::new(gzip).take(limit + (kind.files as u64 + 4) * 1024);
    let mut archive = tar::Archive::new(stream);
    let mut files = BTreeMap::new();
    let mut names = HashSet::new();
    let mut total = 0;
    // Raw: a long-name or extension record is refused as the entry it is.
    for entry in archive.entries().map_err(|e| e.to_string())?.raw(true) {
        let mut entry = entry.map_err(|e| format!("damaged package ({e})"))?;
        if entry.header().entry_type() != tar::EntryType::Regular {
            return Err("the package holds something that is not a plain file".into());
        }
        let name = String::from_utf8(entry.path_bytes().into_owned())
            .ok()
            .filter(|n| (kind.valid)(n))
            .ok_or_else(|| format!("the package holds a file {} can't have", kind.name))?;
        // Two names that differ in case are one file on a card.
        if !names.insert(name.to_ascii_lowercase()) || names.len() > kind.files {
            return Err("the package holds too many files or one twice".into());
        }
        let size = entry.header().size().map_err(|e| e.to_string())?;
        total += size;
        if total > limit {
            return Err("the package is larger than announced".into());
        }
        let mut bytes = Vec::with_capacity(size as usize);
        entry
            .read_to_end(&mut bytes)
            .map_err(|e| format!("damaged package ({e})"))?;
        if bytes.len() as u64 != size {
            return Err("the package ends too early".into());
        }
        write(&into.join(&name), &bytes)?;
        files.insert(name, crate::sha256(&bytes));
    }
    if !files.contains_key(kind.needed) {
        return Err(format!("the package has no {}", kind.needed));
    }
    Ok(files)
}

/// A new file, on the storage before this returns.
pub(crate) fn write(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let io = |e: std::io::Error| match e.raw_os_error() {
        Some(28) => "There isn't enough free space.".to_owned(),
        Some(30) => "The storage can't be changed right now.".to_owned(),
        _ => format!("couldn't be saved ({e})"),
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(io)?;
    }
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o644)
        .open(path)
        .map_err(io)?;
    file.write_all(bytes).map_err(io)?;
    file.sync_all().map_err(io)
}

#[cfg(test)]
#[path = "package_tests.rs"]
mod tests;
