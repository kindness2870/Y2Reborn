//! `state/listening.db`: every song that played (`reborn_core::listening`), what the listener said
//! about songs, the wishlist, and Last.fm's answers. A file of its own: the library's can be
//! rebuilt at any time, this one cannot. Only the app's `for_you` worker opens it.
use crate::{catalog, err};
use reborn_core::{
    albums,
    listening::{Began, Ended, MarkKind, Origin, Play, Song},
    recommend::{
        keys,
        outside::{Answer, Answers},
        Heard, Suggestion,
    },
    Track,
};
use rusqlite::{params, Connection, OpenFlags, OptionalExtension, Transaction};
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    time::Duration,
};

/// Plays are kept for good up to this many (some 25 years at 30 a day), then the oldest go.
const MOST_PLAYS: i64 = 300_000;
/// Taste is read from this long ago on: older plays would count for next to nothing.
const TASTE_DAYS: i64 = 3 * 365;
/// Plays with less than this between them are one sitting.
const SITTING: i64 = 30 * 60;
const SCHEMA: &str = "
 CREATE TABLE IF NOT EXISTS songs(id INTEGER PRIMARY KEY, path TEXT NOT NULL, work INTEGER NOT NULL,
  artist TEXT NOT NULL, title TEXT NOT NULL, album TEXT NOT NULL, album_artist TEXT NOT NULL,
  genre TEXT NOT NULL, year INTEGER NOT NULL, duration_ms INTEGER NOT NULL,
  before INTEGER NOT NULL DEFAULT 0, since INTEGER NOT NULL DEFAULT 0);
 CREATE INDEX IF NOT EXISTS songs_path ON songs(path);
 CREATE INDEX IF NOT EXISTS songs_work ON songs(work, album);
 CREATE TABLE IF NOT EXISTS plays(id INTEGER PRIMARY KEY, song INTEGER NOT NULL,
  at INTEGER NOT NULL,
  zone_min INTEGER NOT NULL, start_ms INTEGER NOT NULL, end_ms INTEGER NOT NULL,
  heard_ms INTEGER NOT NULL, duration_ms INTEGER NOT NULL, began INTEGER NOT NULL,
  ended INTEGER NOT NULL, origin INTEGER NOT NULL, origin_name TEXT NOT NULL,
  session INTEGER NOT NULL, flags INTEGER NOT NULL, idle_s INTEGER NOT NULL);
 CREATE INDEX IF NOT EXISTS plays_at ON plays(at);
 CREATE TABLE IF NOT EXISTS marks(id INTEGER PRIMARY KEY, song INTEGER NOT NULL,
  kind INTEGER NOT NULL,
  at INTEGER NOT NULL, name TEXT NOT NULL);
 CREATE TABLE IF NOT EXISTS outside(key TEXT PRIMARY KEY, state INTEGER NOT NULL,
  at INTEGER NOT NULL,
  what TEXT NOT NULL);
 CREATE TABLE IF NOT EXISTS answers(key TEXT PRIMARY KEY, at INTEGER NOT NULL, body TEXT NOT NULL);
 CREATE TABLE IF NOT EXISTS meta(key TEXT PRIMARY KEY, value TEXT NOT NULL);";

/// What the listener said about a suggestion.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outside {
    Wished = 1,
    NotInterested = 2,
    HaveIt = 3,
}

/// The clock at one moment: UTC when it is known to be right, and the time since the start.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Clock {
    pub unix: Option<i64>,
    pub mono_ms: u64,
}

/// What taste is read from.
#[derive(Debug, Default)]
pub struct Record {
    pub songs: Vec<Song>,
    /// Oldest first; each names its song's place in `songs`.
    pub plays: Vec<Heard>,
    /// Works the listener wants less of.
    pub less: HashSet<u64>,
}

pub struct History {
    c: Connection,
    /// The sitting going on, and when its last play ended (UTC, and since the start).
    session: u32,
    session_end: (i64, Option<u64>),
    /// Plays written while the clock was not set, with their start since the start of the player.
    unstamped: Vec<(i64, u64)>,
}

