//! The shelves beside Music: Audiobooks, Podcasts and Videos, browsed alike (plan:
//! `docs/ui/REBORN-UNIFIED-BROWSING-PLAN.md`). Each opens on a start page (Continue, then its
//! views), has a folder view, and shows on every row where the listener is.
//!
//! The pages are `Screen::Audiobooks` and `Screen::Videos` with a navigation filter: older versions
//! read a session saved on any of them (they show their plain list). Podcasts are pages of
//! Audiobooks, "podcasts" and "podcasts:…".
use crate::{
    catalog::name_key,
    views_books::{self, length},
    Item, Ui,
};
use reborn_core::{
    books::{self, Book},
    AppModel, BookStart, Effect, MediaSource, Screen, Track,
};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
};

/// A row that opens a page of its shelf: this, then the page's filter.
pub(crate) const PAGE: &str = "shelf:";
/// The start page's first row: this, then the key of what goes on.
pub(crate) const CONTINUE: &str = "continue:";
/// The filter of Podcasts' start page.
pub(crate) const PODCASTS: &str = "podcasts";
/// Folder names (folded) that hold videos: Folders opens inside them.
const VIDEO_FOLDERS: [&str; 2] = ["videos", "video"];
/// Recently Added and Latest Episodes end here.
const RECENT_LEN: usize = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shelf {
    Books,
    Podcasts,
    Videos,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum View<'a> {
    Start,
    All,
    /// Series, or a podcast's shows.
    Groups,
    /// One series or show: its key and name.
    Group(&'a str, &'a str),
    Authors,
    Author(&'a str),
    Recent,
    Folders,
    Folder(&'a str),
}

/// The shelf page a screen and its filter stand for; an unknown filter is the start page.
pub(crate) fn parse(screen: Screen, filter: &str) -> Option<(Shelf, View<'_>)> {
    let (shelf, view) = match screen {
        Screen::Videos => (Shelf::Videos, filter),
        Screen::Audiobooks => match filter.strip_prefix(PODCASTS) {
            Some(rest) => (Shelf::Podcasts, rest.strip_prefix(':').unwrap_or("")),
            None => (Shelf::Books, filter),
        },
        _ => return None,
    };
    let view = match view {
        "all" => View::All,
        "series" => View::Groups,
        "authors" => View::Authors,
        "recent" => View::Recent,
        "folders" => View::Folders,
        _ => {
            if let Some((key, name)) = views_books::parse_series(view) {
                View::Group(key, name)
            } else if let Some(name) = view.strip_prefix("author:") {
                View::Author(name)
            } else if let Some(path) = view.strip_prefix("folder:") {
                View::Folder(path)
            } else {
                View::Start
            }
        }
    };
    Some((shelf, view))
}

/// The shelf page on screen.
pub(crate) fn of(m: &AppModel) -> Option<(Shelf, View<'_>)> {
    parse(m.screen, &m.navigation.filter)
}

pub(crate) fn is_start(m: &AppModel) -> bool {
    matches!(of(m), Some((_, View::Start)))
}
pub(crate) fn is_folders(m: &AppModel) -> bool {
    matches!(of(m), Some((_, View::Folders | View::Folder(_))))
}
/// A list of audiobooks, which Cover Flow shows as covers.
pub(crate) fn has_covers(m: &AppModel) -> bool {
    matches!(
        of(m),
        Some((
            Shelf::Books,
            View::All | View::Groups | View::Group(..) | View::Author(_) | View::Recent
        ))
    )
}
/// The lists in A to Z order, which a fast wheel steps through by letter.
pub(crate) fn lettered(m: &AppModel) -> bool {
    matches!(
        of(m),
        Some((Shelf::Videos, View::All) | (_, View::Authors | View::Folder(_)))
    )
}

impl Shelf {
    pub(crate) fn screen(self) -> Screen {
        match self {
            Self::Videos => Screen::Videos,
            Self::Books | Self::Podcasts => Screen::Audiobooks,
        }
    }
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Books => "Audiobooks",
            Self::Podcasts => "Podcasts",
            Self::Videos => "Videos",
        }
    }
    /// The navigation filter of one of its pages ("folders", "author:…").
    pub(crate) fn filter(self, page: &str) -> String {
        match self {
            Self::Podcasts => format!("{PODCASTS}:{page}"),
            Self::Books | Self::Videos => page.to_owned(),
        }
    }
    fn count(self, n: usize) -> String {
        match self {
            Self::Books => crate::components::count(n, "book", "books"),
            Self::Podcasts => crate::components::count(n, "episode", "episodes"),
            Self::Videos => crate::components::count(n, "video", "videos"),
        }
    }
    fn page_row(self, label: &str, page: &str, secondary: impl Into<String>) -> Item {
        Item::new(label, format!("{PAGE}{}", self.filter(page))).with_secondary(secondary)
    }
    /// Where the folder view starts for a file: inside the shelf's own folder, else at its storage.
    fn root(self, m: &AppModel, t: &Track) -> PathBuf {
        let own = match self {
            Self::Videos => books::named_folder(&t.path, &VIDEO_FOLDERS),
            Self::Books => books::shelf_folder(&t.path, false),
            Self::Podcasts => books::shelf_folder(&t.path, true),
        };
        match own {
            Some(at) => t.path.components().take(at + 1).collect(),
            None => m
                .sources
                .iter()
                .find(|s| s.id == t.source_id)
                .map_or_else(|| PathBuf::from("/"), |s| s.root.clone()),
        }
    }
}

