//! Settings > Buttons & Wheel > Fast Scrolling (Y2Reborn #256, #171): two slider cards, Letters
//! Start (how quick a spin must be before a long list steps by letter) and Letters Stay (how long
//! the letter stays after the last detent), and the switch Letters in Album Views. It is
//! `Screen::Customize` with the filter `FAST_SCROLLING`, so a session saved here reads in older
//! versions. Select on a card lets the wheel move it, live; Select or Back ends.
use crate::pages::{row, Page};
use crate::selects::{range_slider_input, RangeAction};
use crate::{RowKind, Ui};
use reborn_core::fast_scroll::{
    LETTERS_START_LEVELS, LETTERS_STAY_MAX_MS, LETTERS_STAY_MIN_MS, LETTERS_STAY_STEP_MS,
};
use reborn_core::{Action, AppModel, Effect, FastScroll, Screen};

/// The page's navigation filter, and the key of its row on Buttons & Wheel.
pub(crate) const FAST_SCROLLING: &str = "fast_scrolling";
pub(crate) const OPEN: &str = "customize:fast_scrolling";
pub(crate) const START: &str = "letters_start";
pub(crate) const STAY: &str = "letters_stay";
pub(crate) const ALBUM_VIEWS: &str = "letters_album_views";

/// The card the wheel moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Slider {
    Start,
    Stay,
}

/// The rows: the two cards, then the switch.
pub(crate) fn rows(m: &AppModel) -> Page {
    let f = m.settings.fast_scroll;
    Page::rows(vec![
        row("Letters Start", START, f.start_label()),
        row("Letters Stay", STAY, f.stay_label()),
        row("Letters in Album Views", ALBUM_VIEWS, "").with_kind(RowKind::Toggle(f.album_views)),
    ])
}

/// Where a card's knob stands, 0 to 1.
fn fraction(f: FastScroll, key: &str) -> f32 {
    match key {
        START => f32::from(f.level()) / f32::from(LETTERS_START_LEVELS - 1),
        _ => {
            f32::from(f.stay().as_millis() as u16 - LETTERS_STAY_MIN_MS)
                / f32::from(LETTERS_STAY_MAX_MS - LETTERS_STAY_MIN_MS)
        }
    }
}

/// Where the slider behind `key` stands, and whether the wheel moves it now.
pub(crate) fn level(ui: &Ui, m: &AppModel, key: &str) -> Option<(f32, bool)> {
    let slider = match key {
        START => Slider::Start,
        STAY => Slider::Stay,
        _ => return None,
    };
    let adjusting = ui.adjusting_fast == Some(slider);
    Some((fraction(m.settings.fast_scroll, key), adjusting))
}

/// The value on Buttons & Wheel's row.
pub(crate) fn summary(f: FastScroll) -> String {
    if f == FastScroll::default() {
        "Normal".into()
    } else {
        "Changed".into()
    }
}

/// Select on a row of the page: a card starts following the wheel, the switch flips.
pub(crate) fn select(ui: &mut Ui, m: &AppModel, key: &str) -> Option<Effect> {
    let f = m.settings.fast_scroll;
    match key {
        START => ui.adjusting_fast = Some(Slider::Start),
        STAY => ui.adjusting_fast = Some(Slider::Stay),
        ALBUM_VIEWS => {
            return Some(Effect::SetFastScroll(FastScroll {
                album_views: !f.album_views,
                ..f
            }))
        }
        _ => return None,
    }
    Some(Effect::None)
}

impl Ui {
    /// A card while it is adjusted: the wheel moves it a step (one level, or 0.1 s) and the
    /// setting follows at once; Select or Back ends. `None` leaves the action to the screen.
    pub(crate) fn fast_scroll_input(&mut self, m: &AppModel, action: Action) -> Option<Effect> {
        let slider = self.adjusting_fast?;
        if m.screen != Screen::Customize
            || m.navigation.filter != FAST_SCROLLING
            || m.navigation.modal.is_some()
        {
            self.adjusting_fast = None;
            return None;
        }
        let f = m.settings.fast_scroll;
        let (current, min, max, step) = match slider {
            Slider::Start => (
                u16::from(f.level()),
                0,
                u16::from(LETTERS_START_LEVELS - 1),
                1,
            ),
            Slider::Stay => (
                f.stay().as_millis() as u16,
                LETTERS_STAY_MIN_MS,
                LETTERS_STAY_MAX_MS,
                LETTERS_STAY_STEP_MS,
            ),
        };
        match range_slider_input(action, current, min, max, step) {
            RangeAction::Value(value) => Some(Effect::SetFastScroll(match slider {
                Slider::Start => f.with_level(value as u8),
                Slider::Stay => FastScroll {
                    letters_stay_ms: value,
                    ..f
                },
            })),
            RangeAction::Commit | RangeAction::Cancel => {
                self.adjusting_fast = None;
                Some(Effect::None)
            }
            RangeAction::Other => {
                self.adjusting_fast = None;
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page_model() -> AppModel {
        let mut m = AppModel {
            screen: Screen::Customize,
            ..Default::default()
        };
        m.navigation.filter = FAST_SCROLLING.into();
        m
    }

    #[test]
    fn a_card_follows_the_wheel_until_select() {
        let mut ui = Ui::default();
        let mut m = page_model();
        assert_eq!(select(&mut ui, &m, START), Some(Effect::None));
        let harder = ui.fast_scroll_input(&m, Action::WheelClockwise(1)).unwrap();
        let Effect::SetFastScroll(f) = harder else {
            panic!("{harder:?}")
        };
        assert_eq!((f.level(), f.start_label().as_str()), (7, "+1"));
        m.settings.fast_scroll = f;
        assert_eq!(ui.fast_scroll_input(&m, Action::Select), Some(Effect::None));
        assert_eq!(ui.adjusting_fast, None);
        assert_eq!(ui.fast_scroll_input(&m, Action::WheelClockwise(1)), None);

        // Letters Stay: 0.1 s a detent, kept inside 0.5 to 2.0 s.
        select(&mut ui, &m, STAY);
        let Some(Effect::SetFastScroll(f)) = ui.fast_scroll_input(&m, Action::WheelClockwise(1))
        else {
            panic!()
        };
        assert_eq!(f.stay_label(), "0.8 s");
        m.settings.fast_scroll.letters_stay_ms = LETTERS_STAY_MIN_MS;
        let Some(Effect::SetFastScroll(f)) =
            ui.fast_scroll_input(&m, Action::WheelCounterClockwise(1))
        else {
            panic!()
        };
        assert_eq!(f.letters_stay_ms, LETTERS_STAY_MIN_MS);
        // Leaving the page ends the adjustment.
        m.screen = Screen::Settings;
        assert_eq!(ui.fast_scroll_input(&m, Action::WheelClockwise(1)), None);
        assert_eq!(ui.adjusting_fast, None);
    }

    #[test]
    fn the_switch_flips_and_the_summary_says_when_changed() {
        let mut ui = Ui::default();
        let m = page_model();
        assert_eq!(summary(m.settings.fast_scroll), "Normal");
        let Some(Effect::SetFastScroll(f)) = select(&mut ui, &m, ALBUM_VIEWS) else {
            panic!()
        };
        assert!(!f.album_views);
        assert_eq!(summary(f), "Changed");
        assert_eq!(fraction(FastScroll::default(), START), 0.5);
        assert!((fraction(FastScroll::default(), STAY) - 0.1333).abs() < 0.01);
    }
}
