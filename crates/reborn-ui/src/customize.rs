//! `Screen::Customize`'s pages: Buttons & Wheel itself (no filter: the buttons, the hold time, how
//! lists scroll, the wheel's click and haptics), Buttons (with its own pages in `buttons_page`) and
//! Home & Lists. They are Customize with the navigation filter naming the
//! page, so a session saved here reads in older versions. A setting with three or more choices
//! opens a picker ("choose:<setting>"); on/off is a switch; two named choices step on Select. The
//! line under each page says what the setting in focus does (`settings_help`).
use crate::buttons_page::parse;
use crate::pages::{home_summary, row, Page};
use crate::{Item, RowKind, Ui};
use reborn_core::{
    AlbumOrder, AlbumView, AppModel, ArtistAlbums, ArtistsList, Effect, Haptics, WheelClick,
    WheelHaptics, WrapAround,
};

/// The navigation filters of Customize's pages.
pub(crate) const BROWSING: &str = "browsing";
/// Haptics' page (fork): the buttons' tick and the wheel's.
pub(crate) const HAPTICS: &str = "haptics";
pub(crate) const HAPTICS_OPEN: &str = "customize:haptics";
/// Home & Lists' page of orders.
pub(crate) const SORTING: &str = "sorting";
/// Buttons & Wheel's page about lists under the wheel.
pub(crate) const SCROLLING: &str = "scrolling";
/// Buttons' filter before Beta 9.3.29 (Wheel & Buttons): a saved session still opens it.
pub(crate) const WHEEL: &str = "wheel";
/// A picker's filter, and its rows' keys: "choose:<setting>", "set:<setting>:<index>".
const CHOOSE: &str = "choose:";
const SET: &str = "set:";

/// The page Customize shows for its navigation filter.
pub(crate) fn page(ui: &Ui, m: &AppModel) -> Page {
    let filter = m.navigation.filter.as_str();
    if let Some(setting) = filter.strip_prefix(CHOOSE) {
        return picker(m, setting);
    }
    if let Some(button_page) = parse(filter) {
        return ui.button_page(m, button_page);
    }
    if filter == crate::fast_scrolling::FAST_SCROLLING {
        return crate::fast_scrolling::rows(m);
    }
    Page::rows(rows(m, filter))
}

/// The rows of Buttons & Wheel, Home & Lists and their pages of switches.
pub(crate) fn rows(m: &AppModel, filter: &str) -> Vec<Item> {
    match filter {
        HAPTICS => vec![
            row("Buttons", "choose:haptics", current(m, "haptics")).with_kind(RowKind::Chevron),
            row("Wheel", "choose:wheel_haptics", current(m, "wheel_haptics"))
                .with_kind(RowKind::Chevron),
        ],
        BROWSING => vec![
            row("Home Menu", "home_menu", home_summary(m)).with_kind(RowKind::Chevron),
            row("Cover Flow", "album_view", "").with_kind(RowKind::Toggle(
                m.settings.album_view == AlbumView::CoverFlow,
            )),
            row("Sorting", "customize:sorting", "").with_kind(RowKind::Chevron),
            row("Play and Shuffle All", "play_rows", "")
                .with_kind(RowKind::Toggle(!m.settings.hide_play_rows)),
            row(
                "Artists List",
                "artists_list",
                artists_list(m.settings.artists_list),
            ),
        ],
        SORTING => vec![
            row(
                "Sort Albums",
                "album_order",
                sort_albums(m.settings.album_order),
            ),
            row(
                "Artist's Albums",
                "choose:artist_albums",
                current(m, "artist_albums"),
            )
            .with_kind(RowKind::Chevron),
            row(
                "Sort Genres",
                "genres_by_size",
                sort_genres(m.settings.genres_by_size),
            ),
            row("Ignore “The” and “A”", "sort_articles", "")
                .with_kind(RowKind::Toggle(!m.settings.sort_articles)),
            row("Audiobook Series", "audiobook_series", "")
                .with_kind(RowKind::Toggle(m.settings.audiobook_series)),
        ],
        SCROLLING => vec![
            row(
                "Letters",
                crate::fast_scrolling::OPEN,
                crate::fast_scrolling::summary(m.settings.fast_scroll),
            )
            .with_kind(RowKind::Chevron),
            row(
                "Lists Wrap Around",
                "choose:wrap_around",
                current(m, "wrap_around"),
            )
            .with_kind(RowKind::Chevron),
            row("Smooth Scrolling", "smooth_scrolling", "")
                .with_kind(RowKind::Toggle(m.settings.smooth_scrolling)),
        ],
        // Buttons & Wheel: how the player answers your hands.
        _ => vec![
            row(
                "Buttons",
                "customize:buttons",
                m.settings.buttons.active_name(),
            )
            .with_kind(RowKind::Chevron),
            row(
                "Hold Time",
                "customize:buttons:hold",
                m.settings.buttons.hold.label(),
            )
            .with_kind(RowKind::Chevron),
            row("Scrolling", "customize:scrolling", "").with_kind(RowKind::Chevron),
            row("Wheel Click", "wheel_click", "")
                .with_kind(RowKind::Toggle(m.settings.wheel_click == WheelClick::On)),
            row("Haptics", HAPTICS_OPEN, haptics_summary(m)).with_kind(RowKind::Chevron),
        ],
    }
}

