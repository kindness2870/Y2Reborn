//! The library as numbers: what For You compares, without the tags' text.
use super::keys;
use crate::{listening::learns_from, Track};
use std::collections::{HashMap, HashSet};

/// The artists' names, each with a number. The library's come first; names heard elsewhere are
/// added after them.
#[derive(Clone, Debug, Default)]
pub struct Names {
    ids: HashMap<String, u32>,
    pub shown: Vec<String>,
}
impl Names {
    pub fn id(&mut self, name: &str) -> u32 {
        let next = self.shown.len() as u32;
        let id = *self.ids.entry(keys::artist(name)).or_insert(next);
        if id == next {
            self.shown.push(name.trim().to_owned());
        }
        id
    }
    pub fn find(&self, name: &str) -> Option<u32> {
        self.ids.get(&keys::artist(name)).copied()
    }
    pub fn len(&self) -> usize {
        self.shown.len()
    }
    pub fn is_empty(&self) -> bool {
        self.shown.is_empty()
    }
}

#[derive(Clone, Debug, Default)]
pub struct Song {
    /// `Track::id`.
    pub id: i64,
    pub work: u64,
    /// The path's hash: names the file from one library to the next.
    pub file: u64,
    pub artists: Box<[u32]>,
    pub album: u32,
    pub genres: Box<[u32]>,
    pub year: u16,
    /// An intro, a skit, a sound: played with its album, but in no list.
    pub short: bool,
}
impl Song {
    pub fn lead(&self) -> u32 {
        self.artists.first().copied().unwrap_or(u32::MAX)
    }
}

/// Shorter than this, Last.fm counts no play either.
const SHORT_MS: u64 = 30_000;

/// The songs that can be played now, and what is owned at all.
#[derive(Clone, Debug, Default)]
pub struct Facts {
    pub songs: Vec<Song>,
    pub names: Names,
    /// Artists below this number are in the library.
    pub owned_artists: usize,
    /// A song of this work (several files of one song: the first).
    pub by_work: HashMap<u64, u32>,
    /// Works and albums on the player, those of a card that is not in too.
    pub owned_works: HashSet<u64>,
    pub owned_albums: HashSet<u64>,
    genre_ids: HashMap<String, u32>,
    /// How telling each genre is: one that half the library has says little.
    pub genre_weight: Vec<f32>,
    /// Each artist's genres, with their share.
    pub artist_genres: Vec<Vec<(u32, f32)>>,
    /// The middle of each artist's years; 0 unknown.
    pub artist_year: Vec<f32>,
    pub artist_songs: Vec<Vec<u32>>,
}

/// The key of an album on the player and in a suggestion.
pub fn album_key(artist: &str, album: &str) -> u64 {
    keys::hash(&[&keys::artist(keys::lead(artist)), &keys::album(album)])
}

