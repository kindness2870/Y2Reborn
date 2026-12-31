//! Current-track lyrics: bounded asynchronous loading, revision checks and audio-position updates.
use crate::*;
use reborn_core::lyrics::Key;
use reborn_ui::lyrics::State;
mod online;
mod worker;
use online::{Ask, Online};
use worker::Worker;

/// Lyrics found online, below the data folder.
pub(crate) const FOLDER: &str = "cache/lyrics";

#[derive(Default)]
pub(crate) struct Controller {
    key: Option<Key>,
    worker: Option<Worker>,
    pending: bool,
    active: Option<usize>,
    /// Why the last song has no lyrics, as written to the log.
    said: Option<String>,
    folder: PathBuf,
    /// Wi-Fi with internet.
    connected: bool,
}
impl Controller {
    pub(crate) fn new(folder: PathBuf) -> Self {
        Self {
            folder,
            ..Self::default()
        }
    }
    pub(crate) fn quiesce(&mut self) -> bool {
        self.key = None;
        self.pending = false;
        self.active = None;
        self.worker.as_mut().is_none_or(Worker::quiesce)
    }
    fn tick(&mut self, model: &AppModel, view: &mut reborn_ui::lyrics::View) -> bool {
        if model.screen != Screen::Lyrics || model.screen_off {
            if self.key.is_some() {
                self.quiesce();
                view.publish(None, State::Missing);
            }
            return false;
        }
        let Some(track) = model
            .current()
            .filter(|t| reborn_core::lyrics::available(t, &model.sources))
        else {
            let changed = view.key.is_some();
            self.quiesce();
            view.publish(None, State::Missing);
            return changed;
        };
        let mut changed = view.expire_pick();
        if !self
            .key
            .as_ref()
            .is_some_and(|key| key.matches(track, &model.sources))
        {
            if let Some(worker) = &mut self.worker {
                worker.stop();
            }
            self.key = Some(Key::new(track, &model.sources));
            self.pending = false;
            self.active = None;
            view.publish(self.key.clone(), State::Loading);
            changed = true;
        }
        if self.connected && matches!(view.state, State::NoWifi) {
            view.publish(self.key.clone(), State::Loading);
            changed = true;
        }
        if !self.pending && matches!(view.state, State::Loading) {
            if self.worker.is_none() {
                match Worker::spawn(Online::new(self.folder.clone())) {
                    Ok(worker) => self.worker = Some(worker),
                    Err(error) => {
                        view.publish(self.key.clone(), State::Failed(error.to_string()));
                        return true;
                    }
                }
            }
            if let (Some(worker), Some(key)) = (&mut self.worker, &self.key) {
                self.pending = worker.request(
                    key.clone(),
                    track.clone(),
                    model.settings.music_directory.clone(),
                    match (model.settings.find_lyrics, self.connected) {
                        (false, _) => Ask::No,
                        (true, false) => Ask::NoWifi,
                        (true, true) => Ask::Yes,
                    },
                );
            }
        }
        if let Some((key, state)) = self.worker.as_mut().and_then(Worker::reply) {
            if self.key.as_ref() == Some(&key) && key.matches(track, &model.sources) {
                view.publish(Some(key), state);
                self.pending = false;
                changed = true;
            }
        }
        let active = view.active(model);
        changed |= active != self.active;
        self.active = active;
        changed
    }
}
/// Lyrics read along with the music keep the screen on, as a playing film does (Y2Linux #142);
/// paused, or with no lyrics to show, the screen times out as usual.
fn keeps_screen_on(model: &AppModel, view: &reborn_ui::lyrics::View) -> bool {
    model.screen == Screen::Lyrics
        && !model.screen_off
        && model.playback == PlaybackState::Playing
        && matches!(view.state, State::Ready(_))
}

impl Runtime {
    /// Lyrics → hold Select → Wrong Lyrics.
    pub(crate) fn wrong_lyrics(&mut self) {
        let key = self.lyrics.key.clone();
        let shown = |track: &&Track| {
            let sources = &self.model.sources;
            key.as_ref().is_some_and(|key| key.matches(track, sources))
        };
        let Some(track) = self.model.current().filter(shown) else {
            return;
        };
        Online::new(self.lyrics.folder.clone()).reject(track);
        self.ui.lyrics.publish(key, State::Unknown);
        self.ui.flash("Lyrics removed");
        self.dirty.mark_render();
    }
    pub(crate) fn lyrics_tick(&mut self) {
        self.lyrics.connected = self.online();
        if self.lyrics.tick(&self.model, &mut self.ui.lyrics) {
            // Once for each song: a state stays until the next one.
            let said = match &self.ui.lyrics.state {
                State::Failed(why) => Some(why.clone()),
                _ => None,
            };
            if said != self.lyrics.said {
                if let Some(why) = &said {
                    self.refused("lyrics", why);
                }
                self.lyrics.said = said;
            }
            self.dirty.mark_render();
        }
        if keeps_screen_on(&self.model, &self.ui.lyrics) {
            self.last_activity = Instant::now();
        }
    }
}

#[cfg(test)]
mod tests;
