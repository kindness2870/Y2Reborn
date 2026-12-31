//! The listening history: what is written down about every song that played, skipped ones too.
//!
//! Only facts are kept (how much was heard, how the song came up, how it ended, where it was played
//! from). What they say about a listener's taste is worked out later (`recommend::taste`), so better
//! rules also read old plays, and Y2Wrapped can tell a year from the same rows. Podcasts, books,
//! films and radio are never written down. Pure data: `reborn-library` stores it.
use crate::{QueueOrigin, Screen, Track};
use serde::{Deserialize, Serialize};

/// An enum stored as a number. Numbers are never given to another meaning: an unknown one
/// (written by a newer version) reads as the first.
macro_rules! coded {
    ($(#[$doc:meta])* $name:ident { $($(#[$each:meta])* $variant:ident = $code:literal,)* }) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
        pub enum $name { #[default] $($(#[$each])* $variant,)* }
        impl $name {
            pub fn code(self) -> u8 {
                match self { $(Self::$variant => $code,)* }
            }
            pub fn from_code(code: u8) -> Self {
                match code { $($code => Self::$variant,)* _ => Self::default() }
            }
        }
    };
}

coded! {
    /// How a song came to play.
    Began {
        /// The next song of the list.
        Order = 0,
        /// The next song of a shuffled list.
        Shuffle = 1,
        /// The listener chose this song.
        Picked = 2,
        /// The first song of an album, a playlist or another list the listener started.
        Started = 3,
        /// Play Next or Add to Queue.
        Queued = 4,
        /// The same song once more: Previous to its start, or Repeat.
        Again = 5,
        /// Went on where it was left (after a sleep or a restart).
        Resumed = 6,
        /// Taken from Last.fm: only that it was heard, and when, is known.
        Imported = 7,
    }
}
coded! {
    /// How a play ended.
    Ended {
        /// Paused, asleep or switched off there; says nothing about the song.
        Stopped = 0,
        /// It played to its end.
        Finished = 1,
        /// Next was pressed.
        Next = 2,
        /// Previous was pressed.
        Previous = 3,
        /// Something else was chosen.
        Chosen = 4,
    }
}
coded! {
    /// Where a song was played from.
    Origin {
        Unknown = 0,
        Album = 1,
        Artist = 2,
        Playlist = 3,
        Genre = 4,
        Folder = 5,
        Search = 6,
        /// All songs of the player.
        Songs = 7,
        /// Recently Added, Recently Played, Most Played.
        History = 8,
        /// One of For You's lists.
        ForYou = 9,
        /// Start Mix.
        Mix = 10,
        /// Keep Playing went on after the queue's end.
        KeepPlaying = 11,
        Imported = 12,
    }
}
coded! {
    /// Something the listener said about a song outside of playing it.
    MarkKind {
        Loved = 0,
        Unloved = 1,
        AddedToPlaylist = 2,
        /// Less Like This.
        Less = 3,
    }
}

/// What a play says beside its times, as bits.
pub mod flag {
    /// The screen was off when it ended.
    pub const SCREEN_OFF: u16 = 1;
    pub const BLUETOOTH: u16 = 1 << 1;
    pub const SPEAKER: u16 = 1 << 2;
    pub const REPEAT_ONE: u16 = 1 << 3;
    /// Went back to hear a part again.
    pub const SEEK_BACK: u16 = 1 << 4;
    pub const SEEK_FORWARD: u16 = 1 << 5;
    pub const VOLUME_UP: u16 = 1 << 6;
    pub const LYRICS: u16 = 1 << 7;
}

/// One song as it was when it played. The file may be gone later; its plays still have a name.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Song {
    /// Empty for a song that was only ever heard elsewhere (Last.fm).
    pub path: String,
    pub artist: String,
    pub title: String,
    pub album: String,
    pub album_artist: String,
    pub genre: String,
    pub year: u16,
    pub duration_ms: u64,
    /// Plays counted before the history began (`play_stats`): their days are not known.
    pub before: u32,
}
impl Song {
    pub fn of(track: &Track) -> Self {
        let title = if track.title.trim().is_empty() {
            &track.filename
        } else {
            &track.title
        };
        Self {
            path: track.path.to_string_lossy().into_owned(),
            artist: track.artist.clone(),
            title: title.clone(),
            album: track.album.clone(),
            album_artist: track.album_artist.clone(),
            genre: track.genre.clone(),
            year: track.year,
            duration_ms: track.duration_ms,
            before: 0,
        }
    }
}

/// One play: the times in it, and what is known around it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Play {
    /// When it began, in UTC seconds; 0 while the clock was not set.
    pub at: i64,
    /// Local time was this many minutes ahead of UTC (Y2Wrapped's days and hours).
    pub zone_min: i16,
    pub start_ms: u32,
    pub end_ms: u32,
    pub heard_ms: u32,
    pub duration_ms: u32,
    pub began: Began,
    pub ended: Ended,
    pub origin: Origin,
    /// The playlist, genre or mix it was played from, where the song does not tell.
    pub origin_name: String,
    /// Plays with less than half an hour between them share a number.
    pub session: u32,
    pub flags: u16,
    /// Since the last button or wheel step: a player left alone plays to nobody.
    pub idle_s: u32,
}
impl Play {
    pub fn has(&self, bit: u16) -> bool {
        self.flags & bit != 0
    }
    /// How much of the song was heard, 0 to 1.
    pub fn share(&self) -> f32 {
        if self.duration_ms == 0 {
            return 0.;
        }
        (self.heard_ms as f32 / self.duration_ms as f32).min(1.)
    }
}

