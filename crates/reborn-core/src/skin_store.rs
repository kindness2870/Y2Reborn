//! The skin store as the screen knows it (docs/SKIN-STORE.md). The player's worker fills it from the
//! signed catalogue and the Skins folders; the pages only read it.
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::PathBuf};

/// A skin the store offers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoreSkin {
    pub id: String,
    pub name: String,
    pub author: String,
    pub description: String,
    pub license: String,
    pub revision: u32,
    /// The package's bytes.
    pub size: u64,
    /// The Reborn it needs, when this one is older.
    pub needs: Option<String>,
    /// Its background and accent (RGBA).
    pub swatch: Option<(u32, u32)>,
    /// What each picture shows ("Now Playing").
    pub pictures: Vec<String>,
}

/// A skin folder on the player.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct OwnSkin {
    pub id: String,
    /// The store's revision; 0 for one copied by hand.
    pub revision: u32,
    /// Its files are not the store's any more: an update would lose the changes.
    pub edited: bool,
    /// In a Skins folder, not in the system.
    pub removable: bool,
    /// Why the store took this revision back.
    pub withdrawn: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub enum StoreList {
    /// Not asked for yet.
    #[default]
    None,
    Loading,
    Ready,
    /// Why there is no list.
    Failed(String),
}

/// A skin on its way to the player.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoreWork {
    pub id: String,
    pub bytes: u64,
    pub size: u64,
}

#[derive(Clone, Debug, Default)]
pub struct SkinStore {
    pub list: StoreList,
    pub skins: Vec<StoreSkin>,
    pub own: Vec<OwnSkin>,
    pub work: Option<StoreWork>,
    /// The chosen skin ended the last starts of Reborn and waits to be chosen again.
    pub held_back: Option<String>,
    /// The picture ready to draw: a skin and which of its pictures.
    pub picture: Option<(String, usize)>,
    /// Each skin's first picture that is on the player already (the whole screen, 4 to 3).
    pub files: BTreeMap<String, PathBuf>,
    /// The order Get Skins shows them in (`arrange`).
    pub order: Vec<String>,
}

/// What can be done about a skin of the store.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Offer {
    Get,
    Update,
    Have,
}

impl SkinStore {
    pub fn skin(&self, id: &str) -> Option<&StoreSkin> {
        self.skins.iter().find(|s| s.id == id)
    }
    pub fn own(&self, id: &str) -> Option<&OwnSkin> {
        self.own.iter().find(|s| s.id == id)
    }
    /// Put Get Skins in order: the chosen skin that is missing, updates, what can be had, what is
    /// here already. It stays while the page is open, so that nothing moves under the wheel when a
    /// skin arrives.
    pub fn arrange(&mut self, chosen: &str) {
        let mut skins: Vec<&StoreSkin> = self.skins.iter().collect();
        skins.sort_by_key(|s| {
            let missing = s.id == chosen && self.own(&s.id).is_none();
            let kind = match self.offer(s) {
                Offer::Update => 0,
                Offer::Get => 1,
                Offer::Have => 2,
            };
            (!missing, kind)
        });
        self.order = skins.into_iter().map(|s| s.id.clone()).collect();
    }
    /// The store's skins in their order; one that came since then at the end.
    pub fn arranged(&self) -> Vec<&StoreSkin> {
        let mut skins: Vec<&StoreSkin> = self.skins.iter().collect();
        let place = |s: &StoreSkin| self.order.iter().position(|id| *id == s.id);
        skins.sort_by_cached_key(|s| place(s).unwrap_or(usize::MAX));
        skins
    }
    /// A folder copied by hand has no revision: it is the owner's, and no update is offered.
    pub fn offer(&self, skin: &StoreSkin) -> Offer {
        match self.own(&skin.id) {
            None => Offer::Get,
            Some(own) if own.revision > 0 && own.revision < skin.revision => Offer::Update,
            Some(_) => Offer::Have,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StoreRequest {
    /// Read the installed skins, and the store's list when it is due.
    Open,
    /// Install or update.
    Install(String),
    Cancel,
    Remove(String),
}
