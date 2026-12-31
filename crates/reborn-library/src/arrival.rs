//! When a song came to the player, for Recently Added (Y2Linux #224). A copy made in Finder, or with a
//! card reader, keeps the date the file had on the computer: by that date a song bought last year never
//! showed. The first scan that finds a file stamps it; every file one scan finds shares its stamp, and
//! their own dates order them. A storage's first scan stamps nothing (`added` 0): all of it would be new.
//! The column is additive: an older Reborn ignores it and leaves 0 in the rows it writes.
use super::err;
use rusqlite::{params, Connection};
use std::time::{SystemTime, UNIX_EPOCH};

/// The stamp of the scan under way, made when it first writes a song.
pub(super) struct Arrival {
    first_scan: bool,
    stamp: Option<i64>,
}

impl Arrival {
    /// Before a scan of `source` writes anything.
    pub(super) fn of_scan(c: &Connection, source: &str) -> Result<Self, String> {
        c.query_row(
            "SELECT NOT EXISTS(SELECT 1 FROM tracks WHERE source_id=?1)",
            params![source],
            |r| r.get(0),
        )
        .map(|first_scan| Self {
            first_scan,
            stamp: None,
        })
        .map_err(err)
    }

    pub(super) fn stamp(&mut self, c: &Connection) -> Result<i64, String> {
        if self.first_scan {
            return Ok(0);
        }
        if let Some(stamp) = self.stamp {
            return Ok(stamp);
        }
        let stamp = after_all(c, now())?;
        self.stamp = Some(stamp);
        Ok(stamp)
    }
}

/// `now`, or just after the library's newest song when the clock is behind it (not set yet, or a file
/// dated in the future): what comes later always sorts later.
fn after_all(c: &Connection, now: i64) -> Result<i64, String> {
    let newest: i64 = c
        .query_row(
            "SELECT ifnull(max(max(added,mtime)),0) FROM tracks",
            [],
            |r| r.get(0),
        )
        .map_err(err)?;
    Ok(now.max(newest.saturating_add(1)))
}

/// In `mtime`'s unit (nanoseconds).
fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |t| i64::try_from(t.as_nanos()).unwrap_or(i64::MAX))
}

#[cfg(test)]
#[path = "arrival_tests.rs"]
mod tests;
