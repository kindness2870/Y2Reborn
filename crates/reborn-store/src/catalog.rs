//! The store's catalogue: one file, its first line the signature over everything after it.
//!
//! ```text
//! y2reborn-skins/1 <key id> <Ed25519 signature, 128 hex digits>
//! {"schema": 1, "serial": …, "skins": […], "withdrawn": […]}
//! ```
//! One file, so a page cache can never serve a catalogue with another one's signature. The
//! signed bytes are `y2reborn-skins/1`, a newline and the JSON: a signature made for anything else
//! (an update, another format) never fits.
use crate::unhex;
use ed25519_compact::{PublicKey, Signature};
use serde::Deserialize;

const MAGIC: &str = "y2reborn-skins/1";
const SCHEMA: u32 = 1;
/// Largest catalogue read, in bytes (about 600 bytes a skin).
pub const CATALOG_MAX: u64 = 2 * 1024 * 1024;
/// Largest package and what one may unpack to.
pub const PACKAGE_MAX: u64 = 8 * 1024 * 1024;
pub const UNPACKED_MAX: u64 = 24 * 1024 * 1024;
pub const PICTURE_MAX: u64 = 1024 * 1024;
const PICTURES: usize = 8;

/// A public key the player trusts: its name in the catalogue's first line, and the key.
pub type Key = (&'static str, &'static str);

/// The store's own keys (never the system update's). The second is kept offline and signs nothing
/// until the first is lost; retiring one is a release without it.
pub const KEYS: &[Key] = &[
    (
        "skins-2026-a",
        "3e412657d2f73e9bfafc6b069319441c22bb98de23aabfbcae2417774a2cdc26",
    ),
    (
        "skins-2026-b",
        "f08d69f20fb6175d153fa53c87b31a31389e43d5106f1991f237b0a3fd00de7d",
    ),
];

/// A picture of a skin: where it lies below the store's address.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct Picture {
    pub path: String,
    pub sha256: String,
    #[serde(default)]
    pub label: String,
}

/// One skin on offer.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct Entry {
    /// The folder it is installed as.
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
    /// The oldest Reborn it is made for ("" for any).
    #[serde(default)]
    pub needs: String,
    pub package: String,
    pub sha256: String,
    pub size: u64,
    pub unpacked: u64,
    #[serde(default)]
    pub pictures: Vec<Picture>,
    /// Background and accent, `#RRGGBB`.
    #[serde(default)]
    pub swatch: Vec<String>,
}

/// A skin taken back: its revisions up to this one.
#[derive(Clone, Debug, Default, Deserialize, PartialEq, Eq)]
pub struct Withdrawn {
    pub id: String,
    pub revision: u32,
    #[serde(default)]
    pub reason: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Catalog {
    pub serial: u64,
    pub skins: Vec<Entry>,
    pub withdrawn: Vec<Withdrawn>,
}

#[derive(Deserialize)]
struct Document {
    schema: u32,
    serial: u64,
    skins: Vec<serde_json::Value>,
    #[serde(default)]
    withdrawn: Vec<serde_json::Value>,
}

/// A skin's id in the store: also its folder's name, on every file system.
pub fn valid_id(id: &str) -> bool {
    (2..=40).contains(&id.len())
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && !id.starts_with('-')
        && !id.ends_with('-')
}

/// A path below the store's address: plain names only.
pub(crate) fn valid_path(path: &str) -> bool {
    path.len() <= 200
        && path.split('/').all(|part| {
            !part.is_empty()
                && !part.starts_with('.')
                && part.bytes().all(|b| {
                    b.is_ascii_lowercase() || b.is_ascii_digit() || matches!(b, b'-' | b'.')
                })
        })
}

/// One line of text for the screen: no control characters, at most `max` characters.
pub(crate) fn plain(text: &str, max: usize) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .filter(|c| !c.is_control())
        .take(max)
        .collect()
}

impl Entry {
    fn checked(mut self) -> Option<Self> {
        let sound = valid_id(&self.id)
            && self.revision > 0
            && valid_path(&self.package)
            && unhex::<32>(&self.sha256).is_some()
            && (1..=PACKAGE_MAX).contains(&self.size)
            && (1..=UNPACKED_MAX).contains(&self.unpacked);
        self.name = plain(&self.name, 40);
        self.author = plain(&self.author, 60);
        self.description = plain(&self.description, 300);
        self.version = plain(&self.version, 20);
        self.license = plain(&self.license, 60);
        self.pictures
            .retain(|p| valid_path(&p.path) && unhex::<32>(&p.sha256).is_some());
        self.pictures.truncate(PICTURES);
        (sound && !self.name.is_empty()).then_some(self)
    }

