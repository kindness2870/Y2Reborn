//! Home and the music library: lists with covers, the album grid, album and
//! artist pages, folders and the queue.
use crate::{
    canvas::{Canvas, Icon, Moving},
    components::{self, cover, cover_rounded, cover_shadow},
    screens::{is_current, row_track, screen_title, visible_rows_for},
    text::{self, Face},
    theme::{alpha, color, HEIGHT, WIDTH},
    Ui,
};
use reborn_core::{AppModel, MediaSource, Screen, Track};
use reborn_graphics::{Quad, Tex};

fn art_quad(c: &mut Canvas, x: f32, y: f32, size: f32, has_art: bool, track: Option<&Track>) {
    if has_art {
        c.draw.push(Quad {
            tex: Tex::Art,
            ..Quad::rect(x, y, size, size, color::TEXT)
        });
    } else {
        components::placeholder_of(c, x, y, size, size * 0.085, 0, track);
    }
}

// ----------------------------------------------------------------------- home

pub fn home(
    c: &mut Canvas,
    ui: &Ui,
    m: &AppModel,
    tracks: &[Track],
    has_art: bool,
    interactive: bool,
) {
    // The cover card is the one place outside Now Playing that wears the
    // cover's colour.
    let cover = ui.cover_accent();
    let current = m.current();
    if let Some(t) = current {
        c.glow(360., 172., 150., 160., alpha(cover, 0x46));
        art_quad(c, 266., 58., 180., has_art, Some(t));
        // As wide as the line below: a long title ran into the menu.
        c.text_center(
            356.,
            270. + Face::S15.mid_offset(),
            &text::fit(Face::S15, crate::track_title(t), 200.),
            Face::S15,
            color::TEXT,
        );
        let sub = format!(
            "{}  ·  {} / {}",
            crate::track_by(t),
            components::time(m.position_ms),
            components::time(t.duration_ms)
        );
        let shown = text::fit(Face::R11, &sub, 200.);
        c.text_center(
            356.,
            290. + Face::R11.mid_offset(),
            &shown,
            Face::R11,
            color::MUTED,
        );
        // The playing wave, smaller, as on Now Playing (8.38).
        let playing = matches!(m.playback, reborn_core::PlaybackState::Playing);
        let amp = ui.ease("home:wave", None, if playing { 2.4 } else { 0. }, 6., 0.02);
        if playing && amp > 0. {
            ui.mark_live();
        }
        let phase = if ui.ui_motion {
            crate::motion::phase(0.9)
        } else {
            0.
        };
        components::wave_progress(
            c,
            272.,
            313.,
            168.,
            components::progress(ui.shown_position(m), t.duration_ms),
            cover,
            phase,
            amp,
            false,
            ui.wave_levels(),
        );
    } else {
        recently_added(c, ui, tracks);
    }
    components::home_bar(c, ui, m);
    home_menu(c, ui, m, tracks, interactive);
}

/// Home's rows: a fixed pitch, so choosing a row moves none of the others, and
/// a window of `HOME_ROWS` that scrolls once more places are on Home (up to
/// eleven with every Music list pinned) as every list on the player does.
pub(crate) const HOME_ROWS: usize = 6;
const HOME_ROW: f32 = 44.;
const HOME_TOP: f32 = 50.;
/// The menu column, left of the cover card.
const HOME_MENU_W: f32 = 262.;
/// How fast a label grows into (and out of) the chosen look: about 190 ms, the
/// pace of scrolling (tried against 125 ms on the player, calm looked better).
const EXPAND_RATE: f32 = crate::motion::CALM;

fn home_menu(c: &mut Canvas, ui: &Ui, m: &AppModel, tracks: &[Track], interactive: bool) {
    let rows = ui.rows(m, tracks);
    let count = rows.len();
    let focus = m.navigation.focus.min(count.saturating_sub(1));
    let first = components::list_window(m, focus, HOME_ROWS);
    // The next row stands half hidden under the window (see `more` below) so a
    // longer list shows that it goes on; with UI motion one more above slides
    // in as the list scrolls.
    let from = first.saturating_sub(usize::from(ui.ui_motion));
    let to = (first + HOME_ROWS + 1).min(count);
    let rows_start = c.draw.len();
    for (i, row) in rows.iter().enumerate().skip(from).take(to - from) {
        let y = HOME_TOP + (i as f32 - first as f32) * HOME_ROW;
        let selected = i == focus;
        if selected {
            home_marker(c, ui, y, interactive);
        }
        // The chosen label grows in place: both looks share one centre and fade
        // into each other, the faces being exact-size bitmaps.
        let grown = ui.ease(
            &format!("home:row:{}", row.key),
            None,
            f32::from(u8::from(selected)),
            EXPAND_RATE,
            0.01,
        );
        let cy = y + HOME_ROW / 2.;
        if grown < 1. {
            let (face, tint) = (Face::L23, crate::theme::fade(color::DIM, 1. - grown));
            c.text(42., cy + face.mid_offset(), &row.label, face, tint);
        }
        if grown > 0. {
            let (face, tint) = (Face::S28, crate::theme::fade(color::TEXT, grown));
            c.text(42., cy + face.mid_offset(), &row.label, face, tint);
        }
    }
    c.mark_moving(Moving::List {
        start: rows_start,
        end: c.draw.len(),
        top: HOME_TOP,
        bottom: HEIGHT,
        row_h: HOME_ROW,
        first,
    });
    // More places below: the row peeking under the window fades into the page,
    // as a list runs off the screen's edge, instead of a scroll bar.
    let more = ui.ease(
        "home:more",
        None,
        f32::from(u8::from(first + HOME_ROWS < count)),
        crate::motion::CALM,
        0.02,
    );
    if more > 0. {
        let edge = HOME_TOP + HOME_ROWS as f32 * HOME_ROW;
        let veil = crate::theme::fade(alpha(color::BG, 0xF0), more);
        c.fade_from_bottom(0., edge, HOME_MENU_W, HEIGHT - edge, veil);
    }
}

