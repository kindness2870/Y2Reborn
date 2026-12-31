//! For You's own thread: it writes the listening history down and works out the lists, away from
//! the screen. It reads the library from its file, so the main thread copies nothing for it, and
//! keeps only what `recommend` needs of it. Last.fm is asked from a thread beside it, one question
//! a second, which stops as soon as the player wants to sleep.
use super::fetch::{self, Fetched};
use reborn_core::{
    listening::{MarkKind, Play, Song},
    playlist::Playlist,
    recommend::{
        facts::Facts,
        keys,
        mixes::{Links, Mixer},
        outside::{asks, links, suggest, Answers},
        taste::{Said, Taste},
        Fetching, ForYou, Importing, Phase, Wish,
    },
    Track,
};
use reborn_library::history::{self, Clock, History, Outside};
use reborn_platform::lastfm;
use std::{
    collections::HashSet,
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc::{channel, Receiver, Sender},
        Arc,
    },
    time::Duration,
};

/// Last.fm is asked for new suggestions at most this often.
const ASK_EVERY: i64 = 3 * 86_400;
/// Rounds of questions in a row: the second asks about the artists the first one found.
const ROUNDS: usize = 3;
/// From this many plays on, one more changes little: lists are made once a day.
const STEADY: u32 = 200;
/// Playlists longer than this say little about what belongs together (Favorites are read whole).
const PLAYLIST_MAX: usize = 500;
/// Songs in a mix, and those Keep Playing adds at a time.
const MIX_LEN: usize = 50;
pub(super) const KEEP_LEN: usize = 10;
const META_ASKED: &str = "asked";

/// The player as it is when something is asked of the worker.
#[derive(Clone, Debug, Default)]
pub(super) struct Context {
    /// Changes when the library was read again.
    pub library: u64,
    pub playlists: Vec<Playlist>,
    pub now: i64,
    /// The listener's day (local time), so that lists change at midnight.
    pub day: i64,
    /// To ask Last.fm with; none while it is turned off, or there is no Wi-Fi.
    pub client: Option<lastfm::Client>,
    /// Suggestions from outside are wanted at all.
    pub outside: bool,
}

/// What a mix is for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Purpose {
    /// Start Mix, by its name; the song it starts from plays first.
    Start { name: String, first: Option<i64> },
    /// The songs after this queue entry.
    KeepPlaying(u64),
}

pub(super) enum Job {
    /// Plays counted before this history began.
    Seed(Vec<Song>),
    Play {
        song: Song,
        play: Play,
        started_ms: u64,
        clock: Clock,
    },
    Mark {
        song: Song,
        kind: MarkKind,
        name: String,
        at: i64,
    },
    /// Show For You; `quiet`: only see whether Last.fm is due (Wi-Fi came up).
    Open {
        ctx: Context,
        quiet: bool,
    },
    Mix {
        ctx: Context,
        seeds: Vec<i64>,
        without: Vec<i64>,
        purpose: Purpose,
        salt: u64,
    },
    Say {
        key: String,
        said: Option<Outside>,
        at: i64,
    },
    /// Music You Don't Have was turned off.
    ForgetOutside,
    Import {
        ctx: Context,
        client: lastfm::Client,
        user: String,
        zone_min: i16,
    },
    Clear,
    Fetched(Fetched),
    /// Everything is on disk (the player goes off).
    Settle(Sender<()>),
}

pub(super) enum Reply {
    View(ForYou),
    Mix { songs: Vec<i64>, purpose: Purpose },
    Failed(String),
}

/// The worker as the main thread holds it.
pub(super) struct Handle {
    jobs: Sender<Job>,
    pub replies: Receiver<Reply>,
    flags: Arc<Flags>,
}
#[derive(Default)]
pub(super) struct Flags {
    /// Jobs sent and not done.
    waiting: AtomicUsize,
    pub fetching: AtomicBool,
    pub stop_fetching: AtomicBool,
}

