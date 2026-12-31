//! Settings in two halves: the rows on the left, and beside them what there is to know about the one
//! in focus. On the first page that is what stands inside a place and how it is set; on the pages
//! under it, how the setting stands and what it does. Skins show the same (`skin::halves`), from
//! the same `Details`.
use crate::{
    canvas::{Canvas, Icon, Moving},
    components, pages,
    pages::Page,
    place_details::{self, Mark},
    settings_help,
    text::{self, Face},
    theme::{alpha, color, fade, HEIGHT},
    views_store::skin_picture,
    Item, RowKind, Ui,
};
use reborn_core::{AppModel, Screen, Track};

const TOP: f32 = 38.;
const ROW: f32 = 45.;
/// Rows that stand whole; the next one runs off the screen's edge, as on Home.
const SHOWN: usize = 6;
/// Where the list ends and the panel stands.
const LIST_END: f32 = 254.;
const PANEL: [f32; 4] = [268., 42., 202., 308.];
const PANEL_ROW: f32 = 26.;

pub(crate) fn root(
    c: &mut Canvas,
    ui: &Ui,
    m: &AppModel,
    tracks: &[Track],
    page: &Page,
    interactive: bool,
) {
    let focus = list(c, ui, m, page, interactive, place);
    if let Some(row) = page.rows.get(focus) {
        panel(c, ui, &details(ui, m, tracks, page, row));
    }
}

/// The left half: `draw` puts each row at its place. Returns the row in focus.
fn list(
    c: &mut Canvas,
    ui: &Ui,
    m: &AppModel,
    page: &Page,
    interactive: bool,
    draw: impl Fn(&mut Canvas, &Item, f32, bool),
) -> usize {
    let count = page.rows.len();
    let focus = m.navigation.focus.min(count.saturating_sub(1));
    // One more than on Home's kind of window fits when it is the last one.
    let shown = if count == SHOWN + 1 { count } else { SHOWN };
    let first = ui.group_window(m, focus, shown, count);
    let start = c.draw.len();
    for (slot, row) in page.rows.iter().skip(first).take(shown + 1).enumerate() {
        let y = TOP + slot as f32 * ROW;
        draw(c, row, y, interactive && first + slot == focus);
    }
    c.mark_moving(Moving::List {
        start,
        end: c.draw.len(),
        top: TOP,
        bottom: HEIGHT,
        row_h: ROW,
        first,
    });
    // A list with a hundred countries says how far down it is.
    if count > 2 * SHOWN {
        let rail = [TOP + 4., HEIGHT - TOP - 16.];
        let accent = ui.accent();
        components::scroll_rail_at(c, LIST_END + 5., rail, first, (count, shown), accent);
        return focus;
    }
    // More below: the last row fades into the page instead of a scroll bar between the halves.
    let below = f32::from(u8::from(first + shown < count));
    let more = ui.ease("settings:more", None, below, crate::motion::CALM, 0.02);
    if more > 0. {
        let edge = TOP + shown as f32 * ROW;
        let veil = fade(alpha(color::BG, 0xF0), more);
        c.fade_from_bottom(0., edge, LIST_END, HEIGHT - edge, veil);
    }
    focus
}

/// The settings pages drawn in two halves: the ones with rows to choose from. Whole pages are left
/// to pictures and messages: a code to scan, a download's progress, Storage's bars, the buttons.
pub(crate) fn in_halves(m: &AppModel, page: &Page) -> bool {
    let choices = matches!(
        m.screen,
        Screen::Crossfade
            | Screen::ScreenTimeout
            | Screen::HeadphoneLevel
            | Screen::DacFilter
            | Screen::Balance
            | Screen::Equalizer
            | Screen::Wifi
            | Screen::Bluetooth
            | Screen::TimeZone
            | Screen::DateTime
            | Screen::HomeMenu
            | Screen::LastFm
            | Screen::ErrorReports
            | Screen::Update
    );
    // Off, or an update waiting: the message has the panel.
    let message = matches!(m.screen, Screen::Wifi | Screen::Bluetooth | Screen::Update);
    let own = match m.screen {
        Screen::Customize => crate::buttons_page::face(m).is_some(),
        Screen::SettingsLibrary => m.navigation.filter == crate::list_actions::UNREAD,
        _ => false,
    };
    (choices || settings_help::explained(m))
        && !own
        && (message || page.hero.is_none())
        && page.facts.is_empty()
        && !page.rows.is_empty()
}

/// A page of settings: its rows, and the one in focus explained beside them.
pub(crate) fn halves(
    c: &mut Canvas,
    ui: &Ui,
    m: &AppModel,
    tracks: &[Track],
    page: &Page,
    interactive: bool,
) {
    let focus = list(c, ui, m, page, interactive, |c, row, y, focused| {
        setting(c, ui, m, row, y, focused);
    });
    if let Some(row) = page.rows.get(focus) {
        panel(c, ui, &details(ui, m, tracks, page, row));
    }
}

