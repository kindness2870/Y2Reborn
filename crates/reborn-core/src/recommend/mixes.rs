//! Lists of songs on the player: On Repeat, Rediscover, Not Played Yet, the Daily Mixes, and the
//! mix that starts from a song.
use super::{facts::Song, Dice, Facts, MadeList, Taste, DAY};
use std::collections::{HashMap, HashSet};

/// Songs in a list at most, and the fewest worth showing.
const LONGEST: usize = 50;
const SHORTEST: usize = 5;
const ON_REPEAT: usize = 30;
/// Not heard for this long is forgotten.
const FORGOTTEN: i64 = 90 * DAY;
/// Of one album in a mix, and how many songs lie between two of one artist where that is possible.
const PER_ALBUM: usize = 3;
const APART: usize = 4;
/// Daily Mixes, and the artists each is built around.
const MIXES: usize = 4;
const CORE: usize = 8;
/// The share of a mix that was never or hardly played.
const NEW_SHARE: f32 = 0.3;
/// Songs liked before Daily Mixes are made: with fewer they would be guesses.
const ENOUGH: usize = 10;

/// Artists Last.fm calls alike, both ways, 0 to 1.
pub type Links = HashMap<(u32, u32), f32>;

pub struct Mixer<'a> {
    pub facts: &'a Facts,
    pub taste: &'a Taste,
    pub links: &'a Links,
    pub now: i64,
    /// The day in the listener's zone: lists stay the same through it.
    pub day: i64,
}

