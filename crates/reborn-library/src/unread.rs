//! The names of a folder's unread files, kept with its record in `scan_folder_unread` (Y2Reborn
//! #304). A quick scan does not read an unchanged folder again: it counted such files without being
//! able to name them, and Settings → Library had a number but no list. The table is additive, as
//! `unplayable`'s: an older Reborn ignores it, and a row counts only while its `mtime` matches the
//! folder record.
use super::{err, Folder};
use rusqlite::{params, Transaction};

impl Folder {
    /// Whether the record can name each of its unread files.
    pub(super) fn names_unread(&self) -> bool {
        self.unread.as_ref().map_or(0, Vec::len) as u64 == self.unreadable
    }
}

/// Forget the names of `source` (with its folder records).
pub(super) fn forget(tx: &Transaction<'_>, source: &str) -> Result<(), String> {
    tx.execute(
        "DELETE FROM scan_folder_unread WHERE source_id=?1",
        [source],
    )
    .map(drop)
    .map_err(err)
}

/// Keep the names of one walked folder; most have none.
pub(super) fn record(tx: &Transaction<'_>, source: &str, folder: &Folder) -> Result<(), String> {
    let Some(names) = folder.unread.as_ref().filter(|names| !names.is_empty()) else {
        return Ok(());
    };
    let names = serde_json::to_string(names).map_err(|e| e.to_string())?;
    tx.prepare_cached("INSERT INTO scan_folder_unread VALUES(?1,?2,?3,?4)")
        .map_err(err)?
        .execute(params![source, folder.path, folder.mtime, names])
        .map(drop)
        .map_err(err)
}

/// The names stored with a folder record (the `files` column of the join), None when missing.
pub(super) fn parse(names: Option<String>) -> Option<Vec<String>> {
    serde_json::from_str(&names?).ok()
}
