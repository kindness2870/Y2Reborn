//! Now Playing's seek screen ("Scrub Track", a command the Buttons pages offer; Reborn Default
//! binds it nowhere). The wheel picks a time while the song plays on; Select seeks there, Back
//! leaves without seeking. A skin may draw it with its `scrub` layout.
//!
//! From Monty Anderson's y2k fork of Reborn (MIT).
use crate::{
    canvas::Canvas, components, text::Face, theme::color, Action, AppModel, Effect, Screen, Ui,
};
use reborn_core::{QueueEntryId, Track};

#[derive(Clone, Copy)]
pub(crate) struct Scrub {
    entry: QueueEntryId,
    generation: u64,
    start: u64,
    target: u64,
}

impl Ui {
    /// Now Playing with nothing over it: the only place the seek screen shows.
    fn scrub_screen(&self, m: &AppModel) -> bool {
        m.screen == Screen::NowPlaying
            && !m.screen_off
            && m.navigation.modal.is_none()
            && self.alert.is_none()
            && self.pairing.is_none()
            && self.keyboard.is_none()
            && !self.update_run
            && !matches!(
                m.platform.busy,
                Some(crate::PlatformTask::UpdateApply | crate::PlatformTask::UpdateRollback)
            )
            && m.platform.shutting_down.is_none()
    }

    /// Opens the seek screen at the playing position. A station or a song of unknown length has
    /// nothing to seek in: its options open instead.
    pub(crate) fn start_scrub(&mut self, m: &mut AppModel, tracks: &[Track]) {
        if !self.scrub_screen(m) {
            return;
        }
        let Some((track, entry)) = m.current().zip(m.current_entry_id()) else {
            return;
        };
        if track.is_radio() || track.duration_ms == 0 {
            self.open_context(m, tracks);
            return;
        }
        let start = m.position_ms.min(track.duration_ms - 1);
        self.volume_until = None;
        self.scrub = Some(Scrub {
            entry,
            generation: m.generation,
            start,
            target: start,
        });
    }

    /// The seek screen shows: still the same song, still on a bare Now Playing.
    pub(crate) fn scrubbing(&self, m: &AppModel) -> bool {
        self.scrub.is_some_and(|s| {
            m.current_entry_id() == Some(s.entry)
                && m.generation == s.generation
                && self.scrub_screen(m)
        })
    }

    /// The wheel moves the picked time, Select seeks to it, Back cancels; anything else closes
    /// the seek screen and goes on as usual. `None`: not scrubbing, or the action is not ours.
    pub(crate) fn scrub_action(&mut self, m: &AppModel, action: Action) -> Option<Effect> {
        let active = self.scrubbing(m);
        let mut s = self.scrub.take()?;
        if !active {
            return None;
        }
        let duration = m.current()?.duration_ms;
        let (forward, speed) = match action {
            Action::WheelClockwise(n) => (true, n),
            Action::WheelCounterClockwise(n) => (false, n),
            Action::Select if s.target != s.start => return Some(Effect::SeekTo(s.target)),
            Action::Select | Action::Back => return Some(Effect::None),
            _ => return None,
        };
        // One second for a precise nudge; a fast spin crosses a long song in larger steps.
        let step = match speed {
            0 | 1 => 1000,
            2 => 3000,
            _ => (duration / 60).clamp(5000, 60_000),
        };
        s.target = if forward {
            s.target
                .saturating_add(step)
                .min(duration.saturating_sub(1))
        } else {
            s.target.saturating_sub(step)
        };
        self.scrub = Some(s);
        Some(Effect::None)
    }

    /// The picked time while the seek screen shows.
    pub(crate) fn scrub_target(&self, m: &AppModel) -> Option<u64> {
        self.scrub.filter(|_| self.scrubbing(m)).map(|s| s.target)
    }

    /// Reborn's own seek screen, for Reborn and for skins without a `scrub` layout.
    pub(crate) fn draw_scrub(&self, c: &mut Canvas, m: &AppModel) {
        let (Some(target), Some(track)) = (self.scrub_target(m), m.current()) else {
            return;
        };
        c.rect(0., 244., 480., 116., color::BG);
        c.rect(0., 244., 480., 1., color::RULE);
        c.text(20., 274., "Track Position", Face::S20, color::TEXT);
        let at = format!(
            "{} / {}",
            components::time(target),
            components::time(track.duration_ms)
        );
        c.text_right(460., 274., &at, Face::S20, color::TEXT);
        let fraction = components::progress(target, track.duration_ms);
        components::slider(c, 24., 300., 432., fraction, color::ACCENT, true);
        c.text_center(
            240.,
            339.,
            "Turn to seek  ·  Select to confirm  ·  Back to cancel",
            Face::R15,
            color::MUTED,
        );
    }
}
