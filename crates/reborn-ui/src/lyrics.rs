//! Lyrics, the reading side of Now Playing: the cover's colour, the line being sung in white, and
//! the wheel picks a line to play from. File reads, parsing and wrapping finish before publication.
use crate::{
    canvas::Canvas,
    components, motion,
    text::{self, Face},
    theme::{alpha, color, fade, HEIGHT, WIDTH},
    Item, Ui,
};
use reborn_core::{
    lyrics::{Key, Lyrics},
    Action, AppModel, Effect, Modal, PlaybackState, Screen,
};
use std::{
    cell::Cell,
    sync::Arc,
    time::{Duration, Instant},
};

const WRONG: &str = "wrong_lyrics";
const TOP: f32 = 40.;
const BOTTOM: f32 = 322.;
const VIEW: f32 = BOTTOM - TOP;
const LEFT: f32 = 24.;
const TEXT_W: f32 = 424.;
const PITCH: f32 = 31.;
/// Between two timed lines, two untimed ones, and two verses of untimed lyrics.
const GAP: f32 = 13.;
const PLAIN_GAP: f32 = 3.;
const VERSE: f32 = 14.;
/// How far down the page the line being sung stands: what comes next has the larger part.
const ANCHOR: f32 = 0.4;
/// Rows leave softly over this height at both edges.
const EDGE: f32 = 32.;
/// A line picked with the wheel is let go after this long without input.
const PICK_FOR: Duration = Duration::from_secs(5);

#[derive(Debug)]
struct Row {
    text: String,
    y: f32,
}
/// One line of the lyrics: its place on the page and its rows, none for a break.
#[derive(Debug)]
struct Entry {
    y: f32,
    height: f32,
    rows: Vec<Row>,
}

/// Fixed-metric layout built once on the reader thread, never during drawing.
#[derive(Debug)]
pub struct Prepared {
    pub document: Lyrics,
    /// Found online, so they can be another song's.
    pub online: bool,
    entries: Vec<Entry>,
    total: f32,
}
impl Prepared {
    pub fn new(document: Lyrics) -> Self {
        let (mut entries, mut y) = (Vec::with_capacity(document.lines.len()), 0.);
        for line in &document.lines {
            let start = y;
            let mut rows = vec![];
            if !is_break(&line.text) {
                for text in text::wrap(Face::S25, &line.text, TEXT_W, 4096) {
                    rows.push(Row { text, y });
                    y += PITCH;
                }
            } else if document.synced {
                y += PITCH;
            } else {
                // Untimed lyrics: an empty line is the gap between verses.
                y += VERSE;
            }
            entries.push(Entry {
                y: start,
                height: y - start,
                rows,
            });
            y += if document.synced { GAP } else { PLAIN_GAP };
        }
        Self {
            document,
            online: false,
            entries,
            total: y,
        }
    }
    /// Lyrics that came from online.
    pub fn found_online(document: Lyrics) -> Self {
        Self {
            online: true,
            ..Self::new(document)
        }
    }
    fn target(&self, line: Option<usize>) -> f32 {
        line.and_then(|i| self.entries.get(i))
            .map_or(0., |e| e.y + e.height / 2. - VIEW * ANCHOR)
            .clamp(0., self.maximum())
    }
    fn maximum(&self) -> f32 {
        (self.total - VIEW).max(0.)
    }
    /// How much of the break `line` has passed, 0 to 1; the last one runs to the song's end.
    fn passed(&self, line: usize, position_ms: u64, length_ms: u64) -> f32 {
        let start = self.document.lines[line].at_ms;
        let next = self.document.lines[line..].iter().find(|l| l.at_ms > start);
        let end = next.map_or(length_ms, |l| l.at_ms);
        components::progress(
            position_ms.saturating_sub(start),
            end.saturating_sub(start).max(1),
        )
    }
}

/// A line without words: a pause between them, which online lyrics often write as "♪".
fn is_break(text: &str) -> bool {
    text.chars()
        .all(|c| c.is_whitespace() || matches!(c, '♪' | '♫'))
}

