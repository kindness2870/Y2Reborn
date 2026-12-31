//! Store skins in the Skins folder. Each is an ordinary skin folder with one more file, its
//! receipt (`store.json`): which revision it is and every file's SHA-256, so a skin the owner
//! changed is known and never overwritten without a question.
use crate::{package, sha256, Entry};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs, io, path::Path};

pub const RECEIPT: &str = "store.json";
/// What the shipped skins and the store's sources say about themselves; its `revision` is the
/// store's when the image was made.
pub const LISTING: &str = "listing.json";
const RECEIPT_MAX: u64 = 64 * 1024;
/// Folders in work; a name with a dot in front is no skin to the scan.
const NEW: &str = ".store-new-";
const OLD: &str = ".store-old-";
const GONE: &str = ".store-gone-";

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct Receipt {
    pub id: String,
    pub revision: u32,
    #[serde(default)]
    pub files: BTreeMap<String, String>,
}

fn small(path: &Path) -> Option<Vec<u8>> {
    let meta = fs::symlink_metadata(path).ok()?;
    (meta.is_file() && meta.len() <= RECEIPT_MAX).then(|| fs::read(path).ok())?
}

/// The receipt of the skin in `dir`, when the store put it there.
pub fn receipt(dir: &Path) -> Option<Receipt> {
    let receipt: Receipt = serde_json::from_slice(&small(&dir.join(RECEIPT))?).ok()?;
    let own = dir.file_name().is_some_and(|n| *n == *receipt.id);
    own.then_some(receipt)
}

/// The store's revision of a shipped skin (0 when it doesn't say).
pub fn shipped_revision(dir: &Path) -> u32 {
    #[derive(Deserialize)]
    struct Listing {
        #[serde(default)]
        revision: u32,
    }
    small(&dir.join(LISTING))
        .and_then(|b| serde_json::from_slice::<Listing>(&b).ok())
        .map_or(0, |l| l.revision)
}

/// Every file below `dir` but the receipt, with its SHA-256; `None` when one can't be read.
fn hashes(dir: &Path) -> Option<BTreeMap<String, String>> {
    fn walk(dir: &Path, prefix: &str, depth: u8, out: &mut BTreeMap<String, String>) -> Option<()> {
        for entry in fs::read_dir(dir).ok()? {
            let entry = entry.ok()?;
            let name = format!("{prefix}{}", entry.file_name().to_str()?);
            let kind = entry.file_type().ok()?;
            if kind.is_dir() && depth < 3 {
                walk(&entry.path(), &format!("{name}/"), depth + 1, out)?;
            } else if kind.is_file() && name != RECEIPT {
                out.insert(name, sha256(&fs::read(entry.path()).ok()?));
            }
        }
        Some(())
    }
    let mut out = BTreeMap::new();
    walk(dir, "", 0, &mut out)?;
    Some(out)
}

/// The skin in `dir` was changed since the store put it there (a computer's own files, such as
/// `.DS_Store` or `Thumbs.db`, are no change).
pub fn edited(dir: &Path) -> bool {
    let Some(receipt) = receipt(dir) else {
        return true;
    };
    let Some(now) = hashes(dir) else {
        return true;
    };
    receipt.files.iter().any(|(f, h)| now.get(f) != Some(h))
        || now
            .keys()
            .any(|f| !receipt.files.contains_key(f) && package::valid_name(f))
}

fn sync(dir: &Path) {
    let _ = fs::File::open(dir).and_then(|d| d.sync_all());
}

/// Remove `dir` whatever it is; missing is fine.
fn clear(dir: &Path) -> io::Result<()> {
    match fs::symlink_metadata(dir) {
        Ok(meta) if meta.is_dir() => fs::remove_dir_all(dir),
        Ok(_) => fs::remove_file(dir),
        Err(_) => Ok(()),
    }
}

/// After a power cut: a replaced skin whose new one never arrived comes back, and what is left of
/// other work goes.
pub fn recover(skins: &Path) {
    let Ok(entries) = fs::read_dir(skins) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let Some(name) = name.to_str().filter(|n| n.starts_with(".store-")) else {
            continue;
        };
        let place = name.strip_prefix(OLD).map(|id| skins.join(id));
        match place {
            Some(place) if !place.exists() => {
                let _ = fs::rename(entry.path(), place);
            }
            _ => {
                let _ = clear(&entry.path());
            }
        }
    }
}

