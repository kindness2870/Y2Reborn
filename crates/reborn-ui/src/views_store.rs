//! The skin picker and the skin store's pages (`skin_store`): both are the same gallery.
use crate::{
    canvas::{Canvas, Icon},
    components, motion,
    pages::Page,
    skin_store::{self, ABOUT, PICTURES},
    text::{self, Face},
    theme::{color, fade, HEIGHT, WIDTH},
    views_settings::{group_page, group_rows, hint},
    Item, RowKind, Ui,
};
use reborn_core::{
    skin_store::{Offer, StoreWork},
    AppModel,
};
use reborn_graphics::{Quad, Tex};

pub(crate) fn screen(
    c: &mut Canvas,
    ui: &Ui,
    m: &AppModel,
    page: &Page,
    focus: usize,
    interactive: bool,
) {
    let filter = m.navigation.filter.as_str();
    if let Some(id) = filter
        .strip_prefix(PICTURES)
        .filter(|_| !page.rows.is_empty())
    {
        pictures(c, ui, page, id, focus);
    } else if let Some(id) = filter.strip_prefix(ABOUT).filter(|_| !page.rows.is_empty()) {
        about(c, ui, m, page, id, focus, interactive);
    } else if page.hero.is_some() {
        group_page(c, ui, m, page, focus, interactive, 38.);
    } else {
        gallery(c, ui, page, focus, filter);
    }
}

/// The picture in the middle of the gallery; the ones beside it are smaller.
const LARGE: [f32; 2] = [280., 210.];
const SMALL: f32 = 0.62;
const MIDDLE: f32 = 146.;
const ASIDE: f32 = 186.;

/// Skins and Get Skins: each look as a picture, turned through with the wheel.
fn gallery(c: &mut Canvas, ui: &Ui, page: &Page, focus: usize, name: &str) {
    let at = ui.ease(
        &format!("skins:{name}"),
        None,
        focus as f32,
        motion::CALM,
        0.002,
    );
    let near = at.round().max(0.) as usize;
    let last = page.rows.len().saturating_sub(1);
    // From the outside in: the one in the middle lies over its neighbours.
    let mut shown: Vec<usize> = (near.saturating_sub(2)..=(near + 2).min(last)).collect();
    shown.sort_by(|a, b| {
        let far = |i: usize| (i as f32 - at).abs();
        far(*b).total_cmp(&far(*a))
    });
    for index in shown {
        let aside = index as f32 - at;
        let part = aside.abs().min(1.);
        let size = 1. - (1. - SMALL) * part;
        let (w, h) = (LARGE[0] * size, LARGE[1] * size);
        let x = WIDTH / 2. + aside * ASIDE - w / 2.;
        let y = MIDDLE - h / 2.;
        look(c, ui, &page.rows[index], [x, y, w, h], index == focus);
        c.rect(x, y, w, h, fade(color::BG, 0.55 * part));
    }
    let Some(row) = page.rows.get(focus) else {
        return;
    };
    let name = text::fit(Face::S20, &row.label, 400.);
    c.text_mid_center(WIDTH / 2., 274., &name, Face::S20, color::TEXT);
    let (line, ink) = caption(ui, row);
    let line = text::fit(Face::R13, &line, 420.);
    c.text_mid_center(WIDTH / 2., 298., &line, Face::R13, ink);
    let hint = page.status.clone().unwrap_or_else(|| {
        let own = ["theme_set:", "theme_set:reborn-light", skin_store::STORE];
        let keys = match row.key.as_str() {
            key if key == skin_store::STORE => "Select to browse",
            "wifi" => "Select to connect",
            key if key.starts_with(ABOUT) => "Select to view",
            key if own.contains(&key) => "Select to apply",
            _ => "Select to apply · Hold Select for options",
        };
        format!("{keys} · {} of {}", focus + 1, page.rows.len())
    });
    let hint = text::fit(Face::R11, &hint, WIDTH - 40.);
    c.text_mid_center(WIDTH / 2., 338., &hint, Face::R11, color::DIM);
}