impl Facts {
    pub fn of<'a>(tracks: impl IntoIterator<Item = &'a Track>) -> Self {
        let mut f = Self::default();
        let mut albums: HashMap<u64, u32> = HashMap::new();
        for t in tracks {
            if !learns_from(t) {
                continue;
            }
            let title = if t.title.trim().is_empty() {
                &t.filename
            } else {
                &t.title
            };
            let work = keys::work(&t.artist, title);
            f.owned_works.insert(work);
            // An untagged song is nobody's: an artist of that name would tie all of them together.
            let artists: Box<[u32]> = t
                .artists()
                .into_iter()
                .filter(|name| !name.is_empty())
                .map(|name| f.names.id(name))
                .collect();
            if !t.album.trim().is_empty() {
                // A song of a compilation makes neither its artist's nor the compilation's album
                // missing.
                f.owned_albums.insert(album_key(&t.album_artist, &t.album));
                f.owned_albums.insert(album_key(&t.artist, &t.album));
            }
            if !t.online {
                continue;
            }
            let key = keys::hash(&[
                &t.album_artist,
                &t.album,
                &t.path
                    .parent()
                    .filter(|_| t.album.is_empty())
                    .map(|p| p.to_string_lossy().into_owned())
                    .unwrap_or_default(),
            ]);
            let next = albums.len() as u32;
            let genres = t
                .genres()
                .into_iter()
                .filter(|g| !g.trim().is_empty())
                .map(|g| {
                    let next = f.genre_ids.len() as u32;
                    *f.genre_ids.entry(crate::sort::fold(g)).or_insert(next)
                })
                .collect();
            let at = f.songs.len() as u32;
            f.by_work.entry(work).or_insert(at);
            f.songs.push(Song {
                id: t.id,
                work,
                file: keys::hash(&[&t.path.to_string_lossy()]),
                artists,
                album: *albums.entry(key).or_insert(next),
                genres,
                year: t.year,
                short: t.duration_ms < SHORT_MS,
            });
        }
        f.owned_artists = f.names.len();
        f.count();
        f
    }

    /// What the songs say about their genres and artists.
    fn count(&mut self) {
        let mut songs_of = vec![0u32; self.genre_ids.len()];
        for g in self.songs.iter().flat_map(|s| s.genres.iter()) {
            songs_of[*g as usize] += 1;
        }
        let all = self.songs.len().max(1) as f32;
        self.genre_weight = songs_of
            .iter()
            .map(|n| (1. + all / (*n).max(1) as f32).ln())
            .collect();
        let n = self.names.len();
        let mut genres: Vec<HashMap<u32, f32>> = vec![HashMap::new(); n];
        let mut years: Vec<Vec<u16>> = vec![vec![]; n];
        self.artist_songs = vec![vec![]; n];
        for (i, song) in self.songs.iter().enumerate() {
            for &a in song.artists.iter() {
                let a = a as usize;
                self.artist_songs[a].push(i as u32);
                for g in song.genres.iter() {
                    *genres[a].entry(*g).or_default() += self.genre_weight[*g as usize];
                }
                if song.year > 0 {
                    years[a].push(song.year);
                }
            }
        }
        self.artist_genres = genres
            .into_iter()
            .map(|counts| {
                let size = counts.values().map(|w| w * w).sum::<f32>().sqrt();
                let mut list: Vec<(u32, f32)> =
                    counts.into_iter().map(|(g, w)| (g, w / size)).collect();
                list.sort_by_key(|(g, _)| *g);
                list
            })
            .collect();
        self.artist_year = years
            .into_iter()
            .map(|mut list| {
                list.sort_unstable();
                list.get(list.len() / 2).map_or(0., |y| f32::from(*y))
            })
            .collect();
    }

    pub fn owns_artist(&self, name: &str) -> bool {
        self.names
            .find(name)
            .is_some_and(|id| (id as usize) < self.owned_artists)
    }
    pub fn owns_song(&self, artist: &str, title: &str) -> bool {
        self.owned_works.contains(&keys::work(artist, title))
    }
    pub fn owns_album(&self, artist: &str, album: &str) -> bool {
        self.owned_albums.contains(&album_key(artist, album))
    }

    /// How alike two artists' genres are, 0 to 1.
    pub fn genres_alike(&self, a: u32, b: u32) -> f32 {
        let list = |i: u32| {
            self.artist_genres
                .get(i as usize)
                .map_or(&[][..], Vec::as_slice)
        };
        let (mut a, mut b) = (list(a), list(b));
        let mut sum = 0.;
        while let (Some(x), Some(y)) = (a.first(), b.first()) {
            match x.0.cmp(&y.0) {
                std::cmp::Ordering::Less => a = &a[1..],
                std::cmp::Ordering::Greater => b = &b[1..],
                std::cmp::Ordering::Equal => {
                    sum += x.1 * y.1;
                    (a, b) = (&a[1..], &b[1..]);
                }
            }
        }
        sum
    }
    /// How near two artists' years are, 0 to 1; half where one is not known.
    pub fn years_alike(&self, a: u32, b: u32) -> f32 {
        let year = |i: u32| self.artist_year.get(i as usize).copied().unwrap_or(0.);
        let (a, b) = (year(a), year(b));
        if a == 0. || b == 0. {
            return 0.5;
        }
        1. / (1. + ((a - b) / 10.).powi(2))
    }
}
