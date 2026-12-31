//! The app drawer: Reborn's app, every installed one, what lies ready on a storage, the store and
//! Manage, in pages of two rows. Holding Back shows it on Home, and leaving an app the same way ends
//! here (Y2Linux docs/developer/PROGRAMS.md). Everything about apps is done here: holding Select on
//! one opens its menu. A page of `Screen::SettingsSystem` like the other app pages (`views_apps`),
//! drawn by Reborn in every skin's colours.
use crate::{
    apps_page::{APPS, DRAWER, INSTALLED, OFFERED, STORE},
    canvas::{Canvas, Icon, Moving},
    components, light, motion,
    pages::{row, Page},
    reorder::{carry_input, Carry, CarryInput},
    skin,
    text::{self, Face},
    theme::{alpha, color, fade, HEIGHT, WIDTH},
    Item, Ui,
};
use reborn_core::{
    apps::{App, StoreApp},
    home::{moved, ordered},
    Action, AppModel, Effect, Modal, Screen,
};
use reborn_graphics::{Quad, Tex};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

/// Opening an app: its tile grows into a page with its icon and name. The app is asked for once
/// this has passed, and the platform keeps that page on until the app draws.
pub const LAUNCH: Duration = Duration::from_millis(420);
/// An app that did not come by then: the drawer is back.
const GIVE_UP: Duration = Duration::from_secs(6);
/// How long the way to the drawer stands on Home, once.
const TOLD: Duration = Duration::from_secs(5);

const HOME: &str = "drawer_home";
const MOVE: &str = "app_move";
const COLUMNS: usize = 4;
const PER_PAGE: usize = 2 * COLUMNS;
const TILE: f32 = 84.;
const COLUMN: f32 = 108.;
const LINE: f32 = 128.;
const LEFT: f32 = (WIDTH - COLUMNS as f32 * COLUMN + COLUMN - TILE) / 2.;
const TOP: f32 = 46.;
/// An app that is not installed yet.
const OFFERED_INK: f32 = 0.4;
pub(crate) const ROUND: f32 = 0.2;
/// The tiles of apps without an icon: white reads on each, in dark looks and light ones.
const TINTS: [u32; 8] = [
    0x3D6FD9FF, 0x2C8F6DFF, 0xC2533CFF, 0x8656C4FF, 0xB07A1CFF, 0x2787A8FF, 0xB3477DFF, 0x5A951FFF,
];
/// The icon's edge and middle on the page an app opens with.
const OPENED: f32 = 112.;
const OPENED_Y: f32 = 142.;

/// The app that is opening.
#[derive(Clone, Debug)]
pub struct Launch {
    id: String,
    name: String,
    /// Where its tile was.
    from: [f32; 3],
    since: Instant,
}

/// The installed apps with a tile, in the listener's order; start screens are on Manage.
fn installed(m: &AppModel) -> Vec<&App> {
    let apps = m.platform.snapshot.apps.iter().flat_map(|a| &a.apps);
    let own: Vec<&App> = apps.filter(|a| a.from.is_none() && !a.home).collect();
    let order = ordered(&own, &m.settings.app_order, |app| &app.id);
    order.into_iter().copied().collect()
}

/// Apps in a storage's Apps folder that are not on the player yet.
fn offered(m: &AppModel) -> impl Iterator<Item = &App> {
    let apps = m.platform.snapshot.apps.iter().flat_map(|a| &a.apps);
    apps.filter(|a| a.from.is_some() && a.installed.is_none())
}

/// A newer version of an installed app: the store's page for it, or the one on a storage.
fn update_key(ui: &Ui, m: &AppModel, app: &App) -> Option<(String, String)> {
    if let Some(offer) = ui.app_store.update(app) {
        return Some((format!("apps:get:{}", app.id), offer.version.clone()));
    }
    let mut on_storage = m.platform.snapshot.apps.iter().flat_map(|a| &a.apps);
    let newer = on_storage.find(|a| a.id == app.id && a.from.is_some())?;
    let from = newer.from.as_ref()?;
    Some((format!("{OFFERED}{from}"), newer.version.clone()))
}

