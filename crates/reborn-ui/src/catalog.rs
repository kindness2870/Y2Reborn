//! Cached ordered row identities, rebuilt on catalog/route change, not wheel ticks.
use crate::{album_filter, display_or_unknown, track_matches, Item};
use reborn_core::{
    sort::{sort_key, SortAs},
    AppModel, Screen, Track,
};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;
/// A genre's cover track, its albums, its song count and whether the cover
/// track has artwork.
type GenreStats<'a> = (usize, BTreeSet<(&'a str, &'a str)>, usize, bool);
#[derive(Clone)]
pub enum Row {
    Track(usize),
    /// A track on its album's own page; the artist line is redundant there.
    AlbumTrack(usize),
    /// A song among search results: its album too, to tell versions apart.
    SearchSong(usize),
    /// An album among search results (a track of it).
    SearchAlbum(usize),
    /// A song in Folders, named by its file (Beta 8.39).
    FolderTrack(usize),
    Item(Item),
}

/// What a row of the search page is: the field, a section heading, Play All,
/// a section's See All or a result.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchKind {
    Field,
    Heading,
    PlayAll,
    SeeAll,
    Result,
}

/// Keys of the search page's own rows.
pub const SEARCH_FIELD: &str = "search_edit";
/// Artists' filter for the album artists beside everyone (Y2Linux #86).
pub(crate) const ALBUM_ARTISTS: &str = "album_artists";
/// What a favorite artist's line starts with.
pub(crate) const FAVORITE: &str = "Favorite · ";
pub const SEARCH_PLAY_ALL: &str = "search_play_all";
/// "See All 24 Songs": `search_all:songs` opens that section alone (#44).
pub const SEARCH_SEE_ALL: &str = "search_all:";
pub(crate) const HEADING: &str = "heading:";
/// Results each section shows on the whole search page; See All shows the rest.
pub const SECTION_PREVIEW: usize = 4;

/// A kind of search result, in the order the page lists them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Artists,
    Albums,
    Playlists,
    Audiobooks,
    Podcasts,
    Videos,
    Songs,
}
impl Section {
    pub fn key(self) -> &'static str {
        match self {
            Self::Artists => "artists",
            Self::Albums => "albums",
            Self::Playlists => "playlists",
            Self::Audiobooks => "audiobooks",
            Self::Podcasts => "podcasts",
            Self::Videos => "videos",
            Self::Songs => "songs",
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Artists => "Artists",
            Self::Albums => "Albums",
            Self::Playlists => "Playlists",
            Self::Audiobooks => "Audiobooks",
            Self::Podcasts => "Podcasts",
            Self::Videos => "Videos",
            Self::Songs => "Songs",
        }
    }
    fn parse(key: &str) -> Option<Self> {
        [
            Self::Artists,
            Self::Albums,
            Self::Playlists,
            Self::Audiobooks,
            Self::Podcasts,
            Self::Videos,
            Self::Songs,
        ]
        .into_iter()
        .find(|s| s.key() == key)
    }
}

