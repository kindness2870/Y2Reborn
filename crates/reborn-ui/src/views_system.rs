//! Everything outside the main flows: the service menu, battery, sleep, the
//! computer connection, diagnostics and the installing screen.
use crate::{
    canvas::Canvas,
    components,
    pages::Page,
    screens::screen_title,
    text::{self, Face},
    theme::{color, HEIGHT, WIDTH},
    views_settings::{group_page, message},
    Ui,
};
use reborn_core::{AppModel, Screen, Track};

/// Shown while an update is installed: the wordmark and one calm line.
pub fn installing(c: &mut Canvas) {
    crate::views_settings::steps(c, 2, color::ACCENT);
    crate::boot::mark(c, 1.);
    c.text_center_tracked(
        240.,
        230. + Face::S10.mid_offset(),
        "Preparing to install…",
        Face::S10,
        color::MUTED,
        1.6,
    );
    c.text_center(
        240.,
        256. + Face::R11.mid_offset(),
        "Keep the player charging",
        Face::R11,
        color::DIM,
    );
}

pub fn page(c: &mut Canvas, ui: &Ui, m: &AppModel, tracks: &[Track], interactive: bool) {
    components::status_bar(c, ui, m, &screen_title(m), true);
    let page = match m.screen {
        Screen::Diagnostics | Screen::DiagnosticSection => Page {
            rows: ui.rows(m, tracks),
            ..Default::default()
        },
        _ => crate::pages::page(ui, m, tracks),
    };
    let focus = m.navigation.focus.min(page.rows.len().saturating_sub(1));
    match m.screen {
        Screen::ValueDetail if ui.showing_install_id(m) => {
            install_id(c, m, &ui.rows(m, tracks), interactive)
        }
        Screen::ValueDetail => value_detail(c, m, &ui.rows(m, tracks), interactive),
        _ => group_page(c, ui, m, &page, focus, interactive, 38.),
    }
}

/// The Install ID alone, large, for someone reading it out or typing it into an issue
/// (Y2Linux #153): hold Select on Error Reports' Install ID row.
fn install_id(c: &mut Canvas, m: &AppModel, rows: &[crate::Item], interactive: bool) {
    let id = m
        .navigation
        .filter
        .split_once('\u{1f}')
        .map_or("", |(_, id)| id);
    let y = message(c, "Install ID", "", 44.);
    c.text_center(
        WIDTH / 2.,
        y + 70. + Face::S36.mid_offset(),
        id,
        Face::S36,
        color::TEXT,
    );
    c.text_center(
        WIDTH / 2.,
        y + 130. + Face::R15.mid_offset(),
        "Include this ID when reporting a problem.",
        Face::R15,
        color::MUTED,
    );
    detail_buttons(c, m, rows, interactive);
}

/// A value, or what a setting does (hold Select on it): its words, then its buttons in a row
/// (Restore Default while the setting differs from how it came, and Back).
fn value_detail(c: &mut Canvas, m: &AppModel, rows: &[crate::Item], interactive: bool) {
    let (title, value) = m
        .navigation
        .filter
        .split_once('\u{1f}')
        .unwrap_or(("Detail", &m.navigation.filter));
    let y = message(c, title, "", 44.);
    let mut cy = y + 6.;
    for line in text::wrap(Face::R15, value, 432., 8) {
        c.text(
            24.,
            cy + Face::R15.mid_offset(),
            &line,
            Face::R15,
            color::TEXT,
        );
        cy += 22.;
    }
    detail_buttons(c, m, rows, interactive);
}

/// A detail page's buttons in a row along the bottom (Restore Default, Back).
fn detail_buttons(c: &mut Canvas, m: &AppModel, rows: &[crate::Item], interactive: bool) {
    let focus = m.navigation.focus.min(rows.len().saturating_sub(1));
    let mut x = 24.;
    for (i, row) in rows.iter().enumerate() {
        let w = if row.key == "back" { 96. } else { 160. };
        components::button(
            c,
            x,
            HEIGHT - 56.,
            w,
            34.,
            &row.label,
            Face::S13,
            interactive && i == focus,
        );
        x += w + 12.;
    }
}