impl History {
    /// Opens the file, or begins it anew when it is damaged (the damaged one is kept beside it).
    pub fn open(path: &Path) -> Result<Self, String> {
        match Self::read(path) {
            Err(why) if damaged(&why) => {
                let aside = path.with_extension("db.damaged");
                std::fs::rename(path, aside).map_err(|e| e.to_string())?;
                for tail in ["-wal", "-shm"] {
                    let mut name = path.as_os_str().to_owned();
                    name.push(tail);
                    let _ = std::fs::remove_file(PathBuf::from(name));
                }
                Self::read(path).map_err(err)
            }
            other => other.map_err(err),
        }
    }
    fn read(path: &Path) -> rusqlite::Result<Self> {
        let c = Connection::open(path)?;
        c.busy_timeout(Duration::from_secs(2))?;
        c.execute_batch(
            "PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL; PRAGMA cache_size=-1024;",
        )?;
        c.execute_batch(SCHEMA)?;
        let last = c
            .query_row(
                "SELECT session, at + heard_ms / 1000 FROM plays WHERE began <> ?1
                 ORDER BY id DESC LIMIT 1",
                [Began::Imported.code()],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let (session, end) = last.unwrap_or((0, 0));
        Ok(Self {
            c,
            session,
            session_end: (end, None),
            unstamped: vec![],
        })
    }

    /// Writes one play down. `started_ms`: its start since the start of the player.
    pub fn add(
        &mut self,
        song: &Song,
        play: &Play,
        started_ms: u64,
        clock: Clock,
    ) -> Result<(), String> {
        self.stamp(clock)?;
        let mut play = play.clone();
        play.session = self.sitting(&play, started_ms);
        let unstamped = play.at == 0;
        let tx = self.c.transaction().map_err(err)?;
        let song = song_row(&tx, song, play.at)?;
        let row = play_row(&tx, song, &play)?;
        tx.execute(
            "DELETE FROM plays WHERE id <= (SELECT id FROM plays
             ORDER BY id DESC LIMIT 1 OFFSET ?1)",
            [MOST_PLAYS],
        )
        .map_err(err)?;
        tx.commit().map_err(err)?;
        if unstamped {
            self.unstamped.push((row, started_ms));
        }
        Ok(())
    }
    fn sitting(&mut self, play: &Play, started_ms: u64) -> u32 {
        let (end, end_ms) = self.session_end;
        let near = if play.at > 0 && end > 0 {
            (play.at - end).abs() < SITTING
        } else {
            end_ms.is_some_and(|end| started_ms.saturating_sub(end) < SITTING as u64 * 1000)
        };
        if !near {
            self.session += 1;
        }
        let end = if play.at > 0 {
            play.at + i64::from(play.heard_ms) / 1000
        } else {
            0
        };
        self.session_end = (end, Some(started_ms + u64::from(play.heard_ms)));
        self.session
    }
    /// The clock is known now: plays from before get their time.
    fn stamp(&mut self, clock: Clock) -> Result<(), String> {
        let Some(unix) = clock.unix else {
            return Ok(());
        };
        for (row, started_ms) in std::mem::take(&mut self.unstamped) {
            let ago = clock.mono_ms.saturating_sub(started_ms) / 1000;
            self.c
                .execute(
                    "UPDATE plays SET at=?1 WHERE id=?2",
                    params![unix - ago as i64, row],
                )
                .map_err(err)?;
        }
        Ok(())
    }

    /// What the listener said about a song: the heart, a playlist, Less Like This.
    pub fn mark(&mut self, song: &Song, kind: MarkKind, name: &str, at: i64) -> Result<(), String> {
        let tx = self.c.transaction().map_err(err)?;
        let song = song_row(&tx, song, at)?;
        tx.execute(
            "INSERT INTO marks(song,kind,at,name) VALUES(?1,?2,?3,?4)",
            params![song, kind.code(), at, name],
        )
        .map_err(err)?;
        tx.commit().map_err(err)
    }

    /// Plays counted before this history began, once.
    pub fn seed(&mut self, songs: &[Song]) -> Result<(), String> {
        if self.meta("seeded")?.is_some() {
            return Ok(());
        }
        let tx = self.c.transaction().map_err(err)?;
        for song in songs {
            let row = song_row(&tx, song, 0)?;
            tx.execute(
                "UPDATE songs SET before=?1 WHERE id=?2",
                params![song.before, row],
            )
            .map_err(err)?;
        }
        tx.commit().map_err(err)?;
        self.set_meta("seeded", "1")
    }

