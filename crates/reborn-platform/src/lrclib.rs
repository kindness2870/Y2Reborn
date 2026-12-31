//! Lyrics from LRCLIB (<https://lrclib.net/docs>), a free service without accounts or keys.
//!
//! Each player asks for itself, through `curl` as the radio and Last.fm do: the artist, title, album
//! and length of one song, on curl's standard input and never on its command line. LRCLIB allows
//! about 90 questions a minute for one internet address and wants `Retry-After` kept; a program
//! that asks on may be shut out.
use crate::radio::encode;
use reborn_core::Track;
use serde::Deserialize;
use std::{
    io::{Read, Write},
    process::{Child, Command, Stdio},
    thread,
    time::Duration,
};

const URL: &str = "https://lrclib.net/api/get";
/// The answer holds the lyrics three times over, one of them with a time for every word.
const MAX_REPLY: u64 = 2 * 1024 * 1024;
/// Between two questions about one song.
const REST: Duration = Duration::from_millis(200);
/// LRCLIB's bounds for a song's length.
const SECONDS: std::ops::RangeInclusive<u64> = 1..=3600;

/// What LRCLIB goes by.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    artist: String,
    title: String,
    album: String,
    seconds: u64,
}
impl Question {
    /// `None` for what can't be asked about: books, radio, films and songs without tags.
    pub fn of(track: &Track) -> Option<Self> {
        let seconds = track.duration_ms.saturating_add(500) / 1000;
        let tagged = !track.artist.trim().is_empty() && !track.title.trim().is_empty();
        (tagged && SECONDS.contains(&seconds) && reborn_core::listening::learns_from(track)).then(
            || Self {
                artist: track.artist.trim().into(),
                title: track.title.trim().into(),
                album: track.album.trim().into(),
                seconds,
            },
        )
    }
    /// The same song in the same words, wherever its file lies.
    pub fn key(&self) -> String {
        format!(
            "{}\n{}\n{}\n{}",
            self.artist, self.title, self.album, self.seconds
        )
    }
    /// The ways to ask, best first: as tagged; without the album (an edition of another name has
    /// the same words); then the first artist and the title without its guests. The length always
    /// has to fit within two seconds, so a looser question finds no other recording.
    fn urls(&self, base: &str) -> Vec<String> {
        let (artist, title) = (first_artist(&self.artist), without_guests(&self.title));
        let mut ways = vec![(
            self.artist.as_str(),
            self.title.as_str(),
            self.album.as_str(),
        )];
        for way in [(ways[0].0, ways[0].1, ""), (artist, title, "")] {
            if !ways.contains(&way) {
                ways.push(way);
            }
        }
        ways.into_iter()
            .map(|(artist, title, album)| {
                let album = match album {
                    "" => String::new(),
                    album => format!("&album_name={}", encode(album)),
                };
                format!(
                    "{base}?artist_name={}&track_name={}&duration={}{album}",
                    encode(artist),
                    encode(title),
                    self.seconds
                )
            })
            .collect()
    }
}

