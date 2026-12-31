//! What a list's rows can do beside opening: the Play button on the row chosen, one of a song's
//! artists, favorite artists, and deleting a file.
use crate::{catalog, shelves, Item, Ui};
use reborn_core::{AppModel, BookStart, ConfirmAction, Effect, Modal, Screen, Track};
use std::path::PathBuf;

/// The menu a song's Go to Artist opens when it has several: this, then the song's index.
pub(crate) const ARTISTS_OF: &str = "artists_of:";
/// A row of that menu: this, then the artist page's filter.
const OPEN_ARTIST: &str = "open_artist:";
/// A row of Settings > Library > Files Not Read: this, then its place in the list.
pub(crate) const UNREAD_FILE: &str = "unread:";
/// That page's filter on `Screen::SettingsLibrary`.
pub(crate) const UNREAD: &str = "unread_files";

/// The pages a song's names lead to: its artists, then album artists not among them.
fn artist_pages(t: &Track) -> Vec<(&str, String)> {
    let artists = t.artists();
    let others = t.album_artists();
    let others = others.into_iter().filter(|a| !artists.contains(a));
    let others: Vec<_> = others.map(|a| (a, format!("albumartist:{a}"))).collect();
    let mut pages: Vec<_> = artists
        .iter()
        .map(|a| (*a, format!("artist:{a}")))
        .collect();
    pages.extend(others);
    pages
}

/// The menu's rows for `key` (`ARTISTS_OF`), if it is that menu.
pub(crate) fn artist_rows(tracks: &[Track], key: &str) -> Option<Vec<Item>> {
    let song = tracks.get(key.strip_prefix(ARTISTS_OF)?.parse::<usize>().ok()?)?;
    let rows = artist_pages(song).into_iter().map(|(name, filter)| {
        Item::new(
            crate::display_or_unknown(name),
            format!("{OPEN_ARTIST}{filter}"),
        )
    });
    Some(rows.collect())
}

/// The artist a row of Artists stands for.
fn artist_of_row(key: &str) -> Option<&str> {
    crate::artist_of_filter(key).filter(|name| !name.is_empty())
}

/// What a group's hold menu has beside playing it.
pub(crate) fn group_extras(m: &AppModel, key: &str) -> Vec<Item> {
    let mut rows = vec![];
    if !key.starts_with("folder:") && key != crate::catalog::SEARCH_PLAY_ALL {
        rows.push(Item::new("Start Mix", crate::for_you::START_MIX));
    }
    if let Some(name) = artist_of_row(key).filter(|_| m.screen == Screen::Artists) {
        let on = m.settings.favorite_artists.iter().any(|a| a == name);
        rows.push(Item::new(
            if on {
                "Remove from Favorites"
            } else {
                "Add to Favorites"
            },
            "artist_favorite",
        ));
    }
    if Ui::selects_groups(m.screen) {
        rows.push(Item::new("Select…", "select_songs"));
    }
    rows
}

impl Ui {
    /// Go to Artist: the page, or a menu of the song's artists when there are several
    /// (Y2Linux #154).
    pub(crate) fn go_to_artist(&self, m: &mut AppModel, tracks: &[Track], index: Option<usize>) {
        let Some((index, song)) = index.and_then(|i| Some((i, tracks.get(i)?))) else {
            Self::close_modal(m);
            return;
        };
        let mut pages = artist_pages(song);
        if pages.len() > 1 {
            m.navigation.context_key = Some(format!("{ARTISTS_OF}{index}"));
            m.navigation.modal_focus = 0;
            return;
        }
        Self::close_modal(m);
        Self::go(m, Screen::Artist, pages.remove(0).1);
    }

    /// A menu row of this file; `None`: another's.
    pub(crate) fn list_menu_action(
        &mut self,
        m: &mut AppModel,
        tracks: &[Track],
        source_key: &str,
        menu_key: &str,
    ) -> Option<Effect> {
        if let Some(filter) = menu_key.strip_prefix(OPEN_ARTIST) {
            Self::close_modal(m);
            Self::go(m, Screen::Artist, filter);
            return Some(Effect::None);
        }
        match menu_key {
            "artist_favorite" => {
                Self::close_modal(m);
                let name = artist_of_row(source_key)?.to_owned();
                let on = !m.settings.favorite_artists.contains(&name);
                Some(Effect::SetFavoriteArtist(name, on))
            }
            "delete_file" => {
                self.delete_target = self.file_of(m, tracks, source_key);
                if self.delete_target.is_none() {
                    Self::close_modal(m);
                    return Some(Effect::None);
                }
                m.navigation.modal = Some(Modal::Confirm(ConfirmAction::DeleteFile));
                m.navigation.modal_focus = 0;
                Some(Effect::None)
            }
            _ => None,
        }
    }