impl Mixer<'_> {
    /// Every list that has enough songs, in the page's order.
    pub fn lists(&self) -> Vec<MadeList> {
        let mut out = self.daily_mixes();
        let more = [
            self.made(
                "repeat",
                "On Repeat",
                "What you play most now",
                self.on_repeat(),
            ),
            self.made(
                "rediscover",
                "Rediscover",
                "Loved, but not heard for months",
                self.rediscover(),
            ),
            self.made(
                "new",
                "Not Played Yet",
                "Songs of yours to discover",
                self.not_played(),
            ),
        ];
        out.extend(more.into_iter().filter(|l| l.songs.len() >= SHORTEST));
        out
    }

    fn made(&self, key: &str, title: &str, about: &str, songs: Vec<u32>) -> MadeList {
        MadeList {
            key: key.into(),
            title: title.into(),
            about: about.into(),
            songs: self.ids(&songs),
        }
    }
    fn ids(&self, songs: &[u32]) -> Vec<i64> {
        songs
            .iter()
            .map(|&i| self.facts.songs[i as usize].id)
            .collect()
    }
    fn dice(&self, salt: u64) -> Dice {
        Dice::new((self.day as u64).wrapping_mul(0x5851_f42d_4c95_7f2d) ^ salt)
    }
    /// The songs that may be suggested: one file of each work, none the listener asked less of,
    /// none that is only an intro.
    fn works(&self) -> impl Iterator<Item = (u32, &Song)> {
        self.facts.songs.iter().enumerate().filter_map(|(i, s)| {
            let i = i as u32;
            let wanted = !s.short && !self.taste.less.contains(&s.work);
            (wanted && self.facts.by_work.get(&s.work) == Some(&i)).then_some((i, s))
        })
    }
    fn heard(&self, song: &Song) -> bool {
        self.taste
            .songs
            .get(&song.work)
            .is_some_and(|t| t.plays > 0 || t.last > 0)
    }
    /// 1 for a song not heard for long, near 0 for one heard today.
    fn rested(&self, song: &Song) -> f32 {
        let Some(t) = self.taste.songs.get(&song.work).filter(|t| t.last > 0) else {
            return 1.;
        };
        let days = (self.now - t.last).max(0) as f32 / DAY as f32;
        1. - 0.9 * 0.5f32.powf(days / 4.)
    }
    /// How much the listener wants this song, about 0 to 1; `None`: skipped too often.
    fn want(&self, song: &Song) -> Option<f32> {
        let artist = song
            .artists
            .iter()
            .map(|a| self.taste.artist(*a))
            .fold(f32::MIN, f32::max);
        let artist = if song.artists.is_empty() { 0. } else { artist };
        let genre = song
            .genres
            .iter()
            .map(|g| self.taste.genres.get(*g as usize).copied().unwrap_or(0.))
            .fold(0., f32::max);
        let around = 0.65 * artist + 0.25 * genre + 0.1;
        match self.taste.songs.get(&song.work) {
            Some(t) if t.like() < -0.3 => None,
            Some(t) if t.plays > 0 || t.last > 0 => Some(0.6 * t.like() + 0.4 * around),
            _ => Some(around),
        }
        .map(|w| w.max(0.01))
    }

    fn on_repeat(&self) -> Vec<u32> {
        let taste = |s: &Song| self.taste.songs.get(&s.work);
        let mut list: Vec<(u32, f32)> = self
            .works()
            .filter_map(|(i, s)| {
                let t = taste(s)?;
                (t.lately >= 2 && t.now > 0.5).then_some((i, t.now))
            })
            .collect();
        list.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        list.truncate(ON_REPEAT);
        list.into_iter().map(|(i, _)| i).collect()
    }

    fn rediscover(&self) -> Vec<u32> {
        let weighed = self.works().filter_map(|(i, s)| {
            let t = self.taste.songs.get(&s.work)?;
            let forgotten = t.last > 0 && self.now - t.last >= FORGOTTEN;
            (forgotten && t.plays >= 2 && t.like() > 0.15).then(|| (i, t.like()))
        });
        self.spread(draw(weighed, LONGEST, &mut self.dice(1)), LONGEST)
    }

    fn not_played(&self) -> Vec<u32> {
        let near = self.near(&self.taste.top_artists(30), true);
        let weighed = self.works().filter(|(_, s)| !self.heard(s)).map(|(i, s)| {
            let link = s
                .artists
                .iter()
                .map(|a| near.get(*a as usize).copied().unwrap_or(0.))
                .fold(0., f32::max);
            (i, (self.want(s).unwrap_or(0.01) + 0.5 * link).powi(2))
        });
        if self.taste.top_artists(1).is_empty() {
            return vec![];
        }
        // More than the list holds, so that a small library's few artists can still take turns.
        self.spread(draw(weighed, LONGEST * 4, &mut self.dice(2)), LONGEST)
    }

    /// How alike two artists are, 0 to 1.
    pub fn alike(&self, a: u32, b: u32) -> f32 {
        if a == b {
            return 1.;
        }
        let link = self
            .links
            .get(&super::taste::pair(a, b))
            .copied()
            .unwrap_or(0.);
        let genres = self.facts.genres_alike(a, b);
        let tags = genres * (0.35 + 0.25 * self.facts.years_alike(a, b));
        let together = self.taste.together(a, b);
        // Each kind of evidence closes part of what is open: two weak ones are more than one.
        1. - (1. - 0.95 * link) * (1. - 0.85 * together) * (1. - tags)
    }
    /// For every artist, how near they are to these; `liked`: a loved one's neighbour is nearer.
    fn near(&self, seeds: &[u32], liked: bool) -> Vec<f32> {
        (0..self.facts.owned_artists as u32)
            .map(|a| {
                seeds
                    .iter()
                    .map(|&s| {
                        let weight = if liked { self.taste.artist(s) } else { 1. };
                        self.alike(a, s) * weight
                    })
                    .fold(0., f32::max)
            })
            .collect()
    }

    fn daily_mixes(&self) -> Vec<MadeList> {
        let mut free: Vec<u32> = self
            .taste
            .top_artists(60)
            .into_iter()
            .filter(|a| (*a as usize) < self.facts.owned_artists)
            .collect();
        let mut out: Vec<MadeList> = vec![];
        if self.taste.songs.values().filter(|t| t.like() > 0.).count() < ENOUGH {
            return out;
        }
        while out.len() < MIXES && !free.is_empty() {
            let first = free.remove(0);
            let mut group = vec![first];
            let mut others: Vec<(u32, f32)> = free
                .iter()
                .map(|&a| (a, self.alike(first, a)))
                .filter(|(_, alike)| *alike >= 0.25)
                .collect();
            others.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
            group.extend(others.into_iter().take(CORE - 1).map(|(a, _)| a));
            free.retain(|a| !group.contains(a));
            let songs = self.mix(&group, &[], &HashSet::new(), LONGEST, 16 + u64::from(first));
            let artists: HashSet<u32> = songs
                .iter()
                .map(|&i| self.facts.songs[i as usize].lead())
                .collect();
            // One artist is an artist's page, not a mix.
            if songs.len() < 15 || artists.len() < 3 {
                continue;
            }
            let n = out.len() + 1;
            out.push(MadeList {
                key: format!("mix{n}"),
                title: format!("Daily Mix {n}"),
                about: self.named(&songs),
                songs: self.ids(&songs),
            });
        }
        out
    }
    /// The artists heard most in a list, by name.
    fn named(&self, songs: &[u32]) -> String {
        let mut counts: HashMap<u32, usize> = HashMap::new();
        for &i in songs {
            *counts
                .entry(self.facts.songs[i as usize].lead())
                .or_default() += 1;
        }
        let mut list: Vec<(u32, usize)> = counts.into_iter().collect();
        list.sort_by_key(|(a, n)| (std::cmp::Reverse(*n), *a));
        let names: Vec<&str> = list
            .iter()
            .filter_map(|(a, _)| self.facts.names.shown.get(*a as usize))
            .take(3)
            .map(String::as_str)
            .collect();
        names.join(", ")
    }

    /// Songs around these artists (and genres, for songs without an artist): the known ones with
    /// some that are new.
    fn mix(
        &self,
        around: &[u32],
        genres: &[u32],
        without: &HashSet<u64>,
        length: usize,
        salt: u64,
    ) -> Vec<u32> {
        let near = self.near(around, false);
        let mut known = vec![];
        let mut fresh = vec![];
        for (i, s) in self.works().filter(|(_, s)| !without.contains(&s.work)) {
            let Some(want) = self.want(s) else {
                continue;
            };
            let artist = s
                .artists
                .iter()
                .map(|a| near.get(*a as usize).copied().unwrap_or(0.))
                .fold(0., f32::max);
            let genre = s.genres.iter().any(|g| genres.contains(g));
            let fits = artist.max(if genre { 0.3 } else { 0. });
            if fits < 0.12 {
                continue;
            }
            let weight = fits.powi(2) * want * self.rested(s);
            if self.heard(s) {
                known.push((i, weight));
            } else {
                fresh.push((i, weight));
            }
        }
        let mut dice = self.dice(salt);
        let new = ((length as f32 * NEW_SHARE) as usize)
            .max(length.saturating_sub(known.len()))
            .min(fresh.len());
        let known = draw(known, (length - new.min(length)) * 2, &mut dice);
        let fresh = draw(fresh, new * 2, &mut dice);
        self.spread(weave(known, fresh, NEW_SHARE), length)
    }

    /// Start Mix and Keep Playing: songs that go with `seeds` (track ids); `first` opens it.
    pub fn start(&self, seeds: &[i64], without: &[i64], length: usize, salt: u64) -> Vec<i64> {
        let at = |ids: &[i64]| -> Vec<u32> {
            let ids: HashSet<i64> = ids.iter().copied().collect();
            (0..self.facts.songs.len() as u32)
                .filter(|&i| ids.contains(&self.facts.songs[i as usize].id))
                .collect()
        };
        let seeds = at(seeds);
        let song = |i: &u32| &self.facts.songs[*i as usize];
        let mut artists: Vec<u32> = seeds
            .iter()
            .flat_map(|i| song(i).artists.iter().copied())
            .collect();
        artists.sort_unstable();
        artists.dedup();
        // An artist's page may hold a hundred guests; its own songs name them often enough.
        artists.truncate(12);
        let genres: Vec<u32> = seeds
            .iter()
            .flat_map(|i| song(i).genres.iter().copied())
            .collect();
        let mut without: HashSet<u64> = at(without).iter().map(|i| song(i).work).collect();
        // One song opens its own mix. An artist's or an album's songs belong into theirs.
        if let [only] = seeds[..] {
            without.insert(song(&only).work);
        }
        let mut songs = self.mix(&artists, &genres, &without, length, salt);
        if songs.len() < length / 2 {
            // Nothing tells what goes with it (no tags, nothing heard yet): what the listener
            // likes at all.
            without.extend(songs.iter().map(|i| song(i).work));
            let rest = self
                .works()
                .filter(|(_, s)| !without.contains(&s.work))
                .filter_map(|(i, s)| Some((i, self.want(s)? * self.rested(s))));
            songs.extend(draw(rest, length * 2, &mut self.dice(salt ^ 3)));
            songs = self.spread(songs, length);
        }
        self.ids(&songs)
    }

    /// `songs` best first, so that no artist follows itself and no album fills the list. Where
    /// there are too few artists for that, they come closer.
    fn spread(&self, mut left: Vec<u32>, length: usize) -> Vec<u32> {
        let mut out: Vec<u32> = vec![];
        let mut albums: HashMap<u32, usize> = HashMap::new();
        let song = |i: u32| &self.facts.songs[i as usize];
        while out.len() < length {
            let next = (0..=APART).rev().find_map(|apart| {
                left.iter().position(|&i| {
                    let s = song(i);
                    let full = albums.get(&s.album).is_some_and(|n| *n >= PER_ALBUM);
                    let close = s.lead() != u32::MAX
                        && out
                            .iter()
                            .rev()
                            .take(apart)
                            .any(|&o| song(o).lead() == s.lead());
                    !close && (!full || apart == 0)
                })
            });
            let Some(at) = next else {
                break;
            };
            let i = left.remove(at);
            *albums.entry(song(i).album).or_default() += 1;
            out.push(i);
        }
        out
    }
}

/// `n` of these at random, the heavier the likelier (Efraimidis and Spirakis 2006), best first.
fn draw(weighed: impl IntoIterator<Item = (u32, f32)>, n: usize, dice: &mut Dice) -> Vec<u32> {
    let mut list: Vec<(f32, u32)> = weighed
        .into_iter()
        .filter(|(_, w)| *w > 0.)
        .map(|(i, w)| (dice.roll().ln() / w, i))
        .collect();
    list.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)));
    list.truncate(n);
    list.into_iter().map(|(_, i)| i).collect()
}

/// Two lists as one, `share` of it from the second as far as it goes.
fn weave(a: Vec<u32>, b: Vec<u32>, share: f32) -> Vec<u32> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let (mut a, mut b) = (a.into_iter(), b.into_iter());
    let mut owed = 0.;
    loop {
        owed += share;
        let next = if owed >= 1. {
            owed -= 1.;
            b.next().or_else(|| a.next())
        } else {
            a.next().or_else(|| b.next())
        };
        match next {
            Some(i) => out.push(i),
            None => return out,
        }
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