/// The search page's filter: what was typed and, after U+1F, the section
/// shown alone ("love\u{1f}songs", from See All).
pub fn search_parts(filter: &str) -> (&str, Option<Section>) {
    match filter.split_once('\u{1f}') {
        Some((query, section)) => (query, Section::parse(section)),
        None => (filter, None),
    }
}
impl Row {
    pub fn item(&self, tracks: &[Track]) -> Item {
        match self {
            Self::Track(i) => track_item(*i, &tracks[*i]),
            Self::AlbumTrack(i) => {
                let mut item = track_item(*i, &tracks[*i]);
                item.secondary.clear();
                item
            }
            Self::SearchSong(i) => {
                let t = &tracks[*i];
                let mut item = track_item(*i, t);
                if !t.album.is_empty() {
                    item.secondary = format!("{} · {}", item.secondary, t.album);
                }
                item
            }
            Self::SearchAlbum(i) => {
                let t = &tracks[*i];
                album_item(&t.album, &t.album_artist, *i, t, t.year)
            }
            Self::FolderTrack(i) => file_item(*i, &tracks[*i]),
            Self::Item(i) => i.clone(),
        }
    }
    pub fn track(&self) -> Option<usize> {
        match self {
            Self::Track(i) | Self::AlbumTrack(i) | Self::SearchSong(i) | Self::FolderTrack(i) => {
                Some(*i)
            }
            Self::SearchAlbum(_) | Self::Item(_) => None,
        }
    }
    /// The row's part of the search page, without making its item.
    pub fn search_kind(&self) -> SearchKind {
        match self {
            Self::Item(i) if i.key == SEARCH_FIELD => SearchKind::Field,
            Self::Item(i) if i.key == SEARCH_PLAY_ALL => SearchKind::PlayAll,
            Self::Item(i) if i.key.starts_with(SEARCH_SEE_ALL) => SearchKind::SeeAll,
            Self::Item(i) if i.key.starts_with(HEADING) => SearchKind::Heading,
            _ => SearchKind::Result,
        }
    }
}
#[derive(Default)]
pub struct Catalog {
    stamp: Option<Stamp>,
    /// Shared with `whole` for a whole-library list: Songs opened again shows the kept rows, not
    /// a copy of 120 000 of them.
    pub rows: Rc<Vec<Row>>,
    /// The letter each row files under, read when a letter jump first
    /// passes it (#30); cleared with the rows.
    letters: Vec<Option<char>>,
    /// An album's or artist's songs, length and year, as its page's header says them.
    pub(crate) detail: String,
    /// The search page: what it found ("2 artists · 9 songs", or "No
    /// matches") and how many results that is.
    pub summary: String,
    pub found: usize,
    /// Folded names for the library search (kept across routes).
    pub index: crate::search::Index,
    /// Every song the search found, in its order: Play All and a song's
    /// queue take them all, not only the few the page shows.
    pub search_songs: Vec<usize>,
    /// The playlists as Playlists lists them, for the search (#44), and the
    /// playlists' generation they were made from.
    pub playlists: Vec<Item>,
    pub playlists_generation: Option<u64>,
    /// Every folder's songs and folders, made once per library.
    pub(crate) folders: crate::folders::FolderIndex,
    /// The whole-library lists (Songs, Albums, Artists, Genres) as last
    /// built for this library: opening one again does not sort 120 000
    /// songs again (Beta 8.39).
    whole: Vec<(WholeKey, Rc<Vec<Row>>)>,
}
/// What the rows were built from: the library, the screen and its filter, who Artists lists
/// and how albums are ordered (Albums, and within an artist, Y2Reborn #75).
type Stamp = (
    usize,
    usize,
    Screen,
    String,
    Sorting,
    // The play history, for the lists made from it (Recently Played, Most Played): no other
    // list changes when a song is counted.
    Option<u64>,
);
/// A whole-library list: the library, the screen, who Artists lists and how
/// Albums orders them.
type WholeKey = ((usize, usize), Screen, Sorting);
/// The settings the lists are made with.
#[derive(Clone, Debug, PartialEq)]
struct Sorting {
    artists_list: reborn_core::ArtistsList,
    album_order: reborn_core::AlbumOrder,
    artist_albums: reborn_core::ArtistAlbums,
    genres_by_size: bool,
    articles: bool,
    hide_play_rows: bool,
    favorites: Vec<String>,
}
impl Sorting {
    fn of(s: &reborn_core::Settings) -> Self {
        Self {
            artists_list: s.artists_list,
            album_order: s.album_order,
            artist_albums: s.artist_albums,
            genres_by_size: s.genres_by_size,
            articles: s.sort_articles,
            hide_play_rows: s.hide_play_rows,
            favorites: s.favorite_artists.clone(),
        }
    }
}
impl Catalog {
    /// The search page (Beta 8.32): the field, then each kind of result
    /// under its heading — artists, albums, playlists, audiobooks, podcasts, videos, then songs
    /// with Play All. Each section shows its first results and See All; See
    /// All shows one section whole (#44). The keyboard's preview shows the
    /// first results of these rows.
    fn search_rows(&mut self, m: &AppModel, tracks: &[Track]) {
        let (query, only) = search_parts(&m.navigation.filter);
        let results = self.index.search(tracks, query);
        // Audiobooks and playlists by name, matched as music is: every typed
        // word begins a word (they are not among the songs).
        let folded = reborn_core::sort::fold(query);
        let named =
            |name: &str| crate::search::words_match(&folded, &reborn_core::sort::fold(name));
        let blank = folded.trim().is_empty();
        let books: Vec<reborn_core::books::Book> = if blank {
            vec![]
        } else {
            reborn_core::books::books(tracks)
                .into_iter()
                .filter(|b| named(&format!("{} {}", b.title, b.author)))
                .collect()
        };
        let (episodes, books): (Vec<_>, Vec<_>) = books.into_iter().partition(|b| b.podcast);
        let videos: Vec<usize> = if blank {
            vec![]
        } else {
            crate::shelves::films(tracks)
                .into_iter()
                .filter(|&i| named(crate::track_title(&tracks[i])))
                .collect()
        };
        let playlists: Vec<Item> = if blank {
            vec![]
        } else {
            self.playlists
                .iter()
                .filter(|p| named(&p.label))
                .cloned()
                .collect()
        };
        let parts: Vec<String> = [
            (results.artists.len(), "artist", "artists"),
            (results.albums.len(), "album", "albums"),
            (playlists.len(), "playlist", "playlists"),
            (books.len(), "audiobook", "audiobooks"),
            (episodes.len(), "episode", "episodes"),
            (videos.len(), "video", "videos"),
            (results.songs.len(), "song", "songs"),
        ]
        .into_iter()
        .filter(|(n, ..)| *n > 0)
        .map(|(n, one, many)| crate::components::count(n, one, many))
        .collect();
        self.found = results.artists.len()
            + results.albums.len()
            + playlists.len()
            + books.len()
            + episodes.len()
            + videos.len()
            + results.songs.len();
        self.summary = if parts.is_empty() {
            "No matches".into()
        } else {
            parts.join(" · ")
        };
        self.search_songs = results.songs.clone();
        // One section alone has no field: Back returns to the whole page.
        if only.is_none() {
            // Skins show this row as a list row: it names the search.
            self.push(
                Item::new("Edit Search", SEARCH_FIELD)
                    .with_secondary(format!("“{query}” · {}", self.summary)),
            );
        }
        let artists = results
            .artists
            .into_iter()
            .map(|(artist, i, albums)| {
                let mut item = Item::new(display_or_unknown(&artist), format!("artist:{artist}"))
                    .with_secondary(crate::components::count(albums, "album", "albums"));
                item.art = Some(i);
                Row::Item(item)
            })
            .collect();
        self.section(only, Section::Artists, artists, None);
        let albums = results.albums.into_iter().map(Row::SearchAlbum).collect();
        self.section(only, Section::Albums, albums, None);
        self.section(
            only,
            Section::Playlists,
            playlists.into_iter().map(Row::Item).collect(),
            None,
        );
        let spoken = |book: reborn_core::books::Book| {
            let mut item = Item::new(book.title.clone(), format!("book:{}", book.key))
                .with_secondary(if book.author.is_empty() && book.podcast {
                    "Podcast".to_owned()
                } else if book.author.is_empty() {
                    "Audiobook".to_owned()
                } else {
                    book.author.clone()
                });
            item.art = book.art;
            Row::Item(item)
        };
        let books = books.into_iter().map(spoken).collect();
        self.section(only, Section::Audiobooks, books, None);
        let episodes = episodes.into_iter().map(spoken).collect();
        self.section(only, Section::Podcasts, episodes, None);
        let videos = videos
            .into_iter()
            .map(|i| Row::Item(crate::shelves::film_item(m, tracks, i, false)))
            .collect();
        self.section(only, Section::Videos, videos, None);
        let play_all = (results.songs.len() > 1).then(|| {
            Item::new("Play All", SEARCH_PLAY_ALL).with_secondary(crate::components::count(
                results.songs.len(),
                "song",
                "songs",
            ))
        });
        let songs = results.songs.into_iter().map(Row::SearchSong).collect();
        self.section(only, Section::Songs, songs, play_all);
    }

