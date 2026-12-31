//! For You on the player: what plays is written down (`reborn_core::listening`), lists and mixes
//! are made from it, and Last.fm is asked for music that is not here, when the listener turned
//! that on. The work is the `worker`'s; this is the main thread's side of it.
mod fetch;
mod worker;

use crate::Runtime;
use reborn_core::{
    clock,
    listening::{
        flag, learns_from, origin_of, Began, Ended, MarkKind, Origin, Play, Song, Span, MIX,
    },
    playlist::PlaylistEdit,
    recommend::Request,
    AppModel, AudioOutput, Effect, PlaybackState, PlaylistRequest, QueueEntryId, QueueOrigin,
    RepeatMode, Screen, ShuffleMode, Track,
};
use reborn_library::history::{Clock, Outside};
use reborn_observability::Level;
use reborn_platform::scrobble as disk;
use serde_json::json;
use std::{
    path::{Component, Path, PathBuf},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use worker::{Context, Handle, Job, Purpose, Reply};

/// A key press explains a new song only for so long.
const CAUSE_FOR: Duration = Duration::from_secs(20);
/// Less heard than this was no play, only a song passed by.
const LEAST_HEARD_MS: u64 = 1_000;
/// Begun further in than this, a song goes on where it was left.
const RESUMED_AT_MS: u64 = 5_000;
/// Keep Playing and mixes look at this many songs before.
const SEEDS: usize = 5;
/// Songs marked at once at most: a whole album added to a playlist, not a library.
const MARKS: usize = 50;

/// Why the next song plays, from what was pressed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Cause {
    ended: Ended,
    /// `None`: as the queue says.
    began: Option<Began>,
}
impl Cause {
    fn of(effect: &Effect) -> Option<Self> {
        let chosen = |began| Self {
            ended: Ended::Chosen,
            began: Some(began),
        };
        Some(match effect {
            Effect::NextTrack => Self {
                ended: Ended::Next,
                began: None,
            },
            Effect::PreviousTrack => Self {
                ended: Ended::Previous,
                began: Some(Began::Again),
            },
            Effect::Play(_) | Effect::PlayNow(_) | Effect::PlayQueue(_) => chosen(Began::Picked),
            Effect::PlayShuffled(_) => chosen(Began::Shuffle),
            Effect::PlayCollection {
                selected,
                members,
                shuffle,
                ..
            } => chosen(match shuffle {
                ShuffleMode::Off if members.first() == Some(selected) => Began::Started,
                ShuffleMode::Off => Began::Picked,
                _ => Began::Shuffle,
            }),
            Effect::PlayBook(..) | Effect::Radio(_) => chosen(Began::Picked),
            _ => return None,
        })
    }
}

/// The play going on, as it was when it began.
struct Current {
    /// `Tracker::play_number`.
    number: u64,
    /// The queue's entry.
    entry: u64,
    /// `None`: nothing is written down about it (a book, a station).
    song: Option<Song>,
    began: Began,
    origin: Origin,
    origin_name: String,
    flags: u16,
}

pub(crate) struct Listener {
    worker: Option<Handle>,
    cause: Option<(Cause, Instant)>,
    current: Option<Current>,
    pressed: Instant,
    /// Counted up with every library read (`Context::library`).
    pub library: u64,
    /// For You or one of its pages was on screen at the last look.
    showing: bool,
    online: bool,
    /// The play (`Tracker::play_number`) Keep Playing already asked songs for.
    kept_after: Option<u64>,
}
impl Listener {
    pub fn new(root: &Path, headless: bool) -> Self {
        Self {
            worker: (!headless).then(|| Handle::spawn(root.into())).flatten(),
            cause: None,
            current: None,
            pressed: Instant::now(),
            library: 0,
            showing: false,
            online: false,
            kept_after: None,
        }
    }
    fn send(&self, job: Job) {
        if let Some(worker) = &self.worker {
            worker.send(job);
        }
    }
    /// The worker rests, or can be made to (before sleep).
    pub fn quiesce(&self) -> bool {
        self.worker.as_ref().is_none_or(Handle::quiesce)
    }
    fn mark_current(&mut self, bit: u16) {
        if let Some(current) = &mut self.current {
            current.flags |= bit;
        }
    }
}

pub(crate) fn unix_now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

/// `dir/location` without its `.` and `..` (a playlist's entry as a file).
fn lexical(dir: &Path, location: &str) -> PathBuf {
    let mut out = PathBuf::new();
    for part in dir.join(location).components() {
        match part {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            part => out.push(part),
        }
    }
    out
}

