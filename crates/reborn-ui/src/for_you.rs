//! For You (Music > For You, or on Home): the mixes made from what was played, and Music You Don't
//! Have. Its lists are Songs with a filter, as Most Played is; its other pages are Music with one,
//! so that an older version that restores the session still knows the screen.
use crate::pages::{row, Page};
use crate::{canvas::*, components, text, theme::*, Item, RowKind, Ui};
use reborn_core::{
    listening::{FOR_YOU, MIX},
    recommend::{Fetching, ForYou, Kind, Phase, Request, Suggestion},
    AppModel, Effect, Screen, Track,
};
use std::collections::HashMap;
use text::Face;

pub(crate) const PAGE: &str = "for_you";
/// Music You Don't Have, its four lists and one thing in them.
pub(crate) const OUTSIDE: &str = "for_you:outside";
const WISHES: &str = "for_you:wishes";
const ITEM: &str = "for_you:item:";
/// The rows' keys: a page of For You by its filter, and what is done there.
const OPEN: &str = "open:";
const TURN_ON: &str = "outside_on";
const WISH: &str = "outside_wish";
const DISMISS: &str = "outside_dismiss";
const HAVE: &str = "outside_have";
/// The menus' rows.
pub(crate) const START_MIX: &str = "start_mix";
pub(crate) const LESS: &str = "less_like_this";
/// Settings > Music & Storage > Listening History.
pub(crate) const HISTORY: &str = "listening_history";

/// The four lists of Music You Don't Have: (filter, title, the empty list's words).
const LISTS: [(&str, &str); 4] = [
    ("for_you:artist", "Artists"),
    ("for_you:album", "Albums"),
    ("for_you:song", "Songs"),
    (WISHES, "Wishlist"),
];

/// One of For You's own pages is on screen (its lists of songs are Songs').
pub(crate) fn on(m: &AppModel) -> bool {
    m.screen == Screen::Music && m.navigation.filter.starts_with(PAGE)
}
/// For You, one of its lists or its settings are on screen: the worker keeps them up to date.
pub fn showing(m: &AppModel) -> bool {
    on(m)
        || (m.screen == Screen::Tracks && m.navigation.filter.starts_with(FOR_YOU))
        || (m.screen == Screen::SettingsLibrary && m.navigation.filter == HISTORY)
}
/// The suggestion shown alone, with the code to scan.
pub(crate) fn item(m: &AppModel) -> Option<&Suggestion> {
    let key = m.navigation.filter.strip_prefix(ITEM).filter(|_| on(m))?;
    m.for_you.find(key)
}

/// Where songs stand in the library, by `Track::id`, in the order asked.
pub fn places(tracks: &[Track], ids: &[i64]) -> Vec<usize> {
    let mut at: HashMap<i64, Option<usize>> = ids.iter().map(|&id| (id, None)).collect();
    for (i, t) in tracks.iter().enumerate() {
        if let Some(place) = at.get_mut(&t.id).filter(|_| t.online) {
            *place = Some(i);
        }
    }
    ids.iter().filter_map(|id| *at.get(id)?).collect()
}

/// The title of one of For You's lists of songs; the worker may not have made it yet.
pub(crate) fn list_title(filter: &str) -> Option<&'static str> {
    Some(match filter.strip_prefix(FOR_YOU)? {
        "mix1" => "Daily Mix 1",
        "mix2" => "Daily Mix 2",
        "mix3" => "Daily Mix 3",
        "mix4" => "Daily Mix 4",
        "repeat" => "On Repeat",
        "rediscover" => "Rediscover",
        "new" => "Not Played Yet",
        _ => return None,
    })
}
pub(crate) fn list_songs(m: &AppModel, tracks: &[Track], filter: &str) -> Option<Vec<usize>> {
    let list = m.for_you.list(filter.strip_prefix(FOR_YOU)?);
    Some(list.map_or_else(Vec::new, |l| places(tracks, &l.songs)))
}
/// A list of For You without songs: not made yet, or gone.
pub(crate) fn empty_list(m: &AppModel) -> (&'static str, &'static str) {
    if m.for_you.phase == Phase::Ready {
        (
            "Not Enough to Go On",
            "Play more music and this list fills up.",
        )
    } else {
        MAKING
    }
}
const MAKING: (&str, &str) = ("Making Your Mixes…", "One moment.");

pub(crate) fn title(filter: &str) -> String {
    let list = LISTS.iter().find(|(f, _)| *f == filter);
    match (list, filter) {
        (Some((_, title)), _) => (*title).into(),
        (_, OUTSIDE) => "Music You Don't Have".into(),
        (_, filter) if filter.starts_with(ITEM) => "Suggestion".into(),
        _ => "For You".into(),
    }
}