    /// One kind of result under its heading: on the whole page its first
    /// few and See All, alone all of it (`only`); another section alone
    /// leaves it out.
    fn section(
        &mut self,
        only: Option<Section>,
        section: Section,
        rows: Vec<Row>,
        lead: Option<Item>,
    ) {
        let total = rows.len();
        if total == 0 || only.is_some_and(|o| o != section) {
            return;
        }
        let mut heading = Item::new(section.name(), format!("{HEADING}{}", section.key()))
            .with_secondary(crate::screens::count_label(total));
        heading.enabled = false;
        self.push(heading);
        if let Some(lead) = lead {
            self.push(lead);
        }
        let whole = only.is_some() || total <= SECTION_PREVIEW;
        self.rows_mut().extend(
            rows.into_iter()
                .take(if whole { total } else { SECTION_PREVIEW }),
        );
        if !whole {
            self.push(Item::new(
                format!("See All {total} {}", section.name()),
                format!("{SEARCH_SEE_ALL}{}", section.key()),
            ));
        }
    }

    /// Folders: the storages, or an opened folder (its Shuffle, its folders, its songs).
    fn folder_rows(&mut self, m: &AppModel, tracks: &[Track]) {
        let parent =
            std::path::Path::new(m.navigation.filter.strip_prefix("folder:").unwrap_or(""));
        if parent.as_os_str().is_empty() {
            self.folder_roots(m, tracks);
            return;
        }
        // A folder as a file manager shows it (Beta 8.39): its
        // folders, then its songs, both by name with numbers in
        // number order; songs by file name, not by title or artist.
        self.folders.ensure(tracks);
        let (folders, songs) = self.folders.listing(tracks, parent);
        // Shuffle the folder with everything in its folders (a Reddit user, 2026-11-13;
        // holding Select on the folder's row did it from the folder above).
        if !songs.is_empty() || folders.iter().any(|(_, n)| *n > 0) {
            for item in play_rows(m, Screen::Folders) {
                self.push(item);
            }
        }
        for (child, songs) in folders {
            let name = child
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            self.push(
                Item::new(name, format!("folder:{}", child.display()))
                    .with_secondary(crate::components::count(songs, "song", "songs")),
            );
        }
        self.rows_mut()
            .extend(songs.into_iter().map(Row::FolderTrack));
    }