    /// When the player's own record begins: Last.fm has the plays before it.
    pub fn first_own_play(&self) -> Result<Option<i64>, String> {
        self.c
            .query_row(
                "SELECT min(at) FROM plays WHERE at > 0 AND began <> ?1",
                [Began::Imported.code()],
                |r| r.get(0),
            )
            .map_err(err)
    }
    /// Plays from Last.fm, in place of those of an earlier import. `plays`: song and UTC start.
    pub fn import(&mut self, mut plays: Vec<(Song, i64)>, zone_min: i16) -> Result<u32, String> {
        plays.sort_by_key(|(_, at)| *at);
        let tx = self.c.transaction().map_err(err)?;
        tx.execute("DELETE FROM plays WHERE began=?1", [Began::Imported.code()])
            .map_err(err)?;
        // Below the player's own numbers, whatever they are.
        let (mut session, mut before) = (0u32, 0i64);
        let mut rows: HashMap<(String, String, String), i64> = HashMap::new();
        for (song, at) in &plays {
            if at - before >= SITTING {
                session += 1;
            }
            before = *at;
            let key = (song.artist.clone(), song.title.clone(), song.album.clone());
            let row = match rows.get(&key) {
                Some(row) => *row,
                None => {
                    let row = song_row(&tx, song, *at)?;
                    // Last.fm counted these plays as well.
                    tx.execute("UPDATE songs SET before=0 WHERE id=?1", [row])
                        .map_err(err)?;
                    rows.insert(key, row);
                    row
                }
            };
            let play = Play {
                at: *at,
                zone_min,
                began: Began::Imported,
                ended: Ended::Finished,
                origin: Origin::Imported,
                session: IMPORTED_SESSIONS + session,
                ..Play::default()
            };
            play_row(&tx, row, &play)?;
        }
        tx.commit().map_err(err)?;
        Ok(plays.len() as u32)
    }

    pub fn plays(&self) -> Result<u32, String> {
        self.c
            .query_row("SELECT count(*) FROM plays", [], |r| r.get(0))
            .map_err(err)
    }

    /// What taste is read from, as of `now`.
    pub fn record(&self, now: i64) -> Result<Record, String> {
        let mut out = Record::default();
        let mut at: HashMap<i64, u32> = HashMap::new();
        let mut query = self
            .c
            .prepare(
                "SELECT id,path,artist,title,album,album_artist,genre,year,duration_ms,before
                 FROM songs",
            )
            .map_err(err)?;
        let songs = query
            .query_map([], |r| {
                let song = Song {
                    path: r.get(1)?,
                    artist: r.get(2)?,
                    title: r.get(3)?,
                    album: r.get(4)?,
                    album_artist: r.get(5)?,
                    genre: r.get(6)?,
                    year: r.get(7)?,
                    duration_ms: r.get(8)?,
                    before: r.get(9)?,
                };
                Ok((r.get::<_, i64>(0)?, song))
            })
            .map_err(err)?;
        for song in songs {
            let (id, song) = song.map_err(err)?;
            at.insert(id, out.songs.len() as u32);
            out.songs.push(song);
        }
        // Imported plays were written later but happened earlier; a play without a time keeps its
        // place after the one written before it.
        let mut query = self
            .c
            .prepare(
                "SELECT song,at,heard_ms,duration_ms,began,ended,origin,session,flags,idle_s,end_ms
                 FROM plays WHERE at=0 OR at>=?1 ORDER BY began<>?2, id",
            )
            .map_err(err)?;
        let since = now - TASTE_DAYS * 86_400;
        let plays = query
            .query_map(params![since, Began::Imported.code()], |r| {
                let play = Play {
                    at: r.get(1)?,
                    heard_ms: r.get(2)?,
                    duration_ms: r.get(3)?,
                    began: Began::from_code(r.get(4)?),
                    ended: Ended::from_code(r.get(5)?),
                    origin: Origin::from_code(r.get(6)?),
                    session: r.get(7)?,
                    flags: r.get(8)?,
                    idle_s: r.get(9)?,
                    end_ms: r.get(10)?,
                    ..Play::default()
                };
                Ok((r.get::<_, i64>(0)?, play))
            })
            .map_err(err)?;
        for play in plays {
            let (song, play) = play.map_err(err)?;
            if let Some(&song) = at.get(&song) {
                out.plays.push(Heard::of(song, &play));
            }
        }
        out.less = self.less()?;
        Ok(out)
    }
    /// Songs asked less of, unless the listener loved or chose them since.
    fn less(&self) -> Result<HashSet<u64>, String> {
        let mut query = self
            .c
            .prepare(
                "SELECT DISTINCT s.work FROM marks m JOIN songs s ON s.id=m.song WHERE m.kind=?1
                 AND NOT EXISTS(SELECT 1 FROM marks l JOIN songs o ON o.id=l.song
                  WHERE o.work=s.work AND l.kind=?2 AND l.id>m.id)
                 AND NOT EXISTS(SELECT 1 FROM plays p JOIN songs o ON o.id=p.song
                  WHERE o.work=s.work AND p.began=?3 AND p.at>m.at AND p.ended=?4)",
            )
            .map_err(err)?;
        let works = query
            .query_map(
                params![
                    MarkKind::Less.code(),
                    MarkKind::Loved.code(),
                    Began::Picked.code(),
                    Ended::Finished.code()
                ],
                |r| r.get::<_, i64>(0),
            )
            .map_err(err)?;
        works
            .map(|w| w.map(|w| w as u64).map_err(err))
            .collect::<Result<_, _>>()
    }