/// The accent marker beside the chosen row, as tall as the row leaves room for;
/// it glides to the chosen place (Beta 7.2). It is centred on the capitals, not
/// on the row: the label's capitals run from 9 px above the row's middle to 10
/// below it, so the middle of the row put the marker 1 px too high (measured on
/// the rendered label).
fn home_marker(c: &mut Canvas, ui: &Ui, row_y: f32, interactive: bool) {
    let (y, h) = (row_y + 6., HOME_ROW - 10.);
    let at = c.draw.len();
    c.rrect(26., y, 4., h, 2., ui.accent());
    if interactive {
        c.mark_focus(at);
    }
    let end = c.draw.len();
    c.mark_moving(Moving::Focus {
        start: at,
        end,
        y,
        layer: 0,
    });
}

// ---------------------------------------------------------------------- music

const MUSIC_H: f32 = 56.;

/// Music: the library's lists as menu entries, each with what it holds.
/// The Music lists that fit at once; more (Playlists and Search off Home) scroll in as every list
/// does (Y2Reborn #74: they stayed below the screen).
pub(crate) const MUSIC_ROWS: usize = 5;

pub fn music(c: &mut Canvas, ui: &Ui, m: &AppModel, tracks: &[Track], interactive: bool) {
    components::status_bar(c, ui, m, &screen_title(m), true);
    if crate::for_you::on(m) {
        let page = crate::pages::page(ui, m, tracks);
        // Words in place of a list, or above what can still be done.
        if page.hero.is_some() {
            let focus = m.navigation.focus.min(page.rows.len().saturating_sub(1));
            return crate::views_settings::group_page(c, ui, m, &page, focus, interactive, 38.);
        }
    }
    let rows = ui.rows(m, tracks);
    let focus = m.navigation.focus.min(rows.len().saturating_sub(1));
    let first = components::list_window(m, focus, MUSIC_ROWS);
    let rows_at = c.draw.len();
    for (i, row) in rows.iter().enumerate().skip(first).take(MUSIC_ROWS) {
        let (tint, icon) = match row.key.as_str() {
            "artists" | "album_artists" => (0x6EA0FFFF, Icon::Person),
            "albums" => (0xFF7A59FF, Icon::Vinyl),
            "tracks" => (0x38C9B4FF, Icon::Headphones),
            "genres" => (0xA07BFFFF, Icon::Note),
            "list:recent:added" => (0xFFC14DFF, Icon::Plus),
            "list:recent:played" => (0xFF6FAEFF, Icon::Refresh),
            "list:most:played" => (0xFF5C7AFF, Icon::Trend),
            key if key == crate::for_you::PAGE || crate::for_you::on(m) => {
                crate::for_you::mark(key)
            }
            key if crate::Ui::is_shelf(m.screen) => shelf_mark(key, m.screen == Screen::Videos),
            _ => (0x5CCB7AFF, Icon::Folder),
        };
        let y = 42. + (i - first) as f32 * MUSIC_H;
        components::menu_entry(c, row, y, MUSIC_H, tint, icon, interactive && i == focus);
    }
    c.mark_moving(Moving::List {
        start: rows_at,
        end: c.draw.len(),
        top: 42.,
        bottom: 42. + MUSIC_ROWS as f32 * MUSIC_H,
        row_h: MUSIC_H,
        first,
    });
    let height = MUSIC_ROWS as f32 * MUSIC_H - 8.;
    components::scroll_rail(c, 46., height, first, rows.len(), MUSIC_ROWS, ui.accent());
}

/// The colour and sign of a start page's row, as Music's rows of the same meaning.
fn shelf_mark(key: &str, videos: bool) -> (u32, Icon) {
    if key.starts_with(crate::shelves::CONTINUE) {
        return (0xFF7A59FF, Icon::Play);
    }
    match key.rsplit(':').next().unwrap_or(key) {
        "all" if videos => (0x38C9B4FF, Icon::Eye),
        "all" => (0x38C9B4FF, Icon::Book),
        "authors" => (0x6EA0FFFF, Icon::Person),
        "series" => (0xA07BFFFF, Icon::Vinyl),
        "recent" => (0xFFC14DFF, Icon::Plus),
        _ => (0x5CCB7AFF, Icon::Folder),
    }
}