pub(crate) fn page(ui: &Ui, m: &AppModel) -> Page {
    let mut rows = vec![row("Reborn", HOME, "Your music")];
    let mut own = installed(m);
    if let Some(c) = ui.app_moving {
        own = moved(&own, c.from, c.to);
    }
    rows.extend(own.into_iter().map(|app| {
        // One the store took back says why on its page.
        let key = match ui.app_store.withdrawn(app) {
            Some(_) => format!("{INSTALLED}{}", app.id),
            None => format!("app_open:{}", app.id),
        };
        row(&app.name, &key, app.description.clone())
    }));
    rows.extend(offered(m).map(|app| {
        let from = app.from.as_deref().unwrap_or_default();
        let note = format!("On {} · Press Select to install", app.storage);
        row(&app.name, &format!("{OFFERED}{from}"), note)
    }));
    let updates = updates(ui, m);
    let store = match updates {
        0 => "New apps from the store".to_owned(),
        n => components::count(n, "update is ready", "updates are ready"),
    };
    rows.push(row("Get Apps", STORE, store));
    rows.push(row("Manage", APPS, "Updates and the start screen"));
    Page::rows(rows)
}

fn updates(ui: &Ui, m: &AppModel) -> usize {
    let apps = m.platform.snapshot.apps.as_ref();
    apps.map_or(0, |apps| ui.app_store.updates(apps).count())
}

fn id_of(key: &str) -> Option<&str> {
    key.strip_prefix("app_open:")
        .or_else(|| key.strip_prefix(INSTALLED))
}

/// The app a tile stands for.
fn app_of<'a>(m: &'a AppModel, key: &str) -> Option<&'a App> {
    let apps = m.platform.snapshot.apps.as_ref()?;
    match key.strip_prefix(OFFERED) {
        Some(from) => apps.offered(from),
        None => apps.installed(id_of(key)?),
    }
}

/// A tile's corner in a gallery whose pages lie side by side: along the top row, along the bottom
/// row, then the next page.
fn place(index: usize) -> (f32, f32) {
    let (page, at) = (index / PER_PAGE, index % PER_PAGE);
    (
        page as f32 * WIDTH + LEFT + (at % COLUMNS) as f32 * COLUMN,
        TOP + (at / COLUMNS) as f32 * LINE,
    )
}

/// What a tile shows of an app, installed or in the store.
pub(crate) struct TileOf<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub icon: Option<&'a str>,
    pub version: &'a str,
}

impl<'a> From<&'a App> for TileOf<'a> {
    fn from(app: &'a App) -> Self {
        Self {
            id: &app.id,
            name: &app.name,
            icon: app.icon.as_deref(),
            version: &app.version,
        }
    }
}

impl<'a> From<&'a StoreApp> for TileOf<'a> {
    fn from(app: &'a StoreApp) -> Self {
        Self {
            id: &app.id,
            name: &app.name,
            icon: None,
            version: &app.version,
        }
    }
}

/// An app's icon, or its first letter on a colour of its own.
pub(crate) fn picture(c: &mut Canvas, ui: &Ui, app: &TileOf, [x, y, size]: [f32; 3], opacity: f32) {
    if let Some(file) = app.icon {
        let key = reborn_core::logo_key(&format!("{file} {}", app.version));
        if ui.thumb_resident(key) {
            c.draw.push(Quad {
                tex: Tex::Thumb(key),
                ..Quad::rect(x, y, size, size, fade(color::TEXT, opacity))
            });
            return;
        }
        ui.want_icon(key, file);
    }
    let pick = app.id.bytes().fold(7usize, |sum, b| {
        sum.wrapping_mul(131).wrapping_add(usize::from(b))
    });
    let tint = TINTS[pick % TINTS.len()];
    c.rrect(x, y, size, size, size * ROUND, fade(tint, opacity));
    let letter: String = app
        .name
        .chars()
        .take(1)
        .flat_map(char::to_uppercase)
        .collect();
    let ink = fade(color::ON_ACCENT, opacity);
    let face = if size < 60. { Face::S20 } else { Face::S36 };
    c.text_mid_center(x + size / 2., y + size / 2., &letter, face, ink);
}

