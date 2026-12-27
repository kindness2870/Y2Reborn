//! Now Playing's seek screen ("Scrub Track", a command the Buttons pages offer; Reborn Default
//! binds it nowhere). The wheel picks a time while the song plays on; Select seeks there, Back
//! leaves without seeking. A skin may draw it with its `scrub` layout.
//!
//! Fork: on Now Playing the wheel itself scrubs. A deliberate turn (`ARM_DETENTS` in a row, each
//! within `ARM_GAP`) opens the seek screen, so a brush of the wheel does nothing; the song goes to
//! the picked time once the wheel rests `SETTLE`, and the screen closes `CLOSE` after the last
//! turn. A real spin moves by a twentieth of the song, as fast lists move by letter.
//!
//! From Monty Anderson's y2k fork of Reborn (MIT).
use crate::{
    canvas::Canvas, components, text::Face, theme::color, Action, AppModel, Effect, Screen, Ui,
};
use reborn_core::{QueueEntryId, Track};
use std::time::{Duration, Instant};

/// Fork: detents the same way, one soon after the other, that open the seek screen from the
/// wheel. One or two (a brush in a pocket or a hand) do nothing.
pub(crate) const ARM_DETENTS: u8 = 3;
/// Fork: detents further apart than this start counting again.
pub(crate) const ARM_GAP: Duration = Duration::from_millis(400);
/// Fork: the song goes to the picked time once the wheel has rested this long.
pub(crate) const SETTLE: Duration = Duration::from_millis(700);
/// Fork: the seek screen closes this long after the wheel's last detent.
pub(crate) const CLOSE: Duration = Duration::from_millis(3000);
/// Fork: the wheel's suggested steps of a real spin (as `LETTER_SCROLL_STEPS`): fast scrubbing.
const FAST_STEPS: i32 = 3;
/// Fork: fast scrubbing moves at most one jump per this long the same way (as `LETTER_PACE`).
const FAST_PACE: Duration = Duration::from_millis(150);