/// How a song came up that nobody chose just now. `before`: the queue entry that played last.
fn came_up(model: &AppModel, entry: QueueEntryId, before: Option<u64>, start_ms: u64) -> Began {
    if before == Some(entry.0) {
        Began::Again
    } else if before.is_none() && start_ms > RESUMED_AT_MS {
        Began::Resumed
    } else if model.is_queued(entry) {
        Began::Queued
    } else if model.settings.shuffle_mode() != ShuffleMode::Off {
        Began::Shuffle
    } else {
        Began::Order
    }
}

impl Runtime {
    /// Something was pressed: what it says about the song that ends and the one that begins.
    pub(crate) fn listening_heard_press(&mut self, effect: &Effect) {
        self.listener.pressed = Instant::now();
        if let Some(cause) = Cause::of(effect) {
            self.listener.cause = Some((cause, Instant::now()));
        }
        if matches!(effect, Effect::AdjustVolume(delta) if *delta > 0) {
            self.listener.mark_current(flag::VOLUME_UP);
        }
        match effect {
            Effect::Seek(by) if *by < 0 => self.listener.mark_current(flag::SEEK_BACK),
            Effect::Seek(_) => self.listener.mark_current(flag::SEEK_FORWARD),
            Effect::SeekTo(to) if *to < self.model.position_ms => {
                self.listener.mark_current(flag::SEEK_BACK);
            }
            Effect::SeekTo(_) => self.listener.mark_current(flag::SEEK_FORWARD),
            _ => {}
        }
    }

    fn zone_min(&self, unix: i64) -> i16 {
        clock::zone(&self.model.settings.time_zone).map_or(0, |z| (z.offset_at(unix) / 60) as i16)
    }

    /// Follows `scrobbles`: a play that ended is written down, one that began is looked at.
    pub(crate) fn listening_tick(&mut self, now_ms: u64, unix: Option<i64>) {
        let cause = self
            .listener
            .cause
            .filter(|(_, at)| at.elapsed() < CAUSE_FOR)
            .map(|(cause, _)| cause);
        if let Some(span) = self.scrobbles.take_ended() {
            self.play_ended(
                &span,
                cause.map(|c| c.ended),
                Clock {
                    unix,
                    mono_ms: now_ms,
                },
            );
        }
        let Some(span) = self.scrobbles.span() else {
            return;
        };
        let begun = self.listener.current.as_ref().map(|c| c.number) != Some(span.number);
        if begun {
            self.play_began(&span, cause);
            self.listener.cause = None;
        }
    }

    fn play_began(&mut self, span: &Span, cause: Option<Cause>) {
        let model = &self.model;
        let (Some(track), Some(entry)) = (model.current(), model.current_entry_id()) else {
            return;
        };
        let before = self.listener.current.as_ref();
        let similar = model.queue_similar.contains(&entry);
        let began = cause
            .and_then(|c| c.began)
            .unwrap_or_else(|| came_up(model, entry, before.map(|c| c.entry), span.start_ms));
        let (origin, origin_name) = if similar {
            (Origin::KeepPlaying, String::new())
        } else {
            origin_of(model.queue_origin.as_ref())
        };
        self.listener.current = Some(Current {
            number: span.number,
            entry: entry.0,
            song: learns_from(track).then(|| Song::of(track)),
            began,
            origin,
            origin_name,
            flags: 0,
        });
    }

    fn play_ended(&mut self, span: &Span, cause: Option<Ended>, clock: Clock) {
        let Some(current) = self.listener.current.as_ref() else {
            return;
        };
        if current.number != span.number
            || span.heard_ms < LEAST_HEARD_MS
            || !self.model.settings.learn
        {
            return;
        }
        let Some(song) = current.song.clone() else {
            return;
        };
        let fade = u64::from(self.model.settings.crossfade_ms);
        let at = span.started_unix.or_else(|| {
            let ago = clock.mono_ms.saturating_sub(span.started_mono_ms) / 1000;
            clock.unix.map(|now| now - ago as i64)
        });
        let settings = &self.model.settings;
        let mut flags = current.flags;
        for (bit, on) in [
            (flag::SCREEN_OFF, self.model.screen_off),
            (
                flag::BLUETOOTH,
                matches!(self.model.output, AudioOutput::Bluetooth(_)),
            ),
            (
                flag::SPEAKER,
                settings.speaker
                    && self.headphones == Some(false)
                    && self.model.output == AudioOutput::Wired,
            ),
            (flag::REPEAT_ONE, settings.repeat == RepeatMode::Track),
            (flag::LYRICS, self.model.screen == Screen::Lyrics),
        ] {
            if on {
                flags |= bit;
            }
        }
        let quiet = self
            .listener
            .pressed
            .elapsed()
            .min(self.last_activity.elapsed());
        let short = |ms: u64| u32::try_from(ms).unwrap_or(u32::MAX);
        let play = Play {
            at: at.unwrap_or(0),
            zone_min: self.zone_min(at.unwrap_or(0)),
            start_ms: short(span.start_ms),
            end_ms: short(span.end_ms),
            heard_ms: short(span.heard_ms),
            duration_ms: short(span.duration_ms),
            began: current.began,
            ended: match cause {
                Some(ended) => ended,
                None if span.reached_end(fade) => Ended::Finished,
                None => Ended::Stopped,
            },
            origin: current.origin,
            origin_name: current.origin_name.clone(),
            session: 0,
            flags,
            idle_s: u32::try_from(quiet.as_secs()).unwrap_or(u32::MAX),
        };
        self.listener.send(Job::Play {
            song,
            play,
            started_ms: span.started_mono_ms,
            clock,
        });
    }

