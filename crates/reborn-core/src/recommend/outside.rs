//! Music that is not on the player: what to ask Last.fm, and which of its answers suit the
//! listener. The player cannot play any of it; a suggestion says why it is made and where to look.
use super::{facts::Names, keys, mixes::Links, taste::pair, Facts, Taste, DAY};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Kind {
    #[default]
    Artist,
    Album,
    Song,
}
impl Kind {
    pub fn key(self) -> &'static str {
        match self {
            Self::Artist => "artist",
            Self::Album => "album",
            Self::Song => "song",
        }
    }
    pub fn parse(key: &str) -> Option<Self> {
        [Self::Artist, Self::Album, Self::Song]
            .into_iter()
            .find(|k| k.key() == key)
    }
}

/// One question to Last.fm.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Ask {
    SimilarArtists(String),
    TopSongs(String),
    TopAlbums(String),
    SimilarSongs { artist: String, title: String },
}
impl Ask {
    /// The answer's name in the cache.
    pub fn key(&self) -> String {
        match self {
            Self::SimilarArtists(a) => format!("similar\u{1f}{}", keys::artist(a)),
            Self::TopSongs(a) => format!("songs\u{1f}{}", keys::artist(a)),
            Self::TopAlbums(a) => format!("albums\u{1f}{}", keys::artist(a)),
            Self::SimilarSongs { artist, title } => {
                format!(
                    "like\u{1f}{}\u{1f}{}",
                    keys::artist(artist),
                    keys::title(title)
                )
            }
        }
    }
}

/// One name in an answer.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Named {
    /// The artist, or whose song or album it is.
    pub artist: String,
    /// The song or album; empty for an artist.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    /// How alike it is, 0 to 1; for an artist's best known, 1 for the first and less after it.
    pub score: f32,
    pub url: String,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Answer {
    pub names: Vec<Named>,
}

/// Answers by `Ask::key`, with when they were given.
pub type Answers = HashMap<String, (i64, Answer)>;

/// Music the listener might get.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Suggestion {
    pub kind: Kind,
    pub artist: String,
    #[serde(default)]
    pub name: String,
    /// Why it is suggested, in a sentence.
    #[serde(default)]
    pub why: String,
    /// Its page on Last.fm.
    #[serde(default)]
    pub url: String,
}
impl Suggestion {
    /// The same for every spelling of it.
    pub fn key(&self) -> String {
        let artist = keys::artist(keys::lead(&self.artist));
        match self.kind {
            Kind::Artist => format!("artist\u{1f}{artist}"),
            Kind::Album => format!("album\u{1f}{artist}\u{1f}{}", keys::album(&self.name)),
            Kind::Song => format!("song\u{1f}{artist}\u{1f}{}", keys::title(&self.name)),
        }
    }
    pub fn title(&self) -> &str {
        match self.kind {
            Kind::Artist => &self.artist,
            Kind::Album | Kind::Song => &self.name,
        }
    }
    /// Where to hear it: its page on Last.fm, which links to the streaming services.
    pub fn page(&self) -> String {
        if !self.url.is_empty() {
            return self.url.clone();
        }
        let part = |name: &str| -> String {
            name.bytes()
                .map(|b| match b {
                    b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                        char::from(b).to_string()
                    }
                    b' ' => "+".into(),
                    b => format!("%{b:02X}"),
                })
                .collect()
        };
        let artist = part(&self.artist);
        let name = part(&self.name);
        match self.kind {
            Kind::Artist => format!("https://www.last.fm/music/{artist}"),
            Kind::Album => format!("https://www.last.fm/music/{artist}/{name}"),
            Kind::Song => format!("https://www.last.fm/music/{artist}/_/{name}"),
        }
    }
    pub fn owned(&self, facts: &Facts) -> bool {
        match self.kind {
            Kind::Artist => facts.owns_artist(&self.artist),
            Kind::Album => facts.owns_album(&self.artist, &self.name),
            Kind::Song => facts.owns_song(&self.artist, &self.name),
        }
    }
}

/// Answers older than this are asked for again.
const GOOD_FOR: i64 = 30 * DAY;
const SEED_ARTISTS: usize = 15;
const SEED_SONGS: usize = 15;
/// Suggested artists whose best known songs are fetched too.
const NEW_ARTISTS: usize = 8;
const LISTED: usize = 30;