    /// An album's or artist's songs, length and year, for its page's header.
    pub(crate) fn page_detail(&self, m: &AppModel, tracks: &[Track]) -> String {
        let mut c = self.catalog.borrow_mut();
        self.ensure_catalog(&mut c, m, tracks);
        c.detail.clone()
    }

    /// After a file is deleted: a page of one album, artist, folder or book that has nothing left
    /// goes back to where it was opened from.
    pub fn leave_empty_page(&self, m: &mut AppModel, tracks: &[Track]) {
        while !m.navigation.filter.is_empty()
            && (Self::is_catalog(m.screen) || Self::is_shelf(m.screen) || m.screen == Screen::Book)
            && self.row_count(m, tracks) <= self.header_lead(m, tracks)
            && !m.navigation.history.is_empty()
        {
            Self::back(m);
        }
    }

    /// The one file a row stands for: a song, a film, an episode or a book of one file.
    fn file_of(&self, m: &AppModel, tracks: &[Track], key: &str) -> Option<PathBuf> {
        if let Some(index) = key.strip_prefix(UNREAD_FILE) {
            return m.library.unread.get(index.parse::<usize>().ok()?).cloned();
        }
        let index = match key.strip_prefix("book:") {
            Some(book) => match self.book(tracks, book)?.parts[..] {
                [only] => only,
                _ => return None,
            },
            None => key.strip_prefix("track:")?.parse().ok()?,
        };
        tracks.get(index).map(|t| t.path.clone())
    }

    /// The Play button where lists have no Play All (Browsing): it plays the row chosen
    /// (Y2Reborn #251). `None`: it pauses and goes on as everywhere, also on what plays already.
    pub(crate) fn play_chosen(&mut self, m: &mut AppModel, tracks: &[Track]) -> Option<Effect> {
        let list = Self::is_catalog(m.screen) || Self::is_shelf(m.screen);
        let covered = m.screen_off
            || m.navigation.modal.is_some()
            || self.keyboard.is_some()
            || self.pairing.is_some()
            || self.selection.is_some();
        if !m.settings.hide_play_rows || !list || covered {
            return None;
        }
        let row = self.row_at(m, tracks, m.navigation.focus)?;
        if let Some(index) = row.key.strip_prefix("track:") {
            let current = self.current_index(m, tracks);
            if index.parse().ok() == current {
                return None;
            }
            return Some(self.play_track(m, tracks, &row.key));
        }
        if let Some(book) = row.key.strip_prefix("book:") {
            if m.book_part().is_some_and(|(b, _)| b.key == book) {
                return None;
            }
            Self::go(m, Screen::NowPlaying, "");
            return Some(Effect::PlayBook(book.to_owned(), BookStart::Resume));
        }
        if row.key.starts_with(shelves::CONTINUE) {
            return self.shelf_select(m, tracks, &row.key);
        }
        let playing = m
            .queue_origin
            .as_ref()
            .is_some_and(|o| o.filter == row.key && m.current().is_some());
        if playing || row.key == catalog::SEARCH_PLAY_ALL || !Self::group_key(&row.key) {
            return None;
        }
        Some(self.group_effect(m, tracks, &row.key, "group_play"))
    }
}

/// Settings > Library > Files Not Read (Y2Reborn #304).
pub(crate) fn unread_rows(m: &AppModel) -> Vec<Item> {
    m.library
        .unread
        .iter()
        .enumerate()
        .map(|(i, path)| {
            let text = |p: Option<&std::ffi::OsStr>| {
                p.map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default()
            };
            let folder = text(path.parent().and_then(|p| p.file_name()));
            Item::new(text(path.file_name()), format!("{UNREAD_FILE}{i}")).with_secondary(folder)
        })
        .collect()
}