/// A setting on the left: its name, under it how it is set, or its switch or check.
fn setting(c: &mut Canvas, ui: &Ui, m: &AppModel, row: &Item, y: f32, focused: bool) {
    let accent = ui.accent();
    const X: f32 = 24.;
    let mid = y + ROW / 2.;
    if focused && row.enabled {
        components::focus_row(c, 10., y + 1., LIST_END - 10., ROW - 2.);
    }
    let right = LIST_END - 12.;
    let mark = place_details::mark(ui, m, row);
    match mark {
        Some(Mark::Signal(bars)) => components::signal_bars(c, right, mid, bars),
        Some(Mark::Busy) => {
            c.spinner(
                right - 10.,
                mid,
                8.,
                accent,
                color::RING_TRACK,
                ui.spin_phase(),
            );
        }
        Some(Mark::Tick) => components::check(c, right - 10., mid, accent),
        None => {}
    }
    let end = match row.kind {
        _ if mark.is_some() => right - 32.,
        RowKind::Toggle(on) => {
            components::toggle(c, right, mid, on);
            right - 52.
        }
        RowKind::Check(true) => {
            components::check(c, right - 10., mid, accent);
            right - 26.
        }
        RowKind::Chevron => {
            components::chevron(c, right - 6., mid);
            right - 18.
        }
        _ => right,
    };
    let tint = if row.enabled { color::TEXT } else { color::DIM };
    let face = if focused { Face::S15 } else { Face::R15 };
    let room = end - X;
    if !row.secondary.is_empty() {
        c.text_mid(X, mid - 8., room, &row.label, face, tint);
        let ink = if place_details::connected(m, row) {
            accent
        } else {
            color::MUTED
        };
        c.text_mid(X, mid + 11., room, &row.secondary, Face::R11, ink);
    } else if text::width(face, &row.label) <= room {
        c.text_mid(X, mid, room, &row.label, face, tint);
    } else {
        let face = if focused { Face::S13 } else { Face::R13 };
        for (n, line) in text::wrap(face, &row.label, room, 2).iter().enumerate() {
            c.text_mid(X, mid - 9. + n as f32 * 18., room, line, face, tint);
        }
    }
}

/// What the panel says about the row in focus.
#[derive(Default)]
pub(crate) struct Details {
    pub title: String,
    /// How the setting stands, in large letters.
    pub value: String,
    /// Where its slider stands (0 to 1), and whether the wheel moves it now.
    pub level: Option<(f32, bool)>,
    /// The equalizer's gains (dB) at its five frequencies.
    pub curve: Option<[f32; 5]>,
    /// The skin whose picture is shown.
    pub picture: Option<String>,
    /// What stands inside, and how it is set.
    pub facts: Vec<(String, String)>,
    /// What it does: the first that fits is shown.
    pub words: Vec<String>,
    /// In small letters at the bottom.
    pub foot: String,
}

/// How a row is set, in a word.
fn standing(row: &Item) -> &str {
    match row.kind {
        RowKind::Toggle(true) => "On",
        RowKind::Toggle(false) => "Off",
        RowKind::Check(true) => "In use",
        _ => &row.secondary,
    }
}

fn facts_of(rows: &[Item]) -> Vec<(String, String)> {
    rows.iter()
        .map(|row| (row.label.clone(), standing(row).to_owned()))
        .collect()
}

pub(crate) fn details(ui: &Ui, m: &AppModel, tracks: &[Track], page: &Page, row: &Item) -> Details {
    let status = page.status.as_deref().unwrap_or_default();
    if m.screen == Screen::Settings {
        place_details(ui, m, tracks, row, status)
    } else {
        place_details::of(ui, m, page, row).unwrap_or_else(|| setting_details(ui, m, row, status))
    }
}

/// A place of the first page: what stands inside.
fn place_details(ui: &Ui, m: &AppModel, tracks: &[Track], place: &Item, hint: &str) -> Details {
    let mut out = Details {
        title: place.label.clone(),
        foot: hint.to_owned(),
        ..Default::default()
    };
    if place.key == "theme" {
        out.picture = Some(m.settings.theme.clone());
        let own = (ui.themes.len() + 2).to_string();
        out.facts = vec![
            ("In use".to_owned(), place.secondary.clone()),
            ("On this player".to_owned(), own),
        ];
        if !ui.store.skins.is_empty() {
            let more = ui.store.skins.len().to_string();
            out.facts.push(("In the store".to_owned(), more));
        }
        return out;
    }
    let inside = pages::place(ui, m, tracks, &place.key);
    out.facts = facts_of(&inside.rows);
    if let (true, Some(words)) = (out.facts.is_empty(), inside.hero) {
        out.facts.push((words.title, String::new()));
    }
    out
}

