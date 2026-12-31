//! How much the listener likes each song, artist and genre, read from the plays, and which artists
//! are heard together.
use super::{facts::Names, keys, Facts, DAY};
use crate::listening::{flag, Began, Ended, Origin, Play, Song};
use std::collections::{HashMap, HashSet};

/// What counts of a play for taste (a year of them stays small in memory).
#[derive(Clone, Copy, Debug, Default)]
pub struct Heard {
    /// Which of the songs given with it.
    pub song: u32,
    pub at: i64,
    pub session: u32,
    pub share: f32,
    /// Less than half a minute of it, or less than a seventh.
    pub barely: bool,
    pub began: Began,
    pub ended: Ended,
    pub origin: Origin,
    pub flags: u16,
    pub idle_s: u32,
}
impl Heard {
    pub fn of(song: u32, play: &Play) -> Self {
        let imported = play.began == Began::Imported;
        Self {
            song,
            at: play.at,
            session: play.session,
            share: if imported { 1. } else { play.share() },
            barely: !imported && (play.heard_ms < 30_000 && play.share() < 0.5)
                || (!imported && play.share() < 0.15),
            began: play.began,
            ended: play.ended,
            origin: play.origin,
            flags: play.flags,
            idle_s: play.idle_s,
        }
    }
    fn skipped(&self) -> bool {
        matches!(self.ended, Ended::Next | Ended::Chosen | Ended::Previous)
    }
    /// It was heard, whatever ended it in its last bars.
    fn whole(&self) -> bool {
        self.share >= 0.85 || (self.ended == Ended::Finished && self.share >= 0.5)
    }
}

/// Skips in a row that say the listener was looking for something, not that the songs were bad.
const SEARCHING: usize = 3;
/// What pulls a like down to half: what one is into now, and what one loves.
const NOW_DAYS: f32 = 14.;
const LONG_DAYS: f32 = 365.;