/// The title of a shelf page.
pub(crate) fn title(m: &AppModel, screen: Screen, filter: &str) -> String {
    let Some((shelf, view)) = parse(screen, filter) else {
        return String::new();
    };
    match (shelf, view) {
        (_, View::Start) => shelf.name().into(),
        (Shelf::Videos, View::All) => "All Videos".into(),
        (Shelf::Podcasts, View::All | View::Recent) => "Latest Episodes".into(),
        (_, View::All) => "Books".into(),
        (Shelf::Podcasts, View::Groups) => "Shows".into(),
        (_, View::Groups) => "Series".into(),
        (_, View::Group(_, name)) => name.into(),
        (_, View::Authors) => "Authors".into(),
        (_, View::Author(name)) => crate::display_or_unknown(name).into(),
        (_, View::Recent) => "Recently Added".into(),
        (_, View::Folders) => "Folders".into(),
        (_, View::Folder(path)) => crate::folder_name(m, path),
    }
}

/// What an empty shelf says and where its files go.
pub(crate) fn empty_copy(shelf: Shelf) -> (&'static str, &'static str) {
    match shelf {
        Shelf::Books => (
            "No Audiobooks Yet",
            "Copy them to a folder named Audiobooks on Internal Storage or the SD card.",
        ),
        Shelf::Podcasts => (
            "No Podcasts Yet",
            "Copy episodes to a folder named Podcasts, with a folder for each show.",
        ),
        Shelf::Videos => (
            "No Videos Yet",
            "Copy them to a folder named Videos on Internal Storage or the SD card.",
        ),
    }
}

// ------------------------------------------------------------------------------------ videos

/// Every film of the library by title, numbers in number order.
pub(crate) fn films(tracks: &[Track]) -> Vec<usize> {
    let mut films = online_films(tracks);
    films.sort_by_cached_key(|&i| name_key(crate::track_title(&tracks[i])));
    films
}
fn online_films(tracks: &[Track]) -> Vec<usize> {
    (0..tracks.len())
        .filter(|&i| tracks[i].online && tracks[i].is_video())
        .collect()
}
fn newest_films(tracks: &[Track]) -> Vec<usize> {
    let mut films = online_films(tracks);
    films.sort_by_key(|&i| std::cmp::Reverse(tracks[i].arrival()));
    films.truncate(RECENT_LEN);
    films
}
/// The films that lie beside `index`, in the folder's order: what Next and Previous follow for one
/// played from elsewhere (Continue, the search).
pub(crate) fn film_neighbours(tracks: &[Track], index: usize) -> Vec<usize> {
    let folder = tracks[index].path.parent();
    let mut films: Vec<usize> = online_films(tracks)
        .into_iter()
        .filter(|&i| tracks[i].path.parent() == folder && tracks[i].video_playable())
        .collect();
    films.sort_by_cached_key(|&i| name_key(&tracks[i].filename));
    films
}

fn film_path(t: &Track) -> std::borrow::Cow<'_, str> {
    t.path.to_string_lossy()
}