    fn push(&mut self, item: Item) {
        self.rows_mut().push(Row::Item(item));
    }
    /// The rows being built. `ensure` starts each list with rows of its own, so they are not
    /// shared yet and nothing is copied here.
    fn rows_mut(&mut self) -> &mut Vec<Row> {
        Rc::make_mut(&mut self.rows)
    }
    pub fn clear(&mut self) {
        self.stamp = None;
        self.index = Default::default();
        self.whole.clear();
        self.folders = Default::default();
    }
    /// The playlists the search looks through, as Playlists lists them.
    pub fn set_playlists(&mut self, generation: u64, items: Vec<Item>) {
        self.playlists = items;
        self.playlists_generation = Some(generation);
        self.stamp = None;
    }
    pub fn ensure(&mut self, m: &AppModel, tracks: &[Track]) {
        let stamp = (
            tracks.as_ptr() as usize,
            tracks.len(),
            m.screen,
            m.navigation.filter.clone(),
            Sorting::of(&m.settings),
            crate::play_options::changes_with(m),
        );
        if self.stamp.as_ref() == Some(&stamp) {
            return;
        }
        self.stamp = Some(stamp);
        self.rows = Rc::default();
        self.letters.clear();
        let whole = (m.navigation.filter.is_empty()
            && matches!(
                m.screen,
                Screen::Tracks | Screen::Albums | Screen::Artists | Screen::Genres
            ))
        .then(|| {
            (
                crate::library_stamp(tracks),
                m.screen,
                Sorting::of(&m.settings),
            )
        });
        if let Some(key) = whole {
            self.whole.retain(|(k, _)| k.0 == key.0);
            if let Some((_, rows)) = self.whole.iter().find(|(k, _)| *k == key) {
                self.rows = Rc::clone(rows);
                return;
            }
            self.build(m, tracks);
            self.whole.push((key, Rc::clone(&self.rows)));
            return;
        }
        self.build(m, tracks);
    }
    /// A whole-library list built ahead (`Ui::prewarm`); the rows on screen
    /// stay as they are.
    pub(crate) fn prewarm(&mut self, m: &AppModel, tracks: &[Track], screen: Screen) {
        let key = (
            crate::library_stamp(tracks),
            screen,
            Sorting::of(&m.settings),
        );
        if self.whole.iter().any(|(k, _)| *k == key) {
            return;
        }
        let view = AppModel {
            screen,
            settings: m.settings.clone(),
            sources: m.sources.clone(),
            ..Default::default()
        };
        let shown = std::mem::take(&mut self.rows);
        self.build(&view, tracks);
        self.whole.retain(|(k, _)| k.0 == key.0);
        self.whole
            .push((key, std::mem::replace(&mut self.rows, shown)));
    }
    fn build(&mut self, m: &AppModel, tracks: &[Track]) {
        let articles = m.settings.sort_articles;
        let title_key = |name: &str| title_key(name, articles);
        let artist_key = |name: &str| artist_key(name, articles);
        match m.screen {
            Screen::Search => self.search_rows(m, tracks),
            Screen::Albums => {
                let mut albums = BTreeMap::new();
                for (i, t) in tracks.iter().enumerate().filter(|(_, t)| {
                    t.is_music()
                        && (m.navigation.filter.is_empty()
                            || track_matches(t, &m.navigation.filter))
                }) {
                    let entry = albums
                        .entry((t.album.as_str(), t.album_artist.as_str()))
                        .or_insert((i, t, 0));
                    entry.2 = crate::earliest_year(entry.2, t.year);
                }
                // A to Z by title, then album artist, articles skipped; or
                // by the artist shown, then oldest first (Customize > Album
                // Order, #56; Y2Reborn #66).
                let mut albums: Vec<_> = albums.into_iter().collect();
                match m.settings.album_order {
                    reborn_core::AlbumOrder::Title => {
                        albums.sort_by_cached_key(|((album, artist), _)| {
                            (title_key(album), artist_key(artist))
                        })
                    }
                    reborn_core::AlbumOrder::Artist => {
                        albums.sort_by_cached_key(|((album, artist), (_, t, year))| {
                            let artist = artist_key(shown_artist(artist, t));
                            let order = m.settings.artist_albums;
                            (artist, within_artist(order, *year, title_key(album)))
                        })
                    }
                }
                // A genre's album view opens with all of its songs, then
                // Shuffle (as on an album page; user request).
                if m.navigation.filter.starts_with("genre:") && !albums.is_empty() {
                    let songs = tracks
                        .iter()
                        .filter(|t| track_matches(t, &m.navigation.filter))
                        .count();
                    self.push(
                        Item::new("All Songs", "all_songs")
                            .with_secondary(crate::components::count(songs, "song", "songs")),
                    );
                    for item in play_rows(m, Screen::Albums) {
                        self.push(item);
                    }
                }
                // A genre's album opens on that genre's songs (#50).
                let genre = m.navigation.filter.strip_prefix("genre:");
                for ((album, artist), (i, t, year)) in albums {
                    let mut item = album_item(album, artist, i, t, year);
                    if let Some(genre) = genre {
                        item.key = format!("{}\u{1f}genre:{genre}", item.key);
                    }
                    self.push(item);
                }
            }
            Screen::Genres => {
                let mut genres: BTreeMap<&str, GenreStats> = BTreeMap::new();
                // Each genre of a joined tag is a genre of its own (#40).
                for (i, t) in tracks.iter().enumerate().filter(|(_, t)| t.is_music()) {
                    for genre in t.genres() {
                        let entry =
                            genres
                                .entry(genre)
                                .or_insert((i, BTreeSet::new(), 0, t.artwork));
                        entry.1.insert((t.album.as_str(), t.album_artist.as_str()));
                        entry.2 += 1;
                        if !entry.3 && t.artwork {
                            entry.0 = i;
                            entry.3 = true;
                        }
                    }
                }
                // Untagged songs go last, under one honest name.
                let (mut named, untagged): (Vec<_>, Vec<_>) =
                    genres.into_iter().partition(|(genre, _)| !genre.is_empty());
                // A to Z as everywhere: case, accents and a leading article aside.
                named.sort_by_cached_key(|(genre, _)| title_key(genre));
                if m.settings.genres_by_size {
                    // The most songs first; the same number stays A to Z.
                    named.sort_by_key(|(_, (_, _, songs, _))| std::cmp::Reverse(*songs));
                }
                for (genre, (i, albums, songs, _)) in named.into_iter().chain(untagged) {
                    let label = if genre.is_empty() { "No Genre" } else { genre };
                    let albums = crate::components::count(albums.len(), "album", "albums");
                    let songs = crate::components::count(songs, "song", "songs");
                    let mut item = Item::new(label, format!("genre:{genre}"))
                        .with_secondary(format!("{albums} · {songs}"));
                    item.art = Some(i);
                    self.push(item);
                }
            }
            Screen::Artists => {
                let mut artists: BTreeMap<&str, (usize, BTreeSet<&str>, bool)> = BTreeMap::new();
                // Each name of a joined or "feat." tag is an artist of its
                // own, so a collaboration doesn't list its album again (#38);
                // or only album artists (Customize > Artists, #41).
                let album_artists = m.settings.artists_list
                    == reborn_core::ArtistsList::AlbumArtists
                    || m.navigation.filter == ALBUM_ARTISTS;
                let prefix = if album_artists {
                    "albumartist"
                } else {
                    "artist"
                };
                for (i, t) in tracks.iter().enumerate().filter(|(_, t)| t.is_music()) {
                    let names = if album_artists {
                        t.album_artists()
                    } else {
                        t.artists()
                    };
                    for artist in names {
                        let entry =
                            artists
                                .entry(artist)
                                .or_insert((i, BTreeSet::new(), t.artwork));
                        entry.1.insert(t.album.as_str());
                        if !entry.2 && t.artwork {
                            entry.0 = i;
                            entry.2 = true;
                        }
                    }
                }
                let mut artists: Vec<_> = artists.into_iter().collect();
                let favorites = &m.settings.favorite_artists;
                let favorite = |artist: &str| favorites.iter().any(|f| f == artist);
                artists.sort_by_cached_key(|(artist, _)| (!favorite(artist), artist_key(artist)));
                for (artist, (i, albums, _)) in artists {
                    let mut item =
                        Item::new(display_or_unknown(artist), format!("{prefix}:{artist}"))
                            .with_secondary(crate::components::count(
                                albums.len(),
                                "album",
                                "albums",
                            ));
                    if favorite(artist) {
                        item.secondary = format!("{FAVORITE}{}", item.secondary);
                    }
                    item.art = Some(i);
                    self.push(item);
                }
            }
            Screen::Folders => self.folder_rows(m, tracks),
            Screen::Tracks | Screen::Album | Screen::Artist => {
                for item in play_rows(m, m.screen) {
                    self.push(item);
                }
                // Music's own lists (Recently Added, Played, Most Played): in their order.
                let list = crate::play_options::list_songs(m, tracks, &m.navigation.filter);
                let mut ids: Vec<_> = match &list {
                    Some(list) => list.iter().map(|&i| (i, &tracks[i])).collect(),
                    None => tracks
                        .iter()
                        .enumerate()
                        .filter(|(_, t)| t.is_music() && track_matches(t, &m.navigation.filter))
                        .collect(),
                };
                if ids.is_empty() {
                    self.rows_mut().clear();
                    return;
                }
                if m.screen == Screen::Tracks && m.navigation.filter.is_empty() {
                    ids.sort_by_cached_key(|(_, t)| {
                        title_key(if t.title.is_empty() {
                            &t.filename
                        } else {
                            &t.title
                        })
                    });
                }
                if m.screen == Screen::Album {
                    ids.sort_by_key(|(_, t)| album_order(t));
                }
                // An album opened from a genre shows that genre's songs and
                // offers the whole album at the end (#50).
                let whole = crate::album_parts(&m.navigation.filter)
                    .filter(|(_, _, genre)| genre.is_some() && m.screen == Screen::Album)
                    .map(|(artist, album, genre)| {
                        let key = format!("album:{artist}\u{1f}{album}");
                        let total = tracks
                            .iter()
                            .filter(|t| t.is_music() && track_matches(t, &key))
                            .count();
                        (key, total, genre.unwrap_or_default())
                    })
                    .filter(|(_, total, _)| *total > ids.len());
                if matches!(m.screen, Screen::Album | Screen::Artist) {
                    self.detail = page_detail(m.screen, &ids, whole.as_ref());
                    let detail = self.detail.clone();
                    if let Some(Row::Item(item)) = self.rows_mut().first_mut() {
                        item.secondary = detail;
                    }
                }
                if m.screen == Screen::Artist {
                    // An artist page lists the artist's albums, not their songs, in
                    // Home & Lists > Sorting > Artist's Albums order (Y2Reborn #66, #75).
                    let mut albums = BTreeMap::new();
                    for (i, t) in &ids {
                        let entry = albums
                            .entry((t.album.as_str(), t.album_artist.as_str()))
                            .or_insert((*i, *t, 0));
                        entry.2 = crate::earliest_year(entry.2, t.year);
                    }
                    let mut albums: Vec<_> = albums.into_iter().collect();
                    let order = m.settings.artist_albums;
                    albums.sort_by_cached_key(|((album, artist), (_, _, year))| {
                        (
                            within_artist(order, *year, title_key(album)),
                            artist_key(artist),
                        )
                    });
                    for ((album, artist), (i, t, year)) in albums {
                        self.push(album_item(album, artist, i, t, year));
                    }
                    return;
                }
                for (i, t) in ids {
                    // Album rows only name an artist when it differs.
                    if m.screen == Screen::Album
                        && (t.artist == t.album_artist || t.album_artist.is_empty())
                    {
                        self.rows_mut().push(Row::AlbumTrack(i));
                    } else {
                        self.rows_mut().push(Row::Track(i));
                    }
                }
                if let Some((key, total, _)) = whole {
                    self.push(Item::new(format!("Show All {total} Songs"), key));
                }
            }
            _ => {}
        }
    }
}
impl Catalog {
    /// Folders' first page: the storages (Internal Storage, SD Card), or
    /// the songs' folders when none is online.
    fn folder_roots(&mut self, m: &AppModel, tracks: &[Track]) {
        self.folders.ensure(tracks);
        let mut children = BTreeSet::new();
        for s in m.sources.iter().filter(|s| s.online) {
            children.insert(s.root.clone());
        }
        if children.is_empty() {
            for t in tracks.iter().filter(|t| t.is_music()) {
                if let Some(p) = t.path.parent() {
                    children.insert(p.to_path_buf());
                }
            }
        }
        for child in children {
            // Storage roots are named for what they are, not their path.
            let source = m.sources.iter().find(|s| s.root == child);
            let label = match source.map(|s| &s.kind) {
                Some(reborn_core::MediaSource::Internal) => "Internal Storage".into(),
                Some(reborn_core::MediaSource::SdCard(_)) => "SD Card".into(),
                None => child
                    .file_name()
                    .map(|x| x.to_string_lossy().into_owned())
                    .unwrap_or_else(|| child.display().to_string()),
            };
            // What a listener finds there (UI v4); free space is on Storage.
            let songs = self.folders.total(&child);
            let detail = match songs {
                0 if source.is_none() => "Folder".into(),
                0 => String::new(),
                n => crate::components::count(n, "song", "songs"),
            };
            self.push(
                Item::new(label, format!("folder:{}", child.display())).with_secondary(detail),
            );
        }
    }
}
impl Catalog {
    /// The letter row `index` files under in an A to Z list
    /// (`crate::initial`; Albums by artist: the artist's, #56), read once
    /// per row.
    pub(crate) fn letter(
        &mut self,
        tracks: &[Track],
        index: usize,
        screen: Screen,
        by_artist: bool,
        articles: bool,
    ) -> Option<char> {
        // Whole names, "The" included, are filed as Folders files them.
        let names = |s: Screen| if articles { Screen::Folders } else { s };
        let row = self.rows.get(index)?;
        if self.letters.len() != self.rows.len() {
            self.letters = vec![None; self.rows.len()];
        }
        if let Some(letter) = self.letters[index] {
            return Some(letter);
        }
        let letter = match row {
            // Play All and Shuffle All stand above the letters.
            Row::Item(item) if crate::play_options::header_choice(&item.key).is_some() => {
                return None;
            }
            // Favorite artists too.
            Row::Item(item)
                if screen == Screen::Artists && item.secondary.starts_with(FAVORITE) =>
            {
                return None;
            }
            Row::Item(item) if by_artist && screen == Screen::Albums => {
                let t = tracks.get(item.art?)?;
                crate::initial(shown_artist(&t.album_artist, t), names(Screen::Artists))
            }
            Row::Item(item) => crate::initial(&item.label, names(screen)),
            Row::FolderTrack(i) => crate::initial(&file_item(*i, &tracks[*i]).label, screen),
            Row::Track(i) | Row::AlbumTrack(i) | Row::SearchSong(i) => {
                crate::initial(crate::track_title(&tracks[*i]), names(screen))
            }
            Row::SearchAlbum(_) => return None,
        };
        self.letters[index] = Some(letter);
        Some(letter)
    }