/// What is not known yet (or no longer) about what the listener likes, most wanted first.
pub fn asks(taste: &Taste, facts: &Facts, answers: &Answers, now: i64) -> Vec<Ask> {
    let mut out = vec![];
    let artists = taste.top_artists(SEED_ARTISTS);
    let names: Vec<&String> = artists
        .iter()
        .filter_map(|a| facts.names.shown.get(*a as usize))
        .collect();
    out.extend(names.iter().map(|a| Ask::SimilarArtists(a.to_string())));
    for seed in song_seeds(taste) {
        out.push(Ask::SimilarSongs {
            artist: seed.artist.clone(),
            title: seed.title.clone(),
        });
    }
    for a in &names {
        out.push(Ask::TopSongs(a.to_string()));
        out.push(Ask::TopAlbums(a.to_string()));
    }
    let new = new_artists(taste, facts, answers, &HashSet::new());
    out.extend(
        new.into_iter()
            .take(NEW_ARTISTS)
            .map(|s| Ask::TopSongs(s.artist)),
    );
    let mut seen = HashSet::new();
    out.retain(|ask| {
        let key = ask.key();
        let fresh = answers
            .get(&key)
            // A clock that was set back must not keep an answer for good.
            .is_some_and(|(at, _)| (now - at).abs() < GOOD_FOR);
        !fresh && seen.insert(key)
    });
    out
}

/// The songs liked most, two of an artist at most.
fn song_seeds(taste: &Taste) -> Vec<&super::taste::Seed> {
    let mut per: HashMap<String, usize> = HashMap::new();
    taste
        .seeds
        .iter()
        .filter(|s| {
            let n = per.entry(keys::artist(&s.artist)).or_default();
            *n += 1;
            *n <= 2
        })
        .take(SEED_SONGS)
        .collect()
}

/// Which of the player's artists (and those heard elsewhere) Last.fm calls alike.
pub fn links(names: &Names, answers: &Answers) -> Links {
    let mut out = Links::new();
    for (key, (_, answer)) in answers {
        let Some(from) = key
            .strip_prefix("similar\u{1f}")
            .and_then(|name| names.find(name))
        else {
            continue;
        };
        for near in &answer.names {
            if let Some(to) = names.find(&near.artist).filter(|to| *to != from) {
                let link = out.entry(pair(from, to)).or_default();
                *link = link.max(near.score.clamp(0., 1.));
            }
        }
    }
    out
}

/// A candidate as its evidence adds up.
#[derive(Default)]
struct Found {
    what: Suggestion,
    score: f32,
    /// What it follows from, and how much each gave.
    from: Vec<(String, f32)>,
}
#[derive(Default)]
struct Pool(HashMap<String, Found>);
impl Pool {
    fn add(&mut self, what: Suggestion, score: f32, from: &str) {
        let found = self.0.entry(what.key()).or_default();
        if found.what.artist.is_empty() {
            found.what = what;
        }
        found.score += score;
        match found.from.iter_mut().find(|(name, _)| name == from) {
            Some((_, sum)) => *sum += score,
            None => found.from.push((from.to_owned(), score)),
        }
    }
    /// Best first, at most `per` of an artist; `why` makes the sentence from the two strongest.
    fn best(
        self,
        per: usize,
        no: &HashSet<String>,
        why: impl Fn(&str) -> String,
    ) -> Vec<Suggestion> {
        let mut list: Vec<Found> = self
            .0
            .into_iter()
            .filter(|(key, _)| !no.contains(key))
            .map(|(_, found)| found)
            .collect();
        list.sort_by(|a, b| {
            b.score
                .total_cmp(&a.score)
                .then_with(|| a.what.key().cmp(&b.what.key()))
        });
        let mut artists: HashMap<String, usize> = HashMap::new();
        list.into_iter()
            .filter(|f| {
                let n = artists.entry(keys::artist(&f.what.artist)).or_default();
                *n += 1;
                *n <= per
            })
            .take(LISTED)
            .map(|mut f| {
                f.from.sort_by(|a, b| b.1.total_cmp(&a.1));
                let names: Vec<&str> = f.from.iter().take(2).map(|(n, _)| n.as_str()).collect();
                f.what.why = why(&names.join(" and "));
                f.what
            })
            .collect()
    }
}