/// A film's line: how much is left, that it was watched, that it cannot play, else `new`.
pub(crate) fn film_status(m: &AppModel, t: &Track, new: &str) -> String {
    let films = &m.library.films;
    if !t.video_playable() {
        crate::views_videos::unplayable_note(t)
    } else if let Some(at) = films.place(&film_path(t)) {
        format!("{} left", length(t.duration_ms.saturating_sub(at)))
    } else if films.watched(&film_path(t)) {
        "Watched".into()
    } else {
        new.to_owned()
    }
}

/// The film's folder as a new film's line says it (nothing for one directly in Videos).
fn film_folder(m: &AppModel, t: &Track) -> String {
    let folder = t.path.parent().unwrap_or(Path::new(""));
    if folder == Shelf::Videos.root(m, t) {
        return String::new();
    }
    folder
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub(crate) fn film_item(m: &AppModel, tracks: &[Track], i: usize, in_folder: bool) -> Item {
    let t = &tracks[i];
    let new = if in_folder {
        String::new()
    } else {
        film_folder(m, t)
    };
    let mut item = Item::new(crate::track_title(t), format!("track:{i}"))
        .with_secondary(film_status(m, t, &new));
    item.art = Some(i);
    item.progress = m
        .library
        .films
        .place(&film_path(t))
        .map(|at| per_mille(at, t.duration_ms));
    item
}

pub(crate) fn per_mille(done: u64, total: u64) -> u16 {
    (done.saturating_mul(1000))
        .checked_div(total)
        .map_or(0, |p| p.min(1000) as u16)
}

/// The film to go on with: the one last left in the middle.
fn unfinished_film(m: &AppModel, tracks: &[Track]) -> Option<usize> {
    let films = &m.library.films;
    if films.places.is_empty() {
        return None;
    }
    online_films(tracks)
        .into_iter()
        .filter(|&i| tracks[i].video_playable() && films.place(&film_path(&tracks[i])).is_some())
        .max_by_key(|&i| films.updated(&film_path(&tracks[i])))
}

fn video_rows(m: &AppModel, tracks: &[Track], view: View) -> Vec<Item> {
    let items = |list: Vec<usize>, in_folder| -> Vec<Item> {
        list.into_iter()
            .map(|i| film_item(m, tracks, i, in_folder))
            .collect()
    };
    match view {
        View::Start => {
            let films = films(tracks);
            if films.is_empty() {
                return vec![];
            }
            let mut rows = vec![];
            if let Some(i) = unfinished_film(m, tracks) {
                let t = &tracks[i];
                let left = film_status(m, t, "");
                let mut row = Item::new("Continue", format!("{CONTINUE}track:{i}"))
                    .with_secondary(format!("{} · {left}", crate::track_title(t)));
                row.art = Some(i);
                rows.push(row);
            }
            rows.push(Shelf::Videos.page_row(
                "All Videos",
                "all",
                Shelf::Videos.count(films.len()),
            ));
            rows.push(Shelf::Videos.page_row("Folders", "folders", ""));
            rows.push(Shelf::Videos.page_row("Recently Added", "recent", ""));
            rows
        }
        View::Recent => items(newest_films(tracks), false),
        View::Folders | View::Folder(_) => {
            let entries = online_films(tracks)
                .into_iter()
                .map(|i| {
                    let t = &tracks[i];
                    Entry {
                        root: Shelf::Videos.root(m, t),
                        dir: t.path.parent().unwrap_or(Path::new("/")).to_path_buf(),
                        sort: t.filename.clone(),
                        item: film_item(m, tracks, i, true),
                    }
                })
                .collect();
            folder_rows(m, Shelf::Videos, view, entries)
        }
        _ => items(films(tracks), false),
    }
}

// ------------------------------------------------------------------------------ folder view

/// A file of a shelf (or a book's folder) in the folder view.
struct Entry {
    root: PathBuf,
    dir: PathBuf,
    sort: String,
    item: Item,
}

/// A folder as Music's Folders shows it: its folders with how much they hold, then its files, both
/// by name. The first page puts both storages' folders together (Y2Reborn #305).
fn folder_rows(m: &AppModel, shelf: Shelf, view: View, entries: Vec<Entry>) -> Vec<Item> {
    let mut folders: BTreeMap<PathBuf, usize> = BTreeMap::new();
    let mut files: Vec<(String, Item)> = vec![];
    for e in entries {
        let base = match view {
            View::Folder(path) => PathBuf::from(path),
            // A book whose folder is the storage itself stands beside it, not above.
            _ if !e.dir.starts_with(&e.root) => e.dir.clone(),
            _ => e.root,
        };
        let Ok(below) = e.dir.strip_prefix(&base) else {
            continue;
        };
        match below.components().next() {
            Some(child) => *folders.entry(base.join(child)).or_default() += 1,
            None => files.push((e.sort, e.item)),
        }
    }
    let name = |p: &Path| {
        p.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    };
    let mut folders: Vec<(String, PathBuf, usize)> = folders
        .into_iter()
        .map(|(path, n)| (name(&path), path, n))
        .collect();
    folders.sort_by_cached_key(|(name, path, _)| (name_key(name), path.clone()));
    let folded: Vec<String> = folders
        .iter()
        .map(|(n, ..)| reborn_core::sort::fold(n))
        .collect();
    let mut rows: Vec<Item> = folders
        .iter()
        .enumerate()
        .map(|(at, (name, path, n))| {
            let mut detail = shelf.count(*n);
            // The same name on both storages: which one it is.
            if folded.iter().filter(|f| **f == folded[at]).count() > 1 {
                if let Some(storage) = storage_name(m, path) {
                    detail = format!("{detail} · {storage}");
                }
            }
            shelf.page_row(name, &format!("folder:{}", path.display()), detail)
        })
        .collect();
    files.sort_by_cached_key(|(sort, _)| name_key(sort));
    rows.extend(files.into_iter().map(|(_, item)| item));
    rows
}

fn storage_name(m: &AppModel, path: &Path) -> Option<&'static str> {
    let source = m.sources.iter().find(|s| path.starts_with(&s.root))?;
    Some(match source.kind {
        MediaSource::Internal => "Internal Storage",
        MediaSource::SdCard(_) => "SD Card",
    })
}