    /// The player goes off: the song playing is written down as far as it was heard.
    pub(crate) fn listening_stop(&mut self) {
        if let Some(span) = self.scrobbles.span() {
            let clock = Clock {
                unix: self.trusted_unix(),
                mono_ms: disk::boottime_ms(),
            };
            self.play_ended(&span, None, clock);
        }
        if let Some(worker) = &self.listener.worker {
            worker.settle(Duration::from_millis(1500));
        }
    }

    /// Songs put into a playlist, the heart's too, as marks on them.
    pub(crate) fn listening_note_playlist(&mut self, request: &PlaylistRequest) {
        match request {
            PlaylistRequest::Edit { path, edit, .. } => self.listening_note_edit(path, edit),
            PlaylistRequest::Create { name, tracks } => {
                let library = &self.model.library.tracks;
                let songs = tracks.iter().filter_map(|&i| library.get(i));
                let songs = songs.take(MARKS).map(Song::of).collect();
                self.listening_mark(songs, MarkKind::AddedToPlaylist, name.clone());
            }
            _ => {}
        }
    }
    fn listening_note_edit(&mut self, path: &Path, edit: &PlaylistEdit) {
        let loved = reborn_ui::playlists_is_favorites(path);
        let (locations, kind): (Vec<&str>, MarkKind) = match edit {
            PlaylistEdit::Append(entries) => (
                entries.iter().map(|e| e.location.as_str()).collect(),
                if loved {
                    MarkKind::Loved
                } else {
                    MarkKind::AddedToPlaylist
                },
            ),
            PlaylistEdit::RemoveLocations(list) if loved => {
                (list.iter().map(String::as_str).collect(), MarkKind::Unloved)
            }
            _ => return,
        };
        let Some(dir) = path.parent() else {
            return;
        };
        let files: Vec<PathBuf> = locations
            .iter()
            .take(MARKS)
            .map(|location| lexical(dir, location))
            .collect();
        let name = path.file_stem().map(|n| n.to_string_lossy().into_owned());
        let songs: Vec<Song> = self
            .model
            .library
            .tracks
            .iter()
            .filter(|t| files.contains(&t.path))
            .map(Song::of)
            .collect();
        self.listening_mark(songs, kind, name.unwrap_or_default());
    }
    fn listening_mark(&mut self, songs: Vec<Song>, kind: MarkKind, name: String) {
        if !self.model.settings.learn && kind != MarkKind::Less {
            return;
        }
        for song in songs {
            self.listener.send(Job::Mark {
                song,
                kind,
                name: name.clone(),
                at: unix_now(),
            });
        }
    }

    fn for_you_context(&mut self) -> Context {
        let now = unix_now();
        let outside = self.ui.lastfm.reads && self.model.settings.outside_music;
        let trusted = self.trusted_unix().is_some();
        Context {
            library: self.listener.library,
            playlists: self.ui.playlists.lists.clone(),
            now,
            day: (now + i64::from(self.zone_min(now)) * 60).div_euclid(86_400),
            client: self
                .lastfm_client()
                .filter(|_| outside && trusted && self.online()),
            outside,
        }
    }