/// Put a finished folder in the place of `id`, whatever is there now.
fn place(skins: &Path, new: &Path, id: &str) -> Result<(), String> {
    let fail = |e: io::Error| format!("couldn't be saved ({e})");
    let (dir, old) = (skins.join(id), skins.join(format!("{OLD}{id}")));
    sync(new);
    clear(&old).map_err(fail)?;
    if fs::symlink_metadata(&dir).is_ok() {
        fs::rename(&dir, &old).map_err(fail)?;
    }
    if let Err(error) = fs::rename(new, &dir) {
        let _ = fs::rename(&old, &dir);
        return Err(fail(error));
    }
    sync(skins);
    let _ = clear(&old);
    Ok(())
}

/// Install the verified `gzip` of `entry` into the folder `skins`. `try_out` loads the unpacked
/// skin with the skin engine; what it refuses is not installed.
pub fn install(
    skins: &Path,
    entry: &Entry,
    gzip: &[u8],
    try_out: &dyn Fn(&Path) -> Result<(), String>,
) -> Result<(), String> {
    if gzip.len() as u64 != entry.size || sha256(gzip) != entry.sha256.to_ascii_lowercase() {
        return Err("The download was damaged. Try again.".into());
    }
    fs::create_dir_all(skins).map_err(|e| format!("couldn't be saved ({e})"))?;
    recover(skins);
    let new = skins.join(format!("{NEW}{}", entry.id));
    let done = (|| {
        fs::create_dir(&new).map_err(|e| format!("couldn't be saved ({e})"))?;
        let files = package::unpack(&package::SKIN, gzip, entry.unpacked, &new)?;
        try_out(&new)?;
        finish(&new, &entry.id, entry.revision, files)?;
        place(skins, &new, &entry.id)
    })();
    if done.is_err() {
        let _ = clear(&new);
    }
    done
}

fn finish(
    dir: &Path,
    id: &str,
    revision: u32,
    files: BTreeMap<String, String>,
) -> Result<(), String> {
    let receipt = Receipt {
        id: id.into(),
        revision,
        files,
    };
    let bytes = serde_json::to_vec_pretty(&receipt).map_err(|e| e.to_string())?;
    package::write(&dir.join(RECEIPT), &bytes)
}

/// Copy the shipped skin in `from` into `skins`, as if the store had installed it: the skin in use
/// stays when a later Reborn no longer ships it. Something already there is left alone.
pub fn keep_shipped(from: &Path, skins: &Path, id: &str) -> Result<bool, String> {
    if skins.join(id).exists() || !crate::catalog::valid_id(id) {
        return Ok(false);
    }
    let files = hashes(from).ok_or("the shipped skin can't be read")?;
    fs::create_dir_all(skins).map_err(|e| e.to_string())?;
    recover(skins);
    let new = skins.join(format!("{NEW}{id}"));
    let done = (|| {
        fs::create_dir(&new).map_err(|e| e.to_string())?;
        let mut kept = BTreeMap::new();
        for (name, hash) in files {
            if !package::valid_name(&name) {
                continue;
            }
            let bytes = fs::read(from.join(&name)).map_err(|e| e.to_string())?;
            package::write(&new.join(&name), &bytes)?;
            kept.insert(name, hash);
        }
        finish(&new, id, shipped_revision(from), kept)?;
        place(skins, &new, id)
    })();
    if done.is_err() {
        let _ = clear(&new);
    }
    done.map(|()| true)
}

/// Remove the skin folder `id` from `skins`.
pub fn remove(skins: &Path, id: &str) -> Result<(), String> {
    if id.is_empty() || id.starts_with('.') || id.contains('/') {
        return Err("not a skin".into());
    }
    let (dir, gone) = (skins.join(id), skins.join(format!("{GONE}{id}")));
    let _ = clear(&gone);
    // Out of the list in one step, then its files.
    fs::rename(&dir, &gone).map_err(|e| format!("couldn't be removed ({e})"))?;
    sync(skins);
    let _ = clear(&gone);
    Ok(())
}

#[cfg(test)]
#[path = "install_tests.rs"]
pub(crate) mod tests;