// -------------------------------------------------------------------- audiobooks and podcasts

/// "Dune · 58 h left": what Continue goes on with.
pub(crate) fn continue_line(m: &AppModel, tracks: &[Track], b: &Book) -> String {
    match views_books::left(m, tracks, b) {
        Some(left) => format!("{} · {left}", b.title),
        None => b.title.clone(),
    }
}

fn book_shelf_rows(ui: &Ui, m: &AppModel, tracks: &[Track], shelf: Shelf, view: View) -> Vec<Item> {
    let podcast = shelf == Shelf::Podcasts;
    let mut all = ui.books(tracks);
    all.retain(|b| b.podcast == podcast);
    let items = |list: Vec<&Book>| -> Vec<Item> {
        list.into_iter()
            .map(|b| views_books::book_item(m, tracks, b))
            .collect()
    };
    match view {
        View::Start => start_rows(m, tracks, shelf, &all),
        View::Groups if podcast => shows(m, tracks, &all),
        View::Groups => views_books::series_rows(tracks, &all),
        View::Group(key, _) if podcast => {
            let mut list = books::episodes(&all, tracks, key);
            // What was begun first, as Audiobooks does; the rest stays newest first.
            list.sort_by_key(|b| views_books::standing(m, tracks, b).0 != 0);
            list.into_iter()
                .map(|b| {
                    let mut item = views_books::book_item(m, tracks, b);
                    // The page names the show: a new episode's line is its length.
                    if views_books::standing(m, tracks, b).0 == 1 {
                        item.secondary = length(b.duration_ms);
                    }
                    item
                })
                .collect()
        }
        View::Group(key, _) => items(books::series_books(&all, key)),
        View::Authors => authors(tracks, &all),
        View::Author(name) => items(all.iter().filter(|b| b.author == name).collect()),
        View::All if podcast => recent(tracks, &all, items),
        View::Recent => recent(tracks, &all, items),
        View::Folders | View::Folder(_) => {
            let entries = all
                .iter()
                .map(|b| Entry {
                    root: shelf.root(m, &tracks[b.parts[0]]),
                    dir: b.place.clone(),
                    sort: b.title.clone(),
                    item: views_books::book_item(m, tracks, b),
                })
                .collect();
            folder_rows(m, shelf, view, entries)
        }
        View::All => views_books::book_rows(m, tracks, &all),
    }
}

fn recent(tracks: &[Track], all: &[Book], items: impl Fn(Vec<&Book>) -> Vec<Item>) -> Vec<Item> {
    let mut list: Vec<&Book> = all.iter().collect();
    books::newest_first(&mut list, tracks);
    list.truncate(RECENT_LEN);
    items(list)
}

