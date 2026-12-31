//! Files of the library themselves: deleting one from the player (Y2Reborn #298) and the list of
//! those a scan could not read (Y2Reborn #304, `state/unread-files.json`).
use crate::Runtime;
use reborn_core::Source;
use std::{
    collections::HashSet,
    io::ErrorKind,
    path::{Path, PathBuf},
};

const UNREAD_FILE: &str = "state/unread-files.json";
/// A list longer than this helps nobody.
const UNREAD_MAX: usize = 500;

/// Whether `path` is a plain file of a storage that is in the player now: only such a file is
/// deleted, never a folder or what a link points to.
fn deletable(path: &Path, sources: &[Source]) -> bool {
    let climbs = path
        .components()
        .any(|c| matches!(c, std::path::Component::ParentDir));
    let stored = sources
        .iter()
        .any(|s| s.online && path.starts_with(&s.root) && path != s.root);
    stored && !climbs && std::fs::symlink_metadata(path).is_ok_and(|m| m.is_file())
}

/// The files still unread. `scanned`: every unread file a complete scan knows of, also in the
/// folders it did not open again; without a scan only files that are gone are dropped. The library
/// says nothing here: it keeps the row of a file that can no longer be read (Y2Reborn #304).
fn still_unread(
    before: &[PathBuf],
    scanned: Option<&[PathBuf]>,
    sources: &[Source],
) -> Vec<PathBuf> {
    // A card taken out keeps its files on the list.
    let away = |p: &Path| sources.iter().any(|s| !s.online && p.starts_with(&s.root));
    let kept = before
        .iter()
        .filter(|p| away(p) || (scanned.is_none() && p.exists()));
    let mut seen = HashSet::new();
    let mut files: Vec<PathBuf> = scanned
        .unwrap_or_default()
        .iter()
        .chain(kept)
        .filter(|p| seen.insert(p.as_path()))
        .cloned()
        .collect();
    files.sort();
    files.truncate(UNREAD_MAX);
    files
}

/// Remove a file; one on the SD card inside a write window, as the card is read-only between writes
/// (Y2Linux 8.27, Y2Reborn #298).
fn remove(path: &Path) -> std::io::Result<()> {
    let window = path.starts_with(reborn_platform::client::SD_ROOT)
        && reborn_platform::client::sd_write_window(true).is_ok();
    let removed = std::fs::remove_file(path);
    if window {
        let _ = reborn_platform::client::sd_write_window(false);
    }
    removed
}

impl Runtime {
    pub(crate) fn load_unread(&mut self) {
        self.model.library.unread = std::fs::read(self.root.join(UNREAD_FILE))
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default();
    }

    /// Bring the list of unread files up to date, after a scan with all it could not read.
    pub(crate) fn settle_unread(&mut self, scanned: Option<&[PathBuf]>) {
        let library = &mut self.model.library;
        let now = still_unread(&library.unread, scanned, &self.model.sources);
        if now == library.unread {
            return;
        }
        if let Ok(bytes) = serde_json::to_vec(&now) {
            // Losing the list costs a Scan for Music, nothing more.
            let _ = reborn_core::atomic_write(&self.root.join(UNREAD_FILE), &bytes);
        }
        library.unread = now;
        self.dirty.mark_render();
    }

    /// Delete a file of the library (asked before) and take it out of the lists and the queue.
    pub(crate) fn delete_file(&mut self, path: &Path) -> Result<(), String> {
        let library = &self.model.library;
        let known = library.unread.iter().any(|p| p == path)
            || library.tracks.iter().any(|t| t.path == path);
        if !known || !deletable(path, &self.model.sources) {
            self.ui.flash("This file is not on the player any more");
            return Ok(());
        }
        if self.model.current().is_some_and(|t| t.path == path) {
            self.ui
                .flash("This file is playing. Play something else first.");
            return Ok(());
        }
        if let Err(error) = remove(path) {
            // The errno alone: the message may name the file.
            let fields =
                serde_json::json!({"errno":error.raw_os_error(),"kind":error.kind().to_string()});
            self.log.emit(
                reborn_observability::Level::Warn,
                "files",
                "delete_failed",
                "",
                None,
                fields,
            );
            self.ui.flash(match error.kind() {
                ErrorKind::ReadOnlyFilesystem => "This storage can't be written to",
                _ => "The file could not be deleted",
            });
            return Ok(());
        }
        let queued: Vec<_> = self
            .model
            .queue
            .iter()
            .zip(&self.model.queue_entry_ids)
            .filter(|(t, _)| t.path == path)
            .map(|(_, id)| *id)
            .collect();
        if self.model.remove_entries(&queued) > 0 {
            self.upcoming_changed();
        }
        self.model.library.tracks.retain(|t| t.path != path);
        self.model.library.films.forget(&path.to_string_lossy());
        self.settle_unread(None);
        self.ui.invalidate_catalog();
        let tracks = std::mem::take(&mut self.model.library.tracks);
        self.ui.leave_empty_page(&mut self.model, &tracks);
        self.model.library.tracks = tracks;
        self.write_films();
        self.checkpoint();
        self.ui.flash("Deleted");
        self.dirty.mark_render();
        // The library forgets it with a scan of its folder; a scan that runs already sees that too.
        let _ = self.scanner.scan(self.model.sources.clone());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use reborn_core::MediaSource;

    fn source(root: &Path, online: bool) -> Source {
        Source {
            id: "s".into(),
            kind: MediaSource::Internal,
            root: root.into(),
            online,
            mount: String::new(),
            mount_id: None,
        }
    }

    #[test]
    fn only_a_plain_file_of_a_storage_in_the_player_is_deleted() {
        let dir = std::env::temp_dir().join(format!("reborn-delete-{}", std::process::id()));
        let root = dir.join("music");
        std::fs::create_dir_all(root.join("folder")).unwrap();
        std::fs::write(root.join("song.mp3"), b"x").unwrap();
        std::fs::write(dir.join("outside.mp3"), b"x").unwrap();
        std::os::unix::fs::symlink(dir.join("outside.mp3"), root.join("link.mp3")).unwrap();
        let here = [source(&root, true)];
        assert!(deletable(&root.join("song.mp3"), &here));
        for no in ["folder", "link.mp3", "gone.mp3", "../outside.mp3"] {
            assert!(!deletable(&root.join(no), &here), "{no}");
        }
        assert!(!deletable(&root, &here), "the storage itself");
        assert!(!deletable(&dir.join("outside.mp3"), &here));
        assert!(!deletable(&root.join("song.mp3"), &[source(&root, false)]));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn unread_files_stay_listed_until_they_are_read_or_gone() {
        let dir = std::env::temp_dir().join(format!("reborn-unread-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for f in ["a.mp3", "b.mp3", "c.mp3"] {
            std::fs::write(dir.join(f), b"x").unwrap();
        }
        let before = [dir.join("b.mp3"), dir.join("c.mp3"), dir.join("gone.mp3")];
        // The scan read c.mp3 this time.
        let met = [dir.join("a.mp3"), dir.join("b.mp3")];
        assert_eq!(
            still_unread(&before, Some(&met), &[source(&dir, true)]),
            met
        );
        // Without a scan (a file deleted, the library loaded) only what is gone leaves the list.
        assert_eq!(
            still_unread(&before, None, &[source(&dir, true)]),
            before[..2]
        );
        // The card is out: nothing is known about its files.
        for scanned in [None, Some(&[][..])] {
            assert_eq!(
                still_unread(&before, scanned, &[source(&dir, false)]),
                before
            );
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