/// A setting: how it stands and what it does.
fn setting_details(ui: &Ui, m: &AppModel, row: &Item, status: &str) -> Details {
    let mut out = Details {
        title: row.label.clone(),
        ..Default::default()
    };
    let short = settings_help::hint(&row.key);
    let inside = pages::inside(ui, m, &row.key);
    if !inside.is_empty() {
        out.facts = facts_of(&inside);
        out.foot = short.unwrap_or_default().to_owned();
        return out;
    }
    // What a reset does stands under its name; it is no value.
    if !row.key.starts_with("confirm:") {
        out.value = standing(row).to_owned();
    }
    out.level = level(ui, m, &row.key);
    // How it came, while it is set otherwise.
    if settings_help::restore(m, &row.key).is_some() {
        if let Some(default) = settings_help::default_label(&row.key) {
            out.foot = format!("Default: {default}. Hold Select for options.");
        }
    }
    // The longer text where all of it fits; a page's own line comes before both, or stands under
    // them where it is about the page and not the row.
    let mut own = Some(status).filter(|s| !s.is_empty() && Some(*s) != short);
    let about_page = matches!(
        m.screen,
        Screen::Wifi
            | Screen::Bluetooth
            | Screen::DateTime
            | Screen::HomeMenu
            | Screen::ErrorReports
    );
    if about_page && short.is_some() {
        out.foot = own.take().unwrap_or_default().to_owned();
    }
    // A choice says what it means, or else what its setting does.
    let setting = match m.screen {
        Screen::Crossfade => "crossfade",
        Screen::HeadphoneLevel => "hp_level",
        Screen::DacFilter => "dac_filter",
        Screen::ScreenTimeout => "screen_timeout",
        Screen::Balance => "balance",
        _ => row.key.as_str(),
    };
    out.words = match own {
        Some(own) => vec![own.to_owned()],
        None => settings_help::longer(setting)
            .into_iter()
            .chain([short.unwrap_or(status)])
            .map(str::to_owned)
            .collect(),
    };
    out
}

/// The panel beside the rows.
fn panel(c: &mut Canvas, ui: &Ui, d: &Details) {
    let [x, y, w, h] = PANEL;
    components::card(c, x, y, w, h);
    let (left, width) = (x + 14., w - 28.);
    let mut at = y + 22.;
    for line in text::wrap(Face::S15, &d.title, width, 2) {
        c.text_mid(left, at, width, &line, Face::S15, color::TEXT);
        at += 20.;
    }
    if let Some(skin) = &d.picture {
        skin_picture(c, ui, skin, [left, at, width, width * 0.75]);
        at += width * 0.75 + 8.;
    }
    let adjusting = d.level.is_some_and(|(_, adjusting)| adjusting);
    let ink = if adjusting { ui.accent() } else { color::TEXT };
    if !d.value.is_empty() {
        at += 6.;
        for line in text::wrap(Face::S20, &d.value, width, 2) {
            c.text_mid(left, at + 2., width, &line, Face::S20, ink);
            at += 26.;
        }
    }
    if let Some((fraction, _)) = d.level {
        components::slider(c, left + 6., at + 8., width - 12., fraction, ink, true);
        at += 24.;
    }
    if let Some(gains) = &d.curve {
        curve(
            c,
            gains,
            [left, at + 6., width, 84.],
            [ui.accent(), color::RULE, color::TEXT],
        );
        at += 98.;
    }
    if d.words.is_empty() {
        let gap = if d.value.is_empty() { 0. } else { 6. };
        facts(c, &d.facts, &d.foot, at + gap);
        return;
    }
    at += 8.;
    let mut bottom = y + h - 12.;
    if !d.foot.is_empty() {
        let lines = text::wrap(Face::R11, &d.foot, width, 3);
        bottom -= lines.len() as f32 * 15.;
        small(c, &lines, Face::R11, (left, bottom + 7., 15.), color::DIM);
        bottom -= 10.;
    }
    let room = ((bottom - at) / 18.).max(1.) as usize;
    let fits = |words: &&String| text::wrap(Face::R13, words, width, room + 1).len() <= room;
    if let Some(words) = d.words.iter().find(fits).or(d.words.last()) {
        let lines = text::wrap(Face::R13, words, width, room);
        small(c, &lines, Face::R13, (left, at + 9., 18.), color::MUTED);
    }
}

/// Lines of text from the middle of the first one down.
fn small(c: &mut Canvas, lines: &[String], face: Face, (x, mid, step): (f32, f32, f32), tint: u32) {
    for (n, line) in lines.iter().enumerate() {
        c.text_mid(x, mid + n as f32 * step, PANEL[2] - 28., line, face, tint);
    }
}

