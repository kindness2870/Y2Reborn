//! Where every film was left and which were watched.
//!
//! The places are `state/videos.json` in the shape it always had (path to milliseconds), so
//! Restore Previous System keeps them; when a film was last seen and whether it is watched are
//! in a file of their own (`state/videos-seen.json`), which older versions do not know.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A film is worth a place once it ran this long.
const WORTH_MS: u64 = 10_000;

/// When a film was last seen and whether to its end.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Seen {
    /// Unix seconds.
    #[serde(default)]
    pub updated: i64,
    #[serde(default)]
    pub watched: bool,
}

/// Every film's place, by its path.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Films {
    pub places: BTreeMap<String, u64>,
    pub seen: BTreeMap<String, Seen>,
    /// Counts the changes: lists made from the places know when to be made again.
    pub generation: u64,
}

/// The end of a film that counts as watched: its last twentieth, from 15 seconds up to five
/// minutes (the credits).
fn credits(length_ms: u64) -> u64 {
    (length_ms / 20).clamp(15_000, 300_000)
}

impl Films {
    /// Whether `position_ms` of a film is a place to go on from.
    pub fn keeps(position_ms: u64, length_ms: u64) -> bool {
        position_ms >= WORTH_MS && position_ms + credits(length_ms) < length_ms
    }
    /// Where the film goes on, if it was left somewhere.
    pub fn place(&self, path: &str) -> Option<u64> {
        self.places.get(path).copied()
    }
    pub fn watched(&self, path: &str) -> bool {
        self.seen.get(path).is_some_and(|s| s.watched)
    }
    /// When the film was last seen (0: never).
    pub fn updated(&self, path: &str) -> i64 {
        self.seen.get(path).map_or(0, |s| s.updated)
    }
    /// The film is at `position_ms` now: keep the place, or note that it was seen to its end.
    pub fn record(&mut self, path: &str, length_ms: u64, position_ms: u64, now: i64) {
        if Self::keeps(position_ms, length_ms) {
            if self.place(path) == Some(position_ms) {
                return;
            }
            self.places.insert(path.to_owned(), position_ms);
            self.note(path, now, false);
        } else if position_ms >= WORTH_MS {
            self.set_watched(path, true, now);
        }
    }
    /// Watched films start over; one marked not watched is new again.
    pub fn set_watched(&mut self, path: &str, watched: bool, now: i64) {
        self.places.remove(path);
        if watched {
            self.note(path, now, true);
        } else {
            self.forget(path);
        }
    }
    pub fn forget(&mut self, path: &str) {
        self.places.remove(path);
        self.seen.remove(path);
        self.generation += 1;
    }
    fn note(&mut self, path: &str, updated: i64, watched: bool) {
        self.seen.insert(path.to_owned(), Seen { updated, watched });
        self.generation += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_film_keeps_its_place_and_is_watched_once_its_credits_run() {
        let hour = 3_600_000;
        let mut films = Films::default();
        films.record("/f", hour, 4_000, 1);
        assert_eq!(films, Films::default(), "the first seconds are no place");
        films.record("/f", hour, 600_000, 2);
        assert_eq!((films.place("/f"), films.updated("/f")), (Some(600_000), 2));
        assert!(!films.watched("/f"));
        // Three minutes before its end: an hour's credits.
        films.record("/f", hour, hour - 170_000, 3);
        assert_eq!(films.place("/f"), None);
        assert!(films.watched("/f"));
        // Seen again: in progress, not watched.
        films.record("/f", hour, 700_000, 4);
        assert!(films.place("/f").is_some() && !films.watched("/f"));
        films.set_watched("/f", false, 5);
        assert_eq!((films.place("/f"), films.updated("/f")), (None, 0));
    }

    #[test]
    fn a_short_clip_keeps_a_place_until_its_last_quarter_minute() {
        assert!(Films::keeps(30_000, 60_000));
        assert!(!Films::keeps(50_000, 60_000));
        assert!(!Films::keeps(20_000, 0), "an unknown length");
    }

    #[test]
    fn saving_a_place_that_did_not_move_changes_nothing() {
        let mut films = Films::default();
        films.record("/f", 600_000, 100_000, 1);
        let before = films.clone();
        films.record("/f", 600_000, 100_000, 9);
        assert_eq!(films, before);
    }
}