/// The book or episode last listened to and not finished.
fn unfinished<'a>(m: &AppModel, tracks: &[Track], all: &'a [Book]) -> Option<&'a Book> {
    all.iter()
        .map(|b| (views_books::standing(m, tracks, b), b))
        .filter(|((group, _), _)| *group == 0)
        .max_by_key(|((_, heard), _)| *heard)
        .map(|(_, b)| b)
}

fn start_rows(m: &AppModel, tracks: &[Track], shelf: Shelf, all: &[Book]) -> Vec<Item> {
    if all.is_empty() {
        return vec![];
    }
    let mut rows = vec![];
    if let Some(b) = unfinished(m, tracks, all) {
        let mut row = Item::new("Continue", format!("{CONTINUE}book:{}", b.key))
            .with_secondary(continue_line(m, tracks, b));
        row.art = b.art;
        rows.push(row);
    }
    let groups = {
        let keys: std::collections::BTreeSet<&str> = all
            .iter()
            .filter_map(|b| b.series.as_ref().map(|s| s.key.as_str()))
            .collect();
        keys.len()
    };
    if shelf == Shelf::Podcasts {
        rows.push(shelf.page_row(
            "Shows",
            "series",
            crate::components::count(groups, "show", "shows"),
        ));
        rows.push(shelf.page_row("Latest Episodes", "recent", shelf.count(all.len())));
        rows.push(shelf.page_row("Folders", "folders", ""));
        return rows;
    }
    rows.push(shelf.page_row("Books", "all", shelf.count(all.len())));
    if groups > 0 && m.settings.audiobook_series {
        rows.push(shelf.page_row(
            "Series",
            "series",
            crate::components::count(groups, "series", "series"),
        ));
    }
    let names = authors(tracks, all).len();
    if all.iter().any(|b| !b.author.is_empty()) {
        rows.push(shelf.page_row(
            "Authors",
            "authors",
            crate::components::count(names, "author", "authors"),
        ));
    }
    rows.push(shelf.page_row("Folders", "folders", ""));
    rows.push(shelf.page_row("Recently Added", "recent", ""));
    rows
}

/// The authors A to Z, each with how many books; books without one last.
fn authors(tracks: &[Track], all: &[Book]) -> Vec<Item> {
    let mut by_name: BTreeMap<&str, (usize, Option<usize>)> = BTreeMap::new();
    for b in all {
        let entry = by_name.entry(&b.author).or_default();
        entry.0 += 1;
        entry.1 = books::better_cover(tracks, entry.1, b.art);
    }
    let mut names: Vec<_> = by_name.into_iter().collect();
    names.sort_by_cached_key(|(name, _)| (name.is_empty(), name_key(name)));
    names
        .into_iter()
        .map(|(name, (n, art))| {
            let label = if name.is_empty() {
                "Unknown Author"
            } else {
                name
            };
            let mut row =
                Shelf::Books.page_row(label, &format!("author:{name}"), Shelf::Books.count(n));
            row.art = art;
            row
        })
        .collect()
}

/// The shows A to Z, each with how many episodes and how many of them are new.
fn shows(m: &AppModel, tracks: &[Track], all: &[Book]) -> Vec<Item> {
    let mut by_key: BTreeMap<&str, (&str, usize, usize, Option<usize>)> = BTreeMap::new();
    for b in all {
        let Some(show) = &b.series else { continue };
        let entry = by_key
            .entry(&show.key)
            .or_insert((show.name.as_str(), 0, 0, None));
        entry.1 += 1;
        entry.2 += usize::from(views_books::standing(m, tracks, b).0 == 1);
        entry.3 = books::better_cover(tracks, entry.3, b.art);
    }
    let mut shows: Vec<_> = by_key.into_iter().collect();
    shows.sort_by_cached_key(|(_, (name, ..))| name_key(name));
    shows
        .into_iter()
        .map(|(key, (name, n, new, art))| {
            let episodes = Shelf::Podcasts.count(n);
            let line = match new {
                0 => episodes,
                new => format!("{episodes} · {new} new"),
            };
            let page = format!("{}{key}\u{1f}{name}", views_books::SERIES);
            let mut row = Shelf::Podcasts.page_row(name, &page, line);
            row.art = art;
            row
        })
        .collect()
}