    /// Whether Reborn `version` can use it ("1.0.0-beta.9.3.78" against `needs`).
    pub fn runs_on(&self, version: &str) -> bool {
        let numbers = |text: &str| -> Vec<u32> {
            text.split(|c: char| !c.is_ascii_digit())
                .filter_map(|n| n.parse().ok())
                .collect()
        };
        // A release (1.0.0) is newer than each of its betas.
        let beta = |text: &str| text.contains("beta");
        let core = |text: &str| numbers(text.split('-').next().unwrap_or_default());
        if self.needs.is_empty() {
            return true;
        }
        match core(version).cmp(&core(&self.needs)) {
            std::cmp::Ordering::Equal => {
                !beta(version) || (beta(&self.needs) && numbers(version) >= numbers(&self.needs))
            }
            order => order.is_gt(),
        }
    }
}

/// What a signed file of the kind `magic` says, once the signature of one of `keys` holds.
pub(crate) fn signed<'a>(
    bytes: &'a [u8],
    magic: &str,
    keys: &[Key],
) -> Result<&'a [u8], &'static str> {
    let end = bytes
        .iter()
        .position(|b| *b == b'\n')
        .ok_or("not a catalogue")?;
    let line = std::str::from_utf8(&bytes[..end]).map_err(|_| "not a catalogue")?;
    let json = &bytes[end + 1..];
    let mut words = line.split(' ');
    if words.next() != Some(magic) {
        return Err("not a catalogue");
    }
    let name = words.next().unwrap_or_default();
    let signature = words.next().and_then(unhex::<64>);
    let (Some(signature), None) = (signature, words.next()) else {
        return Err("not a catalogue");
    };
    let key = keys
        .iter()
        .find(|(id, _)| *id == name)
        .and_then(|(_, key)| unhex::<32>(key))
        .ok_or("unknown key")?;
    let mut signed = Vec::with_capacity(magic.len() + 1 + json.len());
    signed.extend_from_slice(magic.as_bytes());
    signed.push(b'\n');
    signed.extend_from_slice(json);
    PublicKey::new(key)
        .verify(&signed, &Signature::new(signature))
        .map_err(|_| "wrong signature")?;
    Ok(json)
}

impl Catalog {
    /// The catalogue in `bytes`, once its signature holds. An entry this Reborn can't read is left
    /// out; everything else wrong refuses the whole file.
    pub fn read(bytes: &[u8], keys: &[Key]) -> Result<Self, &'static str> {
        let json = signed(bytes, MAGIC, keys)?;
        let document: Document = serde_json::from_slice(json).map_err(|_| "unreadable")?;
        if document.schema != SCHEMA {
            return Err("made for a newer Reborn");
        }
        let mut skins: Vec<Entry> = document
            .skins
            .into_iter()
            .filter_map(|v| serde_json::from_value::<Entry>(v).ok()?.checked())
            .collect();
        skins.sort_by_key(|s| s.name.to_lowercase());
        let mut seen = std::collections::HashSet::new();
        skins.retain(|s| seen.insert(s.id.clone()));
        let withdrawn = document
            .withdrawn
            .into_iter()
            .filter_map(|v| serde_json::from_value::<Withdrawn>(v).ok())
            .filter(|w| valid_id(&w.id))
            .map(|w| Withdrawn {
                reason: plain(&w.reason, 200),
                ..w
            })
            .collect();
        Ok(Self {
            serial: document.serial,
            skins,
            withdrawn,
        })
    }

    pub fn skin(&self, id: &str) -> Option<&Entry> {
        self.skins.iter().find(|s| s.id == id)
    }

    /// Why the installed `revision` of `id` was taken back, if it was.
    pub fn withdrawn(&self, id: &str, revision: u32) -> Option<&Withdrawn> {
        self.withdrawn
            .iter()
            .find(|w| w.id == id && revision <= w.revision)
    }
}

#[cfg(test)]
#[path = "catalog_tests.rs"]
mod tests;