/// The line under a look's name, and its colour.
fn caption(ui: &Ui, row: &Item) -> (String, u32) {
    if row.key == skin_store::STORE {
        return (store_line(ui), color::MUTED);
    }
    if let Some(id) = row.key.strip_prefix(ABOUT) {
        let author = skin_store::author(ui, id);
        let line = match author.is_empty() {
            true => row.secondary.clone(),
            false => format!("by {author} · {}", row.secondary),
        };
        let news = offer(ui, id) == Some(Offer::Update) || working(ui, id).is_some();
        return (line, if news { ui.accent() } else { color::MUTED });
    }
    if let Some(id) = row.key.strip_prefix("theme_set:") {
        if !row.secondary.is_empty() {
            return (row.secondary.clone(), color::DANGER);
        }
        if row.kind == RowKind::Check(true) {
            return ("In use".to_owned(), ui.accent());
        }
        let author = skin_store::author(ui, id);
        let by = (!author.is_empty()).then(|| format!("by {author}"));
        return (by.unwrap_or_default(), color::MUTED);
    }
    (row.secondary.clone(), color::MUTED)
}

/// What the store has for this skin.
fn offer(ui: &Ui, id: &str) -> Option<Offer> {
    Some(ui.store.offer(ui.store.skin(id)?))
}

fn working<'a>(ui: &'a Ui, id: &str) -> Option<&'a StoreWork> {
    ui.store.work.as_ref().filter(|work| work.id == id)
}

fn store_line(ui: &Ui) -> String {
    match ui.store.skins.len() {
        0 => "Download more skins over Wi-Fi".to_owned(),
        n => components::count(n, "skin in the store", "skins in the store"),
    }
}

/// One look of the gallery.
fn look(c: &mut Canvas, ui: &Ui, row: &Item, place: [f32; 4], centre: bool) {
    let [x, y, w, h] = place;
    let store = row.key.strip_prefix(ABOUT);
    match store.or_else(|| row.key.strip_prefix("theme_set:")) {
        Some(id) if centre => skin_picture(c, ui, id, place),
        Some(id) => small_picture(c, ui, id, place),
        None => {
            c.rect(x, y, w, h, color::SHEET);
            let icon = match row.key.as_str() {
                "wifi" => Icon::Wifi,
                _ => Icon::Download,
            };
            c.icon(icon, x + w / 2., y + h / 2., h * 0.3, ui.accent());
        }
    }
    if let Some(id) = store {
        badge(c, ui, id, place);
    }
    c.rrect_outline(x, y, w, h, 2., 1., color::GLASS_STRONG);
    if let Some(quad) = c.draw.last_mut() {
        quad.focus_target = centre;
    }
}

/// On a skin of the store: whether it is on this player or has an update, and its download.
fn badge(c: &mut Canvas, ui: &Ui, id: &str, [x, y, w, h]: [f32; 4]) {
    let accent = ui.accent();
    if let Some(work) = working(ui, id) {
        let part = skin_store::part(work) as f32 / 100.;
        c.rect(x, y + h - 6., w, 6., 0x000000A0);
        c.rect(x, y + h - 6., (w * part).round(), 6., accent);
        return;
    }
    let (tint, icon) = match offer(ui, id) {
        Some(Offer::Have) => (color::SUCCESS, Icon::Check),
        Some(Offer::Update) => (accent, Icon::Download),
        _ => return,
    };
    let size = (h * 0.13).round();
    let (cx, cy) = (x + w - size * 0.8, y + size * 0.8);
    c.disc(cx, cy, size / 2. + 2., 0x000000A0);
    c.disc(cx, cy, size / 2., tint);
    c.icon(icon, cx, cy, size * 0.66, color::INK);
}

/// A skin on the player as it looks: its large picture, until that is there the small one.
pub(crate) fn skin_picture(c: &mut Canvas, ui: &Ui, id: &str, place: [f32; 4]) {
    let ready = ui.store.picture.as_ref();
    match ready.filter(|(skin, _)| skin == id) {
        Some((_, index)) => picture(c, ui, id, *index, place),
        None => small_picture(c, ui, id, place),
    }
}

/// The small picture that came with Reborn, the store's when it is on the player, or the skin's
/// colours.
fn small_picture(c: &mut Canvas, ui: &Ui, id: &str, place: [f32; 4]) {
    let [x, y, w, h] = place;
    let shipped = ui.skin_pictures.get(id);
    let file = shipped.or_else(|| ui.store.files.get(id));
    if let Some(file) = file.and_then(|file| file.to_str()) {
        let key = reborn_core::logo_key(file);
        if ui.thumb_resident(key) {
            // Reborn's was squeezed into its square and gets its shape back; the store's lies in
            // the middle of its square, with an eighth free above and below (in 4096ths).
            let src = match shipped {
                Some(_) => [0; 4],
                None => [0, 512, 4096, 3072],
            };
            c.draw.push(Quad {
                tex: Tex::Thumb(key),
                src,
                ..Quad::rect(x, y, w, h, color::TEXT)
            });
            return;
        }
        ui.want_icon(key, file);
    }
    picture(c, ui, id, usize::MAX - 1, place);
}

