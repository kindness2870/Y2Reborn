//! Get Skins and each skin's own page (docs/SKIN-STORE.md). Pages of `Screen::Theme` with a filter,
//! drawn by Reborn itself in every skin (`views_store`).
use crate::pages::{row, Page};
use crate::{RowKind, Ui};
use reborn_core::skin_store::{Offer, OwnSkin, StoreList, StoreRequest, StoreSkin, StoreWork};
use reborn_core::{AppModel, Effect, Screen};

pub(crate) const STORE: &str = "skins:store";
/// + id: what a skin is and what can be done with it.
pub(crate) const ABOUT: &str = "skins:id:";
/// + id: its pictures on the whole screen, one row each.
pub(crate) const PICTURES: &str = "skins:pictures:";
/// The picture (`Ui::store_picture`) that came with Reborn, not one of the store's.
pub const SHIPPED: usize = usize::MAX;
const REMOVE: &str = "skins:remove:";
const REPLACE: &str = "skins:replace:";

pub(crate) fn is_page(filter: &str) -> bool {
    filter.starts_with("skins:")
}

/// The skin a page is about.
pub(crate) fn id_of(filter: &str) -> Option<&str> {
    [ABOUT, PICTURES, REMOVE, REPLACE]
        .iter()
        .find_map(|page| filter.strip_prefix(page))
}

/// A skin's name, from the store or its folder.
fn name<'a>(ui: &'a Ui, id: &'a str) -> &'a str {
    let folder = || ui.themes.iter().find(|t| t.id == id).map(|t| &*t.name);
    ui.store
        .skin(id)
        .map(|s| &*s.name)
        .or_else(folder)
        .unwrap_or(id)
}

fn description<'a>(ui: &'a Ui, id: &str) -> &'a str {
    let folder = || ui.themes.iter().find(|t| t.id == id);
    match (ui.store.skin(id), folder()) {
        (Some(skin), _) => &skin.description,
        (None, Some(folder)) => &folder.description,
        (None, None) => "",
    }
}

pub(crate) fn author<'a>(ui: &'a Ui, id: &str) -> &'a str {
    let folder = || ui.themes.iter().find(|t| t.id == id).map(|t| &*t.author);
    ui.store
        .skin(id)
        .map(|s| &*s.author)
        .or_else(folder)
        .unwrap_or("")
}

pub(crate) fn title(filter: &str) -> &'static str {
    if filter == STORE {
        "Get Skins"
    } else {
        "Skin"
    }
}

pub(crate) fn page(ui: &Ui, m: &AppModel) -> Page {
    let filter = m.navigation.filter.as_str();
    let Some(id) = id_of(filter) else {
        return list(ui);
    };
    if filter.starts_with(REMOVE) {
        let body = if m.settings.theme == id {
            "It is the skin you use now: Reborn's own look comes back."
        } else {
            "Its folder is deleted from Skins."
        };
        return Page::hero(format!("Remove {}?", name(ui, id)), body).with_rows(vec![row(
            "Remove",
            &format!("skin_remove:{id}"),
            "",
        )]);
    }
    if filter.starts_with(REPLACE) {
        return Page::hero(
            format!("Replace Your {}?", name(ui, id)),
            "You changed this skin's files. The update replaces them, and your changes are lost.",
        )
        .with_rows(vec![row("Update Anyway", &format!("skin_get:{id}"), "")]);
    }
    if filter.starts_with(PICTURES) {
        let pictures = ui.store.skin(id).map(|s| &*s.pictures).unwrap_or_default();
        return Page::rows(pictures.iter().map(|p| row(p, "back", "")).collect());
    }
    about(ui, m, id)
}