pub(crate) fn page(ui: &Ui, m: &AppModel) -> Page {
    match m.navigation.filter.as_str() {
        PAGE => start(ui, m),
        OUTSIDE => outside(ui, m),
        WISHES => wishes(&m.for_you),
        filter if filter.starts_with(ITEM) => Page::rows(item_rows(m)),
        filter => {
            let kind = filter.strip_prefix("for_you:").and_then(Kind::parse);
            suggestions(ui, m, kind.unwrap_or_default())
        }
    }
}

fn start(ui: &Ui, m: &AppModel) -> Page {
    let mut rows: Vec<Item> = m
        .for_you
        .lists
        .iter()
        .map(|l| {
            row(
                &l.title,
                &format!("list:{FOR_YOU}{}", l.key),
                l.about.clone(),
            )
        })
        .collect();
    let empty = rows.is_empty();
    if ui.lastfm.reads {
        rows.push(row(
            "Music You Don't Have",
            &format!("{OPEN}{OUTSIDE}"),
            "Suggestions from Last.fm",
        ));
    }
    if !empty {
        return Page::rows(rows);
    }
    let (title, body) = match (m.for_you.phase, m.settings.learn) {
        (Phase::Idle | Phase::Making, _) => MAKING,
        (Phase::Ready, true) => (
            "Play Something First",
            "Your mixes appear here once the player knows what you like.",
        ),
        (Phase::Ready, false) => (
            "Not Learning",
            "Turn on Learn from What I Play in Settings, under Music & Storage.",
        ),
    };
    Page::hero(title, body).with_rows(rows)
}

/// What stands in the way of suggestions, if anything does.
fn obstacle(ui: &Ui, m: &AppModel) -> Option<Page> {
    if !ui.lastfm.reads {
        return Some(Page::hero(
            "Last.fm Isn't Available",
            "This version can't connect to Last.fm.",
        ));
    }
    (!m.settings.outside_music).then(|| {
        Page::hero(
            "Discover New Music",
            "Get suggestions for music that isn't on this player. The names of artists and songs \
             you like are sent to Last.fm.",
        )
        .with_rows(vec![row("Turn On", TURN_ON, "")])
    })
}
/// Why a list of suggestions is empty.
fn nothing(ui: &Ui, m: &AppModel) -> (&'static str, String) {
    match &m.for_you.fetching {
        Fetching::Running => ("Looking for Music…", "This can take a minute.".into()),
        Fetching::Failed(why) => (
            "No Suggestions Yet",
            format!("{why}. Open this page again later."),
        ),
        Fetching::Idle if m.for_you.phase != Phase::Ready => ("One Moment…", String::new()),
        Fetching::Idle if !ui.online() => (
            "Connect to Wi-Fi",
            "Suggestions come from Last.fm and stay on the player afterwards.".into(),
        ),
        Fetching::Idle => (
            "No Suggestions Yet",
            "Play more music, then look here again.".into(),
        ),
    }
}

fn outside(ui: &Ui, m: &AppModel) -> Page {
    let f = &m.for_you;
    if let Some(page) = obstacle(ui, m) {
        // The wishlist stays the listener's, with the suggestions off as well.
        return match f.wishes.is_empty() {
            true => page,
            false => {
                let rows = page.rows.iter().cloned().chain([wish_row(f)]).collect();
                page.with_rows(rows)
            }
        };
    }
    let counts = [f.artists.len(), f.albums.len(), f.songs.len()];
    if counts.iter().all(|n| *n == 0) && f.wishes.is_empty() {
        let (title, body) = nothing(ui, m);
        return Page::hero(title, &body);
    }
    let mut rows: Vec<Item> = LISTS
        .iter()
        .zip(counts)
        .map(|((filter, title), n)| {
            let words = match n {
                0 => String::new(),
                n => components::count(n, "suggestion", "suggestions"),
            };
            row(title, &format!("{OPEN}{filter}"), words)
        })
        .collect();
    rows.push(wish_row(f));
    Page::rows(rows)
}
fn wish_row(f: &ForYou) -> Item {
    let arrived = f.wishes.iter().filter(|w| w.arrived).count();
    let words = match (f.wishes.len(), arrived) {
        (0, _) => "Empty".to_owned(),
        (n, 0) => components::count(n, "item", "items"),
        (n, a) => format!(
            "{} · {a} on this player",
            components::count(n, "item", "items")
        ),
    };
    row("Wishlist", &format!("{OPEN}{WISHES}"), words)
}