#[derive(Clone, Copy)]
pub(crate) struct Scrub {
    entry: QueueEntryId,
    start: u64,
    target: u64,
    /// The time the song was last sent to (`start` until then).
    sent: u64,
    /// The seek screen opened from the wheel: it seeks when the wheel rests and closes by itself.
    from_wheel: bool,
    /// The wheel's last detent.
    turned: Instant,
    /// Fast scrubbing lasts until this moment.
    fast_until: Option<Instant>,
    /// The last fast jump and its direction (forward).
    fast_at: Option<(Instant, bool)>,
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
        if !self.open_scrub(m, false) {
            self.open_context(m, tracks);
        }
    }

    /// The song playing can be scrubbed: it has a length and is no station or film.
    pub(crate) fn scrubbable(m: &AppModel) -> bool {
        m.current()
            .is_some_and(|t| !t.is_radio() && !t.is_video() && t.duration_ms > 0)
    }

    /// Opens the seek screen; false if the song has nothing to seek in.
    fn open_scrub(&mut self, m: &AppModel, from_wheel: bool) -> bool {
        let Some((track, entry)) = m.current().zip(m.current_entry_id()) else {
            return false;
        };
        if track.is_radio() || track.duration_ms == 0 {
            return false;
        }
        let start = m.position_ms.min(track.duration_ms - 1);
        self.volume_until = None;
        self.scrub_arm = None;
        self.scrub = Some(Scrub {
            entry,
            start,
            target: start,
            sent: start,
            from_wheel,
            turned: Instant::now(),
            fast_until: None,
            fast_at: None,
        });
        true
    }

    /// Fork: a detent of the wheel on a bare Now Playing that is not scrubbing yet. Counts it, and
    /// the `ARM_DETENTS`th in a row opens the seek screen and moves it.
    pub(crate) fn wheel_scrub(&mut self, m: &AppModel, suggested: i32) -> Effect {
        let now = Instant::now();
        let forward = suggested > 0;
        let count = match self.scrub_arm {
            Some((at, way, count)) if way == forward && now.duration_since(at) < ARM_GAP => {
                count.saturating_add(1)
            }
            _ => 1,
        };
        self.scrub_arm = Some((now, forward, count));
        if count < ARM_DETENTS || !self.scrub_screen(m) || !self.open_scrub(m, true) {
            return Effect::None;
        }
        self.scrub_action(m, Self::wheel_action(suggested))
            .unwrap_or(Effect::None)
    }

    fn wheel_action(suggested: i32) -> Action {
        let steps = suggested.unsigned_abs().clamp(1, u8::MAX.into()) as u8;
        if suggested > 0 {
            Action::WheelClockwise(steps)
        } else {
            Action::WheelCounterClockwise(steps)
        }
    }

    /// The seek screen shows: still the same song, still on a bare Now Playing.
    pub(crate) fn scrubbing(&self, m: &AppModel) -> bool {
        // Fork: no generation check: the song reopens at the picked time while the screen shows.
        self.scrub
            .is_some_and(|s| m.current_entry_id() == Some(s.entry) && self.scrub_screen(m))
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
            Action::Select if s.target != s.sent => return Some(Effect::SeekTo(s.target)),
            // Fork: Back after the song went to the picked time goes back to where it was.
            Action::Back if s.sent != s.start => return Some(Effect::SeekTo(s.start)),
            Action::Select | Action::Back => return Some(Effect::None),
            _ => return None,
        };
        let now = Instant::now();
        s.turned = now;
        let fast = i32::from(speed) >= FAST_STEPS || s.fast_until.is_some_and(|t| now < t);
        let step = if fast {
            // Fork: fast scrubbing, a twentieth of the song a jump, paced like letters.
            let stay = m.settings.fast_scroll.stay();
            s.fast_until = Some(now + stay);
            let too_soon = s
                .fast_at
                .is_some_and(|(at, way)| way == forward && now.duration_since(at) < FAST_PACE);
            if too_soon {
                self.scrub = Some(s);
                return Some(Effect::None);
            }
            s.fast_at = Some((now, forward));
            (duration / 20).max(10_000)
        } else {
            // A precise nudge moves seconds; a quick turn a little more.
            match speed {
                0 | 1 if s.from_wheel => 2000,
                0 | 1 => 1000,
                2 if s.from_wheel => 5000,
                2 => 3000,
                _ => (duration / 60).clamp(5000, 60_000),
            }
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

    /// Fork: the seek screen's timers, from the main loop. The song goes to the picked time once
    /// the wheel rests; the screen closes a little later. `Some` when the screen changed.
    pub fn scrub_due(&mut self, m: &AppModel) -> Option<Effect> {
        if !self.scrubbing(m) {
            return None;
        }
        let s = self.scrub.as_mut()?;
        if !s.from_wheel {
            return None;
        }
        let rested = s.turned.elapsed();
        if s.target != s.sent && rested >= SETTLE {
            s.sent = s.target;
            return Some(Effect::SeekTo(s.target));
        }
        if rested >= CLOSE {
            self.scrub = None;
            return Some(Effect::None);
        }
        None
    }

    /// Test hook: the wheel's last detent came `ago`, and the last fast jump with it.
    #[cfg(test)]
    pub(crate) fn scrub_rested(&mut self, ago: Duration) {
        if let Some(s) = &mut self.scrub {
            s.turned = Instant::now() - ago;
            s.fast_at = s.fast_at.map(|(_, way)| (Instant::now() - ago, way));
        }
    }

    /// Fork: the seek screen waits on a timer (the main loop keeps calling `scrub_due`).
    pub(crate) fn scrub_waiting(&self) -> bool {
        self.scrub.is_some_and(|s| s.from_wheel)
    }

    /// Fork: fast scrubbing shows.
    fn scrub_fast(&self, m: &AppModel) -> bool {
        self.scrub
            .filter(|_| self.scrubbing(m))
            .and_then(|s| s.fast_until)
            .is_some_and(|t| Instant::now() < t)
    }

    /// The picked time while the seek screen shows.
    pub(crate) fn scrub_target(&self, m: &AppModel) -> Option<u64> {
        self.scrub.filter(|_| self.scrubbing(m)).map(|s| s.target)
    }

    /// Fork: the picked time, for the main loop's wheel haptic (a tick when it moved).
    pub fn scrub_mark(&self, m: &AppModel) -> Option<u64> {
        self.scrub_target(m)
    }

    /// Reborn's own seek screen, for Reborn and for skins without a `scrub` layout.
    pub(crate) fn draw_scrub(&self, c: &mut Canvas, m: &AppModel) {
        let (Some(target), Some(track)) = (self.scrub_target(m), m.current()) else {
            return;
        };
        let from_wheel = self.scrub.is_some_and(|s| s.from_wheel);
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
        let hint = if from_wheel {
            "Turn to scrub  ·  Spin to jump  ·  Back to undo"
        } else {
            "Turn to seek  ·  Select to confirm  ·  Back to cancel"
        };
        c.text_center(240., 339., hint, Face::R15, color::MUTED);
        if self.scrub_fast(m) {
            // Fork: the large time while scrubbing fast, as the large letter of a fast list.
            let accent = self.accent();
            let text = components::time(target);
            c.rrect(170., 150., 140., 64., 18., 0x0E1014F5);
            c.rrect_outline(
                170.,
                150.,
                140.,
                64.,
                18.,
                1.,
                crate::theme::alpha(accent, 170),
            );
            c.text_center(
                240.,
                182. + Face::S36.mid_offset(),
                &text,
                Face::S36,
                accent,
            );
        }
    }
}