fn list(ui: &Ui) -> Page {
    let store = &ui.store;
    if store.skins.is_empty() {
        let online = ui.online();
        return match &store.list {
            _ if !online => Page::hero(
                "Connect to Wi-Fi",
                "Skins are downloaded over Wi-Fi. A skin's folder can also be copied into Skins \
                 from a computer.",
            )
            .with_rows(vec![row("Wi-Fi", "wifi", "").with_kind(RowKind::Chevron)]),
            StoreList::Failed(why) => Page::hero("No Skins Right Now", why.as_str())
                .with_rows(vec![row("Try Again", "skin_store", "")]),
            StoreList::Ready => Page::hero("No Skins Yet", "The store has no skins yet."),
            StoreList::None | StoreList::Loading => {
                Page::hero("Loading the Skins…", "This takes a moment.")
            }
        };
    }
    let rows = store.arranged().into_iter().map(|skin| {
        let work = store.work.as_ref().filter(|w| w.id == skin.id);
        let note = match (work, store.offer(skin)) {
            (Some(work), _) => format!("Downloading · {} %", part(work)),
            (None, Offer::Update) => "Update available".to_owned(),
            (None, Offer::Have) => "On this player".to_owned(),
            (None, Offer::Get) => size(skin.size),
        };
        row(&skin.name, &format!("{ABOUT}{}", skin.id), note).with_kind(RowKind::Chevron)
    });
    let offline = (!ui.online()).then(|| connect("New skins and pictures need it"));
    let mut page = Page::rows(offline.into_iter().chain(rows).collect());
    page.status = match &store.list {
        StoreList::Failed(why) => Some(why.clone()),
        _ => None,
    };
    page
}

/// Without Wi-Fi the way there stands where the download would.
fn connect(why: &str) -> crate::Item {
    row("Connect to Wi-Fi", "wifi", why).with_kind(RowKind::Chevron)
}

pub(crate) fn size(bytes: u64) -> String {
    match bytes / 1000 {
        kb @ 0..=999 => format!("{} KB", kb.max(1)),
        kb => format!("{}.{} MB", kb / 1000, kb % 1000 / 100),
    }
}

/// How much of a download is here, in percent.
pub(crate) fn part(work: &StoreWork) -> u64 {
    (work.bytes * 100 / work.size.max(1)).min(100)
}

/// What to do about getting a skin, when there is anything.
fn getting(ui: &Ui, skin: &StoreSkin, own: Option<&OwnSkin>) -> Option<crate::Item> {
    let id = &skin.id;
    if let Some(work) = ui.store.work.as_ref().filter(|w| w.id == *id) {
        return Some(row("Cancel", "skin_cancel", format!("{} %", part(work))));
    }
    let offer = ui.store.offer(skin);
    let (label, key) = match offer {
        Offer::Have => return None,
        Offer::Get => ("Get This Skin", format!("skin_get:{id}")),
        Offer::Update if own.is_some_and(|o| o.edited) => ("Update", format!("{REPLACE}{id}")),
        Offer::Update => ("Update", format!("skin_get:{id}")),
    };
    if skin.needs.is_none() && !ui.online() {
        return Some(connect("To download it"));
    }
    let mut item = row(label, &key, size(skin.size));
    item.enabled = ui.store.work.is_none() && skin.needs.is_none();
    Some(item)
}

fn about(ui: &Ui, m: &AppModel, id: &str) -> Page {
    let skin = ui.store.skin(id);
    let own = ui.store.own(id);
    let folder = ui.themes.iter().find(|t| t.id == id);
    if skin.is_none() && folder.is_none() {
        return Page::hero(
            "This Skin Is Gone",
            "It is no longer on the player or in the store.",
        );
    }
    let mut rows = Vec::new();
    rows.extend(skin.and_then(|skin| getting(ui, skin, own)));
    if own.is_some() {
        rows.push(if m.settings.theme == id {
            row("Go Back to Reborn's Look", "theme_set:", "")
        } else {
            row("Use This Skin", &format!("theme_set:{id}"), "")
        });
    }
    if skin.is_some_and(|s| !s.pictures.is_empty()) {
        rows.push(
            row("See Its Screens", &format!("{PICTURES}{id}"), "").with_kind(RowKind::Chevron),
        );
    }
    if own.is_some_and(|o| o.removable) {
        rows.push(row("Remove", &format!("{REMOVE}{id}"), "").with_kind(RowKind::Chevron));
    }
    let mut page = Page::hero(name(ui, id), description(ui, id)).with_rows(rows);
    page.status = own
        .and_then(|o| o.withdrawn.as_ref())
        .map(|why| format!("Removed from the store: {why}"))
        .or_else(|| {
            let needs = skin?.needs.as_ref()?;
            Some(format!(
                "Needs Reborn {needs}. Update in Settings › System."
            ))
        });
    page
}