fn suggestions(ui: &Ui, m: &AppModel, kind: Kind) -> Page {
    if let Some(page) = obstacle(ui, m) {
        return page;
    }
    let list = m.for_you.suggested(kind);
    if list.is_empty() {
        let (title, body) = nothing(ui, m);
        return Page::hero(title, &body);
    }
    let rows = list.iter().map(|s| match kind {
        Kind::Artist => item_row(s, s.why.clone()),
        Kind::Album | Kind::Song => item_row(s, s.artist.clone()),
    });
    Page::rows(rows.collect())
}
fn wishes(f: &ForYou) -> Page {
    if f.wishes.is_empty() {
        return Page::hero(
            "Your Wishlist Is Empty",
            "Open a suggestion and choose Add to Wishlist.",
        );
    }
    let rows = f.wishes.iter().map(|w| {
        let words = match (w.arrived, w.what.kind) {
            (true, _) => "On this player".to_owned(),
            (false, Kind::Artist) => "Artist".to_owned(),
            (false, Kind::Album) => format!("Album · {}", w.what.artist),
            (false, Kind::Song) => format!("Song · {}", w.what.artist),
        };
        item_row(&w.what, words)
    });
    Page::rows(rows.collect())
}
fn item_row(s: &Suggestion, words: String) -> Item {
    row(s.title(), &format!("{OPEN}{ITEM}{}", s.key()), words)
}
fn item_rows(m: &AppModel) -> Vec<Item> {
    let Some(what) = item(m) else {
        return vec![row("Back", "back", "")];
    };
    if m.for_you.wished(&what.key()) {
        return vec![row("Remove", WISH, ""), row("Back", "back", "")];
    }
    vec![
        row("Add to Wishlist", WISH, ""),
        row("Not Interested", DISMISS, ""),
        row("I Have This", HAVE, ""),
    ]
}

/// Settings > Music & Storage > Listening History.
pub(crate) fn history(ui: &Ui, m: &AppModel) -> Page {
    use reborn_core::recommend::Importing;
    let mut rows = vec![
        row("Learn from What I Play", "learn", "").with_kind(RowKind::Toggle(m.settings.learn))
    ];
    if ui.lastfm.reads {
        rows.push(
            row("Suggest New Music", "outside_music", "")
                .with_kind(RowKind::Toggle(m.settings.outside_music)),
        );
    }
    if ui.lastfm.reads && ui.lastfm.user.is_some() {
        let words = match &m.for_you.importing {
            Importing::Idle => String::new(),
            Importing::Running(0) => "Starting…".to_owned(),
            Importing::Running(n) => components::count(*n as usize, "play", "plays") + " read…",
            Importing::Done(n) => components::count(*n as usize, "play", "plays") + " imported",
            Importing::Failed(why) => why.clone(),
        };
        rows.push(row("Import from Last.fm", "lastfm_import", words));
    }
    let plays = components::count(m.for_you.plays as usize, "play", "plays");
    rows.push(row(
        "Clear Listening History…",
        "confirm:clear_history",
        plays,
    ));
    Page::rows(rows)
}

/// A settings row of For You, wherever it stands.
pub(crate) fn setting(m: &AppModel, key: &str) -> Option<Effect> {
    Some(Effect::ForYou(match key {
        "learn" => Request::SetLearn(!m.settings.learn),
        "outside_music" => Request::SetOutside(!m.settings.outside_music),
        "keep_playing" => Request::SetKeepPlaying(!m.settings.keep_playing),
        "lastfm_import" => Request::Import,
        TURN_ON => Request::SetOutside(true),
        _ => return None,
    }))
}

impl Ui {
    /// Select on one of For You's pages; `None`: another's row.
    pub(crate) fn select_for_you(&mut self, m: &mut AppModel, key: &str) -> Option<Effect> {
        if key == PAGE || key == HISTORY {
            let screen = match key {
                PAGE => Screen::Music,
                _ => Screen::SettingsLibrary,
            };
            Self::go(m, screen, key);
            return Some(Effect::None);
        }
        if !on(m) {
            return None;
        }
        if let Some(filter) = key.strip_prefix(OPEN) {
            Self::go(m, Screen::Music, filter);
            return Some(Effect::None);
        }
        let about = item(m).map(Suggestion::key)?;
        let request = match key {
            WISH if m.for_you.wished(&about) => Request::Unwish(about),
            // It stays on screen: the code is still to be scanned.
            WISH => return Some(Effect::ForYou(Request::Wish(about))),
            DISMISS => Request::Dismiss(about),
            HAVE => Request::Have(about),
            _ => return None,
        };
        Self::back(m);
        Some(Effect::ForYou(request))
    }

    /// Start Mix and Less Like This, for a song (`index`) or a group's row (`key`).
    pub(crate) fn mix_action(
        &mut self,
        m: &mut AppModel,
        tracks: &[Track],
        key: &str,
        menu_key: &str,
        index: Option<usize>,
    ) -> Option<Effect> {
        let request = match menu_key {
            LESS => Request::Less(index?),
            START_MIX => match index.and_then(|i| Some((i, tracks.get(i)?))) {
                Some((i, song)) => Request::StartMix {
                    seeds: vec![i],
                    name: crate::track_title(song).to_owned(),
                },
                None => Request::StartMix {
                    seeds: self.group_members(m, tracks, key),
                    name: Self::group_label(m, key),
                },
            },
            _ => return None,
        };
        Self::close_modal(m);
        Some(Effect::ForYou(request))
    }
}