// ---------------------------------------------------------------------------- the rows, kept

/// What a shelf page's rows were made from: the library, the page, everything's progress, how many
/// files' chapters are known and the playing book.
#[derive(PartialEq)]
pub(crate) struct Stamp {
    library: (usize, usize),
    screen: Screen,
    filter: String,
    series: bool,
    shelf: books::Shelf,
    films: u64,
    chapters: usize,
    playing: Option<String>,
}

/// A shelf page's rows with what they were made from.
pub(crate) type RowsCache = (Stamp, Vec<Item>);

impl Ui {
    /// The rows of the shelf page on screen, built again only when what they show changed; the
    /// playing book's place moves with the sound, so its row is refreshed.
    pub(crate) fn with_shelf_rows<R>(
        &self,
        m: &AppModel,
        tracks: &[Track],
        read: impl FnOnce(&[Item]) -> R,
    ) -> R {
        let library = crate::library_stamp(tracks);
        let playing = m.book.as_ref().map(|l| l.key.as_str());
        let fresh = matches!(&*self.shelf_rows.borrow(), Some((s, _))
            if s.library == library
                && s.screen == m.screen
                && s.filter == m.navigation.filter
                && s.series == m.settings.audiobook_series
                && s.films == m.library.films.generation
                && s.chapters == m.library.chapters.len()
                && s.playing.as_deref() == playing
                && s.shelf == m.library.shelf);
        if !fresh {
            let rows = match of(m) {
                Some((Shelf::Videos, view)) => video_rows(m, tracks, view),
                Some((shelf, view)) => book_shelf_rows(self, m, tracks, shelf, view),
                None => vec![],
            };
            let stamp = Stamp {
                library,
                screen: m.screen,
                filter: m.navigation.filter.clone(),
                series: m.settings.audiobook_series,
                shelf: m.library.shelf.clone(),
                films: m.library.films.generation,
                chapters: m.library.chapters.len(),
                playing: playing.map(str::to_owned),
            };
            *self.shelf_rows.borrow_mut() = Some((stamp, rows));
        } else if let Some(key) = playing {
            self.follow_playing_book(m, tracks, key);
        }
        let cache = self.shelf_rows.borrow();
        read(cache.as_ref().map_or(&[][..], |(_, rows)| rows.as_slice()))
    }

    fn follow_playing_book(&self, m: &AppModel, tracks: &[Track], key: &str) {
        let mut cache = self.shelf_rows.borrow_mut();
        let Some((_, rows)) = cache.as_mut() else {
            return;
        };
        let is = |r: &Item, prefix: &str| r.key.strip_prefix(prefix) == Some(key);
        let Some(row) = rows
            .iter_mut()
            .find(|r| is(r, "book:") || is(r, "continue:book:"))
        else {
            return;
        };
        // Every count and window of a frame comes here: the book is read where it is kept, not
        // copied.
        self.with_books(tracks, |books| {
            let Some(book) = books.iter().find(|b| b.key == key) else {
                return;
            };
            if row.key.starts_with(CONTINUE) {
                row.secondary = continue_line(m, tracks, book);
            } else {
                row.secondary = views_books::status(m, tracks, book);
                row.progress = views_books::done(m, tracks, book);
            }
        });
    }
}

// ------------------------------------------------------------------------------ what rows do

impl Ui {
    /// Select on a row of a shelf page that opens a page or goes on with something.
    pub(crate) fn shelf_select(
        &mut self,
        m: &mut AppModel,
        tracks: &[Track],
        key: &str,
    ) -> Option<Effect> {
        if key == PODCASTS {
            Self::go(m, Screen::Audiobooks, PODCASTS);
            return Some(Effect::None);
        }
        if let Some(page) = key.strip_prefix(PAGE) {
            let screen = of(m)?.0.screen();
            Self::go(m, screen, page);
            return Some(Effect::None);
        }
        let key = key.strip_prefix(CONTINUE)?;
        if let Some(book) = key.strip_prefix("book:") {
            Self::go(m, Screen::NowPlaying, "");
            return Some(Effect::PlayBook(book.to_owned(), BookStart::Resume));
        }
        Some(self.play_track(m, tracks, key))
    }