fn recently_added(c: &mut Canvas, ui: &Ui, tracks: &[Track]) {
    let mut seen = std::collections::HashSet::new();
    let recent: Vec<(usize, &Track)> = tracks
        .iter()
        .enumerate()
        .rev()
        .filter(|(_, t)| t.is_music() && t.artwork && seen.insert(components::art_key(t)))
        .take(4)
        .collect();
    if recent.is_empty() {
        return;
    }
    components::section_label(c, 272., 72., "Recently added");
    for (slot, item) in recent.iter().enumerate() {
        let x = 272. + (slot % 2) as f32 * 92.;
        let y = 94. + (slot / 2) as f32 * 92.;
        cover_rounded(c, ui, Some(*item), x, y, 84., 10.);
    }
}

// --------------------------------------------------------------------- browse

pub fn browse(
    c: &mut Canvas,
    ui: &Ui,
    m: &AppModel,
    tracks: &[Track],
    has_art: bool,
    interactive: bool,
) {
    let count = ui.row_count(m, tracks);
    if count == 0 {
        components::status_bar(c, ui, m, &screen_title(m), true);
        return empty(c, ui, m, interactive);
    }
    if crate::shelves::is_start(m) {
        return music(c, ui, m, tracks, interactive);
    }
    match m.screen {
        Screen::Albums | Screen::Audiobooks if crate::cover_flow(m) => {
            crate::views_coverflow::albums(c, ui, m, tracks, interactive)
        }
        Screen::Albums => albums_grid(c, ui, m, tracks, interactive),
        Screen::Album => album_page(c, ui, m, tracks, has_art, interactive),
        Screen::Artist => artist_page(c, ui, m, tracks, interactive),
        Screen::Folders if m.navigation.filter.is_empty() => {
            folder_roots(c, ui, m, tracks, interactive)
        }
        Screen::Folders => folder_list(c, ui, m, tracks, interactive),
        Screen::Queue => song_list(c, ui, m, tracks, interactive),
        _ => song_list(c, ui, m, tracks, interactive),
    }
}

/// Songs, artists and queue entries: a cover, two lines and a duration.
fn song_list(c: &mut Canvas, ui: &Ui, m: &AppModel, tracks: &[Track], interactive: bool) {
    let accent = ui.accent();
    let count = ui.row_count(m, tracks);
    let focus = m.navigation.focus.min(count.saturating_sub(1));
    let visible = visible_rows_for(m.screen);
    let scroll = components::list_window(m, focus, visible);
    components::status_bar(c, ui, m, &ui.list_title(m), true);
    let artists = m.screen == Screen::Artists;
    let queue = m.screen == Screen::Queue;
    // With UI motion one row more on each side slides in as the list scrolls.
    let (from, shown) = components::scroll_rows(ui, scroll, visible, count);
    let rows_start = c.draw.len();
    for (i, row) in ui.visible_rows(m, tracks, from, shown).iter().enumerate() {
        let index = from + i;
        let y = 38. + (index as f32 - scroll as f32) * 53.;
        let selected = interactive && index == focus;
        let queue_track = if queue { m.queue.get(index) } else { None };
        let song = row_track(row, tracks).map(|(_, t)| t).or(queue_track);
        let playing = if queue {
            index == m.queue_position
        } else {
            song.is_some_and(|t| is_current(m, t))
        };
        if selected {
            components::focus_row(c, 10., y + 1., WIDTH - 24., 50.);
        }
        let art_track = row.art.and_then(|i| tracks.get(i).map(|t| (i, t)));
        let queue_art = queue_track.and_then(|q| {
            tracks
                .iter()
                .position(|t| t.id == q.id && t.source_id == q.source_id)
                .map(|i| (i, &tracks[i]))
        });
        if let Some(choice) = crate::play_options::header_choice(&row.key) {
            // Play All and Shuffle All: their sign where a cover would be.
            let icon = if choice == crate::play_options::Choice::Play {
                Icon::Play
            } else {
                Icon::Shuffle
            };
            c.icon(icon, 39., y + 26., 24., accent);
        } else if row.key.starts_with(crate::shelves::PAGE)
            && art_track.is_none_or(|(_, t)| ui.cover_missing(components::art_key(t)))
        {
            // A folder, or a show without a cover.
            c.icon(Icon::Folder, 39., y + 26., 24., 0x6EA0FFFF);
        } else if artists {
            // Artists are round.
            cover(c, ui, art_track, 20., y + 7., 38.);
            components::round_cover(c, 20., y + 7., 38., selected);
        } else {
            cover(c, ui, art_track.or(queue_art), 20., y + 7., 38.);
        }
        let title_face = if selected { Face::S15 } else { Face::R15 };
        let title_color = if playing { accent } else { color::TEXT };
        let mark = ui.selection_mark(m, &row.key);
        let tail_w = if mark.is_some() {
            34.
        } else {
            song.map_or(0., |t| {
                text::width(Face::R11, &components::time(t.duration_ms)) + 16.
            })
        };
        c.text_mid(
            70.,
            // A row without a second line stands in the middle.
            y + if row.secondary.is_empty() { 26. } else { 18. },
            340. - tail_w,
            &row.label,
            title_face,
            title_color,
        );
        let sub = if playing && queue {
            format!("Playing  ·  {}", row.secondary)
        } else {
            row.secondary.clone()
        };
        let sub_color = if playing { accent } else { color::MUTED };
        c.text_mid(70., y + 36., 340. - tail_w, &sub, Face::R11, sub_color);
        if let Some(done) = row.progress {
            place_line(c, 70., y + 46., 340. - tail_w, done, accent);
        }
        if let Some(on) = mark {
            components::select_mark(c, WIDTH - 50., y + 26., on, accent);
        } else if let Some(t) = song {
            c.text_mid_right(
                WIDTH - 40.,
                y + 26.,
                &components::time(t.duration_ms),
                Face::R11,
                if selected { color::TEXT } else { color::DIM },
            );
        }
    }
    c.mark_moving(Moving::List {
        start: rows_start,
        end: c.draw.len(),
        top: 38.,
        bottom: 38. + visible as f32 * 53.,
        row_h: 53.,
        first: scroll,
    });
    if count > visible {
        components::scroll_rail(c, 44., 286., scroll, count, visible, accent);
    }
    if matches!(m.screen, Screen::Tracks | Screen::Artists) || crate::shelves::lettered(m) {
        letter_bubble(c, ui, m, tracks, focus);
    }
}