fn sign(c: &mut Canvas, icon: Icon, x: f32, y: f32, back: u32, ink: u32) {
    c.rrect(x, y, TILE, TILE, TILE * ROUND, back);
    c.icon(icon, x + TILE / 2., y + TILE / 2., 34., ink);
}

/// A mark on a tile's corner: how many updates, or none said: there is one.
fn badge(c: &mut Canvas, ui: &Ui, x: f32, y: f32, count: Option<usize>) {
    let (cx, cy) = (x + TILE - 6., y + 6.);
    match count {
        Some(n) => {
            c.rrect(cx - 12., cy - 12., 24., 24., 12., ui.accent());
            let ink = color::ON_ACCENT;
            c.text_mid_center(cx, cy, &n.min(99).to_string(), Face::S13, ink);
        }
        None => c.rrect(cx - 7., cy - 7., 14., 14., 7., ui.accent()),
    }
}

fn tile(c: &mut Canvas, ui: &Ui, m: &AppModel, row: &Item, x: f32, y: f32) {
    match (app_of(m, &row.key), row.key.as_str()) {
        (Some(app), key) if key.starts_with(OFFERED) => {
            picture(c, ui, &app.into(), [x, y, TILE], OFFERED_INK);
            c.icon(
                Icon::Download,
                x + TILE - 16.,
                y + TILE - 16.,
                18.,
                color::TEXT,
            );
        }
        (Some(app), _) => {
            picture(c, ui, &app.into(), [x, y, TILE], 1.);
            if update_key(ui, m, app).is_some() {
                badge(c, ui, x, y, None);
            }
        }
        (None, HOME) => sign(c, Icon::Note, x, y, ui.accent(), color::ON_ACCENT),
        (None, STORE) => {
            sign(c, Icon::Download, x, y, color::GLASS, color::TEXT);
            match updates(ui, m) {
                0 => {}
                n => badge(c, ui, x, y, Some(n)),
            }
        }
        (None, _) => sign(c, Icon::Sliders, x, y, color::GLASS, color::TEXT),
    }
}

pub(crate) fn screen(c: &mut Canvas, ui: &Ui, m: &AppModel, interactive: bool) {
    components::status_bar(c, ui, m, "Apps", false);
    let page = page(ui, m);
    let focus = m.navigation.focus.min(page.rows.len().saturating_sub(1));
    let shown = focus / PER_PAGE;
    let scroll = ui.ease("drawer page", None, shown as f32, motion::CALM, 0.002) * WIDTH;
    let (at_x, at_y) = place(focus);
    if interactive {
        let x = ui.ease("drawer x", None, at_x, motion::QUICK, 0.3) - scroll;
        let y = ui.ease("drawer y", None, at_y, motion::QUICK, 0.3);
        let edge = TILE + 12.;
        c.rrect(x - 6., y - 6., edge, edge, edge * ROUND, color::GLASS);
        c.rrect_outline(x - 6., y - 6., edge, edge, edge * ROUND, 2., ui.accent());
    }
    for (index, row) in page.rows.iter().enumerate() {
        let (x, y) = place(index);
        let x = x - scroll;
        if x + COLUMN < 0. || x > WIDTH {
            continue;
        }
        tile(c, ui, m, row, x, y);
        let (face, ink) = if interactive && index == focus {
            (Face::S13, color::TEXT)
        } else {
            (Face::R13, color::MUTED)
        };
        let name = text::fit(face, &row.label, COLUMN - 6.);
        c.text_mid_center(x + TILE / 2., y + TILE + 16., &name, face, ink);
    }
    if let Some(row) = page.rows.get(focus) {
        about_line(c, ui, row);
    }
    dots(c, ui, shown, page.rows.len().div_ceil(PER_PAGE));
}