    /// Play a film with the films around it: the list it stands in, or its folder's when it was
    /// chosen elsewhere (Continue, the search). Next and Previous go to the film below and above,
    /// never to a song (#128).
    pub(crate) fn play_film(&self, m: &AppModel, tracks: &[Track], index: usize) -> Effect {
        let listed = if m.screen == Screen::Videos {
            self.with_shelf_rows(m, tracks, |rows| {
                rows.iter()
                    .filter_map(|r| r.key.strip_prefix("track:")?.parse().ok())
                    .filter(|&i| tracks.get(i).is_some_and(Track::video_playable))
                    .collect::<Vec<usize>>()
            })
        } else {
            vec![]
        };
        let (members, origin) = if listed.contains(&index) {
            (listed, crate::page_origin(m))
        } else {
            let folder = tracks[index].path.parent().unwrap_or(Path::new("/"));
            let origin = reborn_core::QueueOrigin {
                screen: Screen::Videos,
                filter: format!("folder:{}", folder.display()),
            };
            (film_neighbours(tracks, index), Some(origin))
        };
        let source = origin
            .as_ref()
            .map_or_else(String::new, |o| title(m, o.screen, &o.filter));
        Effect::PlayCollection {
            selected: index,
            members,
            shuffle: reborn_core::ShuffleMode::Off,
            source,
            origin,
        }
    }

    /// A film's hold menu, on its row or while it plays.
    pub(crate) fn film_action(
        &mut self,
        m: &mut AppModel,
        tracks: &[Track],
        source_key: &str,
        action: &str,
    ) -> Effect {
        let index = if m.screen == Screen::NowPlaying {
            self.current_index(m, tracks)
        } else {
            source_key
                .strip_prefix("track:")
                .and_then(|i| i.parse().ok())
        };
        let Some((index, film)) = index.and_then(|i| Some((i, tracks.get(i)?))) else {
            return Effect::None;
        };
        let path = film_path(film).into_owned();
        match action {
            "film_play" => self.play_track(m, tracks, &format!("track:{index}")),
            "film_restart" if m.screen == Screen::NowPlaying => Effect::SeekTo(0),
            "film_restart" => {
                // Its place goes first: the film then starts as a new one, also when it is the
                // one playing.
                m.library.films.forget(&path);
                let effect = self.play_film(m, tracks, index);
                Self::go(m, Screen::NowPlaying, "");
                effect
            }
            "film_folder" => {
                let folder = film.path.parent().unwrap_or(Path::new("/"));
                let filter = Shelf::Videos.filter(&format!("folder:{}", folder.display()));
                self.go_to_row(
                    m,
                    tracks,
                    Screen::Videos,
                    &filter,
                    &format!("track:{index}"),
                );
                Effect::None
            }
            "film_watched" => {
                let watched = !m.library.films.watched(&path);
                Effect::SetFilmWatched(path, watched)
            }
            "film_forget" => Effect::ForgetFilm(path),
            _ => Effect::None,
        }
    }

    /// Go to Author, Go to Show or Go to Folder of a book, with the book chosen there.
    pub(crate) fn go_to_book_place(
        &mut self,
        m: &mut AppModel,
        tracks: &[Track],
        key: &str,
        place: &str,
    ) -> Effect {
        let Some(book) = self.book(tracks, key) else {
            return Effect::None;
        };
        let shelf = if book.podcast {
            Shelf::Podcasts
        } else {
            Shelf::Books
        };
        let page = match (&book.series, place) {
            (_, "folder") => format!("folder:{}", book.place.display()),
            (Some(show), _) if book.podcast => views_books::series_filter(show),
            _ => format!("author:{}", book.author),
        };
        let row = format!("book:{key}");
        self.go_to_row(m, tracks, shelf.screen(), &shelf.filter(&page), &row);
        Effect::None
    }

    /// Open a page with the row `key` chosen.
    fn go_to_row(
        &mut self,
        m: &mut AppModel,
        tracks: &[Track],
        screen: Screen,
        filter: &str,
        key: &str,
    ) {
        Self::go(m, screen, filter);
        let row = self.with_shelf_rows(m, tracks, |rows| rows.iter().position(|r| r.key == key));
        if let Some(row) = row {
            // From where the list opened: its top, or the row it remembers (Y2Reborn #284).
            let from = m.navigation.focus as i32;
            self.move_focus(m, tracks, row as i32 - from);
        }
    }
}