fn swatch(ui: &Ui, id: &str) -> (u32, u32) {
    // Reborn and Reborn Light show their own colours in either look (the light look recolours
    // the frame: there the dark swatch is drawn in what maps to dark, and the other way round).
    match id {
        "" if ui.light => (color::TEXT, color::ACCENT),
        "" => (color::BG, color::ACCENT),
        crate::theme::REBORN_LIGHT if ui.light => (color::BG, color::ACCENT),
        crate::theme::REBORN_LIGHT => (crate::light::BG, crate::light::ACCENT),
        _ => {
            let folder = ui.themes.iter().find(|s| s.id == id);
            folder
                .and_then(|s| s.swatch)
                .or_else(|| ui.store.skin(id)?.swatch)
                .unwrap_or((color::GLASS_STRONG, color::MUTED))
        }
    }
}

/// A skin's picture in this place, or its colours until it is there.
fn picture(c: &mut Canvas, ui: &Ui, id: &str, index: usize, [x, y, w, h]: [f32; 4]) {
    let ready = ui.store.picture.as_ref();
    if ready.is_some_and(|(skin, shown)| skin == id && *shown == index) {
        c.draw.push(Quad {
            tex: Tex::Video,
            ..Quad::rect(x, y, w, h, color::TEXT)
        });
        return;
    }
    let (bg, tint) = swatch(ui, id);
    c.rect(x, y, w, h, bg);
    c.rrect(
        x + w * 0.2,
        y + h * 0.62,
        w * 0.6,
        h * 0.05,
        h * 0.025,
        tint,
    );
}

/// What a skin is: its Now Playing and its words, what can be done below.
fn about(
    c: &mut Canvas,
    ui: &Ui,
    m: &AppModel,
    page: &Page,
    id: &str,
    focus: usize,
    interactive: bool,
) {
    const PICTURE: [f32; 4] = [24., 40., 184., 138.];
    const LEFT: f32 = 224.;
    let width = WIDTH - 24. - LEFT;
    skin_picture(c, ui, id, PICTURE);
    c.rrect_outline(
        PICTURE[0],
        PICTURE[1],
        PICTURE[2],
        PICTURE[3],
        2.,
        1.,
        color::GLASS_STRONG,
    );
    if ui.store.skin(id).is_some() {
        badge(c, ui, id, PICTURE);
    }
    let Some(words) = &page.hero else { return };
    let mut y = 52.;
    for line in text::wrap(Face::S20, &words.title, width, 2) {
        c.text_mid(LEFT, y, width, &line, Face::S20, color::TEXT);
        y += 25.;
    }
    let author = skin_store::author(ui, id);
    if !author.is_empty() {
        c.text_mid(
            LEFT,
            y,
            width,
            &format!("by {author}"),
            Face::R13,
            color::MUTED,
        );
        y += 22.;
    }
    let room = ((PICTURE[1] + PICTURE[3] - y) / 15.).max(1.) as usize;
    for line in text::wrap(Face::R11, &words.body, width, room) {
        c.text_mid(LEFT, y, width, &line, Face::R11, color::DIM);
        y += 15.;
    }
    group_rows(c, ui, m, page, focus, interactive, 186.);
    hint(c, page);
}

/// One picture on the whole screen; the wheel turns to the next.
fn pictures(c: &mut Canvas, ui: &Ui, page: &Page, id: &str, focus: usize) {
    picture(c, ui, id, focus, [0., 0., WIDTH, HEIGHT]);
    let Some(row) = page.rows.get(focus) else {
        return;
    };
    let words = format!("{} · {} of {}", row.label, focus + 1, page.rows.len());
    let width = text::width(Face::S13, &words) + 28.;
    c.rrect(
        (WIDTH - width) / 2.,
        HEIGHT - 38.,
        width,
        28.,
        14.,
        0x000000C8,
    );
    c.text_mid_center(WIDTH / 2., HEIGHT - 24., &words, Face::S13, 0xFFFFFFFF);
}