/// What the tile in focus is, and what else can be done with it.
fn about_line(c: &mut Canvas, ui: &Ui, row: &Item) {
    let more = " · Hold Select for more";
    let line = if ui.app_moving.is_some() {
        "Turn the wheel to move. Press Select to place or Back to cancel.".to_owned()
    } else if id_of(&row.key).is_some() {
        let room = WIDTH - 40. - text::width(Face::R11, more);
        let about = text::fit(Face::R11, &row.secondary, room);
        format!("{about}{more}")
            .trim_start_matches(" · ")
            .to_owned()
    } else {
        text::fit(Face::R11, &row.secondary, WIDTH - 40.)
    };
    c.text_mid_center(WIDTH / 2., HEIGHT - 38., &line, Face::R11, color::DIM);
}

fn dots(c: &mut Canvas, ui: &Ui, shown: usize, pages: usize) {
    if pages < 2 {
        return;
    }
    let left = WIDTH / 2. - (pages as f32 * 14. - 7.) / 2.;
    for page in 0..pages {
        let ink = if page == shown {
            ui.accent()
        } else {
            color::GLASS_STRONG
        };
        c.rrect(left + page as f32 * 14., HEIGHT - 18., 7., 7., 3.5, ink);
    }
}

const MENU_ROW: f32 = 40.;

/// The menu of the app in focus: a panel with its icon, over the dimmed drawer.
pub(crate) fn draw_menu(c: &mut Canvas, ui: &Ui, m: &AppModel, rows: &[Item], focus: usize) {
    let key = m.navigation.context_key.as_deref().unwrap_or_default();
    let Some(app) = app_of(m, key) else { return };
    let scrim = c.draw.len();
    components::scrim(c, true);
    let start = c.draw.len();
    let (w, h) = (272., 72. + rows.len() as f32 * MENU_ROW + 10.);
    let (x, y) = ((WIDTH - w) / 2., ((HEIGHT - h) / 2.).max(6.));
    c.rrect(x, y, w, h, 18., color::SHEET);
    c.rrect_outline(x, y, w, h, 18., 1., color::GLASS);
    picture(c, ui, &app.into(), [x + 16., y + 14., 44.], 1.);
    let room = w - 88.;
    c.text_mid(x + 72., y + 27., room, &app.name, Face::S17, color::TEXT);
    let version = format!("Version {}", app.version);
    c.text_mid(x + 72., y + 47., room, &version, Face::R11, color::MUTED);
    for (i, row) in rows.iter().enumerate() {
        let top = y + 68. + i as f32 * MENU_ROW;
        let mid = top + MENU_ROW / 2.;
        let face = if i == focus { Face::S15 } else { Face::R15 };
        if i == focus {
            components::focus_row_on(c, x + 8., top + 1., w - 16., MENU_ROW - 2., 1);
        }
        let ink = match (row.enabled, row.label.as_str()) {
            (false, _) => color::DIM,
            (_, "Remove") => color::DANGER,
            _ => color::TEXT,
        };
        c.text_mid(x + 22., mid, w - 44., &row.label, face, ink);
        c.text_mid_right(x + w - 22., mid, &row.secondary, Face::R11, color::MUTED);
    }
    let end = c.draw.len();
    c.mark_moving(Moving::Dialog { scrim, start, end });
}