    /// The worker's answers, For You opening, Wi-Fi coming up, and the songs after the last one.
    pub(crate) fn for_you_tick(&mut self) {
        let replies: Vec<Reply> = self
            .listener
            .worker
            .as_ref()
            .map(|w| w.replies.try_iter().collect())
            .unwrap_or_default();
        for reply in replies {
            self.for_you_reply(reply);
        }
        // The library is read first: lists made before it would be empty.
        if self.query.is_some() || self.model.library.tracks.is_empty() {
            return;
        }
        let showing = reborn_ui::for_you::showing(&self.model);
        let online = self.online();
        let opened = showing && (!self.listener.showing || !self.listener.online && online);
        let wanted = self.ui.lastfm.reads && self.model.settings.outside_music;
        let came_online = online && !self.listener.online && wanted;
        self.listener.showing = showing;
        self.listener.online = online;
        if opened || came_online {
            let ctx = self.for_you_context();
            self.listener.send(Job::Open {
                ctx,
                quiet: !opened,
            });
        }
        self.keep_playing_tick();
    }

    /// Near the end of the queue, with Keep Playing on: songs that go with the last ones.
    fn keep_playing_tick(&mut self) {
        let m = &self.model;
        let last = m.queue_position + 1 >= m.queue.len();
        if !m.settings.keep_playing
            || !last
            || m.playback != PlaybackState::Playing
            || m.settings.repeat != RepeatMode::Off
            || m.book.is_some()
            || !m.current().is_some_and(learns_from)
        {
            return;
        }
        let Some(entry) = m.current_entry_id().map(|e| e.0) else {
            return;
        };
        let play = Some(self.scrobbles.play_number());
        if self.listener.kept_after == play {
            return;
        }
        self.listener.kept_after = play;
        let seeds = m.queue.iter().rev().take(SEEDS).map(|t| t.id).collect();
        let without = m.queue.iter().map(|t| t.id).collect();
        self.for_you_mix(seeds, without, Purpose::KeepPlaying(entry));
    }
    fn for_you_mix(&mut self, seeds: Vec<i64>, without: Vec<i64>, purpose: Purpose) {
        let ctx = self.for_you_context();
        self.listener.send(Job::Mix {
            ctx,
            seeds,
            without,
            purpose,
            salt: crate::shuffle_seed(),
        });
    }

    fn for_you_reply(&mut self, reply: Reply) {
        match reply {
            Reply::View(view) => {
                self.model.for_you = view.into();
                self.dirty.mark_render();
            }
            Reply::Mix { songs, purpose } => {
                if let Err(why) = self.for_you_play(&songs, purpose) {
                    self.fail("library", why);
                }
            }
            Reply::Failed(why) => self.log.emit(
                Level::Warn,
                "library",
                "for_you_failed",
                "Listening history or recommendations failed",
                None,
                json!({ "error": why }),
            ),
        }
    }
    fn for_you_play(&mut self, songs: &[i64], purpose: Purpose) -> Result<(), String> {
        let tracks = &self.model.library.tracks;
        let places = reborn_ui::for_you::places(tracks, songs);
        match purpose {
            Purpose::KeepPlaying(entry) => {
                let at = self.model.current_entry_id().map(|e| e.0);
                let last = self.model.queue_position + 1 >= self.model.queue.len();
                if at == Some(entry) && last {
                    let more: Vec<Track> = places.iter().map(|&i| tracks[i].clone()).collect();
                    if self.model.go_on_with(more) > 0 {
                        self.upcoming_changed();
                        self.checkpoint();
                    }
                }
                Ok(())
            }
            Purpose::Start { name, first } => {
                let first = first.and_then(|id| tracks.iter().position(|t| t.id == id));
                if places.is_empty() {
                    self.ui.flash("Not enough songs for a mix");
                    return Ok(());
                }
                self.start_mix(name, first, places)
            }
        }
    }
    fn start_mix(
        &mut self,
        name: String,
        first: Option<usize>,
        places: Vec<usize>,
    ) -> Result<(), String> {
        let origin = Some(QueueOrigin {
            screen: Screen::Tracks,
            filter: MIX.into(),
        });
        let source = format!("{name} Mix");
        // The song it starts from plays already: it plays on, and the mix follows it.
        let playing = matches!(
            self.model.playback,
            PlaybackState::Playing | PlaybackState::Buffering
        );
        let on = first.is_some_and(|i| {
            let song = &self.model.library.tracks[i];
            self.model.current().is_some_and(|t| t.path == song.path)
        });
        if playing && on && self.model.book.is_none() {
            let more = places
                .iter()
                .map(|&i| self.model.library.tracks[i].clone())
                .collect();
            self.model.clear_future_queue();
            self.model.go_on_with(more);
            self.model.queue_similar.clear();
            self.model.queue_source = source;
            self.model.queue_origin = origin;
            self.upcoming_changed();
            self.checkpoint();
        } else {
            let members: Vec<usize> = first.into_iter().chain(places).collect();
            self.listener.cause = Some((
                Cause {
                    ended: Ended::Chosen,
                    began: Some(Began::Started),
                },
                Instant::now(),
            ));
            let start = members[0];
            self.with_model_action(|rt| {
                rt.play_members(start, members, ShuffleMode::Off, source, origin)
            })?;
        }
        self.ui.flash(format!("Playing {name} Mix"));
        self.dirty.mark_both();
        Ok(())
    }