#[derive(Clone, Debug, Default)]
pub enum State {
    Loading,
    #[default]
    Missing,
    /// Not known online either.
    Unknown,
    Instrumental,
    /// To be looked for online, without Wi-Fi.
    NoWifi,
    /// The service online did not answer.
    NoAnswer,
    Ready(Arc<Prepared>),
    Failed(String),
}
#[derive(Default)]
pub struct View {
    pub key: Option<Key>,
    pub state: State,
    /// The song whose menu is open: the next one can start behind it.
    menu: Option<Key>,
    /// Where the wheel scrolled untimed lyrics to.
    manual: Cell<Option<f32>>,
    /// The timed line picked with the wheel, and since when.
    picked: Cell<Option<(usize, Instant)>>,
    shown: Cell<f32>,
    generation: Cell<Option<u64>>,
    position: Cell<Option<u64>>,
    snap: Cell<bool>,
}
impl View {
    pub fn publish(&mut self, key: Option<Key>, state: State) {
        self.key = key;
        self.state = state;
        self.follow();
        self.generation.set(None);
        self.position.set(None);
    }
    fn follow(&self) {
        self.manual.set(None);
        self.picked.set(None);
        self.snap.set(true);
    }
    /// The page glides back from a picked line to the one being sung.
    fn let_go(&self) -> bool {
        self.picked.take().is_some()
    }
    /// A picked line nobody turned from or selected for a while is let go.
    pub fn expire_pick(&self) -> bool {
        let old = |(_, since): (usize, Instant)| since.elapsed() >= PICK_FOR;
        self.picked.get().is_some_and(old) && self.let_go()
    }
    fn prepared(&self, model: &AppModel) -> Option<&Prepared> {
        let track = model.current()?;
        if !reborn_core::lyrics::available(track, &model.sources)
            || !self.key.as_ref()?.matches(track, &model.sources)
        {
            return None;
        }
        match &self.state {
            State::Ready(prepared) => Some(prepared),
            _ => None,
        }
    }
    pub fn active(&self, model: &AppModel) -> Option<usize> {
        self.prepared(model)?.document.active(model.position_ms)
    }
    /// The wheel: line by line through timed lyrics, else the text scrolls.
    fn browse(&self, model: &AppModel, steps: i32) {
        let Some(prepared) = self.prepared(model) else {
            return;
        };
        if !prepared.document.synced {
            let offset = self.manual.get().unwrap_or(self.shown.get());
            let to = offset + steps as f32 * PITCH;
            self.manual.set(Some(to.clamp(0., prepared.maximum())));
            return;
        }
        let from = self.picked.get().map(|(line, _)| line);
        let from = from.or_else(|| self.active(model));
        // Before the first line, the first step picks it.
        let to = from.map_or(-1, |line| line as i64) + i64::from(steps);
        let last = prepared.entries.len().saturating_sub(1) as i64;
        self.picked
            .set(Some((to.clamp(0, last) as usize, Instant::now())));
    }
    /// The picked line's time, to play from there.
    fn chosen(&self, model: &AppModel) -> Option<u64> {
        let (line, _) = self.picked.get()?;
        Some(self.prepared(model)?.document.lines.get(line)?.at_ms)
    }
    /// The page offers to turn Find Lyrics Online on: only for a song that can be asked about.
    fn offers_online(&self, model: &AppModel) -> bool {
        matches!(self.state, State::Missing)
            && !model.settings.find_lyrics
            && self.of_current(model)
            && model.current().is_some_and(|track| {
                !track.artist.trim().is_empty() && reborn_core::listening::learns_from(track)
            })
    }
    /// What is shown belongs to the song playing.
    fn of_current(&self, model: &AppModel) -> bool {
        let track = model.current().zip(self.key.as_ref());
        track.is_some_and(|(track, key)| key.matches(track, &model.sources))
    }
}