impl Handle {
    pub fn spawn(root: PathBuf) -> Option<Self> {
        let (jobs, inbox) = channel();
        let (outbox, replies) = channel();
        let flags = Arc::new(Flags::default());
        let worker = Worker {
            root,
            outbox,
            jobs: jobs.clone(),
            flags: flags.clone(),
            ctx: Context::default(),
            known: None,
            view: ForYou::default(),
            rounds: 0,
        };
        std::thread::Builder::new()
            .name("for-you".into())
            .spawn(move || worker.run(&inbox))
            .ok()?;
        Some(Self {
            jobs,
            replies,
            flags,
        })
    }
    pub fn send(&self, job: Job) {
        self.flags.waiting.fetch_add(1, Ordering::AcqRel);
        if self.jobs.send(job).is_err() {
            self.flags.waiting.fetch_sub(1, Ordering::AcqRel);
        }
    }
    /// Stops asking Last.fm; whether the worker rests.
    pub fn quiesce(&self) -> bool {
        self.flags.stop_fetching.store(true, Ordering::Release);
        !self.flags.fetching.load(Ordering::Acquire)
            && self.flags.waiting.load(Ordering::Acquire) == 0
    }
    /// Waits until what was sent is on disk.
    pub fn settle(&self, at_most: Duration) {
        self.flags.stop_fetching.store(true, Ordering::Release);
        let (done, wait) = channel();
        self.send(Job::Settle(done));
        let _ = wait.recv_timeout(at_most);
    }
}

/// What was worked out from the library and the history.
struct Known {
    day: i64,
    facts: Facts,
    taste: Taste,
    links: Links,
    answers: Answers,
}

struct Worker {
    root: PathBuf,
    outbox: Sender<Reply>,
    /// For the thread that asks Last.fm.
    jobs: Sender<Job>,
    flags: Arc<Flags>,
    ctx: Context,
    known: Option<Known>,
    view: ForYou,
    rounds: usize,
}

impl Worker {
    fn run(mut self, inbox: &Receiver<Job>) {
        let mut history = None;
        while let Ok(job) = inbox.recv() {
            let from_outside = matches!(job, Job::Fetched(_));
            let result = match &mut history {
                Some(h) => self.work(h, job),
                None => History::open(&self.root.join("state/listening.db"))
                    .and_then(|h| self.work(history.insert(h), job)),
            };
            if let Err(why) = result {
                self.fail(why);
            }
            if !from_outside {
                self.flags.waiting.fetch_sub(1, Ordering::AcqRel);
            }
        }
    }
    fn fail(&mut self, why: String) {
        // A page that waits for its lists must not wait for good.
        if self.view.phase == Phase::Making {
            self.view.phase = Phase::Ready;
            self.show();
        }
        let _ = self.outbox.send(Reply::Failed(why));
    }
    fn show(&mut self) {
        self.view.generation += 1;
        let _ = self.outbox.send(Reply::View(self.view.clone()));
    }

    fn work(&mut self, h: &mut History, job: Job) -> Result<(), String> {
        match job {
            Job::Seed(songs) => h.seed(&songs),
            Job::Play {
                song,
                play,
                started_ms,
                clock,
            } => h.add(&song, &play, started_ms, clock),
            Job::Mark {
                song,
                kind,
                name,
                at,
            } => {
                h.mark(&song, kind, &name, at)?;
                if kind == MarkKind::Less {
                    self.leave_out(&song);
                }
                Ok(())
            }
            Job::Open { ctx, quiet } => self.open(h, ctx, quiet),
            Job::Mix {
                ctx,
                seeds,
                without,
                purpose,
                salt,
            } => {
                self.take(ctx);
                self.learn(h, false)?;
                let length = match purpose {
                    Purpose::Start { .. } => MIX_LEN,
                    Purpose::KeepPlaying(_) => KEEP_LEN,
                };
                let songs = self.known.as_ref().map_or_else(Vec::new, |k| {
                    k.mixer(self.ctx.now).start(&seeds, &without, length, salt)
                });
                let _ = self.outbox.send(Reply::Mix { songs, purpose });
                Ok(())
            }
            Job::Say { key, said, at } => {
                let Some(what) = self.view.find(&key).cloned() else {
                    return Ok(());
                };
                h.say(&what, said, at)?;
                self.outside_lists(h)?;
                self.show();
                Ok(())
            }
            Job::ForgetOutside => {
                h.forget_answers()?;
                self.known = None;
                self.view.artists.clear();
                self.view.albums.clear();
                self.view.songs.clear();
                self.view.fetching = Fetching::Idle;
                self.show();
                Ok(())
            }
            Job::Import {
                ctx,
                client,
                user,
                zone_min,
            } => {
                self.take(ctx);
                if self.flags.fetching.load(Ordering::Acquire) {
                    self.view.importing = Importing::Failed("Try again in a moment.".into());
                } else {
                    let until = h.first_own_play()?;
                    self.view.importing = Importing::Running(0);
                    self.fetch(move |jobs, flags| {
                        fetch::import(jobs, flags, &client, &user, until, zone_min)
                    });
                }
                self.show();
                Ok(())
            }
            Job::Clear => {
                h.clear()?;
                self.known = None;
                let wishes = std::mem::take(&mut self.view.wishes);
                self.view = ForYou {
                    generation: self.view.generation,
                    wishes,
                    ..ForYou::default()
                };
                self.show();
                Ok(())
            }
            Job::Fetched(fetched) => self.fetched(h, fetched),
            Job::Settle(done) => {
                let result = h.settle();
                let _ = done.send(());
                result
            }
        }
    }

