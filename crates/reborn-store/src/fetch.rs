//! Downloads for the store, through the `curl` binary as the radio does (no TLS stack in Reborn).
//! HTTPS only, also after a redirect. What arrives is checked against the signed catalogue by the
//! callers here, never trusted for where it came from.
use crate::{catalog::CATALOG_MAX, sha256};
use std::{
    io::Read,
    process::{Command, Stdio},
    sync::atomic::{AtomicBool, AtomicU64, Ordering},
};

/// Where a store lies (GitHub Pages of Y2Reborn), and the variable that names another place for
/// tests on the host.
pub struct Store(&'static str, &'static str);

/// `site/skins/store/`.
pub const SKINS: Store = Store(
    "https://schulzcode.github.io/Y2Reborn/skins/store/",
    "REBORN_SKIN_STORE",
);
/// `site/apps/store/`.
pub const APPS: Store = Store(
    "https://schulzcode.github.io/Y2Reborn/apps/store/",
    "REBORN_APP_STORE",
);
const CATALOG: &str = "catalog.signed";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// No answer: Wi-Fi, name resolution, a stall.
    Offline,
    /// The store answered, but not with what was asked for.
    Missing,
    /// Not the bytes the catalogue names.
    Damaged,
    Cancelled,
}

/// How far a download is, and the wish to end it; shared with the screen.
#[derive(Debug, Default)]
pub struct Progress {
    pub bytes: AtomicU64,
    pub cancel: AtomicBool,
}

fn get(store: &Store, path: &str, limit: u64, progress: &Progress) -> Result<Vec<u8>, Error> {
    let base = std::env::var(store.1).unwrap_or_else(|_| store.0.into());
    let protocols = if base.starts_with("http://127.0.0.1:") {
        "=http"
    } else {
        "=https"
    };
    let curl = std::env::var("REBORN_CURL").unwrap_or_else(|_| "/usr/bin/curl".into());
    let mut child = Command::new(curl)
        .args(["--silent", "--fail", "--globoff", "--location"])
        .args(["--max-redirs", "3", "--proto", protocols])
        .args(["--proto-redir", protocols, "--connect-timeout", "10"])
        .args(["--speed-limit", "100", "--speed-time", "20"])
        .args(["--max-filesize", &limit.to_string()])
        .args(["--user-agent", "Y2Reborn", "--"])
        .arg(format!("{base}{path}"))
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|_| Error::Offline)?;
    let mut out = Vec::new();
    let mut ended = child.stdout.take().map(|mut pipe| {
        let mut chunk = [0; 16 * 1024];
        loop {
            if progress.cancel.load(Ordering::Relaxed) {
                return Err(Error::Cancelled);
            }
            match pipe.read(&mut chunk) {
                Ok(0) => return Ok(()),
                Ok(n) if (out.len() + n) as u64 > limit => return Err(Error::Damaged),
                Ok(n) => out.extend_from_slice(&chunk[..n]),
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => return Err(Error::Offline),
            }
            progress.bytes.store(out.len() as u64, Ordering::Relaxed);
        }
    });
    if !matches!(ended, Some(Ok(()))) {
        let _ = child.kill();
    }
    let status = child.wait().map_err(|_| Error::Offline)?;
    match ended.take().unwrap_or(Err(Error::Offline)) {
        Ok(()) if status.success() => Ok(out),
        // 22: an HTTP error; 63: larger than asked for.
        Ok(()) if status.code() == Some(22) => Err(Error::Missing),
        Ok(()) if status.code() == Some(63) => Err(Error::Damaged),
        Ok(()) => Err(Error::Offline),
        Err(error) => Err(error),
    }
}

/// The catalogue as served, not yet verified (`Catalog::read`).
pub fn catalog(store: &Store, progress: &Progress) -> Result<Vec<u8>, Error> {
    get(store, CATALOG, CATALOG_MAX, progress)
}

/// The file at `path`, whose SHA-256 the catalogue gives.
pub fn file(
    store: &Store,
    path: &str,
    hash: &str,
    limit: u64,
    progress: &Progress,
) -> Result<Vec<u8>, Error> {
    let bytes = get(store, path, limit, progress)?;
    if sha256(&bytes) != hash.to_ascii_lowercase() {
        return Err(Error::Damaged);
    }
    Ok(bytes)
}
