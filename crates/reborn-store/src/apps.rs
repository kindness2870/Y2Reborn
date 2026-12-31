//! The app store's catalogue and packages (docs/APP-STORE.md). Signed as the skins' (`catalog`), with
//! keys that sign apps alone. An app runs isolated by the platform whatever is in its package; what is
//! checked here is that it is the one offered, asking for what the owner was shown.
use crate::catalog::{plain, signed, valid_id, valid_path, Key, Withdrawn};
use crate::catalog::{PACKAGE_MAX, UNPACKED_MAX};
use crate::{package, sha256, unhex};
use serde::Deserialize;
use std::{fs, path::Path};

const MAGIC: &str = "y2reborn-apps/1";
const SCHEMA: u32 = 1;
const MANIFEST: &str = "manifest.json";
/// Read by the platform (`app list`): which revision of the store an app is.
const RECEIPT: &str = "store.json";
const PACKAGE: package::Kind = package::Kind {
    name: "an app",
    files: 500,
    valid: valid_name,
    needed: MANIFEST,
};

/// The second is kept offline and signs nothing until the first is lost.
pub const KEYS: &[Key] = &[
    (
        "apps-2026-a",
        "7a6847c8d2638a2479078babdf60b9c452bff73f75a30ffbc7343bdfcc96d566",
    ),
    (
        "apps-2026-b",
        "1a427db63f29f06e8c354d06ffb731328a2341e3d0c9bb4de9478d29c09cd2f2",
    ),
];

/// One app on offer.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct AppEntry {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub author: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub version: String,
    /// Counts up with every published change; `version` is only shown.
    pub revision: u32,
    #[serde(default)]
    pub license: String,
    /// The program interface it needs.
    pub api: u32,
    pub permissions: Vec<String>,
    pub package: String,
    pub sha256: String,
    pub size: u64,
    pub unpacked: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AppCatalog {
    pub serial: u64,
    pub apps: Vec<AppEntry>,
    pub withdrawn: Vec<Withdrawn>,
}

#[derive(Deserialize)]
struct Document {
    schema: u32,
    serial: u64,
    apps: Vec<serde_json::Value>,
    #[serde(default)]
    withdrawn: Vec<serde_json::Value>,
}

/// A file's name inside an app, on every file system.
fn valid_name(name: &str) -> bool {
    let plain = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b' ' | b'.' | b'_' | b'-');
    name.len() <= 120
        && name != RECEIPT
        && name.split('/').count() <= 5
        && name.split('/').all(|part| {
            !part.is_empty()
                && !part.starts_with(['.', ' ', '-'])
                && !part.ends_with(['.', ' '])
                && part.bytes().all(plain)
        })
}

impl AppEntry {
    fn checked(mut self) -> Option<Self> {
        let sound = valid_id(&self.id)
            && self.revision > 0
            && self.api > 0
            && valid_path(&self.package)
            && unhex::<32>(&self.sha256).is_some()
            && (1..=PACKAGE_MAX).contains(&self.size)
            && (1..=UNPACKED_MAX).contains(&self.unpacked)
            // Never from the store, whoever signed it.
            && !self.permissions.iter().any(|p| p == "full_access");
        self.name = plain(&self.name, 40);
        self.author = plain(&self.author, 60);
        self.description = plain(&self.description, 200);
        self.version = plain(&self.version, 32);
        self.license = plain(&self.license, 60);
        self.permissions.sort();
        self.permissions.dedup();
        (sound && !self.name.is_empty()).then_some(self)
    }
}

impl AppCatalog {
    /// The catalogue in `bytes`, once its signature holds. An entry this Reborn can't read is left
    /// out; everything else wrong refuses the whole file.
    pub fn read(bytes: &[u8], keys: &[Key]) -> Result<Self, &'static str> {
        let json = signed(bytes, MAGIC, keys)?;
        let document: Document = serde_json::from_slice(json).map_err(|_| "unreadable")?;
        if document.schema != SCHEMA {
            return Err("made for a newer Reborn");
        }
        let mut apps: Vec<AppEntry> = document
            .apps
            .into_iter()
            .filter_map(|v| serde_json::from_value::<AppEntry>(v).ok()?.checked())
            .collect();
        apps.sort_by_key(|a| a.name.to_lowercase());
        let mut seen = std::collections::HashSet::new();
        apps.retain(|a| seen.insert(a.id.clone()));
        let withdrawn = document.withdrawn.into_iter();
        let withdrawn = withdrawn
            .filter_map(|v| serde_json::from_value::<Withdrawn>(v).ok())
            .map(|w| Withdrawn {
                reason: plain(&w.reason, 200),
                ..w
            })
            .collect();
        Ok(Self {
            serial: document.serial,
            apps,
            withdrawn,
        })
    }

    pub fn app(&self, id: &str) -> Option<&AppEntry> {
        self.apps.iter().find(|a| a.id == id)
    }
}

#[derive(Deserialize)]
struct Manifest {
    id: String,
    api: u32,
    role: String,
    #[serde(default)]
    permissions: Vec<String>,
}

/// Unpack the verified `gzip` of `entry` into the new folder `into`, ready for the platform to
/// install. On an error nothing stays.
pub fn unpack(entry: &AppEntry, gzip: &[u8], into: &Path) -> Result<(), String> {
    if gzip.len() as u64 != entry.size || sha256(gzip) != entry.sha256.to_ascii_lowercase() {
        return Err("The download was damaged. Try again.".into());
    }
    let done = (|| {
        fs::create_dir(into).map_err(|e| format!("couldn't be saved ({e})"))?;
        package::unpack(&PACKAGE, gzip, entry.unpacked, into)?;
        let text = fs::read(into.join(MANIFEST)).map_err(|e| e.to_string())?;
        let mut manifest: Manifest =
            serde_json::from_slice(&text).map_err(|_| "its manifest can't be read")?;
        manifest.permissions.sort();
        // What the owner was shown is what it gets.
        let same = manifest.id == entry.id
            && manifest.api == entry.api
            && manifest.role == "app"
            && manifest.permissions == entry.permissions;
        if !same {
            return Err("It isn't what the store says it is.".into());
        }
        let receipt = serde_json::json!({"id": entry.id, "revision": entry.revision});
        package::write(&into.join(RECEIPT), receipt.to_string().as_bytes())
    })();
    if done.is_err() {
        let _ = fs::remove_dir_all(into);
    }
    done
}

#[cfg(test)]
#[path = "apps_tests.rs"]
mod tests;