/// How far a book, an episode or a film was heard or seen, under its row.
fn place_line(c: &mut Canvas, x: f32, y: f32, w: f32, per_mille: u16, accent: u32) {
    c.rrect(x, y, w, 2., 1., alpha(color::TEXT, 0x28));
    let done = w * f32::from(per_mille.min(1000)) / 1000.;
    c.rrect(x, y, done.max(2.), 2., 1., accent);
}

/// The large letter shown while a long list is scrolling fast; while it
/// shows, the wheel steps by letter (#30).
pub(crate) fn letter_bubble(c: &mut Canvas, ui: &Ui, m: &AppModel, tracks: &[Track], focus: usize) {
    if ui
        .fast_scroll_until
        .is_none_or(|t| t <= std::time::Instant::now())
    {
        return;
    }
    // The letter the list is ordered by (Albums by artist: the artist's,
    // #56); a list in another order shows its row's first letter.
    let letter = match ui.row_letter(m, tracks, focus) {
        Some(letter) => letter,
        None => match ui.row_at(m, tracks, focus) {
            Some(row) => crate::initial(&row.label, m.screen),
            None => return,
        },
    }
    .to_string();
    let accent = ui.accent();
    c.rrect(206., 150., 68., 64., 18., 0x0E1014F5);
    c.rrect_outline(206., 150., 68., 64., 18., 1., alpha(accent, 170));
    c.text_center(
        240.,
        182. + Face::S36.mid_offset(),
        &letter,
        Face::S36,
        accent,
    );
}

// ---------------------------------------------------------------- album grid

fn albums_grid(c: &mut Canvas, ui: &Ui, m: &AppModel, tracks: &[Track], interactive: bool) {
    components::status_bar(c, ui, m, &ui.list_title(m), true);
    let count = ui.row_count(m, tracks);
    let focus = m.navigation.focus.min(count.saturating_sub(1));
    let focus_row = focus / 4;
    let first_row = (m.navigation.scroll / 4)
        .min(focus_row)
        .max((focus_row + 1).saturating_sub(2));
    let (size, gap) = (96., 14.);
    let x0 = ((WIDTH - (4. * size + 3. * gap)) / 2.).floor();
    let rows = ui.visible_rows(m, tracks, first_row * 4, 8);
    for (i, row) in rows.iter().enumerate() {
        let index = first_row * 4 + i;
        let (col, line) = ((i % 4) as f32, (i / 4) as f32);
        let x = x0 + col * (size + gap);
        let y = 46. + line * (size + gap + 8.);
        let art = row.art.and_then(|a| tracks.get(a).map(|t| (a, t)));
        if interactive && index == focus {
            cover_shadow(c, x - 7., y - 7., size + 14.);
            let at = c.draw.len();
            cover_rounded(c, ui, art, x - 7., y - 7., size + 14., 10.);
            c.rrect_outline(x - 8., y - 8., size + 16., size + 16., 11., 2., color::TEXT);
            c.mark_focus(at);
        } else {
            cover_rounded(c, ui, art, x, y, size, 8.);
            c.rrect(x, y, size, size, 8., 0x00000046);
        }
        if let Some(on) = ui.selection_mark(m, &row.key) {
            components::select_mark(c, x + size - 14., y + 14., on, ui.accent());
        }
    }
    if let Some(row) = ui.row_at(m, tracks, focus) {
        c.text_center(
            240.,
            292. + Face::S20.mid_offset(),
            &text::fit(Face::S20, &row.label, 420.),
            Face::S20,
            color::TEXT,
        );
        c.text_center(
            240.,
            316. + Face::R13.mid_offset(),
            &text::fit(Face::R13, &row.secondary, 420.),
            Face::R13,
            color::MUTED,
        );
        // Only an album has a year and length line, as in Cover Flow: a
        // genre's All Songs and Shuffle All counted the whole library there.
        if row.key.starts_with("album:") {
            let detail = ui.album_detail(m, tracks, &row.key);
            c.text_center(
                240.,
                338. + Face::R11.mid_offset(),
                &detail,
                Face::R11,
                color::DIM,
            );
        }
    }
    letter_bubble(c, ui, m, tracks, focus);
}

