//! For You: what to listen to next, worked out from what was listened to before
//! (`listening`), on the player itself. Pure logic: `reborn-library` keeps the history,
//! the app's `for_you` worker calls this.
//!
//! - `keys`: when two names mean the same song, album or artist.
//! - `facts`: the library as numbers.
//! - `taste`: how much the listener likes each song, artist and genre, and who is heard together.
//! - `mixes`: lists of songs on the player.
//! - `outside`: music that is not on the player, from Last.fm's similar artists and songs.
pub mod facts;
pub mod keys;
pub mod mixes;
pub mod outside;
pub mod taste;

pub use facts::Facts;
pub use outside::{Answer, Ask, Kind, Named, Suggestion};
pub use taste::{Heard, Taste};

/// Seconds in a day.
pub(crate) const DAY: i64 = 86_400;

/// A small random generator (splitmix64): the same seed makes the same list, so a day's mixes
/// stay as they are.
pub(crate) struct Dice(u64);
impl Dice {
    pub(crate) fn new(seed: u64) -> Self {
        Self(seed)
    }
    /// Above 0, at most 1.
    pub(crate) fn roll(&mut self) -> f32 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        ((z >> 40) + 1) as f32 / (1u64 << 24) as f32
    }
}

/// A list of songs For You made.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MadeList {
    /// After `listening::FOR_YOU` in the page's filter: "repeat", "mix1".
    pub key: String,
    pub title: String,
    /// What is in it, or why.
    pub about: String,
    /// The songs, as `Track::id`.
    pub songs: Vec<i64>,
}

/// How far For You is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    /// Not asked for yet.
    #[default]
    Idle,
    /// Being worked out for the first time.
    Making,
    Ready,
}

/// How far fetching from Last.fm is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Fetching {
    #[default]
    Idle,
    Running,
    /// Why it stopped, for the listener.
    Failed(String),
}

/// The import of older plays from Last.fm.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Importing {
    #[default]
    Idle,
    /// Plays taken over so far.
    Running(u32),
    Done(u32),
    Failed(String),
}

/// What For You shows (the worker's last answer).
#[derive(Clone, Debug, Default)]
pub struct ForYou {
    pub phase: Phase,
    /// Changes with every answer: lists on screen are built again.
    pub generation: u64,
    pub lists: Vec<MadeList>,
    pub artists: Vec<Suggestion>,
    pub albums: Vec<Suggestion>,
    pub songs: Vec<Suggestion>,
    pub wishes: Vec<Wish>,
    pub fetching: Fetching,
    pub importing: Importing,
    /// Plays written down, those from Last.fm too.
    pub plays: u32,
}
impl ForYou {
    pub fn list(&self, key: &str) -> Option<&MadeList> {
        self.lists.iter().find(|l| l.key == key)
    }
    /// The suggestions of one kind.
    pub fn suggested(&self, kind: Kind) -> &[Suggestion] {
        match kind {
            Kind::Artist => &self.artists,
            Kind::Album => &self.albums,
            Kind::Song => &self.songs,
        }
    }
    /// One suggestion or wish by its key.
    pub fn find(&self, key: &str) -> Option<&Suggestion> {
        let all = [&self.artists, &self.albums, &self.songs];
        all.into_iter()
            .flatten()
            .chain(self.wishes.iter().map(|w| &w.what))
            .find(|s| s.key() == key)
    }
    pub fn wished(&self, key: &str) -> bool {
        self.wishes.iter().any(|w| w.what.key() == key)
    }
}

/// Something on the wishlist.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Wish {
    pub what: Suggestion,
    /// It is on the player by now.
    pub arrived: bool,
}

/// What the listener asks of For You.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Request {
    /// Play what goes with these songs (library indices); the mix gets this name.
    StartMix {
        seeds: Vec<usize>,
        name: String,
    },
    /// Less Like This, for a song of the library.
    Less(usize),
    Wish(String),
    Unwish(String),
    /// Not Interested.
    Dismiss(String),
    /// I Already Have This.
    Have(String),
    SetLearn(bool),
    SetOutside(bool),
    SetKeepPlaying(bool),
    /// Take over the plays Last.fm has from before.
    Import,
    /// Forget everything that was played.
    Clear,
}