    /// `Effect::ForYou`.
    pub(crate) fn for_you_request(&mut self, request: Request) -> Result<(), String> {
        match request {
            Request::StartMix { seeds, name } => {
                let tracks = &self.model.library.tracks;
                let ids: Vec<i64> = seeds
                    .iter()
                    .filter_map(|&i| tracks.get(i))
                    .map(|t| t.id)
                    .collect();
                let first = (ids.len() == 1).then(|| ids[0]);
                self.ui.flash("Making your mix…");
                self.for_you_mix(ids, vec![], Purpose::Start { name, first });
            }
            Request::Less(index) => {
                let song = self.model.library.tracks.get(index).map(Song::of);
                self.listening_mark(song.into_iter().collect(), MarkKind::Less, String::new());
                self.ui.flash("You'll hear less like this");
                let playing = self.library_song_playing(index);
                if playing && self.model.screen == Screen::NowPlaying {
                    self.listening_heard_press(&Effect::NextTrack);
                    self.on_next_or_previous_track(&Effect::NextTrack)?;
                }
            }
            Request::Wish(key) => {
                self.say_outside(key, Some(Outside::Wished));
                self.ui.flash("Added to Wishlist");
            }
            Request::Unwish(key) => {
                self.say_outside(key, None);
                self.ui.flash("Removed from Wishlist");
            }
            Request::Dismiss(key) => self.say_outside(key, Some(Outside::NotInterested)),
            Request::Have(key) => self.say_outside(key, Some(Outside::HaveIt)),
            Request::SetLearn(on) => {
                self.model.settings.learn = on;
                self.checkpoint();
            }
            Request::SetOutside(on) => {
                self.model.settings.outside_music = on;
                self.checkpoint();
                if on {
                    let ctx = self.for_you_context();
                    self.listener.send(Job::Open { ctx, quiet: false });
                } else {
                    self.listener.quiesce();
                    self.listener.send(Job::ForgetOutside);
                }
            }
            Request::SetKeepPlaying(on) => {
                self.model.settings.keep_playing = on;
                self.listener.kept_after = None;
                self.checkpoint();
            }
            Request::Import => self.import_plays()?,
            Request::Clear => self.clear_history(),
        }
        self.dirty.mark_render();
        Ok(())
    }
    fn library_song_playing(&self, index: usize) -> bool {
        let song = self.model.library.tracks.get(index);
        song.is_some_and(|t| self.model.current().is_some_and(|c| c.path == t.path))
    }
    fn say_outside(&mut self, key: String, said: Option<Outside>) {
        self.listener.send(Job::Say {
            key,
            said,
            at: unix_now(),
        });
    }
    fn import_plays(&mut self) -> Result<(), String> {
        if !self.online() {
            return Err("Connect to Wi-Fi first".into());
        }
        if self.trusted_unix().is_none() {
            return Err("The clock isn't set yet; try again in a moment".into());
        }
        let (Some(client), Some(user)) = (self.lastfm_client(), self.lastfm_user()) else {
            return Err("Connect to Last.fm first".into());
        };
        let ctx = self.for_you_context();
        self.listener.send(Job::Import {
            ctx,
            client,
            user,
            zone_min: self.zone_min(unix_now()),
        });
        Ok(())
    }
    fn clear_history(&mut self) {
        self.listener.current = None;
        self.model.play_stats.clear();
        self.model.history.clear();
        self.save_play_stats();
        self.checkpoint();
        self.listener.send(Job::Clear);
        self.listener.showing = false;
        self.ui.flash("Listening history cleared");
    }

    /// Plays counted by versions before the history: a first idea of what is liked.
    pub(crate) fn listening_seed(&mut self) {
        let stats = &self.model.play_stats;
        let tracks = self.model.library.tracks.iter();
        let songs: Vec<Song> = tracks
            .filter(|t| learns_from(t))
            .filter_map(|t| {
                let before = stats.plays(t);
                (before > 0).then(|| Song {
                    before,
                    ..Song::of(t)
                })
            })
            .collect();
        self.listener.send(Job::Seed(songs));
    }
}

#[cfg(test)]
#[path = "tests.rs"]
mod tests;