/// "9 songs · 38 min" for the album with filter `key`; an album shorter than
/// a minute shows its length as "0:42" rather than "0 min".
pub(crate) fn album_detail(m: &AppModel, tracks: &[Track], key: &str) -> String {
    let _ = m;
    let total = tracks.iter().filter(|t| crate::track_matches(t, key)).fold(
        crate::AlbumTotal::default(),
        |a, t| crate::AlbumTotal {
            songs: a.songs + 1,
            ms: a.ms + t.duration_ms,
            year: crate::earliest_year(a.year, t.year),
        },
    );
    album_line(total)
}

/// "2019 · 12 songs · 48 min" (a short album in seconds; no year when unknown, Y2Reborn #66).
pub(crate) fn album_line(total: crate::AlbumTotal) -> String {
    let length = if total.ms < 60_000 {
        components::time(total.ms)
    } else {
        format!("{} min", total.ms / 60_000)
    };
    let songs = match total.songs {
        1 => format!("1 song · {length}"),
        n => format!("{n} songs · {length}"),
    };
    match total.year {
        0 => songs,
        year => format!("{year} · {songs}"),
    }
}

// ------------------------------------------------------------ album / artist

pub(crate) fn pill_row(c: &mut Canvas, x: f32, y: f32, labels: &[(&str, bool)], interactive: bool) {
    // Three with long names stand closer inside, so that the last one ends on the screen.
    let gaps = 12. * labels.len().saturating_sub(1) as f32;
    let words: f32 = labels.iter().map(|(l, _)| text::width(Face::S13, l)).sum();
    let room = (WIDTH - 16. - x - gaps - words) / labels.len().max(1) as f32;
    let pad = room.clamp(16., 44.);
    let mut x = x;
    for (label, focused) in labels {
        let w = text::width(Face::S13, label) + pad;
        components::button(c, x, y, w, 34., label, Face::S13, interactive && *focused);
        x += w + 12.;
    }
}