    /// Less Like This: out of the lists at once, and of every mix from now on.
    fn leave_out(&mut self, song: &Song) {
        let work = keys::work(&song.artist, &song.title);
        let Some(known) = &mut self.known else {
            return;
        };
        known.taste.less.insert(work);
        let same = known.facts.songs.iter().filter(|s| s.work == work);
        let ids: HashSet<i64> = same.map(|s| s.id).collect();
        for list in &mut self.view.lists {
            list.songs.retain(|id| !ids.contains(id));
        }
        self.show();
    }

    fn take(&mut self, ctx: Context) {
        if ctx.library != self.ctx.library || ctx.day != self.ctx.day {
            self.known = None;
        }
        self.ctx = ctx;
    }

    fn open(&mut self, h: &mut History, ctx: Context, quiet: bool) -> Result<(), String> {
        let asked: i64 = h
            .meta(META_ASKED)?
            .and_then(|t| t.parse().ok())
            .unwrap_or(0);
        let due = ctx.client.is_some() && (ctx.now - asked).abs() >= ASK_EVERY;
        if quiet && !due {
            return Ok(());
        }
        self.take(ctx);
        // The first plays make lists within the day; after that they stay until midnight.
        let plays = h.plays()?;
        let new = plays != self.view.plays;
        self.learn(h, new && plays < STEADY)?;
        if new && plays != self.view.plays {
            self.view.plays = plays;
            self.show();
        }
        if due && !self.flags.fetching.load(Ordering::Acquire) {
            self.rounds = 0;
            self.ask_outside();
        }
        Ok(())
    }

    /// Reads the library and the history, unless what is known of them still holds.
    fn learn(&mut self, h: &mut History, again: bool) -> Result<(), String> {
        if self.known.is_some() && !again {
            return Ok(());
        }
        if self.view.phase != Phase::Ready {
            self.view.phase = Phase::Making;
            self.show();
        }
        self.known = None;
        let tracks = history::read_library(&self.root.join("library.db"))?;
        let mut facts = Facts::of(&tracks);
        let (mut said, favorites) = self.playlists(&tracks, &facts);
        drop(tracks);
        let record = h.record(self.ctx.now)?;
        said.less = record.less;
        said.loved = favorites;
        // A clock that runs behind its own history would make every play one of tomorrow.
        let latest = record.plays.iter().map(|p| p.at).max().unwrap_or(0);
        self.ctx.now = self.ctx.now.max(latest);
        let taste = Taste::read(&mut facts, &record.songs, &record.plays, said, self.ctx.now);
        let answers = if self.ctx.outside {
            h.answers()?
        } else {
            Answers::new()
        };
        let known = Known {
            day: self.ctx.day,
            links: links(&facts.names, &answers),
            facts,
            taste,
            answers,
        };
        self.view.lists = known.mixer(self.ctx.now).lists();
        self.view.plays = h.plays()?;
        self.view.phase = Phase::Ready;
        self.known = Some(known);
        self.outside_lists(h)?;
        self.show();
        Ok(())
    }

    /// Each playlist's songs as `Facts` numbers them, and the works in Favorites.
    fn playlists(&self, tracks: &[Track], facts: &Facts) -> (Said, HashSet<u64>) {
        let place: std::collections::HashMap<i64, u32> = facts
            .songs
            .iter()
            .enumerate()
            .map(|(i, s)| (s.id, i as u32))
            .collect();
        let mut index = reborn_ui::playlist_index::Index::default();
        let mut said = Said::default();
        let mut favorites = HashSet::new();
        for list in &self.ctx.playlists {
            let loved = reborn_ui::playlists_is_favorites(&list.path);
            if !loved && list.entries.len() > PLAYLIST_MAX {
                continue;
            }
            let songs: Vec<u32> = index
                .resolve_all(tracks, list)
                .iter()
                .flatten()
                .filter_map(|&t| place.get(&tracks.get(t)?.id).copied())
                .collect();
            if loved {
                favorites.extend(songs.iter().map(|&s| facts.songs[s as usize].work));
            } else {
                said.playlists.push(songs);
            }
        }
        (said, favorites)
    }