/// The equalizer's curve in a box: a line over the five frequencies, in the colours of the line, the
/// grid and the points.
pub(crate) fn curve(c: &mut Canvas, gains: &[f32; 5], [x, y, w, h]: [f32; 4], tints: [u32; 3]) {
    let [line, grid, point] = tints;
    let at = |i: usize| {
        let across = x + 4. + i as f32 * (w - 8.) / 4.;
        (across, y + h / 2. - gains[i] / 12. * (h / 2. - 5.))
    };
    for i in 0..5 {
        c.rect(at(i).0.round(), y, 1., h, grid);
    }
    c.rect(x, (y + h / 2.).round(), w, 1., grid);
    for i in 0..4 {
        let ((x0, y0), (x1, y1)) = (at(i), at(i + 1));
        // Short steps along the axes: the canvas has no slanted lines.
        let steps = (x1 - x0).ceil().max(1.) as usize;
        for s in 0..steps {
            let part = s as f32 / steps as f32;
            let (px, py) = (x0 + (x1 - x0) * part, y0 + (y1 - y0) * part);
            let rise = ((y1 - y0) / steps as f32).abs();
            c.rect(
                px.round(),
                (py - 1. - rise / 2.).round(),
                2.,
                2.5 + rise,
                line,
            );
        }
    }
    for i in 0..5 {
        c.disc(at(i).0, at(i).1, 3.5, point);
    }
}

/// Where the slider of a setting with one stands (0 to 1), and whether the wheel moves it now.
fn level(ui: &Ui, m: &AppModel, key: &str) -> Option<(f32, bool)> {
    if key == "brightness" {
        let level = f32::from(m.settings.brightness) / 100.;
        return Some((level, ui.adjusting_brightness));
    }
    if let Some(balance) = key.strip_prefix("balance_set:") {
        let most = f32::from(reborn_core::MAX_BALANCE);
        let at = balance.parse::<i8>().ok()?;
        return Some(((f32::from(at) + most) / (2. * most), false));
    }
    crate::fast_scrolling::level(ui, m, key)
}

/// A place's colour and icon.
pub(crate) fn place_icon(key: &str) -> (u32, Icon) {
    match key {
        "bluetooth" => (0x3E82FFFF, Icon::Bluetooth),
        "wifi" => (0x3CBE78FF, Icon::Wifi),
        "audio" => (0xFF6E5AFF, Icon::Speaker),
        "theme" => (0xB45AF0FF, Icon::Palette),
        "customize:browsing" => (0x5A78F0FF, Icon::Vinyl),
        "library" => (0xFF7A59FF, Icon::Drive),
        "display" => (0xFFBE3CFF, Icon::Sun),
        "customize" => (0x2EB8C8FF, Icon::Sliders),
        _ => (0x828CA0FF, Icon::Info),
    }
}

fn place(c: &mut Canvas, row: &Item, y: f32, focused: bool) {
    let mid = y + ROW / 2.;
    if focused {
        components::focus_row(c, 10., y + 1., LIST_END - 10., ROW - 2.);
    }
    let (tint, icon) = place_icon(&row.key);
    c.rrect(22., mid - 14., 28., 28., 8., tint);
    c.icon(icon, 36., mid, 17., color::TEXT);
    let face = if focused { Face::S17 } else { Face::R17 };
    c.text_mid(64., mid, LIST_END - 68., &row.label, face, color::TEXT);
}

/// The panel from `at` down: rows and how they are set, and at the bottom what the place is for.
fn facts(c: &mut Canvas, rows: &[(String, String)], hint: &str, mut at: f32) {
    let [x, y, w, h] = PANEL;
    let (left, width) = (x + 14., w - 28.);
    let lines = text::wrap(Face::R11, hint, width, 6);
    let hint_top = y + h - 10. - lines.len() as f32 * 15.;
    let room = ((hint_top - 6. - at) / PANEL_ROW).max(0.) as usize;
    for row in rows.iter().take(room) {
        fact(c, row, left, at + PANEL_ROW / 2., width);
        at += PANEL_ROW;
    }
    small(c, &lines, Face::R11, (left, hint_top + 7., 15.), color::DIM);
}

/// A row of the place and how it is set.
fn fact(c: &mut Canvas, (name, value): &(String, String), x: f32, mid: f32, width: f32) {
    let label = text::width(Face::R13, name).min(width);
    c.text_mid(x, mid, width, name, Face::R13, color::MUTED);
    // Whole or not at all: the page itself has the room for a long one.
    let room = width - label - 8.;
    let faces = [Face::S13, Face::R11];
    if let Some(face) = faces.into_iter().find(|f| text::width(*f, value) <= room) {
        c.text_mid_right(x + width, mid, value, face, color::TEXT);
    }
}