fn album_page(
    c: &mut Canvas,
    ui: &Ui,
    m: &AppModel,
    tracks: &[Track],
    has_art: bool,
    interactive: bool,
) {
    let accent = ui.accent();
    let title = if ui.selecting(m).is_some() {
        ui.list_title(m)
    } else {
        "Album".into()
    };
    components::status_bar(c, ui, m, &title, true);
    let count = ui.row_count(m, tracks);
    let focus = m.navigation.focus.min(count.saturating_sub(1));
    // The header stays; only the songs under it scroll (8.37).
    let lead = ui.header_lead(m, tracks);
    let first = components::header_list_first(focus, lead, count, m.navigation.scroll);
    // Opening from Cover Flow: the centre cover flies into the header box.
    let opening = ui
        .transition_progress()
        .filter(|(kind, _)| *kind == crate::flow::TransitionKind::Open)
        .map(|(_, t)| t);
    let range = components::header_list_rows(ui, first, lead, count);
    let rows_at = c.draw.len();
    for (n, row) in ui
        .visible_rows(m, tracks, range.start, range.len())
        .iter()
        .enumerate()
    {
        let index = range.start + n;
        let y = components::header_list_y(index, lead, first);
        let song = row_track(row, tracks).map(|(_, t)| t);
        let selected = interactive && index == focus;
        if selected {
            components::focus_row(c, 10., y + 1., WIDTH - 20., 50.);
        }
        // Songs carry their number; "Show All 12 Songs" (#50) none.
        if let Some(t) = song {
            let number = if t.track > 0 {
                t.track as usize
            } else {
                index + 1 - lead
            };
            c.text_mid_center(
                34.,
                y + 26.,
                &number.to_string(),
                Face::R11,
                if selected { color::TEXT } else { color::DIM },
            );
        }
        let playing = song.is_some_and(|t| is_current(m, t));
        let face = if selected { Face::S15 } else { Face::R15 };
        let tint = if playing { accent } else { color::TEXT };
        let tail = song.map_or(0., |t| {
            text::width(Face::R11, &components::time(t.duration_ms)) + 20.
        });
        c.text_mid(58., y + 26., 360. - tail, &row.label, face, tint);
        if let Some(on) = ui.selection_mark(m, &row.key) {
            components::select_mark(c, WIDTH - 40., y + 26., on, accent);
        } else if let Some(t) = song {
            c.text_mid_right(
                WIDTH - 28.,
                y + 26.,
                &components::time(t.duration_ms),
                Face::R11,
                if selected { color::TEXT } else { color::DIM },
            );
        }
    }
    components::header_list_motion(c, rows_at, first, count.saturating_sub(lead), accent);
    let rows_end = c.draw.len();
    // The header over the list: a song gliding up passes under it.
    c.rect(0., 38., WIDTH, components::PAGE_LIST_TOP - 38., color::BG);
    let cover_at = c.draw.len();
    let head = ui.collection_track(m, tracks);
    let key = head.map(|t| {
        (
            tracks.iter().position(|x| std::ptr::eq(x, t)).unwrap_or(0),
            t,
        )
    });
    let matches_current = head
        .zip(m.current())
        .is_some_and(|(t, cur)| t.album == cur.album && t.album_artist == cur.album_artist);
    if has_art && matches_current {
        art_quad(c, 24., 44., 104., true, None);
    } else {
        cover_rounded(c, ui, key, 24., 44., 104., 9.);
    }
    let rest_at = c.draw.len();
    if let Some(t) = head {
        c.text_mid(
            144.,
            72.,
            316.,
            &t.album_or_unknown(),
            Face::S25,
            color::TEXT,
        );
        let artist = if t.album_artist.is_empty() {
            &t.artist
        } else {
            &t.album_artist
        };
        c.text_mid(
            144.,
            98.,
            310.,
            &crate::names_or_unknown(artist),
            Face::R15,
            color::TEXT,
        );
        let detail = ui.page_detail(m, tracks);
        c.text_mid(144., 119., 310., &detail, Face::R11, color::MUTED);
    }
    if lead > 0 {
        pill_row(
            c,
            144.,
            134.,
            &[("Play All", focus == 0), ("Shuffle All", focus == 1)],
            interactive,
        );
    }
    if let Some(t) = opening {
        fly_in(c, rows_at..rows_end, cover_at, rest_at, t);
    }
}

/// The album page's first frames after Cover Flow: every quad of the header
/// cover is carried from the centre of Cover Flow into its box, and the rest
/// of the page rises and fades in.
fn fly_in(c: &mut Canvas, rows: std::ops::Range<usize>, cover_at: usize, rest_at: usize, t: f32) {
    let (bx, by, bs) = crate::views_coverflow::PAGE_COVER;
    let from = crate::flow::cover_corners(0.);
    let at = |u: f32, v: f32| -> [f32; 2] {
        // The point (u, v) of the box, moved along the flight.
        let top = [
            from[0][0] + (from[1][0] - from[0][0]) * u,
            from[0][1] + (from[1][1] - from[0][1]) * u,
        ];
        let bottom = [
            from[3][0] + (from[2][0] - from[3][0]) * u,
            from[3][1] + (from[2][1] - from[3][1]) * u,
        ];
        let start = [
            top[0] + (bottom[0] - top[0]) * v,
            top[1] + (bottom[1] - top[1]) * v,
        ];
        let end = [bx + u * bs, by + v * bs];
        [
            start[0] + (end[0] - start[0]) * t,
            start[1] + (end[1] - start[1]) * t,
        ]
    };
    for q in &mut c.draw[cover_at..rest_at] {
        let (u0, v0) = ((q.x - bx) / bs, (q.y - by) / bs);
        let (u1, v1) = ((q.x + q.w - bx) / bs, (q.y + q.h - by) / bs);
        q.warp = Some(reborn_graphics::Warp {
            corners: [at(u0, v0), at(u1, v0), at(u1, v1), at(u0, v1)],
            colors: [q.color; 4],
        });
    }
    let rise = (1. - t) * 48.;
    let rest = c.draw.len();
    for i in rows.chain(rest_at..rest) {
        let q = &mut c.draw[i];
        q.y += rise;
        let a = ((q.color & 0xff) as f32 * t).round() as u32;
        q.color = q.color & !0xff | a;
    }
}

