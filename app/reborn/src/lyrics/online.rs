//! Lyrics the player found online (`reborn_platform::lrclib`), one small file for each song asked
//! about: the words, or that there are none.
use reborn_core::{lyrics, Track};
use reborn_platform::lrclib::{Answer, Client, Error, Question};
use reborn_ui::lyrics::{Prepared, State};
use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::PathBuf,
    sync::Arc,
    time::{Duration, Instant},
};

/// People add lyrics to LRCLIB every day: a song it did not know is asked about again after this.
const ASK_AGAIN_S: i64 = 14 * 86_400;

/// Whether to ask when a song brings no lyrics.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) enum Ask {
    /// The listener has not turned it on.
    #[default]
    No,
    NoWifi,
    Yes,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Kept {
    Lyrics(String),
    Instrumental,
    /// Not known on this day (Unix seconds).
    Unknown(i64),
    /// The listener said they were the wrong ones.
    Wrong,
}

#[derive(Debug, Default)]
pub(super) struct Online {
    folder: PathBuf,
    client: Client,
    /// The service wants quiet until then.
    not_before: Option<Instant>,
}
impl Online {
    pub fn new(folder: PathBuf) -> Self {
        Self {
            folder,
            ..Self::default()
        }
    }
    fn file(&self, song: &Question) -> PathBuf {
        let name = reborn_store::sha256(song.key().as_bytes());
        self.folder.join(name + ".json")
    }
    fn kept(&self, song: &Question) -> Option<Kept> {
        serde_json::from_slice(&fs::read(self.file(song)).ok()?).ok()
    }
    /// What can't be saved is asked for again next time.
    fn keep(&self, song: &Question, kept: &Kept) {
        if let Ok(bytes) = serde_json::to_vec(kept) {
            let _ = reborn_core::atomic_write(&self.file(song), &bytes);
        }
    }

    /// The lyrics of a song that brings none itself.
    pub fn find(&mut self, track: &Track, ask: Ask, cancelled: &dyn Fn() -> bool) -> State {
        let Some(song) = Question::of(track) else {
            return State::Missing;
        };
        let now = crate::for_you::unix_now();
        match self.kept(&song) {
            // A clock set back must not keep the question away for years.
            Some(Kept::Unknown(day)) if !(0..ASK_AGAIN_S).contains(&(now - day)) => {}
            Some(kept) => return shown(kept),
            None => {}
        }
        match ask {
            Ask::No => return State::Missing,
            Ask::NoWifi => return State::NoWifi,
            Ask::Yes => {}
        }
        if self.not_before.is_some_and(|time| Instant::now() < time) {
            return State::NoAnswer;
        }
        let kept = match self.client.ask(&song, cancelled) {
            Ok(Answer::Lyrics(text)) => Kept::Lyrics(text),
            Ok(Answer::Instrumental) => Kept::Instrumental,
            Ok(Answer::Unknown) => Kept::Unknown(now),
            Err(Error::Wait(time)) => {
                self.not_before = Some(Instant::now() + time.max(Duration::from_secs(1)));
                return State::NoAnswer;
            }
            Err(Error::Failed | Error::Cancelled) => return State::NoAnswer,
        };
        self.keep(&song, &kept);
        shown(kept)
    }
    /// These are another song's: never shown again.
    pub fn reject(&self, track: &Track) {
        if let Some(song) = Question::of(track) {
            self.keep(&song, &Kept::Wrong);
        }
    }
}

fn shown(kept: Kept) -> State {
    let text = match kept {
        Kept::Lyrics(text) => text,
        Kept::Instrumental => return State::Instrumental,
        Kept::Unknown(_) | Kept::Wrong => return State::Unknown,
    };
    match lyrics::parse_tag(text.as_bytes()) {
        Ok(document) if !document.lines.is_empty() => {
            State::Ready(Arc::new(Prepared::found_online(document)))
        }
        _ => State::Unknown,
    }
}

#[cfg(test)]
#[path = "online_tests.rs"]
mod tests;