/// The page an app opens with, over `frame`, in the look's colours.
pub(crate) fn draw_launch(ui: &Ui, m: &AppModel, frame: &mut Vec<Quad>) {
    let Some(launch) = &ui.launch else { return };
    let p = ui.ease("drawer launch", Some(0.), 1., motion::CALM, 0.004);
    let between = |from: f32, to: f32| from + (to - from) * p;
    let [x, y, size] = launch.from;
    let mut c = Canvas::new();
    let skin = ui.skin.as_deref();
    let bg = skin.map_or(color::BG, |skin| skin.bg());
    let (w, h) = (between(size, WIDTH), between(size, HEIGHT));
    let (left, top) = (between(x, 0.), between(y, 0.));
    c.rrect(left, top, w, h, between(size * ROUND, 0.), bg);
    let since = c.draw.len();
    let edge = between(size, OPENED);
    let icon = [
        between(x, (WIDTH - OPENED) / 2.),
        between(y, OPENED_Y - OPENED / 2.),
        edge,
    ];
    if let Some(app) = installed(m).into_iter().find(|a| a.id == launch.id) {
        picture(&mut c, ui, &app.into(), icon, 1.);
    }
    let ink = alpha(color::TEXT, (p * 255.) as u8);
    let name = text::fit(Face::S20, &launch.name, WIDTH - 60.);
    c.text_mid_center(
        WIDTH / 2.,
        OPENED_Y + OPENED / 2. + 34.,
        &name,
        Face::S20,
        ink,
    );
    match skin {
        Some(skin) => skin::remap(&mut c, since, &skin.palette, ui.cover_accent()),
        None if ui.light => light::apply(&mut c.draw),
        None => {}
    }
    frame.extend(c.finish());
}

impl Ui {
    /// The drawer is open.
    pub fn on_drawer(&self, m: &AppModel) -> bool {
        m.screen == Screen::SettingsSystem && m.navigation.filter == DRAWER
    }

    /// Show the drawer over Home, on the app just left.
    pub fn open_drawer(&self, m: &mut AppModel, left: Option<&str>) {
        Self::home(m);
        Self::go(m, Screen::SettingsSystem, DRAWER);
        let left = left.map(|id| format!("app_open:{id}"));
        let rows = page(self, m).rows;
        let at = rows.iter().position(|row| Some(&row.key) == left.as_ref());
        m.navigation.focus = at.unwrap_or(0);
    }

    /// Reborn's own tile; `false`: another page's key.
    pub(crate) fn select_drawer(m: &mut AppModel, key: &str) -> bool {
        if key == HOME {
            Self::home(m);
        }
        key == HOME
    }

    /// Holding Select on an installed app opens its menu, on one to install its page.
    pub(crate) fn drawer_context(&self, m: &mut AppModel, key: &str) -> bool {
        if !self.on_drawer(m) {
            return false;
        }
        if key.starts_with(OFFERED) {
            Self::go(m, Screen::SettingsSystem, key);
        } else if id_of(key).is_some() {
            m.navigation.context_target = Some(m.navigation.focus);
            m.navigation.context_key = Some(key.to_owned());
            Self::open_modal(m, Modal::ContextMenu);
        }
        true
    }

    /// The menu of an installed app.
    pub(crate) fn drawer_menu(&self, m: &AppModel) -> Vec<Item> {
        let key = m.navigation.context_key.as_deref().unwrap_or_default();
        let Some(app) = app_of(m, key) else {
            return vec![];
        };
        let id = &app.id;
        let mut rows = vec![];
        if self.app_store.withdrawn(app).is_none() {
            rows.push(row("Open", &format!("app_open:{id}"), ""));
        }
        if let Some((key, version)) = update_key(self, m, app) {
            rows.push(row("Update", &key, format!("to {version}")));
        }
        if installed(m).len() > 1 {
            rows.push(row("Move", MOVE, ""));
        }
        rows.push(row("About This App", &format!("{INSTALLED}{id}"), ""));
        if app.removable {
            rows.push(row("Remove", &format!("apps:remove:{id}"), ""));
        }
        rows
    }