/// The title of a Customize page.
pub(crate) fn title(filter: &str) -> String {
    if let Some(page) = parse(filter) {
        return crate::buttons_page::title(page);
    }
    match filter {
        BROWSING => "Home & Lists",
        SORTING => "Sorting",
        SCROLLING => "Scrolling",
        HAPTICS => "Haptics",
        crate::fast_scrolling::FAST_SCROLLING => "Letters",
        f => f
            .strip_prefix(CHOOSE)
            .and_then(|setting| choices(&AppModel::default(), setting))
            .map_or("Buttons & Wheel", |(name, _)| name),
    }
    .into()
}

/// The default label for a two- or three-way setting.
pub(crate) fn default_name(key: &str) -> Option<&'static str> {
    let d = AppModel::default();
    Some(match key {
        "album_order" => sort_albums(d.settings.album_order),
        "artists_list" => artists_list(d.settings.artists_list),
        "genres_by_size" => sort_genres(d.settings.genres_by_size),
        k => {
            let setting = k.strip_prefix(CHOOSE)?;
            current(&d, setting)
        }
    })
}

/// The value on Buttons & Wheel's Haptics row (fork): Off while neither ticks.
fn haptics_summary(m: &AppModel) -> &'static str {
    let s = &m.settings;
    if s.haptics == Haptics::Off && s.wheel_haptics == WheelHaptics::Off {
        "Off"
    } else {
        "On"
    }
}

fn sort_albums(order: AlbumOrder) -> &'static str {
    match order {
        AlbumOrder::Title => "By Title",
        AlbumOrder::Artist => "By Artist",
    }
}

fn sort_genres(by_size: bool) -> &'static str {
    if by_size {
        "By Songs"
    } else {
        "By Name"
    }
}

fn artists_list(list: ArtistsList) -> &'static str {
    match list {
        ArtistsList::All => "All Artists",
        ArtistsList::AlbumArtists => "Album Artists Only",
    }
}

/// One choice of a picker: its name, what it means, whether it is the setting now and the
/// effect of choosing it.
struct Choice {
    name: &'static str,
    meaning: &'static str,
    chosen: bool,
    effect: Effect,
}