    /// The listener's word on a suggestion; `None` takes it back.
    pub fn say(&self, what: &Suggestion, said: Option<Outside>, at: i64) -> Result<(), String> {
        match said {
            Some(said) => {
                let text = serde_json::to_string(what).map_err(|e| e.to_string())?;
                self.c.execute(
                    "INSERT INTO outside(key,state,at,what) VALUES(?1,?2,?3,?4)
                     ON CONFLICT(key) DO UPDATE SET state=?2, at=?3, what=?4",
                    params![what.key(), said as u8, at, text],
                )
            }
            None => self
                .c
                .execute("DELETE FROM outside WHERE key=?1", [what.key()]),
        }
        .map(|_| ())
        .map_err(err)
    }
    /// The wishlist, newest first, and the keys not to suggest again.
    pub fn said(&self) -> Result<(Vec<Suggestion>, HashSet<String>), String> {
        let mut query = self
            .c
            .prepare("SELECT key,state,what FROM outside ORDER BY at DESC, key")
            .map_err(err)?;
        let rows = query
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, u8>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })
            .map_err(err)?;
        let (mut wishes, mut no) = (vec![], HashSet::new());
        for row in rows {
            let (key, state, what) = row.map_err(err)?;
            if state == Outside::Wished as u8 {
                wishes.extend(serde_json::from_str::<Suggestion>(&what).ok());
            } else {
                no.insert(key);
            }
        }
        Ok((wishes, no))
    }

    pub fn answers(&self) -> Result<Answers, String> {
        let mut query = self
            .c
            .prepare("SELECT key,at,body FROM answers")
            .map_err(err)?;
        let rows = query
            .query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, i64>(1)?,
                    r.get::<_, String>(2)?,
                ))
            })
            .map_err(err)?;
        let mut out = Answers::new();
        for row in rows {
            let (key, at, body) = row.map_err(err)?;
            if let Ok(answer) = serde_json::from_str::<Answer>(&body) {
                out.insert(key, (at, answer));
            }
        }
        Ok(out)
    }
    /// Keeps an answer; those not renewed for half a year go.
    pub fn keep_answer(&self, key: &str, at: i64, answer: &Answer) -> Result<(), String> {
        let body = serde_json::to_string(answer).map_err(|e| e.to_string())?;
        self.c
            .execute(
                "INSERT OR REPLACE INTO answers(key,at,body) VALUES(?1,?2,?3)",
                params![key, at, body],
            )
            .and_then(|_| {
                self.c
                    .execute("DELETE FROM answers WHERE at < ?1", [at - 180 * 86_400])
            })
            .map(|_| ())
            .map_err(err)
    }
    /// Music You Don't Have was turned off: nothing of Last.fm's stays. The wishlist does.
    pub fn forget_answers(&self) -> Result<(), String> {
        self.c
            .execute_batch("DELETE FROM answers; DELETE FROM meta WHERE key='asked';")
            .map_err(err)
    }

    pub fn meta(&self, key: &str) -> Result<Option<String>, String> {
        self.c
            .query_row("SELECT value FROM meta WHERE key=?1", [key], |r| r.get(0))
            .optional()
            .map_err(err)
    }
    pub fn set_meta(&self, key: &str, value: &str) -> Result<(), String> {
        self.c
            .execute(
                "INSERT OR REPLACE INTO meta(key,value) VALUES(?1,?2)",
                params![key, value],
            )
            .map(|_| ())
            .map_err(err)
    }

    /// Clear Listening History: all of it but the wishlist, and nothing of it left in the file.
    pub fn clear(&mut self) -> Result<(), String> {
        self.unstamped.clear();
        self.session_end = (0, None);
        self.c
            .execute_batch(
                "BEGIN; DELETE FROM plays; DELETE FROM marks; DELETE FROM songs;
             DELETE FROM answers;
                 DELETE FROM outside WHERE state<>1; DELETE FROM meta WHERE key<>'seeded'; COMMIT;
                 VACUUM; PRAGMA wal_checkpoint(TRUNCATE);",
            )
            .map_err(err)
    }
    /// Everything written is in the file itself (before sleep and the end).
    pub fn settle(&self) -> Result<(), String> {
        self.c
            .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
            .map_err(err)
    }
}

