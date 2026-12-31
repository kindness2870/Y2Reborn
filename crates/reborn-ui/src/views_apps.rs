//! The drawer's pages in the drawer's own look: an app with its icon, the store's list, the rest as
//! plain rows. Reborn draws them in every skin's colours (`apps_page` says what stands on them).
use crate::{
    app_drawer::{picture, TileOf},
    apps_page::{self, DRAWER, GET, INSTALLED, OFFERED, STORE},
    canvas::{Canvas, Moving},
    components,
    pages::Page,
    screens::screen_title,
    text::{self, Face},
    theme::{color, WIDTH},
    views_settings::{group_page, group_rows, hint},
    Item, Ui,
};
use reborn_core::AppModel;

const STORE_ROW: f32 = 62.;
const STORE_TOP: f32 = 40.;
const STORE_ROWS: usize = 5;

pub(crate) fn screen(c: &mut Canvas, ui: &Ui, m: &AppModel, interactive: bool) {
    let filter = m.navigation.filter.as_str();
    if filter == DRAWER {
        return crate::app_drawer::screen(c, ui, m, interactive);
    }
    let page = apps_page::page(ui, m);
    components::status_bar(c, ui, m, &screen_title(m), true);
    let focus = m.navigation.focus.min(page.rows.len().saturating_sub(1));
    if filter == STORE && page.hero.is_none() {
        return store(c, ui, m, &page, focus, interactive);
    }
    let Some((app, line)) = subject(ui, m, filter) else {
        return group_page(c, ui, m, &page, focus, interactive, 38.);
    };
    about(c, ui, &app, &line);
    group_rows(c, ui, m, &page, focus, interactive, 146.);
    hint(c, &page);
}

/// The app a page is about, and what it does.
fn subject<'a>(ui: &'a Ui, m: &'a AppModel, filter: &str) -> Option<(TileOf<'a>, [String; 2])> {
    if let Some(id) = filter.strip_prefix(GET) {
        let app = ui.app_store.app(id)?;
        let mut from = format!("Version {}", app.version);
        if !app.author.is_empty() {
            from = format!("by {} · {from}", app.author);
        }
        return Some((app.into(), [from, app.description.clone()]));
    }
    if !filter.starts_with(INSTALLED) && !filter.starts_with(OFFERED) {
        return None;
    }
    let app = apps_page::of(m, filter)?;
    let from = format!("Version {}", app.version);
    Some((app.into(), [from, app.description.clone()]))
}

fn about(c: &mut Canvas, ui: &Ui, app: &TileOf, [from, about]: &[String; 2]) {
    const ICON: f32 = 88.;
    const LEFT: f32 = 128.;
    let width = WIDTH - 24. - LEFT;
    picture(c, ui, app, [24., 48., ICON], 1.);
    c.text_mid(LEFT, 60., width, app.name, Face::S20, color::TEXT);
    c.text_mid(LEFT, 82., width, from, Face::R11, color::MUTED);
    for (i, line) in text::wrap(Face::R13, about, width, 2).iter().enumerate() {
        let y = 104. + i as f32 * 18.;
        c.text_mid(LEFT, y, width, line, Face::R13, color::TEXT);
    }
}

/// The store: each app with its icon and what it does.
fn store(c: &mut Canvas, ui: &Ui, m: &AppModel, page: &Page, focus: usize, interactive: bool) {
    let count = page.rows.len();
    let first = ui.group_window(m, focus, STORE_ROWS, count);
    let start = c.draw.len();
    let shown = page.rows.iter().enumerate().skip(first).take(STORE_ROWS);
    for (slot, (index, row)) in shown.enumerate() {
        let y = STORE_TOP + slot as f32 * STORE_ROW;
        store_row(c, ui, m, row, y, interactive && index == focus);
    }
    c.mark_moving(Moving::List {
        start,
        end: c.draw.len(),
        top: STORE_TOP,
        bottom: STORE_TOP + STORE_ROWS as f32 * STORE_ROW,
        row_h: STORE_ROW,
        first,
    });
    let height = STORE_ROWS as f32 * STORE_ROW - 8.;
    let rail = STORE_TOP + 4.;
    components::scroll_rail(c, rail, height, first, count, STORE_ROWS, ui.accent());
    if STORE_ROWS > count {
        hint(c, page);
    }
}

fn store_row(c: &mut Canvas, ui: &Ui, m: &AppModel, row: &Item, y: f32, focused: bool) {
    let mid = y + STORE_ROW / 2.;
    if focused {
        components::focus_row(c, 10., y + 1., WIDTH - 26., STORE_ROW - 2.);
    }
    let face = if focused { Face::S15 } else { Face::R15 };
    let note = text::fit(Face::R11, &row.secondary, 150.);
    c.text_mid_right(WIDTH - 40., mid, &note, Face::R11, color::MUTED);
    components::chevron(c, WIDTH - 22., mid);
    let room = WIDTH - 40. - 78. - text::width(Face::R11, &note) - 14.;
    let app = row
        .key
        .strip_prefix(GET)
        .and_then(|id| ui.app_store.app(id));
    let Some(app) = app else {
        c.text_mid(28., mid, room, &row.label, face, color::TEXT);
        return;
    };
    // The installed one has its icon here already.
    let own = m.platform.snapshot.apps.as_ref();
    let icon = own.and_then(|a| a.installed(&app.id)?.icon.as_deref());
    let tile = TileOf { icon, ..app.into() };
    picture(c, ui, &tile, [22., mid - 22., 44.], 1.);
    c.text_mid(78., mid - 10., room, &row.label, face, color::TEXT);
    c.text_mid(
        78.,
        mid + 11.,
        room,
        &app.description,
        Face::R11,
        color::MUTED,
    );
}