    /// A row of that menu was chosen.
    pub(crate) fn drawer_menu_action(&mut self, m: &mut AppModel, key: &str) -> Effect {
        Self::close_modal(m);
        if key == MOVE {
            // Reborn's tile stands first and stays there.
            let place = m.navigation.focus.saturating_sub(1);
            self.app_moving = Some(Carry::at(place));
            return Effect::None;
        }
        self.select_app(m, key).unwrap_or(Effect::None)
    }

    /// An app being carried to another place with the wheel.
    pub(crate) fn app_move_input(&mut self, m: &mut AppModel, action: Action) -> Option<Effect> {
        let carry = self.app_moving?;
        if !self.on_drawer(m) || m.navigation.modal.is_some() {
            self.app_moving = None;
            return None;
        }
        let ids: Vec<String> = installed(m).iter().map(|a| a.id.clone()).collect();
        Some(match carry_input(carry, action, ids.len()) {
            CarryInput::Moved(c) => {
                self.app_moving = Some(c);
                m.navigation.focus = 1 + c.to;
                Effect::None
            }
            CarryInput::Place => {
                self.app_moving = None;
                Effect::SetAppOrder(moved(&ids, carry.from, carry.to))
            }
            CarryInput::Cancel => {
                self.app_moving = None;
                m.navigation.focus = 1 + carry.from;
                Effect::None
            }
        })
    }

    /// Home stands still with nothing over it: the moment to say where the apps are.
    pub fn can_tell_of_drawer(&self, m: &AppModel) -> bool {
        m.screen == Screen::Home
            && m.platform.snapshot.apps.is_some()
            && !m.screen_off
            && m.navigation.modal.is_none()
            && self.alert.is_none()
            && self.keyboard.is_none()
            && self.pairing.is_none()
            && self.notice.is_empty()
    }

    pub fn tell_of_drawer(&mut self) {
        self.flash("Your apps: hold Back here");
        self.notice_until = Some(Instant::now() + TOLD);
    }

    /// The app is on its way: its page grows out of its tile, or out of the middle.
    pub fn start_launch(&mut self, m: &AppModel, id: &str) {
        let from = if self.on_drawer(m) {
            let (x, y) = place(m.navigation.focus % PER_PAGE);
            [x, y, TILE]
        } else {
            [(WIDTH - TILE) / 2., OPENED_Y - TILE / 2., TILE]
        };
        let name = installed(m).into_iter().find(|a| a.id == id);
        self.launch = Some(Launch {
            id: id.to_owned(),
            name: name.map(|a| a.name.clone()).unwrap_or_default(),
            from,
            since: Instant::now(),
        });
    }

    /// Its page is complete: from now on the display is the platform's to hand over.
    pub fn launched(&self) -> bool {
        self.launch
            .as_ref()
            .is_some_and(|l| l.since.elapsed() >= LAUNCH)
    }

    /// The app did not come (`refused`, or it takes too long); whether that ended a launch.
    pub fn end_launch(&mut self, refused: bool) -> bool {
        let ends = |l: &mut Launch| refused || l.since.elapsed() >= GIVE_UP;
        self.launch.take_if(ends).is_some()
    }

    pub(crate) fn want_icon(&self, key: u64, file: &str) {
        self.icons.borrow_mut().insert(key);
        let mut wanted = self.wanted_icons.borrow_mut();
        if wanted.len() < 32 && !wanted.iter().any(|(k, _)| *k == key) {
            wanted.push((key, file.into()));
        }
    }

    /// Whether this thumbnail is an app's icon, not a cover.
    pub fn is_icon(&self, key: u64) -> bool {
        self.icons.borrow().contains(&key)
    }

    /// App icons the last `draw` could not show yet, with their file.
    pub fn take_wanted_icons(&self) -> Vec<(u64, PathBuf)> {
        std::mem::take(&mut self.wanted_icons.borrow_mut())
    }
}

#[cfg(test)]
#[path = "app_drawer_tests.rs"]
mod app_drawer_tests;
