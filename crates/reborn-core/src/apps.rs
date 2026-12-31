//! Apps: other programs of the player (Y2Linux docs/design/programs.md), which the platform
//! installs, opens and removes. One program is in front: Reborn ends when an app opens and starts
//! again after it.

use crate::skin_store::{StoreList, StoreWork};

/// What an app may use beyond the screen, the buttons and its own files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Permission {
    Sound,
    Network,
    Files,
    Vibration,
    Music,
    FullAccess,
}

impl Permission {
    /// As a manifest and the store name it.
    pub fn named(name: &str) -> Option<Self> {
        Some(match name {
            "sound" => Self::Sound,
            "network" => Self::Network,
            "files" => Self::Files,
            "vibration" => Self::Vibration,
            "music" => Self::Music,
            "full_access" => Self::FullAccess,
            _ => return None,
        })
    }
    fn words(self) -> &'static str {
        match self {
            Self::Sound => "play sound",
            Self::Network => "use the internet",
            Self::Files => "read your files",
            Self::Vibration => "vibrate",
            Self::Music => "add music in its own folder",
            Self::FullAccess => "change everything on the player",
        }
    }
}

/// "Can play sound and use the internet."
pub fn may(permissions: &[Permission]) -> String {
    if permissions.contains(&Permission::FullAccess) {
        return "Full access. This app can change anything on the player.".into();
    }
    match permissions {
        [] => "Access limited to the screen and buttons.".into(),
        [one] => format!("Can {}.", one.words()),
        [some @ .., last] => {
            let some: Vec<_> = some.iter().map(|p| p.words()).collect();
            format!("Can {} and {}.", some.join(", "), last.words())
        }
    }
}

/// One program that is not Reborn.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct App {
    pub id: String,
    pub name: String,
    pub version: String,
    pub description: String,
    /// It can be started instead of Reborn.
    pub home: bool,
    /// Installed by the owner (one of the system can't be removed).
    pub removable: bool,
    /// On a storage, ready to install from this folder.
    pub from: Option<String>,
    /// The storage it is on ("SD Card").
    pub storage: &'static str,
    /// The version installed now, for one on a storage.
    pub installed: Option<String>,
    pub permissions: Vec<Permission>,
    /// Its picture's file, when it has one.
    pub icon: Option<String>,
    /// The store's revision; 0 for one that came another way.
    pub revision: u32,
}

/// An app the store offers.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StoreApp {
    pub id: String,
    pub name: String,
    pub author: String,
    pub description: String,
    pub version: String,
    pub revision: u32,
    /// The package's bytes.
    pub size: u64,
    pub permissions: Vec<Permission>,
    /// It is made for a newer player than this one.
    pub too_new: bool,
}

/// The app store as the screen knows it (docs/APP-STORE.md).
#[derive(Clone, Debug, Default)]
pub struct AppStore {
    pub list: StoreList,
    pub apps: Vec<StoreApp>,
    /// Apps taken back: (id, up to this revision, why).
    pub withdrawn: Vec<(String, u32, String)>,
    pub work: Option<StoreWork>,
    /// Update All: how many still wait behind the one on its way.
    pub waiting: usize,
}

/// Whether `offer` asks for something the installed app may not do: the owner has to see that
/// first, so Update All leaves it out.
pub fn asks_for_more(own: &App, offer: &StoreApp) -> bool {
    let granted = |p| own.permissions.contains(p);
    !offer.permissions.iter().all(granted)
}

impl AppStore {
    pub fn app(&self, id: &str) -> Option<&StoreApp> {
        self.apps.iter().find(|a| a.id == id)
    }
    /// Why the store took this app back, when it came from there.
    pub fn withdrawn(&self, app: &App) -> Option<&str> {
        self.withdrawn
            .iter()
            .find(|(id, last, _)| app.revision > 0 && *id == app.id && app.revision <= *last)
            .map(|(_, _, why)| &**why)
    }
    /// The store has a newer revision of this app of its own.
    pub fn update(&self, app: &App) -> Option<&StoreApp> {
        let newer = |offer: &&StoreApp| app.revision > 0 && offer.revision > app.revision;
        self.app(&app.id).filter(newer)
    }
    /// The installed apps with a newer revision this player can run, and that revision.
    pub fn updates<'a>(&'a self, apps: &'a Apps) -> impl Iterator<Item = (&'a App, &'a StoreApp)> {
        let own = apps.apps.iter().filter(|app| app.from.is_none());
        own.filter_map(|app| Some((app, self.update(app).filter(|offer| !offer.too_new)?)))
    }
}

/// How a program failed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Failed {
    pub name: String,
    /// It started in place of Reborn, and Reborn took over again.
    pub replaced: bool,
    /// It ran, but never said that it was ready.
    pub silent: bool,
}

impl Failed {
    pub fn words(&self) -> String {
        let name = &self.name;
        match (self.replaced, self.silent) {
            (true, true) => format!("{name} didn't say it was ready, so Reborn took over."),
            (true, false) => format!("{name} kept stopping, so Reborn took over."),
            _ => format!("{name} stopped by itself the last time."),
        }
    }
}

/// What `y2-platform app list` tells.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Apps {
    pub apps: Vec<App>,
    /// Folders in Apps that can't be used: (folder, why).
    pub rejected: Vec<(String, String)>,
    /// The home that starts with the player, when it is not Reborn.
    pub other_home: Option<String>,
    /// The last program that ended by itself with an error.
    pub failed: Option<Failed>,
}

impl Apps {
    pub fn installed(&self, id: &str) -> Option<&App> {
        self.apps.iter().find(|a| a.from.is_none() && a.id == id)
    }
    pub fn offered(&self, from: &str) -> Option<&App> {
        self.apps.iter().find(|a| a.from.as_deref() == Some(from))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AppRequest {
    Open(String),
    /// From its folder on a storage.
    Install(String),
    /// With everything it saved.
    Remove(String),
    /// Start this home with the player from now on.
    Home(String),
    /// Ask for the store's list when it is due.
    Store,
    /// Install or update from the store.
    Get(String),
    /// Update these from the store, one after the other.
    Update(Vec<String>),
    /// Stop that download, and what waits behind it.
    Cancel,
}