    fn outside_lists(&mut self, h: &History) -> Result<(), String> {
        let (wishes, mut no) = h.said()?;
        // What is wished for has its own list.
        no.extend(wishes.iter().map(reborn_core::recommend::Suggestion::key));
        if let Some(known) = &self.known {
            self.view.wishes = wishes
                .into_iter()
                .map(|what| Wish {
                    arrived: what.owned(&known.facts),
                    what,
                })
                .collect();
            if self.ctx.outside {
                let (artists, albums, songs) =
                    suggest(&known.taste, &known.facts, &known.answers, &no);
                self.view.artists = artists;
                self.view.albums = albums;
                self.view.songs = songs;
            }
        }
        Ok(())
    }

    /// Asks Last.fm what is not known yet. Whether there was anything to ask.
    fn ask_outside(&mut self) -> bool {
        let (Some(client), Some(known)) = (self.ctx.client.clone(), &self.known) else {
            return false;
        };
        let wanted = asks(&known.taste, &known.facts, &known.answers, self.ctx.now);
        if wanted.is_empty() || self.rounds >= ROUNDS {
            return false;
        }
        self.rounds += 1;
        self.view.fetching = Fetching::Running;
        self.show();
        self.fetch(move |jobs, flags| fetch::ask(jobs, flags, &client, wanted));
        true
    }
    fn fetch(&self, work: impl FnOnce(&Sender<Job>, &Flags) -> Fetched + Send + 'static) {
        self.flags.fetching.store(true, Ordering::Release);
        self.flags.stop_fetching.store(false, Ordering::Release);
        let (jobs, flags) = (self.jobs.clone(), self.flags.clone());
        let started = std::thread::Builder::new()
            .name("for-you-net".into())
            .spawn(move || {
                let end = work(&jobs, &flags);
                // Before the end is told: the worker may ask again at once.
                flags.fetching.store(false, Ordering::Release);
                let _ = jobs.send(Job::Fetched(end));
            });
        if started.is_err() {
            self.flags.fetching.store(false, Ordering::Release);
        }
    }
    fn fetched(&mut self, h: &mut History, fetched: Fetched) -> Result<(), String> {
        match fetched {
            Fetched::Answer { key, answer } => {
                // Turned off meanwhile: nothing of Last.fm's is kept.
                if self.ctx.outside {
                    h.keep_answer(&key, self.ctx.now, &answer)?;
                    if let Some(known) = &mut self.known {
                        known.answers.insert(key, (self.ctx.now, answer));
                    }
                }
                Ok(())
            }
            Fetched::Stopped => {
                self.view.fetching = Fetching::Idle;
                self.show();
                Ok(())
            }
            Fetched::Failed(why) => {
                self.view.fetching = Fetching::Failed(why);
                self.outside_lists(h)?;
                self.show();
                Ok(())
            }
            Fetched::Done => {
                if self.ask_outside() {
                    return Ok(());
                }
                h.set_meta(META_ASKED, &self.ctx.now.to_string())?;
                self.view.fetching = Fetching::Idle;
                // Who is alike helps the player's own mixes as well: from the next day's on.
                if let Some(known) = &mut self.known {
                    known.links = links(&known.facts.names, &known.answers);
                }
                self.outside_lists(h)?;
                self.show();
                Ok(())
            }
            Fetched::Plays(count) => {
                self.view.importing = Importing::Running(count);
                self.show();
                Ok(())
            }
            Fetched::Imported { plays, zone_min } => {
                let count = h.import(plays, zone_min)?;
                self.view.importing = Importing::Done(count);
                self.learn(h, true)
            }
            Fetched::ImportFailed(why) => {
                self.view.importing = Importing::Failed(why);
                self.show();
                Ok(())
            }
        }
    }
}

impl Known {
    fn mixer(&self, now: i64) -> Mixer<'_> {
        Mixer {
            facts: &self.facts,
            taste: &self.taste,
            links: &self.links,
            now,
            day: self.day,
        }
    }
}

#[cfg(test)]
#[path = "worker_tests.rs"]
mod tests;
