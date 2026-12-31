//! `Runtime`'s methods, by area (the struct and its small helpers are in main.rs).
mod apps;
pub(crate) use apps::{list_apps, AppReply};
mod art_owner;
#[cfg(test)]
pub(crate) use art_owner::keeps_art;
pub(crate) use art_owner::{art_owner_of, ArtOwner};
mod audio;
#[cfg(test)]
pub(crate) use audio::keep_live_parts;
mod app_store;
mod effects;
mod idle;
mod platform;
pub(crate) mod queue;
mod radio;
mod saver;
pub(crate) use app_store::AppStore;
mod skin_store;
pub(crate) use skin_store::{replace as replace_file, SkinStore};
mod sleep;
mod themes;
mod transport;
mod whats_new;
