//! What is fetched from Last.fm for For You, on a thread of its own: slowly, and only until told to
//! stop. Answers go back to the worker as jobs.
use super::worker::{Flags, Job};
use reborn_core::{
    listening::Song,
    recommend::outside::{Answer, Ask},
};
use reborn_platform::lastfm::{Client, Error};
use std::{
    sync::{atomic::Ordering, mpsc::Sender},
    time::Duration,
};

/// Between two questions (Last.fm allows several a second).
const PAUSE: Duration = Duration::from_secs(1);
/// Pages of old plays read at most: 20 000 plays.
const PAGES: u32 = 100;
/// Tries for one page before the import gives up.
const TRIES: u32 = 3;

pub(super) enum Fetched {
    Answer {
        key: String,
        answer: Answer,
    },
    Done,
    /// Told to stop (sleep, or the player goes off).
    Stopped,
    Failed(String),
    /// Old plays read so far.
    Plays(u32),
    Imported {
        plays: Vec<(Song, i64)>,
        zone_min: i16,
    },
    ImportFailed(String),
}

fn pause(flags: &Flags) {
    // A test's stand-in answers at once; only the real service needs the pause.
    if !cfg!(test) && !flags.stop_fetching.load(Ordering::Acquire) {
        std::thread::sleep(PAUSE);
    }
}

pub(super) fn ask(jobs: &Sender<Job>, flags: &Flags, client: &Client, wanted: Vec<Ask>) -> Fetched {
    for ask in wanted {
        if flags.stop_fetching.load(Ordering::Acquire) {
            return Fetched::Stopped;
        }
        match client.ask(&ask) {
            Ok(answer) => {
                let key = ask.key();
                let _ = jobs.send(Job::Fetched(Fetched::Answer { key, answer }));
            }
            Err(e) => return Fetched::Failed(e.message()),
        }
        pause(flags);
    }
    Fetched::Done
}

pub(super) fn import(
    jobs: &Sender<Job>,
    flags: &Flags,
    client: &Client,
    user: &str,
    until: Option<i64>,
    zone_min: i16,
) -> Fetched {
    match history(jobs, flags, client, user, until) {
        Ok(plays) => Fetched::Imported { plays, zone_min },
        Err(why) => Fetched::ImportFailed(why),
    }
}

/// All pages, or nothing: half an import would look like a year that never was.
fn history(
    jobs: &Sender<Job>,
    flags: &Flags,
    client: &Client,
    user: &str,
    until: Option<i64>,
) -> Result<Vec<(Song, i64)>, String> {
    let mut plays = vec![];
    let (mut page, mut pages) = (1, 1);
    while page <= pages.min(PAGES) {
        let (more, all) = one_page(flags, || client.recent(user, page, until))?;
        pages = all;
        plays.extend(more);
        let _ = jobs.send(Job::Fetched(Fetched::Plays(plays.len() as u32)));
        page += 1;
        pause(flags);
    }
    Ok(plays)
}
type Page = (Vec<(Song, i64)>, u32);
fn one_page(flags: &Flags, get: impl Fn() -> Result<Page, Error>) -> Result<Page, String> {
    let mut tries = 1;
    loop {
        if flags.stop_fetching.load(Ordering::Acquire) {
            return Err("The import was interrupted.".into());
        }
        match get() {
            Ok(page) => return Ok(page),
            Err(e) if e.retry_later() && tries < TRIES => tries += 1,
            Err(e) => return Err(e.message()),
        }
        pause(flags);
    }
}