/// The three lists of Music You Don't Have. `no`: keys not to suggest (not interested, have it).
pub fn suggest(
    taste: &Taste,
    facts: &Facts,
    answers: &Answers,
    no: &HashSet<String>,
) -> (Vec<Suggestion>, Vec<Suggestion>, Vec<Suggestion>) {
    let artists = new_artists(taste, facts, answers, no);
    let answer = |ask: &Ask| answers.get(&ask.key()).map(|(_, a)| a.names.as_slice());
    // An artist nobody wants to hear of has no songs to suggest either.
    let refused = |artist: &str| {
        let key = Suggestion {
            artist: artist.to_owned(),
            ..Suggestion::default()
        }
        .key();
        no.contains(&key)
            || facts
                .names
                .find(artist)
                .is_some_and(|id| taste.artist(id) < -0.2)
    };
    let mut songs = Pool::default();
    let mut albums = Pool::default();
    for seed in song_seeds(taste) {
        let ask = Ask::SimilarSongs {
            artist: seed.artist.clone(),
            title: seed.title.clone(),
        };
        for near in answer(&ask).into_iter().flatten() {
            if !refused(&near.artist) && !facts.owns_song(&near.artist, &near.name) {
                let what = suggestion(Kind::Song, near);
                songs.add(what, seed.like * near.score, &format!("“{}”", seed.title));
            }
        }
    }
    let loved: Vec<(&str, f32)> = taste
        .top_artists(SEED_ARTISTS)
        .into_iter()
        .filter_map(|a| Some((facts.names.shown.get(a as usize)?.as_str(), taste.artist(a))))
        .collect();
    for (artist, like) in &loved {
        for near in answer(&Ask::TopSongs(artist.to_string()))
            .into_iter()
            .flatten()
        {
            if !facts.owns_song(&near.artist, &near.name) {
                songs.add(
                    suggestion(Kind::Song, near),
                    like * near.score * 0.6,
                    artist,
                );
            }
        }
        for near in answer(&Ask::TopAlbums(artist.to_string()))
            .into_iter()
            .flatten()
        {
            let real = !near.name.is_empty() && near.name != "(null)" && near.name != "[unknown]";
            // Last.fm lists singles as albums: one named like a song that is there is that song.
            let single = facts.owns_song(&near.artist, &near.name);
            if real && !single && !facts.owns_album(&near.artist, &near.name) {
                albums.add(suggestion(Kind::Album, near), like * near.score, artist);
            }
        }
    }
    for (place, new) in artists.iter().take(NEW_ARTISTS).enumerate() {
        let like = 0.5 / (1. + place as f32 * 0.2);
        for near in answer(&Ask::TopSongs(new.artist.clone()))
            .into_iter()
            .flatten()
            .take(3)
        {
            let what = suggestion(Kind::Song, near);
            songs.add(what, like * near.score, &new.artist);
        }
    }
    let because = |from: &str| format!("Because you like {from}.");
    (
        artists,
        albums.best(3, no, because),
        songs.best(3, no, because),
    )
}

fn suggestion(kind: Kind, from: &Named) -> Suggestion {
    Suggestion {
        kind,
        artist: from.artist.clone(),
        name: from.name.clone(),
        why: String::new(),
        url: from.url.clone(),
    }
}

/// Artists that are not on the player and like several the listener loves.
fn new_artists(
    taste: &Taste,
    facts: &Facts,
    answers: &Answers,
    no: &HashSet<String>,
) -> Vec<Suggestion> {
    let mut pool = Pool::default();
    for a in taste.top_artists(SEED_ARTISTS) {
        let Some(name) = facts.names.shown.get(a as usize) else {
            continue;
        };
        let ask = Ask::SimilarArtists(name.clone());
        let near = answers.get(&ask.key()).map(|(_, a)| a.names.as_slice());
        for near in near.into_iter().flatten() {
            if near.score >= 0.1 && !facts.owns_artist(&near.artist) {
                let what = suggestion(Kind::Artist, near);
                pool.add(what, taste.artist(a) * near.score, name);
            }
        }
    }
    pool.best(1, no, |from| format!("Because you like {from}."))
}