/// What one play says about its song: above 0 it was liked.
fn value(p: &Heard, searching: bool) -> f32 {
    if p.whole() {
        let chosen = matches!(p.began, Began::Picked | Began::Queued | Began::Again);
        let mut v = if chosen { 1.5 } else { 1. };
        if p.flags & (flag::SEEK_BACK | flag::VOLUME_UP | flag::LYRICS) != 0 {
            v += 0.3;
        }
        // Nobody touched the player for long: maybe nobody listens.
        return match p.idle_s {
            _ if chosen => v,
            0..=3_600 => v,
            3_601..=10_800 => v * 0.6,
            _ => v * 0.2,
        };
    }
    // Going on where it was left, then away: the song was heard before.
    if !p.skipped() || p.began == Began::Resumed {
        return if p.share >= 0.5 { 0.3 } else { 0. };
    }
    let left = if p.share > 0.6 {
        0.2
    } else if searching {
        -0.1
    } else if p.barely {
        -0.7
    } else {
        -0.3
    };
    // Another song was wanted more; that is less than not wanting this one.
    match p.ended {
        Ended::Chosen if left < 0. => left * 0.5,
        Ended::Previous => 0.,
        _ => left,
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub struct SongTaste {
    /// The plays' values, faded over two weeks and over a year.
    pub now: f32,
    pub long: f32,
    /// Times heard to the end.
    pub plays: u32,
    /// Plays in the last 30 days.
    pub lately: u32,
    pub last: i64,
}
impl SongTaste {
    /// −1 (skipped every time) to 1 (one of the favourites).
    pub fn like(&self) -> f32 {
        let sum = 0.6 * self.long + 0.4 * self.now;
        if sum < 0. {
            (sum / 2.).max(-1.)
        } else {
            (sum.ln_1p() / 3.).min(1.)
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Taste {
    pub songs: HashMap<u64, SongTaste>,
    /// By the artists' numbers (`Facts::names`), 0 to 1 (below 0: not wanted).
    pub artists: Vec<f32>,
    pub genres: Vec<f32>,
    /// Who is heard, or kept in one playlist, with whom.
    pub together: HashMap<(u32, u32), f32>,
    /// Less Like This.
    pub less: HashSet<u64>,
    pub loved: HashSet<u64>,
    /// Plays the taste was read from.
    pub plays: usize,
    /// The title of a work as it was heard, and its artist: seeds for Last.fm.
    pub seeds: Vec<Seed>,
}

/// A loved song, by name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seed {
    pub artist: String,
    pub title: String,
    pub like: f32,
}

/// What the listener said beside playing.
#[derive(Clone, Debug, Default)]
pub struct Said {
    /// Songs in Favorites, as works.
    pub loved: HashSet<u64>,
    /// Songs marked Less Like This.
    pub less: HashSet<u64>,
    /// Each playlist's songs, as places in `Facts::songs`.
    pub playlists: Vec<Vec<u32>>,
}

impl Taste {
    /// `plays` oldest first; each names its song in `songs`.
    pub fn read(facts: &mut Facts, songs: &[Song], plays: &[Heard], said: Said, now: i64) -> Self {
        let mut taste = Self {
            plays: plays.len(),
            less: said.less,
            loved: said.loved,
            ..Self::default()
        };
        let works: Vec<u64> = songs
            .iter()
            .map(|s| keys::work(&s.artist, &s.title))
            .collect();
        let leads: Vec<Option<u32>> = songs
            .iter()
            .map(|s| lead(&mut facts.names, &s.artist))
            .collect();
        taste.add_plays(&works, plays, now);
        for (song, work) in songs.iter().zip(&works) {
            if song.before > 0 {
                // Counted before the history began: liked once, nobody knows when.
                let entry = taste.songs.entry(*work).or_default();
                entry.long += 0.5 * (song.before.min(20) as f32);
                entry.plays += song.before;
            }
        }
        for work in &taste.less {
            taste.songs.entry(*work).or_default().long -= 2.;
        }
        for work in &taste.loved {
            taste.songs.entry(*work).or_default().long += 4.;
        }
        taste.heard_together(&leads, plays);
        taste.kept_together(facts, &said.playlists);
        taste.add_up(facts, songs, &works, &leads);
        taste
    }

    fn add_plays(&mut self, works: &[u64], plays: &[Heard], now: i64) {
        let searching = searching(plays);
        // A play without a time happened between its neighbours.
        let mut at = plays.iter().map(|p| p.at).find(|at| *at > 0).unwrap_or(now);
        let mut today: HashMap<(i64, u64), u32> = HashMap::new();
        for (p, searching) in plays.iter().zip(searching) {
            if p.at > 0 {
                at = p.at;
            }
            let Some(&work) = works.get(p.song as usize) else {
                continue;
            };
            let age = ((now - at).max(0) as f32) / DAY as f32;
            let mut v = value(p, searching);
            if v > 0. {
                // A song on repeat all day is liked, but not thirty times as much.
                let times = today.entry((at / DAY, work)).or_default();
                *times += 1;
                v /= *times as f32;
            }
            let song = self.songs.entry(work).or_default();
            song.now += v * 0.5f32.powf(age / NOW_DAYS);
            song.long += v * 0.5f32.powf(age / LONG_DAYS);
            if p.whole() {
                song.plays += 1;
                song.lately += u32::from(age <= 30.);
            }
            // A song skipped at once was still not played now.
            if !p.barely {
                song.last = song.last.max(at);
            }
        }
    }

    /// Two artists liked in one sitting belong together, unless chance put them side by side.
    fn heard_together(&mut self, leads: &[Option<u32>], plays: &[Heard]) {
        for (i, a) in plays.iter().enumerate() {
            if !a.whole() {
                continue;
            }
            for (steps, b) in plays[i + 1..].iter().take(4).enumerate() {
                if b.session != a.session {
                    break;
                }
                let of = |p: &Heard| leads.get(p.song as usize).copied().flatten();
                let (Some(x), Some(y)) = (of(a), of(b)) else {
                    continue;
                };
                if x == y || !b.whole() {
                    continue;
                }
                let weight = match (b.began, b.origin) {
                    // For You would only hear its own echo.
                    (_, Origin::ForYou | Origin::Mix | Origin::KeepPlaying) => 0.,
                    (Began::Picked | Began::Queued, _) => 1.,
                    (_, Origin::Playlist | Origin::Imported) => 0.6,
                    (Began::Shuffle, _) | (_, Origin::Songs) => 0.1,
                    _ => 0.4,
                };
                *self.together.entry(pair(x, y)).or_default() += weight / (steps + 1) as f32;
            }
        }
    }

    fn kept_together(&mut self, facts: &Facts, playlists: &[Vec<u32>]) {
        for list in playlists {
            let mut artists: Vec<u32> = list
                .iter()
                .filter_map(|&i| facts.songs.get(i as usize))
                .map(super::facts::Song::lead)
                .filter(|a| *a != u32::MAX)
                .collect();
            artists.sort_unstable();
            artists.dedup();
            // A list of everybody says nothing about anybody.
            if !(2..=60).contains(&artists.len()) {
                continue;
            }
            let weight = 2. / (1. + artists.len() as f32).ln();
            for (i, &x) in artists.iter().enumerate() {
                for &y in &artists[i + 1..] {
                    *self.together.entry(pair(x, y)).or_default() += weight;
                }
            }
        }
    }

    /// Artists and genres from their songs.
    fn add_up(&mut self, facts: &Facts, songs: &[Song], works: &[u64], leads: &[Option<u32>]) {
        let mut sums = vec![(0f32, 0u32); facts.names.len()];
        let mut seen: HashSet<u64> = HashSet::new();
        for ((song, work), lead) in songs.iter().zip(works).zip(leads) {
            let Some(taste) = self.songs.get(work).copied() else {
                continue;
            };
            if !seen.insert(*work) {
                continue;
            }
            if let Some(lead) = lead {
                let sum = &mut sums[*lead as usize];
                sum.0 += 0.6 * taste.long + 0.4 * taste.now;
                sum.1 += 1;
                if taste.like() > 0.2 {
                    self.seeds.push(Seed {
                        artist: keys::lead(&song.artist).to_owned(),
                        title: song.title.clone(),
                        like: taste.like(),
                    });
                }
            }
        }
        // Favorites that were never played speak for their artists too.
        for work in self.loved.iter().filter(|w| !seen.contains(w)) {
            let Some(&at) = facts.by_work.get(work) else {
                continue;
            };
            if let Some(sum) = sums.get_mut(facts.songs[at as usize].lead() as usize) {
                sum.0 += 2.;
                sum.1 += 1;
            }
        }
        self.artists = sums
            .iter()
            .map(|&(sum, n)| {
                if sum < 0. {
                    return (sum / 4.).max(-1.);
                }
                // One song is a song, several are an artist.
                let sure = n as f32 / (n as f32 + 1.);
                (sum.ln_1p() / 4. * sure).min(1.)
            })
            .collect();
        self.genres = vec![0.; facts.genre_weight.len()];
        for (artist, like) in self.artists.iter().enumerate() {
            let genres = facts.artist_genres.get(artist).into_iter().flatten();
            for (genre, share) in genres {
                self.genres[*genre as usize] += like * share;
            }
        }
        let most = self.genres.iter().copied().fold(0.01f32, f32::max);
        self.genres.iter_mut().for_each(|g| *g /= most);
        self.seeds.sort_by(|a, b| b.like.total_cmp(&a.like));
    }

    pub fn artist(&self, id: u32) -> f32 {
        self.artists.get(id as usize).copied().unwrap_or(0.)
    }
    /// How much two artists are heard together, 0 to 1.
    pub fn together(&self, a: u32, b: u32) -> f32 {
        let n = self.together.get(&pair(a, b)).copied().unwrap_or(0.);
        1. - (-n * 0.6).exp()
    }
    /// The artists liked most, best first.
    pub fn top_artists(&self, n: usize) -> Vec<u32> {
        let mut list: Vec<u32> = (0..self.artists.len() as u32)
            .filter(|a| self.artist(*a) > 0.05)
            .collect();
        list.sort_by(|a, b| self.artist(*b).total_cmp(&self.artist(*a)).then(a.cmp(b)));
        list.truncate(n);
        list
    }
}

fn lead(names: &mut Names, tag: &str) -> Option<u32> {
    let name = keys::lead(tag);
    (!name.trim().is_empty()).then(|| names.id(name))
}

pub(crate) fn pair(a: u32, b: u32) -> (u32, u32) {
    (a.min(b), a.max(b))
}

/// For every play, whether it stands in a run of songs skipped at once.
fn searching(plays: &[Heard]) -> Vec<bool> {
    let mut out = vec![false; plays.len()];
    let mut from = 0;
    for i in 0..=plays.len() {
        let on = plays.get(i).is_some_and(|p| {
            p.barely && p.skipped() && (i == from || plays[i - 1].session == p.session)
        });
        if !on {
            if i - from >= SEARCHING {
                out[from..i].fill(true);
            }
            from = i + 1;
        }
    }
    out
}