/// The pickers: the setting's name and its choices.
fn choices(m: &AppModel, setting: &str) -> Option<(&'static str, Vec<Choice>)> {
    let s = &m.settings;
    let choice = |name, meaning, chosen, effect| Choice {
        name,
        meaning,
        chosen,
        effect,
    };
    Some(match setting {
        "wrap_around" => (
            "Lists Wrap Around",
            [
                (
                    WrapAround::Off,
                    "Off",
                    "Stop at the first and last item in each list.",
                ),
                (
                    WrapAround::Menus,
                    "Menus Only",
                    "Wrap around in Home, Music and Settings only.",
                ),
                (
                    WrapAround::Everywhere,
                    "Everywhere",
                    "Wrap around in all lists, including your library.",
                ),
            ]
            .map(|(v, name, meaning)| {
                choice(name, meaning, s.wrap_around == v, Effect::SetWrapAround(v))
            })
            .into(),
        ),
        "artist_albums" => (
            "Artist's Albums",
            [
                (
                    ArtistAlbums::OldestFirst,
                    "Oldest First",
                    "Show the earliest releases first.",
                ),
                (
                    ArtistAlbums::NewestFirst,
                    "Newest First",
                    "Show the latest releases first.",
                ),
                (ArtistAlbums::Title, "A to Z", "By album title."),
            ]
            .map(|(v, name, meaning)| {
                choice(
                    name,
                    meaning,
                    s.artist_albums == v,
                    Effect::SetArtistAlbums(v),
                )
            })
            .into(),
        ),
        "haptics" => (
            "Haptics",
            [
                (Haptics::Off, "Off", "No vibration."),
                (Haptics::Light, "Light", "Vibrate lightly with each press."),
                (Haptics::Strong, "Strong", "Vibrate firmly with each press."),
            ]
            .map(|(v, name, meaning)| choice(name, meaning, s.haptics == v, Effect::SetHaptics(v)))
            .into(),
        ),
        "wheel_haptics" => (
            "Wheel Haptics",
            [
                (WheelHaptics::Off, "No buzz as the wheel turns."),
                (
                    WheelHaptics::Light,
                    "A light tick on each step through a list.",
                ),
                (
                    WheelHaptics::Medium,
                    "A medium tick on each step through a list.",
                ),
                (
                    WheelHaptics::Hard,
                    "A firm tick on each step through a list.",
                ),
            ]
            .map(|(v, meaning)| {
                choice(
                    v.label(),
                    meaning,
                    s.wheel_haptics == v,
                    Effect::SetWheelHaptics(v),
                )
            })
            .into(),
        ),
        _ => return None,
    })
}

/// The name of a picker setting's current choice, for its row.
fn current(m: &AppModel, setting: &str) -> &'static str {
    choices(m, setting)
        .and_then(|(_, all)| all.into_iter().find(|c| c.chosen))
        .map_or("", |c| c.name)
}

/// A picker: each choice checked when it is the setting, its meaning under the list.
fn picker(m: &AppModel, setting: &str) -> Page {
    let Some((_, all)) = choices(m, setting) else {
        return Page::default();
    };
    let meaning = all.get(m.navigation.focus).map(|c| c.meaning.to_owned());
    let mut page = Page::rows(
        all.iter()
            .enumerate()
            .map(|(i, c)| {
                row(c.name, &format!("{SET}{setting}:{i}"), "").with_kind(RowKind::Check(c.chosen))
            })
            .collect(),
    );
    page.status = meaning;
    page
}

/// Where a picker opens: on the current choice.
pub(crate) fn picker_focus(ui: &Ui, m: &AppModel, key: &str) -> usize {
    if let Some(filter) = key
        .strip_prefix("customize:")
        .filter(|f| parse(f).is_some())
    {
        return ui.button_page_focus(m, filter);
    }
    let setting = key.strip_prefix(CHOOSE).unwrap_or(key);
    choices(m, setting)
        .and_then(|(_, all)| all.iter().position(|c| c.chosen))
        .unwrap_or(0)
}

/// What Select on a picker's choice does.
pub(crate) fn chosen(m: &AppModel, key: &str) -> Option<Effect> {
    let (setting, index) = key.strip_prefix(SET)?.rsplit_once(':')?;
    let index: usize = index.parse().ok()?;
    choices(m, setting)?
        .1
        .into_iter()
        .nth(index)
        .map(|c| c.effect)
}

/// Whether a row key opens one of Customize's pages or pickers, and which filter.
pub(crate) fn opens(key: &str) -> Option<String> {
    key.strip_prefix("customize:")
        .map(str::to_owned)
        .or_else(|| key.starts_with(CHOOSE).then(|| key.to_owned()))
}