    /// A letter jump from row `from` (#30): forward to the first row of the
    /// next letter (after the last letter: the last row); back to the first
    /// row of this letter, else of the one before. None when the row has no
    /// letter.
    pub(crate) fn letter_jump(
        &mut self,
        tracks: &[Track],
        from: usize,
        forward: bool,
        screen: Screen,
        by_artist: bool,
        articles: bool,
    ) -> Option<usize> {
        letter_jump(self.rows.len(), from, forward, |i| {
            self.letter(tracks, i, screen, by_artist, articles)
        })
    }
}

/// `Catalog::letter_jump` over any list of `len` rows whose letters `letter` tells.
pub(crate) fn letter_jump(
    len: usize,
    from: usize,
    forward: bool,
    mut letter: impl FnMut(usize) -> Option<char>,
) -> Option<usize> {
    let here = letter(from)?;
    if forward {
        let mut i = from + 1;
        while i < len && letter(i) == Some(here) {
            i += 1;
        }
        return Some(i.min(len - 1));
    }
    let mut first = from;
    while first > 0 && letter(first - 1) == Some(here) {
        first -= 1;
    }
    if first < from || first == 0 {
        return Some(first);
    }
    let before = letter(first - 1);
    let mut i = first - 1;
    while i > 0 && letter(i - 1) == before {
        i -= 1;
    }
    Some(i)
}
/// A file or folder name's place in Folders (`natural_key`); the name
/// itself breaks ties.
pub(crate) fn name_key(name: &str) -> (String, String) {
    (reborn_core::sort::natural_key(name), name.to_owned())
}
/// A song in Folders: its file name without the extension.
fn file_item(i: usize, t: &Track) -> Item {
    let mut item = track_item(i, t);
    let stem = std::path::Path::new(&t.filename)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .filter(|s| !s.is_empty());
    if let Some(stem) = stem {
        item.label = stem;
    }
    item
}
/// A to Z keys (`reborn_core::sort::sort_key`): an artist skips a leading
/// "The ", a title "The", "A" or "An". The name itself breaks ties.
/// A list's Play All and Shuffle All, unless Browsing leaves them out.
fn play_rows(m: &AppModel, screen: Screen) -> Vec<Item> {
    if m.settings.hide_play_rows {
        return vec![];
    }
    crate::play_options::header_rows(screen)
}
fn artist_key(name: &str, articles: bool) -> (String, String) {
    if articles {
        return name_key(name);
    }
    (sort_key(name, SortAs::Artist), name.to_owned())
}
fn title_key(name: &str, articles: bool) -> (String, String) {
    if articles {
        return name_key(name);
    }
    (sort_key(name, SortAs::Title), name.to_owned())
}
/// The artist an album row shows: its album artist, else its first song's.
fn shown_artist<'a>(album_artist: &'a str, t: &'a Track) -> &'a str {
    if album_artist.is_empty() {
        &t.artist
    } else {
        album_artist
    }
}
/// The artist an album row names for `t`, one of its songs, without the year (Cover Flow shows
/// the year in its own line, Y2Reborn #73).
pub(crate) fn album_artist(t: &Track) -> std::borrow::Cow<'_, str> {
    crate::names_or_unknown(shown_artist(&t.album_artist, t))
}
/// Where a song stands on its album's page: by disc, track, then file name.
pub(crate) fn album_order(t: &Track) -> (u32, u32, &str) {
    (t.disc, t.track, t.filename.as_str())
}
/// An album row: its artist, and its year when known (Y2Reborn #66).
fn album_item(album: &str, artist: &str, index: usize, t: &Track, year: u16) -> Item {
    let artist = crate::names_or_unknown(shown_artist(artist, t));
    let secondary = match year {
        0 => artist.into_owned(),
        year => format!("{artist} · {year}"),
    };
    let mut item = Item::new(display_or_unknown(album), album_filter(t)).with_secondary(secondary);
    item.art = Some(index);
    item
}
/// Sorts years oldest first and unknown ones last.
/// Where an album stands among one artist's albums (Y2Reborn #75): by year either way, albums
/// without a year last, or A to Z.
fn within_artist(
    order: reborn_core::ArtistAlbums,
    year: u16,
    album: (String, String),
) -> (u16, (String, String)) {
    use reborn_core::ArtistAlbums::*;
    let year = match (order, year) {
        (Title, _) => 0,
        (NewestFirst, 1..) => u16::MAX - 1 - year,
        _ => year_key(year),
    };
    (year, album)
}
fn year_key(year: u16) -> u16 {
    if year == 0 {
        u16::MAX
    } else {
        year
    }
}
fn track_item(i: usize, t: &Track) -> Item {
    let mut item = Item::new(
        if t.title.is_empty() {
            &t.filename
        } else {
            &t.title
        },
        format!("track:{i}"),
    )
    .with_secondary(crate::names_or_unknown(&t.artist));
    item.art = Some(i);
    item
}

/// The line under an album's or artist's page title: "2019 · 12 songs · 48:10". An album opened from
/// a genre counts that genre's songs of all of them; an album's page leads with its year, as album
/// lists do (Y2Linux #125).
fn page_detail(
    screen: Screen,
    ids: &[(usize, &Track)],
    whole: Option<&(String, usize, &str)>,
) -> String {
    let songs = match whole {
        Some((_, total, genre)) => format!(
            "{} · {} of {total} songs",
            if genre.is_empty() { "No Genre" } else { genre },
            ids.len()
        ),
        None => crate::components::count(ids.len(), "song", "songs"),
    };
    let length = crate::components::time(ids.iter().map(|(_, t)| t.duration_ms).sum());
    let year = ids
        .iter()
        .fold(0, |y, (_, t)| crate::earliest_year(y, t.year));
    match year {
        year if year > 0 && screen == Screen::Album => format!("{year} · {songs} · {length}"),
        _ => format!("{songs} · {length}"),
    }
}
