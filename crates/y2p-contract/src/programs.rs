//! Programs: what a manifest says (`manifest.json`), which one is in front (`front.json`), the
//! owner's choice of home, and what `y2-platform app` answers (docs/design/programs.md).
// SPDX-License-Identifier: MIT
use crate::lenient;
use crate::power::ProcessIdentity;
use serde::{Deserialize, Serialize};

/// The version of the program interface: a manifest asking for a newer one is refused.
pub const API: u32 = 4;

/// What an app may use beyond the screen, the buttons and its own folder. The owner reads it before
/// installing; the session enforces it (docs/design/app-isolation.md).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Permission {
    Sound,
    Network,
    /// Reading Internal Storage and the SD card.
    Files,
    Vibration,
    /// Adding, listing and removing music in its own folder on each storage (since interface 3).
    Music,
    /// Runs as root with everything: never in the store.
    FullAccess,
}

impl Permission {
    /// What a program written for interface 1, which had no permissions, gets.
    pub const ORDINARY: [Self; 4] = [Self::Sound, Self::Network, Self::Files, Self::Vibration];

    /// The first interface that has it.
    pub fn since(self) -> u32 {
        match self {
            Self::Music => 3,
            _ => 2,
        }
    }
}

/// What a program is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    /// Starts at boot; an app returns to it.
    Home,
    /// Opened from the home.
    App,
}

/// Who handles Power, the idle screen and sleep.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PowerOwner {
    /// The session: the program is told when its screen goes off and on.
    #[default]
    Platform,
    /// The program itself, over its own control socket (a home of the image only).
    Program,
}

/// Who gets the buttons of an app.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Buttons {
    /// Holding Back leaves the app.
    #[default]
    Standard,
    /// Every button is the app's, also held. Holding Power asks it for its menu (since interface 4).
    Game,
}

impl Buttons {
    fn is_standard(&self) -> bool {
        *self == Self::Standard
    }
}

/// `manifest.json`: strict, so a mistake is told to its author instead of being ignored.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub schema: u32,
    /// Lowercase letters, digits, `-` and `.`; its folder and data keep this name.
    pub id: String,
    pub name: String,
    pub version: String,
    /// The program interface it was written for ([`API`]).
    pub api: u32,
    pub role: Role,
    /// The program: below its own folder, or a full path for one of the image.
    pub exec: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub args: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Since interface 2.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub permissions: Vec<Permission>,
    /// Since interface 4.
    #[serde(default, skip_serializing_if = "Buttons::is_standard")]
    pub buttons: Buttons,
    // The rest is for programs of the image only.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub default: bool,
    #[serde(default)]
    pub power: PowerOwner,
    /// The program's own control socket (with `power: program`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub control: Option<String>,
    /// It takes the display over from the boot screen itself.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub splash_handoff: bool,
    /// Private directories made before it starts.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub directories: Vec<String>,
    /// Where its stderr and exits are kept.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logs: Option<String>,
}

impl Manifest {
    /// What it may use. Interface 1: a home (it installs and opens programs) everything, an app
    /// what is ordinary.
    pub fn granted(&self) -> Vec<Permission> {
        match (self.api, self.role) {
            (1, Role::Home) => vec![Permission::FullAccess],
            (1, Role::App) => Permission::ORDINARY.into(),
            _ => self.permissions.clone(),
        }
    }
}

/// `store.json` in a program's folder: the store's revision it is.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StoreReceipt {
    pub id: String,
    #[serde(deserialize_with = "lenient::or_default")]
    pub revision: u32,
}

/// `front.json`: the program in front, written by the session daemon (in /run, so never another
/// boot's).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Front {
    pub schema: u32,
    pub id: String,
    pub role: Role,
    pub exec: String,
    pub program: ProcessIdentity,
    /// Whose acknowledgement a shutdown waits for: the program, or the session for it.
    pub client: ProcessIdentity,
    /// The session daemon.
    pub session: ProcessIdentity,
    /// The socket that answers `status`, `sleep_prepare` and `sleep_restore`.
    pub control: String,
}

/// The owner's choice of home (`home.json`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct HomeChoice {
    pub schema: u32,
    #[serde(deserialize_with = "lenient::text")]
    pub id: Option<String>,
}

/// Where a program is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    Image,
    Installed,
    /// On Internal Storage or the SD card, ready to install.
    Internal,
    Sd,
}

/// One program as `app list` shows it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Program {
    pub id: String,
    pub name: String,
    pub version: String,
    pub role: Role,
    pub place: Place,
    #[serde(default)]
    pub description: Option<String>,
    /// The folder to install from (on a storage only).
    #[serde(default)]
    pub from: Option<String>,
    /// The version installed now, for one on a storage.
    #[serde(default)]
    pub installed: Option<String>,
    #[serde(default)]
    pub permissions: Vec<Permission>,
    /// Its picture (`icon.png` in its folder), when it has one.
    #[serde(default)]
    pub icon: Option<String>,
    /// The store's revision of an installed one; none for one copied by hand.
    #[serde(default)]
    pub store_revision: Option<u32>,
}

/// A folder in `Apps` that is no program, and why.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rejected {
    pub from: String,
    pub reason: String,
}

/// How the last program that failed ended (`program-last.json`).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LastFailure {
    pub schema: u32,
    pub id: String,
    pub name: String,
    /// `exited`, `signalled`, `not_started`, `no_first_frame`.
    pub reason: String,
    pub status: Option<i32>,
    /// The default home runs instead of it, until the owner chooses it again or the next start.
    pub home_replaced: bool,
}

/// `y2-platform app list`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Programs {
    pub schema: String,
    /// The home chosen (the default one without a choice), and the program in front.
    pub home: Option<String>,
    pub default_home: Option<String>,
    pub front: Option<String>,
    pub programs: Vec<Program>,
    pub rejected: Vec<Rejected>,
    pub last_failure: Option<LastFailure>,
}

/// `y2-platform app install|remove|home|open|close`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Done {
    pub schema: String,
    pub ok: bool,
    pub id: Option<String>,
    /// Why not, as a short code.
    pub reason: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_manifest_is_strict_and_its_image_fields_have_defaults() {
        let text = r#"{"schema":1,"id":"hello","name":"Hello","version":"1","api":1,
            "role":"app","exec":"hello"}"#;
        let manifest: Manifest = serde_json::from_str(text).unwrap();
        assert_eq!(manifest.power, PowerOwner::Platform);
        assert!(!manifest.default && !manifest.splash_handoff);
        let typo = text.replace("\"exec\"", "\"excec\"");
        assert!(serde_json::from_str::<Manifest>(&typo).is_err());
        assert_eq!(manifest.granted(), Permission::ORDINARY, "interface 1");
        let mut newer = manifest.clone();
        newer.api = 2;
        assert_eq!(newer.granted(), []);
        newer.permissions = vec![Permission::Files];
        assert_eq!(newer.granted(), [Permission::Files]);
        let home = Manifest {
            role: Role::Home,
            ..manifest
        };
        assert_eq!(home.granted(), [Permission::FullAccess]);
    }
}