fn artist_page(c: &mut Canvas, ui: &Ui, m: &AppModel, tracks: &[Track], interactive: bool) {
    components::status_bar(c, ui, m, "Artist", true);
    let count = ui.row_count(m, tracks);
    let focus = m.navigation.focus.min(count.saturating_sub(1));
    let head = tracks
        .iter()
        .enumerate()
        .find(|(_, t)| crate::track_matches(t, &m.navigation.filter));
    let key = head;
    let head = head.map(|(_, t)| t);
    cover(c, ui, key, 24., 52., 64.);
    c.round_off(24., 52., 64., 32., color::BG);
    let all = ui.rows(m, tracks);
    let lead = ui.header_lead(m, tracks);
    if let Some(t) = head {
        c.text_mid(
            108.,
            70.,
            350.,
            // The artist the page is for, not its first song's whole tag.
            crate::display_or_unknown(
                crate::artist_of_filter(&m.navigation.filter).unwrap_or(&t.artist),
            ),
            Face::S25,
            color::TEXT,
        );
        let albums = all.len().saturating_sub(lead);
        let sub = format!(
            "{} · {}",
            components::count(albums, "album", "albums"),
            ui.page_detail(m, tracks)
                .split(" · ")
                .next()
                .unwrap_or_default()
        );
        c.text_mid(108., 96., 350., &sub, Face::R13, color::MUTED);
    }
    if lead > 0 {
        pill_row(
            c,
            108.,
            112.,
            &[("Play All", focus == 0), ("Shuffle All", focus == 1)],
            interactive,
        );
    }
    components::section_label(c, 28., 172., "Albums");
    // Three covers at a time, the focused one lifted.
    let albums = all.len().saturating_sub(lead);
    if albums == 0 {
        return;
    }
    let album_focus = focus.saturating_sub(lead);
    let first = album_focus.saturating_sub(2);
    for slot in 0..3usize.min(albums - first) {
        let index = first + slot;
        let Some(row) = all.get(lead + index) else {
            continue;
        };
        let selected = interactive && focus >= lead && index == album_focus;
        let x = 24. + slot as f32 * 150.;
        let art = row.art.and_then(|a| tracks.get(a).map(|t| (a, t)));
        if selected {
            let at = c.draw.len();
            cover_shadow(c, x - 4., 184., 128.);
            cover_rounded(c, ui, art, x - 4., 184., 128., 11.);
            c.rrect_outline(x - 5., 183., 130., 130., 12., 2., color::TEXT);
            c.mark_focus(at);
        } else {
            cover_rounded(c, ui, art, x, 190., 116., 10.);
            c.rrect(x, 190., 116., 116., 10., 0x00000046);
        }
        c.text_center(
            x + 60.,
            328. + Face::S13.mid_offset(),
            &text::fit(Face::S13, &row.label, 130.),
            Face::S13,
            color::TEXT,
        );
        c.text_center(
            x + 60.,
            346. + Face::R11.mid_offset(),
            &text::fit(Face::R11, &row.secondary, 130.),
            Face::R11,
            color::DIM,
        );
    }
    // Ask for the covers around the three shown too, nearest first and forward before back, so
    // they are in place by the time the wheel gets there (Cover Flow shows five either side).
    let shown = first..first + 3.min(albums - first);
    let mut ahead: Vec<usize> = (album_focus.saturating_sub(COVERS_AHEAD)
        ..(album_focus + COVERS_AHEAD + 1).min(albums))
        .filter(|index| !shown.contains(index))
        .collect();
    ahead.sort_by_key(|index| (index.abs_diff(album_focus), *index < album_focus));
    for index in ahead {
        let art = all.get(lead + index).and_then(|row| row.art);
        if let Some((at, track)) = art.and_then(|a| tracks.get(a).map(|t| (a, t))) {
            let key = components::art_key(track);
            if !ui.thumb_resident(key) {
                ui.want_thumb(key, at);
            }
        }
    }
}

/// Albums either side of the focus on an artist's page whose covers are loaded before they show.
const COVERS_AHEAD: usize = 5;

// ------------------------------------------------------------------- folders

fn folder_roots(c: &mut Canvas, ui: &Ui, m: &AppModel, tracks: &[Track], interactive: bool) {
    components::status_bar(c, ui, m, "Folders", true);
    let focus = m.navigation.focus;
    for (i, row) in ui.visible_rows(m, tracks, 0, 4).iter().enumerate() {
        let y = 44. + i as f32 * 72.;
        let source = m
            .sources
            .iter()
            .find(|s| row.key.ends_with(&*s.root.to_string_lossy()));
        let internal = source.is_none_or(|s| matches!(s.kind, MediaSource::Internal));
        if interactive && i == focus {
            components::focus_row(c, 10., y, WIDTH - 20., 64.);
        } else {
            components::card(c, 10., y, WIDTH - 20., 64.);
        }
        let tint = if internal { 0x6EA0FFFF } else { 0x3CC878FF };
        c.icon(
            if internal { Icon::Folder } else { Icon::Sd },
            38.,
            y + 24.,
            26.,
            tint,
        );
        c.text_mid(66., y + 24., 300., &row.label, Face::S17, color::TEXT);
        // What a listener finds there (UI v4), counted when Folders opened.
        c.text_mid(66., y + 44., 300., &row.secondary, Face::R11, color::MUTED);
        components::chevron(c, WIDTH - 24., y + 32.);
    }
}