impl Ui {
    /// The picture the open page wants to show: a skin, and which of its pictures.
    pub fn store_picture(&self, m: &AppModel) -> Option<(String, usize)> {
        if m.screen_off {
            return None;
        }
        if m.screen == Screen::Settings {
            let place = crate::pages::PLACES.get(m.navigation.focus)?;
            return (*place == "theme").then(|| self.look_of(&m.settings.theme))?;
        }
        if m.screen != Screen::Theme {
            return None;
        }
        let filter = m.navigation.filter.as_str();
        if filter.is_empty() {
            let rows = crate::pages::page(self, m, &[]).rows;
            let look = rows.get(m.navigation.focus)?;
            return self.look_of(look.key.strip_prefix("theme_set:")?);
        }
        if filter == STORE {
            let rows = page(self, m).rows;
            return self.look_of(rows.get(m.navigation.focus)?.key.strip_prefix(ABOUT)?);
        }
        let id = id_of(filter)?;
        if !filter.starts_with(PICTURES) {
            return self.look_of(id);
        }
        let count = self.store.skin(id)?.pictures.len();
        let index = m.navigation.focus;
        (index < count).then(|| (id.to_owned(), index))
    }

    /// The skins beside the one in the middle of Get Skins whose picture is not on the player yet,
    /// the nearest first.
    pub fn store_neighbours(&self, m: &AppModel) -> Vec<String> {
        if m.screen_off || m.screen != Screen::Theme || m.navigation.filter != STORE {
            return vec![];
        }
        let rows = page(self, m).rows;
        let at = m.navigation.focus;
        let near = [
            Some(at + 1),
            at.checked_sub(1),
            Some(at + 2),
            at.checked_sub(2),
        ];
        near.into_iter()
            .flatten()
            .filter_map(|index| rows.get(index)?.key.strip_prefix(ABOUT))
            .filter(|id| !self.skin_pictures.contains_key(*id))
            .filter(|id| !self.store.files.contains_key(*id))
            .map(str::to_owned)
            .collect()
    }

    /// Get Skins may be put in order anew: it is not open, or still at its first skin.
    pub fn store_may_arrange(&self, m: &AppModel) -> bool {
        m.screen != Screen::Theme || (m.navigation.filter == STORE && m.navigation.focus == 0)
    }

    /// The picture of a skin on the player: the one that came with Reborn, or the store's.
    fn look_of(&self, id: &str) -> Option<(String, usize)> {
        if self.skin_pictures.contains_key(id) {
            return Some((id.to_owned(), SHIPPED));
        }
        let pictures = &self.store.skin(id)?.pictures;
        (!pictures.is_empty()).then(|| (id.to_owned(), 0))
    }

    /// Get Skins or a skin's page is open.
    pub fn on_store_page(&self, m: &AppModel) -> bool {
        m.screen == Screen::Theme && is_page(&m.navigation.filter)
    }

    /// Holding Select on a skin in the picker opens its page.
    pub(crate) fn open_skin(m: &mut AppModel, key: &str) -> bool {
        match key.strip_prefix("theme_set:") {
            Some(id) if !id.is_empty() && id != crate::theme::REBORN_LIGHT => {
                Self::go(m, Screen::Theme, format!("{ABOUT}{id}"));
                true
            }
            _ => false,
        }
    }

    /// A row of these pages was chosen; `None`: the key is another page's.
    pub(crate) fn select_skin(&mut self, m: &mut AppModel, key: &str) -> Option<Effect> {
        if is_page(key) {
            Self::go(m, Screen::Theme, key);
            let opened = key == STORE;
            if opened {
                self.store.arrange(&m.settings.theme);
            }
            return Some(if opened {
                Effect::Store(StoreRequest::Open)
            } else {
                Effect::None
            });
        }
        let request = match key {
            "skin_store" => StoreRequest::Open,
            "skin_cancel" => StoreRequest::Cancel,
            _ => {
                let (action, id) = key.strip_prefix("skin_")?.split_once(':')?;
                let id = id.to_owned();
                match action {
                    "get" => StoreRequest::Install(id),
                    "remove" => StoreRequest::Remove(id),
                    _ => return None,
                }
            }
        };
        // The question is answered: back to the skin's page.
        if [REMOVE, REPLACE]
            .iter()
            .any(|page| m.navigation.filter.starts_with(page))
        {
            Self::back(m);
        }
        Some(Effect::Store(request))
    }
}

#[cfg(test)]
#[path = "skin_store_tests.rs"]
mod tests;