impl Ui {
    /// The new menu entry uses ordinary context-menu selection and navigation.
    pub(crate) fn lyrics_menu(&mut self, model: &mut AppModel, key: &str) -> Option<Effect> {
        if key == WRONG {
            Self::close_modal(model);
            let same = self.lyrics.menu.take() == self.lyrics.key;
            return Some(if same {
                Effect::WrongLyrics
            } else {
                Effect::None
            });
        }
        if key != "lyrics" || model.screen != Screen::NowPlaying {
            return None;
        }
        self.open_lyrics(model);
        Some(Effect::None)
    }
    /// The lyrics of the song playing, from Now Playing's menu or a button.
    pub(crate) fn open_lyrics(&mut self, model: &mut AppModel) {
        let song = |t: &reborn_core::Track| !t.is_radio() && !t.is_video();
        if model.current().is_some_and(song) && model.book_part().is_none() {
            Self::go(model, Screen::Lyrics, "");
            self.lyrics.follow();
        } else {
            self.flash("Play a song to see its lyrics");
        }
    }
    /// Hold Select in Lyrics.
    pub(crate) fn open_lyrics_menu(&mut self, model: &mut AppModel) {
        if !self.lyrics_rows(model).is_empty() {
            self.lyrics.menu = self.lyrics.key.clone();
            Self::open_modal(model, Modal::ContextMenu);
            model.navigation.context_target = Some(0);
        }
    }
    /// Only lyrics found online can be the wrong ones.
    pub(crate) fn lyrics_rows(&self, model: &AppModel) -> Vec<Item> {
        match self.lyrics.prepared(model) {
            Some(prepared) if prepared.online => vec![Item::new("Wrong Lyrics", WRONG)],
            _ => vec![],
        }
    }
    /// The wheel, Select and Back on a picked line are Lyrics' own; playback buttons work as
    /// everywhere.
    pub(crate) fn lyrics_action(&mut self, model: &AppModel, action: Action) -> Option<Effect> {
        if model.screen != Screen::Lyrics
            || model.screen_off
            || model.navigation.modal.is_some()
            || self.keyboard.is_some()
            || self.alert.is_some()
            || self.update_run
            || model.platform.busy.is_some()
            || model.platform.shutting_down.is_some()
        {
            return None;
        }
        match action {
            Action::WheelClockwise(n) => self.lyrics.browse(model, i32::from(n.max(1))),
            Action::WheelCounterClockwise(n) => self.lyrics.browse(model, -i32::from(n.max(1))),
            Action::Select if self.lyrics.offers_online(model) => {
                // Loading asks the reader again, now with the setting on.
                self.lyrics.state = State::Loading;
                return Some(Effect::SetFindLyrics(true));
            }
            Action::Select => {
                let chosen = self.lyrics.chosen(model);
                self.lyrics.follow();
                return Some(chosen.map_or(Effect::None, Effect::SeekTo));
            }
            Action::Back if self.lyrics.let_go() => {}
            Action::SeekForward
            | Action::SeekBackward
            | Action::PreviousTrack
            | Action::NextTrack => {
                self.lyrics.follow();
                return None;
            }
            _ => return None,
        }
        Some(Effect::None)
    }
}

pub(crate) fn draw(c: &mut Canvas, ui: &Ui, model: &AppModel, interactive: bool) {
    let accent = ui.cover_accent();
    // Now Playing's wash in the cover's colour; a skin keeps its own plain ground.
    if ui.skin.is_none() {
        c.glow(150., 90., 300., 210., alpha(accent, 0x3C));
        c.glow(420., 60., 160., 120., alpha(accent, 0x1E));
        c.fade_from_bottom(0., 120., WIDTH, HEIGHT - 120., 0x06070ADC);
    }
    let title = model.current().map_or("Lyrics", crate::track_title);
    components::status_bar(c, ui, model, title, true);
    if let Some(prepared) = ui.lyrics.prepared(model) {
        draw_lines(c, ui, model, prepared);
        draw_time(c, ui, model, accent);
    } else {
        draw_empty(c, ui, model, interactive);
    }
}

/// Why there are no words, and what helps.
fn draw_empty(c: &mut Canvas, ui: &Ui, model: &AppModel, interactive: bool) {
    let view = &ui.lyrics;
    let same = view.of_current(model);
    let offer = view.offers_online(model);
    let (title, body) = match &view.state {
        State::Loading if same => ("Loading lyrics…", ""),
        State::Failed(reason) if same => ("Unable to read lyrics", reason.as_str()),
        State::Instrumental if same => ("Instrumental", "This song has no words."),
        State::NoWifi if same => (
            "No lyrics found",
            "Connect to Wi-Fi to look for them online.",
        ),
        State::NoAnswer if same => (
            "Couldn't look for lyrics",
            "Check your Wi-Fi or try again later.",
        ),
        _ if offer => (
            "No lyrics found",
            "Reborn can look on LRCLIB when you open Lyrics. It sends the song's artist, title, \
             album and length.",
        ),
        _ => (
            "No lyrics found",
            "Add lyrics to the song's tags or put an .lrc file next to the song.",
        ),
    };
    let mark = if same && matches!(view.state, State::Loading) {
        components::Mark::Busy(ui.spin_phase())
    } else {
        components::Mark::Empty
    };
    let y = components::empty_state(c, 128., mark, title, body);
    if offer {
        components::empty_button(c, y + 14., "Turn On Find Lyrics Online", interactive);
    }
}

/// The time line under the words: flat, so the page rests between two seconds. A picked line's
/// time takes the elapsed time's place, and a knob shows where Select would jump to.
fn draw_time(c: &mut Canvas, ui: &Ui, model: &AppModel, accent: u32) {
    let length = model.current().map_or(0, |t| t.duration_ms);
    let position = ui.shown_position(model);
    let right = match model.playback {
        PlaybackState::Paused => "Paused".into(),
        PlaybackState::Buffering if crate::views_playing::starting(model) => "Starting…".into(),
        PlaybackState::Stopped | PlaybackState::Error => "Stopped".into(),
        _ if length == 0 => String::new(),
        _ => format!("-{}", components::time(length.saturating_sub(position))),
    };
    let chosen = ui.lyrics.chosen(model);
    let left = components::time(chosen.unwrap_or(position));
    let ink = chosen.map_or(color::MUTED, |_| color::TEXT);
    let (cy, end) = (341., LEFT + 432.);
    c.text_mid(LEFT, cy, 90., &left, Face::R11, ink);
    c.text_mid_right(end, cy, &right, Face::R11, color::MUTED);
    let x = LEFT + text::width(Face::R11, &left).max(30.) + 12.;
    let w = end - text::width(Face::R11, &right).max(34.) - 12. - x;
    let part = components::progress(position, length);
    components::slider(c, x, cy, w, part, accent, false);
    if let Some(at) = chosen {
        let knob = x + w * components::progress(at, length);
        c.disc(knob, cy, 6., color::TEXT);
    }
}