/// Imported sittings are numbered from here, far from the player's own.
const IMPORTED_SESSIONS: u32 = 1 << 30;

fn damaged(error: &rusqlite::Error) -> bool {
    matches!(
        error.sqlite_error_code(),
        Some(rusqlite::ErrorCode::DatabaseCorrupt | rusqlite::ErrorCode::NotADatabase)
    )
}

/// The song's row, with its tags as they are now. A file that moved keeps its row.
fn song_row(tx: &Transaction, song: &Song, at: i64) -> Result<i64, String> {
    // SQLite's numbers are signed; the bits stay the same.
    let work = keys::work(&song.artist, &song.title) as i64;
    let by_path = if song.path.is_empty() {
        None
    } else {
        tx.query_row("SELECT id FROM songs WHERE path=?1", [&song.path], |r| {
            r.get::<_, i64>(0)
        })
        .optional()
        .map_err(err)?
    };
    let found = match by_path {
        Some(id) => Some(id),
        None => {
            // A scrobble names no file and may lack the album: any version of the song will do.
            let sql = if song.path.is_empty() {
                "SELECT id FROM songs WHERE work=?1 ORDER BY album<>?2, id LIMIT 1"
            } else {
                "SELECT id FROM songs WHERE work=?1 AND album=?2 ORDER BY path<>'', id LIMIT 1"
            };
            tx.query_row(sql, params![work, song.album], |r| r.get(0))
                .optional()
                .map_err(err)?
        }
    };
    if let Some(id) = found {
        if !song.path.is_empty() {
            tx.execute(
                "UPDATE songs SET path=?2,work=?3,artist=?4,title=?5,album=?6,album_artist=?7,
                 genre=?8,year=?9,duration_ms=?10 WHERE id=?1",
                params![
                    id,
                    song.path,
                    work,
                    song.artist,
                    song.title,
                    song.album,
                    song.album_artist,
                    song.genre,
                    song.year,
                    song.duration_ms
                ],
            )
            .map_err(err)?;
        }
        return Ok(id);
    }
    tx.execute(
        "INSERT INTO songs(path,work,artist,title,album,album_artist,genre,year,duration_ms,since)
         VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10)",
        params![
            song.path,
            work,
            song.artist,
            song.title,
            song.album,
            song.album_artist,
            song.genre,
            song.year,
            song.duration_ms,
            at
        ],
    )
    .map_err(err)?;
    Ok(tx.last_insert_rowid())
}

fn play_row(tx: &Transaction, song: i64, play: &Play) -> Result<i64, String> {
    tx.prepare_cached(
        "INSERT INTO plays(song,at,zone_min,start_ms,end_ms,heard_ms,duration_ms,began,ended,
         origin,origin_name,session,flags,idle_s)
         VALUES(?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
    )
    .and_then(|mut q| {
        q.execute(params![
            song,
            play.at,
            play.zone_min,
            play.start_ms,
            play.end_ms,
            play.heard_ms,
            play.duration_ms,
            play.began.code(),
            play.ended.code(),
            play.origin.code(),
            play.origin_name,
            play.session,
            play.flags,
            play.idle_s
        ])
    })
    .map_err(err)?;
    Ok(tx.last_insert_rowid())
}

/// The library as the player shows it, read beside its own thread (For You's worker).
pub fn read_library(path: &Path) -> Result<Vec<Track>, String> {
    let flags = OpenFlags::SQLITE_OPEN_READ_ONLY | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let mut c = Connection::open_with_flags(path, flags).map_err(err)?;
    c.busy_timeout(Duration::from_secs(5)).map_err(err)?;
    let mut tracks = catalog(&mut c)?;
    albums::unify_album_artists(&mut tracks);
    Ok(tracks)
}

#[cfg(test)]
#[path = "history_tests.rs"]
mod tests;