fn folder_list(c: &mut Canvas, ui: &Ui, m: &AppModel, tracks: &[Track], interactive: bool) {
    let accent = ui.accent();
    components::status_bar(c, ui, m, &screen_title(m), true);
    let count = ui.row_count(m, tracks);
    let focus = m.navigation.focus.min(count.saturating_sub(1));
    let visible = visible_rows_for(Screen::Folders);
    let scroll = components::list_window(m, focus, visible);
    let (from, shown) = components::scroll_rows(ui, scroll, visible, count);
    let rows_start = c.draw.len();
    for (i, row) in ui.visible_rows(m, tracks, from, shown).iter().enumerate() {
        let index = from + i;
        let y = 40. + (index as f32 - scroll as f32) * 54.;
        let song = row_track(row, tracks).map(|(_, t)| t);
        if interactive && index == focus {
            components::focus_row(c, 10., y, WIDTH - 24., 50.);
        }
        match song {
            Some(t) => {
                c.icon(Icon::Note, 36., y + 25., 22., color::MUTED);
                let playing = is_current(m, t);
                c.text_mid(
                    64.,
                    y + 25.,
                    310.,
                    &row.label,
                    Face::R15,
                    if playing { accent } else { color::TEXT },
                );
                c.text_mid_right(
                    WIDTH - 36.,
                    y + 25.,
                    &components::time(t.duration_ms),
                    Face::R11,
                    color::DIM,
                );
            }
            None => {
                // The folder's Shuffle row (9.3.30) is no folder.
                let icon = if row.key == crate::play_options::SHUFFLE_ALL {
                    Icon::Shuffle
                } else {
                    Icon::Folder
                };
                c.icon(icon, 36., y + 25., 24., 0x6EA0FFFF);
                c.text_mid(64., y + 25., 310., &row.label, Face::R15, color::TEXT);
                // Counted once when the folder opened, not every frame.
                c.text_mid_right(WIDTH - 36., y + 25., &row.secondary, Face::R11, color::DIM);
            }
        }
    }
    c.mark_moving(Moving::List {
        start: rows_start,
        end: c.draw.len(),
        top: 40.,
        bottom: 40. + visible as f32 * 54.,
        row_h: 54.,
        first: scroll,
    });
    if count > visible {
        components::scroll_rail(c, 44., 250., scroll, count, visible, accent);
    }
    letter_bubble(c, ui, m, tracks, focus);
}

// --------------------------------------------------------------- empty states

pub(crate) fn empty(c: &mut Canvas, ui: &Ui, m: &AppModel, interactive: bool) {
    let (title, body, action) = empty_copy(m);
    let mark = if m.library.scanning {
        components::Mark::Busy(ui.spin_phase())
    } else {
        components::Mark::Empty
    };
    let y = components::empty_state(c, 128., mark, title, body);
    if let Some(label) = action {
        components::empty_button(c, (y + 16.).max(292.), label, interactive);
    }
}

/// The empty library's one button; Select on the empty list presses it.
pub(crate) const SCAN_FOR_MUSIC: &str = "Scan for Music";
/// The same button on an empty Audiobooks, Podcasts or Videos.
pub(crate) const SCAN_FOR_FILES: &str = "Scan for New Files";

pub(crate) fn empty_copy(m: &AppModel) -> (&'static str, &'static str, Option<&'static str>) {
    if m.screen == Screen::Queue {
        return (
            "Queue empty",
            "Choose a song, album or artist to start listening.",
            Some("Browse Music"),
        );
    }
    if m.library.scanning {
        return (
            "Scanning for music…",
            "Songs appear here as the player finds them.",
            None,
        );
    }
    if !m.sources.iter().any(|s| s.online) {
        return (
            "Can't Read Your Music",
            "Reinsert the SD card if you removed it, then restart the player.",
            None,
        );
    }
    if m.library.error.is_some() {
        return (
            "Scan Didn't Finish",
            "Your library is intact. Scan again to finish.",
            Some(SCAN_FOR_MUSIC),
        );
    }
    if let Some((shelf, _)) = crate::shelves::of(m) {
        let (title, body) = crate::shelves::empty_copy(shelf);
        return (title, body, Some(SCAN_FOR_FILES));
    }
    let filter = m.navigation.filter.as_str();
    if m.screen == Screen::Tracks
        && [
            crate::play_options::RECENTLY_PLAYED,
            crate::play_options::MOST_PLAYED,
        ]
        .contains(&filter)
    {
        return (
            "No listening history",
            "Songs appear here after you play them.",
            None,
        );
    }
    if m.screen == Screen::Tracks && filter.starts_with(reborn_core::listening::FOR_YOU) {
        let (title, body) = crate::for_you::empty_list(m);
        return (title, body, None);
    }
    (
        "No Music Yet",
        "Connect the player to a computer and copy music to Internal Storage or the SD card.",
        Some(SCAN_FOR_MUSIC),
    )
}

/// Heading and explanation of an empty list, for product-surface tests.
#[cfg(test)]
pub(crate) fn empty_catalog_copy(m: &AppModel) -> String {
    let (title, body, _) = empty_copy(m);
    format!("{title} {body}")
}

trait AlbumName {
    fn album_or_unknown(&self) -> String;
}
impl AlbumName for Track {
    fn album_or_unknown(&self) -> String {
        crate::display_or_unknown(&self.album).to_owned()
    }
}