/// `text` up to the first of `marks` (lower case) that has something before it.
fn before<'a>(text: &'a str, marks: &[&str]) -> &'a str {
    // ASCII only: the byte places stay those of `text`.
    let lower = text.to_ascii_lowercase();
    let end = marks.iter().filter_map(|m| lower.find(m)).min();
    match end.map(|end| text[..end].trim()) {
        Some(start) if !start.is_empty() => start,
        _ => text,
    }
}
/// "Ann; Bob" and "Ann feat. Bob" are Ann's; "Simon & Garfunkel" and "AC/DC" stay whole.
fn first_artist(artist: &str) -> &str {
    before(artist, &[";", " feat. ", " feat ", " ft. ", " featuring "])
}
fn without_guests(title: &str) -> &str {
    before(
        title,
        &[" (feat", " [feat", " (ft.", " [ft.", " feat. ", " ft. "],
    )
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    /// LRC, or plain text when nobody has timed it.
    Lyrics(String),
    Instrumental,
    Unknown,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// No usable answer: Wi-Fi, name resolution, a fault over there.
    Failed,
    /// Not before this long.
    Wait(Duration),
    Cancelled,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Record {
    #[serde(default)]
    instrumental: bool,
    plain_lyrics: Option<String>,
    synced_lyrics: Option<String>,
}
/// Some instrumentals are entered as a single "♪".
fn has_words(lyrics: &str) -> bool {
    lyrics.lines().any(|line| {
        let words = line.trim_start().strip_prefix('[');
        let words = words.and_then(|l| l.split_once(']')).map_or(line, |l| l.1);
        words.chars().any(char::is_alphanumeric)
    })
}
impl From<Record> for Answer {
    fn from(record: Record) -> Self {
        let text = |lyrics: Option<String>| lyrics.filter(|l| !l.trim().is_empty());
        match text(record.synced_lyrics).or_else(|| text(record.plain_lyrics)) {
            Some(lyrics) if !has_words(&lyrics) => Self::Instrumental,
            Some(lyrics) => Self::Lyrics(lyrics),
            None if record.instrumental => Self::Instrumental,
            None => Self::Unknown,
        }
    }
}

/// The curl program and the service (tests use stand-ins).
#[derive(Clone, Debug)]
pub struct Client {
    curl: String,
    url: String,
}
impl Default for Client {
    fn default() -> Self {
        let set = |name: &str, usual: &str| std::env::var(name).unwrap_or_else(|_| usual.into());
        Self {
            curl: set("REBORN_CURL", "/usr/bin/curl"),
            url: set("REBORN_LRCLIB", URL),
        }
    }
}
impl Client {
    pub fn new(curl: String) -> Self {
        Self {
            curl,
            url: URL.into(),
        }
    }
    /// One way after the other until one is known, with the short rest LRCLIB asks for between.
    pub fn ask(&self, song: &Question, cancelled: &dyn Fn() -> bool) -> Result<Answer, Error> {
        for (n, url) in song.urls(&self.url).iter().enumerate() {
            if n > 0 {
                thread::sleep(REST);
            }
            if cancelled() {
                return Err(Error::Cancelled);
            }
            let answer = self.get(url, cancelled)?;
            if answer != Answer::Unknown {
                return Ok(answer);
            }
        }
        Ok(Answer::Unknown)
    }
    fn get(&self, url: &str, cancelled: &dyn Fn() -> bool) -> Result<Answer, Error> {
        let mut child = Command::new(&self.curl)
            .args(["--silent", "--globoff", "--proto", "=https"])
            .args(["--connect-timeout", "8", "--max-time", "15"])
            .args(["--write-out", "\n%{http_code} %header{retry-after}"])
            .args(["--user-agent", USER_AGENT, "--config", "-"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| Error::Failed)?;
        if let Some(mut stdin) = child.stdin.take() {
            // A curl that ended already says so by its answer.
            let _ = writeln!(stdin, "url = \"{url}\"");
        }
        read(&reply(child, cancelled)?)
    }
}
/// LRCLIB asks programs for their name and where they come from; it names no player.
const USER_AGENT: &str = concat!(
    "Y2Reborn/",
    env!("CARGO_PKG_VERSION"),
    " (https://github.com/SchulzCode/Y2Reborn)"
);

/// All that `child` prints; ended early when the listener has gone on.
fn reply(mut child: Child, cancelled: &dyn Fn() -> bool) -> Result<Vec<u8>, Error> {
    let out = child.stdout.take().ok_or(Error::Failed)?;
    let reader = thread::spawn(move || {
        let mut bytes = Vec::new();
        out.take(MAX_REPLY).read_to_end(&mut bytes).map(|_| bytes)
    });
    let mut stopped = false;
    while !reader.is_finished() {
        if !stopped && cancelled() {
            stopped = true;
            let _ = child.kill();
        }
        thread::sleep(Duration::from_millis(20));
    }
    let bytes = reader.join();
    // Beyond the limit it still writes; what it has to say no longer matters.
    let _ = child.kill();
    let _ = child.wait();
    match bytes {
        _ if stopped => Err(Error::Cancelled),
        Ok(Ok(bytes)) => Ok(bytes),
        _ => Err(Error::Failed),
    }
}

/// The body, then a line with the HTTP status and `Retry-After`.
fn read(reply: &[u8]) -> Result<Answer, Error> {
    let text = std::str::from_utf8(reply).map_err(|_| Error::Failed)?;
    let (body, end) = text.rsplit_once('\n').ok_or(Error::Failed)?;
    let (status, after) = end.split_once(' ').unwrap_or((end, ""));
    match status {
        "200" => serde_json::from_str::<Record>(body)
            .map(Answer::from)
            .map_err(|_| Error::Failed),
        "404" => Ok(Answer::Unknown),
        "429" | "503" => {
            let seconds = after.trim().parse::<u64>().unwrap_or(60).clamp(1, 3600);
            // A little more than asked for, as LRCLIB wants it.
            Err(Error::Wait(Duration::from_millis(seconds * 1300)))
        }
        _ => Err(Error::Failed),
    }
}

#[cfg(test)]
#[path = "lrclib_tests.rs"]
mod tests;