fn draw_lines(c: &mut Canvas, ui: &Ui, model: &AppModel, prepared: &Prepared) {
    let view = &ui.lyrics;
    let lines = &prepared.document.lines;
    let active = prepared.document.active(model.position_ms);
    let changed = view.generation.replace(Some(model.generation)) != Some(model.generation);
    // Drawn at least once a second while it plays: more than that is a seek.
    let jumped = view
        .position
        .replace(Some(model.position_ms))
        .is_some_and(|old| old.abs_diff(model.position_ms) > 2500);
    if changed || jumped {
        view.follow();
    }
    let picked = view.picked.get().map(|(line, _)| line);
    let target = view
        .manual
        .get()
        .unwrap_or_else(|| prepared.target(picked.or(active)));
    if view.snap.replace(false) {
        ui.motion.reset("lyrics-scroll", target);
    }
    let offset = ui.ease("lyrics-scroll", None, target, motion::CALM, 0.3);
    view.shown.set(offset);
    // Nothing fades at an edge the text does not go past.
    let (above, below) = (offset > 0.5, offset < prepared.maximum() - 0.5);
    let edge = |y: f32| {
        let top = if above { (y - TOP) / EDGE } else { 1. };
        let bottom = if below { (BOTTOM - y) / EDGE } else { 1. };
        top.min(bottom).clamp(0., 1.)
    };
    let stamp = active.map(|i| lines[i].at_ms);
    let first = prepared
        .entries
        .partition_point(|e| e.y + e.height <= offset);
    for (i, entry) in prepared.entries.iter().enumerate().skip(first) {
        let y = TOP + entry.y - offset;
        if y >= BOTTOM {
            break;
        }
        let sung = stamp == Some(lines[i].at_ms);
        let tint = if picked == Some(i) {
            let start = c.draw.len();
            let (h, w) = (entry.height + 10., TEXT_W + 28.);
            c.rrect(LEFT - 14., y - 5., w, h, 12., components::FOCUS_FILL);
            c.mark_focus(start);
            color::TEXT
        } else if sung && picked.is_some() {
            // Still playing here while another line is picked.
            ui.cover_accent()
        } else if sung || !prepared.document.synced {
            color::TEXT
        } else if active.is_some_and(|a| i < a) {
            fade(color::TEXT, 0.4)
        } else {
            fade(color::TEXT, 0.6)
        };
        if entry.rows.is_empty() && prepared.document.synced {
            let length = model.current().map_or(0, |t| t.duration_ms);
            let passed = match sung {
                true => prepared.passed(i, ui.shown_position(model), length),
                false => 0.,
            };
            let mid = y + entry.height / 2.;
            for dot in 0..3 {
                // The first is lit at once, all three before the words return.
                let lit = sung && passed * 3. >= dot as f32;
                let ink = if lit { tint } else { fade(color::TEXT, 0.3) };
                let x = LEFT + 6. + dot as f32 * 19.;
                c.disc(x, mid, 5., fade(ink, edge(mid)));
            }
        }
        for row in &entry.rows {
            let mid = TOP + row.y - offset + PITCH / 2.;
            let seen = edge(mid);
            if seen > 0. && mid > TOP - PITCH && mid < BOTTOM {
                let baseline = mid + Face::S25.mid_offset();
                c.text(LEFT, baseline, &row.text, Face::S25, fade(tint, seen));
            }
        }
    }
    if !prepared.document.synced && prepared.total > VIEW {
        let (top, h) = (TOP + 4., VIEW - 8.);
        let thumb = (h * VIEW / prepared.total).max(18.);
        let at = top + (h - thumb) * offset / prepared.maximum();
        c.rrect(WIDTH - 14., top, 2., h, 1., color::TRACK);
        c.rrect(
            WIDTH - 14.,
            at.round(),
            2.,
            thumb.round(),
            1.,
            ui.cover_accent(),
        );
    }
}

#[cfg(test)]
#[path = "lyrics_tests.rs"]
mod tests;
