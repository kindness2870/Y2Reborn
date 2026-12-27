//! Fork: on Now Playing the wheel scrubs through the song live, with nothing shown over it: every
//! detent moves the song (the position bar follows, the sound resumes once the wheel rests, as a
//! held Previous/Next does). One detent alone does nothing: the next the same way within
//! `ARM_GAP` starts scrubbing, so a brush of the wheel never moves the song. Scrubbing goes on
//! while detents keep coming within `LIVE_GAP`. A real spin jumps a twentieth of the song a detent,
//! paced and held as a fast list moves by letter.
use crate::{AppModel, Effect, Ui};
use std::time::{Duration, Instant};

/// Detents the same way, one soon after the other, that start scrubbing.
pub(crate) const ARM_DETENTS: u8 = 2;
/// Detents further apart than this start counting again.
pub(crate) const ARM_GAP: Duration = Duration::from_millis(400);
/// Scrubbing goes on while the next detent comes within this long, either way.
pub(crate) const LIVE_GAP: Duration = Duration::from_millis(1500);
/// The wheel's suggested steps of a real spin (as `LETTER_SCROLL_STEPS`): fast scrubbing.
const FAST_STEPS: i32 = 3;
/// Fast scrubbing moves at most one jump per this long the same way (as `LETTER_PACE`).
const FAST_PACE: Duration = Duration::from_millis(150);

/// Scrubbing in progress.
#[derive(Clone, Copy)]
pub(crate) struct LiveScrub {
    /// The last detent.
    turned: Instant,
    /// Fast scrubbing lasts until this moment.
    fast_until: Option<Instant>,
    /// The last fast jump and its direction (forward).
    fast_at: Option<(Instant, bool)>,
}

impl Ui {
    /// The song playing can be scrubbed: it has a length and is no station or film.
    pub(crate) fn scrubbable(m: &AppModel) -> bool {
        m.current()
            .is_some_and(|t| !t.is_radio() && !t.is_video() && t.duration_ms > 0)
    }

    /// A detent of the wheel on Now Playing, `suggested` steps (its speed) either way.
    pub(crate) fn wheel_scrub(&mut self, m: &AppModel, suggested: i32) -> Effect {
        let now = Instant::now();
        let forward = suggested > 0;
        let live = self
            .live_scrub
            .filter(|s| now.duration_since(s.turned) < LIVE_GAP);
        let Some(mut s) = live.or_else(|| self.arm_scrub(now, forward)) else {
            self.live_scrub = None;
            return Effect::None;
        };
        s.turned = now;
        let Some(duration) = m.current().map(|t| t.duration_ms) else {
            return Effect::None;
        };
        let fast = suggested.abs() >= FAST_STEPS || s.fast_until.is_some_and(|t| now < t);
        let step = if fast {
            s.fast_until = Some(now + m.settings.fast_scroll.stay());
            let too_soon = s
                .fast_at
                .is_some_and(|(at, way)| way == forward && now.duration_since(at) < FAST_PACE);
            if too_soon {
                self.live_scrub = Some(s);
                return Effect::None;
            }
            s.fast_at = Some((now, forward));
            (duration / 20).max(10_000)
        } else if suggested.abs() >= 2 {
            5_000
        } else {
            2_000
        };
        self.live_scrub = Some(s);
        self.scrub_steps = self.scrub_steps.wrapping_add(1);
        let at = m.position_ms.min(duration.saturating_sub(1));
        Effect::SeekTo(if forward {
            at.saturating_add(step).min(duration.saturating_sub(1))
        } else {
            at.saturating_sub(step)
        })
    }

    /// Counts a detent towards starting to scrub; the scrub once `ARM_DETENTS` came in a row.
    fn arm_scrub(&mut self, now: Instant, forward: bool) -> Option<LiveScrub> {
        let count = match self.scrub_arm {
            Some((at, way, count)) if way == forward && now.duration_since(at) < ARM_GAP => {
                count.saturating_add(1)
            }
            _ => 1,
        };
        if count < ARM_DETENTS {
            self.scrub_arm = Some((now, forward, count));
            return None;
        }
        self.scrub_arm = None;
        Some(LiveScrub {
            turned: now,
            fast_until: None,
            fast_at: None,
        })
    }

    /// Scrub steps taken so far: the main loop ticks the wheel haptic when it moved.
    pub fn scrub_steps(&self) -> u64 {
        self.scrub_steps
    }

    /// Test hook: the last detent (and the last fast jump) came `ago`.
    #[cfg(test)]
    pub(crate) fn scrub_rested(&mut self, ago: Duration) {
        if let Some(s) = &mut self.live_scrub {
            s.turned = Instant::now() - ago;
            s.fast_at = s.fast_at.map(|(_, way)| (Instant::now() - ago, way));
        }
    }
}