/// Less Like This stands where For You chose the song: in its lists, and while a mix plays.
pub(crate) fn offers_less(m: &AppModel) -> bool {
    let made = |filter: &str| filter.starts_with(FOR_YOU);
    match m.screen {
        Screen::Tracks => made(&m.navigation.filter),
        Screen::NowPlaying => {
            m.current_entry_id()
                .is_some_and(|id| m.queue_similar.contains(&id))
                || m.queue_origin
                    .as_ref()
                    .is_some_and(|o| o.screen == Screen::Tracks && made(&o.filter))
        }
        _ => false,
    }
}
/// The page a queue came from can be opened: a mix has none.
pub(crate) fn has_page(filter: &str) -> bool {
    filter != MIX && list_title(filter).is_some()
}

/// The colour and sign of a row.
pub(crate) fn mark(key: &str) -> (u32, Icon) {
    let key = key.strip_prefix(OPEN).unwrap_or(key);
    let item = |kind: &str| key.strip_prefix(ITEM).is_some_and(|k| k.starts_with(kind));
    match key {
        PAGE => (0xFF6B8BFF, Icon::Heart),
        "list:for:repeat" => (0xFF5C7AFF, Icon::Repeat),
        "list:for:rediscover" => (0x6EA0FFFF, Icon::Refresh),
        "list:for:new" => (0xFFC14DFF, Icon::Star),
        key if key.starts_with("list:for:mix") => (0xA07BFFFF, Icon::Shuffle),
        OUTSIDE => (0x38C9B4FF, Icon::Globe),
        WISHES => (0xFF6FAEFF, Icon::Heart),
        TURN_ON => (0x5CCB7AFF, Icon::Check),
        "for_you:album" => (0xFF7A59FF, Icon::Vinyl),
        "for_you:song" => (0x38C9B4FF, Icon::Note),
        _ if item("album") => (0xFF7A59FF, Icon::Vinyl),
        _ if item("song") => (0x38C9B4FF, Icon::Note),
        _ => (0x6EA0FFFF, Icon::Person),
    }
}

/// The hint and the code of a suggestion: the player cannot play it, a phone can.
pub(crate) fn draw_item(
    c: &mut Canvas,
    ui: &Ui,
    m: &AppModel,
    what: &Suggestion,
    interactive: bool,
) {
    components::status_bar(c, ui, m, &title(&m.navigation.filter), true);
    let code = crate::qr::encode(what.page().as_bytes());
    let x = match &code {
        Some(code) => 24. + crate::views_settings::qr_code(c, code, 200.) + 20.,
        None => 28.,
    };
    let room = WIDTH - x - 20.;
    let mut y = 62.;
    let mut say = |c: &mut Canvas, words: &str, face: Face, tint: u32, lines: usize, step: f32| {
        for line in text::wrap(face, words, room, lines) {
            c.text(x, y, &line, face, tint);
            y += step;
        }
        y += 5.;
    };
    say(c, what.title(), Face::S17, color::TEXT, 2, 22.);
    if what.kind != Kind::Artist {
        say(c, &what.artist, Face::R13, color::TEXT, 1, 18.);
    }
    say(c, &what.why, Face::R13, color::MUTED, 2, 18.);
    let arrived = m
        .for_you
        .wishes
        .iter()
        .any(|w| w.arrived && w.what == *what);
    let hint = match (arrived, code.is_some()) {
        (true, _) => "This is on your player now.",
        (false, true) => {
            "Scan the code to hear it on your phone. To play it here, get the music and copy it to \
             the player."
        }
        (false, false) => {
            "Listen to it on another device. To play it here, get the music and copy it to the \
             player."
        }
    };
    say(c, hint, Face::R13, color::TEXT, 5, 18.);
    c.text_mid(
        x,
        HEIGHT - 74.,
        room,
        "Powered by AudioScrobbler",
        Face::R11,
        color::DIM,
    );
    let rows = item_rows(m);
    let focus = m.navigation.focus.min(rows.len().saturating_sub(1));
    let w = (WIDTH - 48. - 12. * (rows.len() as f32 - 1.)) / rows.len() as f32;
    for (i, row) in rows.iter().enumerate() {
        let at = 24. + i as f32 * (w + 12.);
        let on = interactive && i == focus;
        components::button(c, at, HEIGHT - 52., w, 36., &row.label, Face::S13, on);
    }
}

#[cfg(test)]
#[path = "for_you_tests.rs"]
mod tests;
