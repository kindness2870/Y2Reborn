//! The skin store (docs/SKIN-STORE.md): a signed catalogue, one package per skin, and their place
//! in the Skins folder.
//!
//! What protects the player, in this order:
//! 1. the catalogue is read only after its Ed25519 signature holds (`catalog`), and an older one
//!    than the newest seen is refused, so a withdrawal can't be hidden;
//! 2. a package or picture is used only when its size and SHA-256 are the catalogue's (`fetch`);
//! 3. a package holds plain files of the few kinds a skin needs, inside its folder and within its
//!    announced size (`package`);
//! 4. it is unpacked beside the skins, loaded once by the skin engine and only then renamed into
//!    place (`install`), so a power cut leaves the old skin or the new one.
//!
//! Apps (docs/APP-STORE.md, `apps`) go the same way with keys of their own; the platform installs
//! them.
//!
//! The transport (GitHub Pages, TLS) is not trusted for any of this.
pub mod apps;
pub mod catalog;
pub mod fetch;
pub mod install;
pub mod package;

pub use catalog::{Catalog, Entry, Picture, Withdrawn};

/// SHA-256 as lowercase hex.
pub fn sha256(bytes: &[u8]) -> String {
    hex(&hmac_sha256::Hash::hash(bytes))
}

pub(crate) fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// `N` bytes from exactly `2 * N` hex digits.
pub(crate) fn unhex<const N: usize>(text: &str) -> Option<[u8; N]> {
    if text.len() != 2 * N || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = [0; N];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&text[2 * i..2 * i + 2], 16).ok()?;
    }
    Some(out)
}