/// Whether plays of `track` are written down.
pub fn learns_from(track: &Track) -> bool {
    track.is_music() && !track.is_radio() && !track.book && !track.podcast && track.duration_ms > 0
}

/// The filters of For You's own lists of songs (`Screen::Tracks`) start so.
pub const FOR_YOU: &str = "for:";
/// The queue of a Start Mix.
pub const MIX: &str = "for:mix";

/// Where a queue was started, and the name that goes with it.
pub fn origin_of(origin: Option<&QueueOrigin>) -> (Origin, String) {
    let Some(QueueOrigin { screen, filter }) = origin else {
        return (Origin::Unknown, String::new());
    };
    let named = |prefix: &str| filter.strip_prefix(prefix).unwrap_or("").to_owned();
    match screen {
        Screen::Album | Screen::Albums => (Origin::Album, String::new()),
        Screen::Artist | Screen::Artists => (Origin::Artist, String::new()),
        Screen::Playlist | Screen::Playlists => {
            let name = std::path::Path::new(filter).file_stem();
            (
                Origin::Playlist,
                name.map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default(),
            )
        }
        Screen::Genres => (Origin::Genre, named("genre:")),
        Screen::Folders => (Origin::Folder, String::new()),
        Screen::Search => (Origin::Search, String::new()),
        Screen::Tracks if filter == MIX => (Origin::Mix, String::new()),
        Screen::Tracks if filter.starts_with(FOR_YOU) => (Origin::ForYou, named(FOR_YOU)),
        Screen::Tracks if filter.starts_with("genre:") => (Origin::Genre, named("genre:")),
        Screen::Tracks if filter.is_empty() => (Origin::Songs, String::new()),
        Screen::Tracks => (Origin::History, String::new()),
        _ => (Origin::Unknown, String::new()),
    }
}

/// Where a play stands in its song (`scrobble::Tracker`), without what is around it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Span {
    /// Which play of this run of the player it is (`Tracker::play_number`).
    pub number: u64,
    pub start_ms: u64,
    pub end_ms: u64,
    pub heard_ms: u64,
    pub duration_ms: u64,
    pub started_unix: Option<i64>,
    pub started_mono_ms: u64,
}
impl Span {
    /// It ran to its end on its own: the last look at it may be half a second old (screen off),
    /// and a crossfade leaves a song up to `fade_ms` early.
    pub fn reached_end(&self, fade_ms: u64) -> bool {
        self.end_ms.saturating_add(fade_ms).saturating_add(3_000) >= self.duration_ms
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_stable_and_unknown_ones_read_as_the_first() {
        for code in 0..8 {
            assert_eq!(Began::from_code(code).code(), code);
        }
        for code in 0..5 {
            assert_eq!(Ended::from_code(code).code(), code);
        }
        for code in 0..13 {
            assert_eq!(Origin::from_code(code).code(), code);
        }
        assert_eq!(Ended::from_code(200), Ended::Stopped);
        assert_eq!(Origin::from_code(200), Origin::Unknown);
    }

    #[test]
    fn a_queue_says_where_it_came_from() {
        let from = |screen, filter: &str| {
            origin_of(Some(&QueueOrigin {
                screen,
                filter: filter.into(),
            }))
        };
        assert_eq!(
            from(Screen::Playlist, "/m/Playlists/Night Drive.m3u8"),
            (Origin::Playlist, "Night Drive".into())
        );
        assert_eq!(
            from(Screen::Tracks, "genre:Jazz"),
            (Origin::Genre, "Jazz".into())
        );
        assert_eq!(
            from(Screen::Tracks, "for:repeat"),
            (Origin::ForYou, "repeat".into())
        );
        assert_eq!(from(Screen::Tracks, MIX).0, Origin::Mix);
        assert_eq!(from(Screen::Tracks, "most:played").0, Origin::History);
        assert_eq!(from(Screen::Tracks, "").0, Origin::Songs);
        assert_eq!(origin_of(None).0, Origin::Unknown);
    }
}
