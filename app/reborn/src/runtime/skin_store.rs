//! The skin store's work (docs/SKIN-STORE.md): the signed list, pictures, installing and removing,
//! each on a thread of its own; the main loop collects the results (`poll_store`).
use crate::*;
use reborn_core::skin_store::{OwnSkin, StoreList, StoreRequest, StoreSkin, StoreWork};
use reborn_store::{catalog, fetch, install, Catalog, Entry};
use std::sync::mpsc::{sync_channel, Receiver, TryRecvError};
use std::sync::{atomic::Ordering, PoisonError};

/// The list is asked for again after this long.
const FRESH: Duration = Duration::from_secs(10 * 60);
/// Pictures kept in the cache, newest first: the first one of every skin, and some of the others.
const PICTURES_KEPT: usize = 160;
const LIST: &str = "skin-store.signed";
const PICTURE: &str = "skin-store-";
/// The highest list number seen: an older one is refused, so nobody can hide a withdrawal.
const SERIAL: &str = "state/skin-store.json";
const VERSION: &str = env!("CARGO_PKG_VERSION");
pub(super) const LIST_BROKEN: &str = "Couldn't verify the store list. Try again later.";

/// One thread at a time looks into or changes the Skins folders.
static FOLDERS: Mutex<()> = Mutex::new(());

type Picture = ((String, usize), Option<(u32, u32, Vec<u8>)>);

/// Wi-Fi that came back, or a server that was busy: the open page's picture is tried again.
const RETRY: Duration = Duration::from_secs(5);

#[derive(Default)]
pub(crate) struct SkinStore {
    catalog: Option<Catalog>,
    asked: Option<Instant>,
    list: Option<Receiver<Result<Catalog, String>>>,
    own: Option<Receiver<(Vec<OwnSkin>, Option<Catalog>)>>,
    work: Option<Work>,
    picture: Option<Receiver<Picture>>,
    /// The picture that couldn't be had, and when: asked for again after a while (`RETRY`).
    failed: Option<((String, usize), Instant)>,
    /// A picture for beside the one in the middle of Get Skins, on its way to the cache.
    beside: Option<Receiver<(String, Option<PathBuf>)>>,
    /// Those that couldn't be had; asked for again when the store is opened.
    without: Vec<String>,
    /// The skin in use was looked after at this start (`tend_skins`).
    tended: bool,
}

struct Work {
    id: String,
    removing: bool,
    progress: Arc<fetch::Progress>,
    done: Receiver<Result<(), String>>,
}

/// A folder skins live in, and whether it is on the SD card (read-only between writes).
#[derive(Clone)]
struct Place {
    skins: PathBuf,
    card: bool,
}

impl Place {
    /// Change this folder: alone, and on the SD card inside a write window.
    fn change<T>(&self, work: impl FnOnce(&Path) -> Result<T, String>) -> Result<T, String> {
        let _alone = FOLDERS.lock().unwrap_or_else(PoisonError::into_inner);
        if self.card {
            client::sd_write_window(true)
                .map_err(|_| "The SD card can't be changed right now.".to_owned())?;
        }
        let result = work(&self.skins);
        if self.card {
            let _ = client::sd_write_window(false);
        }
        result
    }
}

#[derive(serde::Serialize, serde::Deserialize, Default)]
struct Seen {
    serial: u64,
}

pub(super) fn words(error: &fetch::Error) -> &'static str {
    match error {
        fetch::Error::Offline => "The store can't be reached. Check Wi-Fi and try again.",
        fetch::Error::Missing => "The store doesn't have it right now. Try again later.",
        fetch::Error::Damaged => "Download damaged. Nothing was installed. Try again.",
        fetch::Error::Cancelled => "Cancelled",
    }
}

/// The list in `bytes`, when its signature holds and it is no older than one seen before.
fn trusted(bytes: &[u8], root: &Path, keys: &[catalog::Key]) -> Result<Catalog, String> {
    let list = Catalog::read(bytes, keys).map_err(|_| LIST_BROKEN.to_owned())?;
    no_older(&root.join(SERIAL), list.serial)?;
    Ok(list)
}

/// Refuse a list older than the newest seen, whose number is kept in `path`.
pub(super) fn no_older(path: &Path, serial: u64) -> Result<(), String> {
    let seen: Seen = fs::read(path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
    if serial < seen.serial {
        return Err(LIST_BROKEN.into());
    }
    if serial > seen.serial {
        let now = Seen { serial };
        let text = serde_json::to_vec(&now).map_err(|e| e.to_string())?;
        replace(path, &text).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Write a small file whole or not at all.
pub(crate) fn replace(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let new = path.with_extension("new");
    let mut file = fs::File::create(&new)?;
    std::io::Write::write_all(&mut file, bytes)?;
    file.sync_all()?;
    fs::rename(new, path)
}

fn fetch_list(root: &Path) -> Result<Catalog, String> {
    let bytes = fetch::catalog(&fetch::SKINS, &fetch::Progress::default())
        .map_err(|e| words(&e).to_owned())?;
    let list = trusted(&bytes, root, catalog::KEYS)?;
    let _ = replace(&root.join("cache").join(LIST), &bytes);
    Ok(list)
}

fn cached_list(root: &Path) -> Option<Catalog> {
    let bytes = fs::read(root.join("cache").join(LIST)).ok()?;
    trusted(&bytes, root, catalog::KEYS).ok()
}

/// A picture from the cache or the store, checked against the list either way.
/// Where a picture of the store lies once it was fetched.
fn picture_file(cache: &Path, picture: &reborn_store::Picture) -> PathBuf {
    let hash = picture.sha256.to_ascii_lowercase();
    cache.join(format!("{PICTURE}{hash}.webp"))
}

fn load_picture(cache: &Path, picture: &reborn_store::Picture) -> Option<(u32, u32, Vec<u8>)> {
    let path = keep_picture(cache, picture)?;
    reborn_media::decode_image(&path, 480, 360).ok()
}

/// The picture's file in the cache, fetched if it is not there whole.
fn keep_picture(cache: &Path, picture: &reborn_store::Picture) -> Option<PathBuf> {
    let hash = picture.sha256.to_ascii_lowercase();
    let path = picture_file(cache, picture);
    let kept = fs::read(&path).is_ok_and(|bytes| reborn_store::sha256(&bytes) == hash);
    if !kept {
        let progress = fetch::Progress::default();
        let bytes = fetch::file(
            &fetch::SKINS,
            &picture.path,
            &hash,
            catalog::PICTURE_MAX,
            &progress,
        )
        .ok()?;
        forget_old_pictures(cache);
        replace(&path, &bytes).ok()?;
    }
    Some(path)
}

fn forget_old_pictures(cache: &Path) {
    let mut kept: Vec<_> = fs::read_dir(cache)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| {
            let name = e.file_name();
            let name = name.to_string_lossy();
            name.starts_with(PICTURE) && name.ends_with(".webp")
        })
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    kept.sort();
    let extra = kept.len().saturating_sub(PICTURES_KEPT - 1);
    for (_, path) in kept.into_iter().take(extra) {
        let _ = fs::remove_file(path);
    }
}

pub(super) fn thread<T: Send + 'static>(
    work: impl FnOnce() -> T + Send + 'static,
) -> Result<Receiver<T>, String> {
    let (tx, rx) = sync_channel(1);
    thread::Builder::new()
        .name("skin-store".into())
        .spawn(move || {
            let _ = tx.send(work());
        })
        .map_err(|e| e.to_string())?;
    Ok(rx)
}

/// A finished thread's answer; `Err`: it ended without one.
pub(super) fn answer<T>(slot: &mut Option<Receiver<T>>) -> Option<Result<T, ()>> {
    let result = match slot.as_ref()?.try_recv() {
        Ok(value) => Ok(value),
        Err(TryRecvError::Empty) => return None,
        Err(TryRecvError::Disconnected) => Err(()),
    };
    *slot = None;
    Some(result)
}

fn offered(entry: &Entry) -> StoreSkin {
    let colour = |i: usize| {
        let hex = entry.swatch.get(i)?.strip_prefix('#')?;
        Some(u32::from_str_radix(hex, 16).ok()? << 8 | 0xFF)
    };
    StoreSkin {
        id: entry.id.clone(),
        name: entry.name.clone(),
        author: entry.author.clone(),
        description: entry.description.clone(),
        license: entry.license.clone(),
        revision: entry.revision,
        size: entry.size,
        needs: (!entry.runs_on(VERSION)).then(|| entry.needs.clone()),
        swatch: colour(0).zip(colour(1)),
        pictures: entry.pictures.iter().map(|p| p.label.clone()).collect(),
    }
}

impl SkinStore {
    /// Something is on its way: the player stays awake for it.
    pub(crate) fn busy(&self) -> bool {
        self.work.is_some()
    }
}

impl Runtime {
    /// The Skins folder of Internal Storage, whatever its letter case; made when a skin arrives.
    fn internal_skins(&self) -> Place {
        let internal = &self.model.settings.music_directory;
        let skins = fs::read_dir(internal)
            .into_iter()
            .flatten()
            .flatten()
            .find(|e| e.file_name().eq_ignore_ascii_case("skins"))
            .map_or_else(|| internal.join("Skins"), |e| e.path());
        Place { skins, card: false }
    }

    /// Where the skin `id` lies, when it is in a Skins folder and not in the system.
    fn place_of(&self, id: &str) -> Option<Place> {
        let dir = &self.ui.themes.iter().find(|t| t.id == id)?.dir;
        let internal = &self.model.settings.music_directory;
        let root = self
            .storage_roots()
            .into_iter()
            .find(|r| dir.starts_with(r))?;
        Some(Place {
            skins: dir.parent()?.to_owned(),
            card: root != *internal,
        })
    }

    /// Look at the skins on the player: their revision, and whether they were changed.
    pub(crate) fn read_own_skins(&mut self) {
        let skins: Vec<(String, PathBuf, bool)> = self
            .ui
            .themes
            .iter()
            .map(|t| (t.id.clone(), t.dir.clone(), self.place_of(&t.id).is_some()))
            .collect();
        let cached = self.skin_store.catalog.is_none().then(|| self.root.clone());
        let read = thread(move || {
            let _alone = FOLDERS.lock().unwrap_or_else(PoisonError::into_inner);
            let own = skins.into_iter().map(|(id, dir, removable)| {
                let receipt = install::receipt(&dir);
                OwnSkin {
                    id,
                    revision: receipt
                        .as_ref()
                        .map_or_else(|| install::shipped_revision(&dir), |r| r.revision),
                    edited: receipt.is_some() && install::edited(&dir),
                    removable,
                    withdrawn: None,
                }
            });
            (own.collect(), cached.and_then(|root| cached_list(&root)))
        });
        self.skin_store.own = read.ok();
    }

    /// Give the pages what the list and the folders say.
    fn show_store(&mut self) {
        let Some(list) = &self.skin_store.catalog else {
            return;
        };
        self.ui.store.skins = list.skins.iter().map(offered).collect();
        let cache = self.root.join("cache");
        let first = list.skins.iter().filter_map(|entry| {
            let file = picture_file(&cache, entry.pictures.first()?);
            file.is_file().then(|| (entry.id.clone(), file))
        });
        self.ui.store.files = first.collect();
        if self.ui.store_may_arrange(&self.model) {
            self.ui.store.arrange(&self.model.settings.theme);
        }
        for own in &mut self.ui.store.own {
            own.withdrawn = (own.revision > 0)
                .then(|| list.withdrawn(&own.id, own.revision))
                .flatten()
                .map(|w| w.reason.clone());
        }
        self.dirty.mark_render();
    }

    pub(crate) fn store_request(&mut self, request: StoreRequest) -> Result<(), String> {
        match request {
            StoreRequest::Open => self.open_store(),
            StoreRequest::Cancel => {
                if let Some(work) = &self.skin_store.work {
                    work.progress.cancel.store(true, Ordering::Relaxed);
                }
                Ok(())
            }
            StoreRequest::Install(id) => self.install_skin(id),
            StoreRequest::Remove(id) => self.remove_skin(id),
        }
    }

    /// For the control socket (`Command::Store`).
    pub(crate) fn store_state(&self) -> Value {
        let store = &self.ui.store;
        json!({"list": store.list, "own": store.own, "busy": self.skin_store.busy(),
            "skins": store.skins.iter().map(|s| &s.id).collect::<Vec<_>>(),
            "notice": self.ui.notice})
    }

    fn open_store(&mut self) -> Result<(), String> {
        self.skin_store.without.clear();
        self.scan_themes();
        self.read_own_skins();
        let fresh = self.skin_store.asked.is_some_and(|at| at.elapsed() < FRESH);
        if fresh || self.skin_store.list.is_some() || !(self.ui.online() || self.headless) {
            return Ok(());
        }
        let root = self.root.clone();
        self.skin_store.list = Some(thread(move || fetch_list(&root))?);
        self.ui.store.list = StoreList::Loading;
        Ok(())
    }

    fn install_skin(&mut self, id: String) -> Result<(), String> {
        if self.skin_store.busy() {
            return Err("Wait for the current skin to finish downloading.".into());
        }
        let Some(entry) = self.skin_store.catalog.as_ref().and_then(|c| c.skin(&id)) else {
            return Err("This skin is no longer in the store.".into());
        };
        let entry = entry.clone();
        let place = self.place_of(&id).unwrap_or_else(|| self.internal_skins());
        let progress = Arc::new(fetch::Progress::default());
        let shown = progress.clone();
        let done = thread(move || {
            let gzip = fetch::file(
                &fetch::SKINS,
                &entry.package,
                &entry.sha256,
                entry.size,
                &progress,
            )
            .map_err(|e| words(&e).to_owned())?;
            place.change(|skins| {
                install::install(skins, &entry, &gzip, &|dir| {
                    let decode = |path: &Path, w, h| reborn_media::decode_image(path, w, h);
                    skins::load(dir, &entry.id, &decode).map(drop)
                })
            })
        })?;
        self.skin_store.work = Some(Work {
            id,
            removing: false,
            progress: shown,
            done,
        });
        self.show_work();
        Ok(())
    }

    fn remove_skin(&mut self, id: String) -> Result<(), String> {
        if self.skin_store.busy() {
            return Err("Wait for the current skin to finish downloading.".into());
        }
        let place = self
            .place_of(&id)
            .ok_or("Built-in skins can't be removed.")?;
        let folder = id.clone();
        let done = thread(move || place.change(|skins| install::remove(skins, &folder)))?;
        self.skin_store.work = Some(Work {
            id,
            removing: true,
            progress: Arc::default(),
            done,
        });
        Ok(())
    }

    /// The download as the pages show it.
    fn show_work(&mut self) {
        let now = self.skin_store.work.as_ref().filter(|w| !w.removing);
        let now = now.map(|work| StoreWork {
            id: work.id.clone(),
            bytes: work.progress.bytes.load(Ordering::Relaxed),
            size: self.ui.store.skin(&work.id).map_or(0, |s| s.size),
        });
        if self.ui.store.work != now {
            self.ui.store.work = now;
            self.dirty.mark_render();
        }
    }

    /// The pages opened without the list, or without Wi-Fi: it is asked for once there is some
    /// (back from Wi-Fi's page, or a session that ended here).
    fn open_waiting_store(&mut self) {
        let waiting = self.ui.store.list == StoreList::None && self.skin_store.list.is_none();
        if waiting && self.ui.on_store_page(&self.model) && self.ui.online() {
            if let Err(why) = self.open_store() {
                self.ui.store.list = StoreList::Failed(why);
            }
        }
    }

    pub(crate) fn poll_store(&mut self) {
        self.tend_skins();
        self.open_waiting_store();
        if let Some(Ok((own, cached))) = answer(&mut self.skin_store.own) {
            self.ui.store.own = own;
            self.skin_store.catalog = self.skin_store.catalog.take().or(cached);
            self.show_store();
            self.dirty.mark_render();
        }
        if let Some(list) = answer(&mut self.skin_store.list) {
            match list.unwrap_or_else(|()| Err(LIST_BROKEN.into())) {
                Ok(list) => {
                    self.skin_store.catalog = Some(list);
                    self.skin_store.asked = Some(Instant::now());
                    self.ui.store.list = StoreList::Ready;
                    self.show_store();
                }
                Err(why) => {
                    self.store_warning("skin_list", &why, "");
                    self.ui.store.list = StoreList::Failed(why);
                    self.dirty.mark_render();
                }
            }
        }
        self.poll_store_work();
        self.poll_store_picture();
        self.poll_store_neighbours();
    }

    /// Once the picture in the middle of Get Skins is there, fetch the ones beside it, one after
    /// the other.
    fn poll_store_neighbours(&mut self) {
        if let Some(Ok((id, file))) = answer(&mut self.skin_store.beside) {
            match file {
                Some(file) => {
                    self.ui.store.files.insert(id, file);
                    self.dirty.mark_render();
                }
                None => self.skin_store.without.push(id),
            }
        }
        let store = &self.skin_store;
        let free = store.beside.is_none() && store.picture.is_none();
        if !free || self.ui.store.picture.is_none() || !(self.ui.online() || self.headless) {
            return;
        }
        let wanted = self.ui.store_neighbours(&self.model).into_iter();
        let Some(id) = wanted.into_iter().find(|id| !store.without.contains(id)) else {
            return;
        };
        let entry = store.catalog.as_ref().and_then(|c| c.skin(&id));
        let Some(picture) = entry.and_then(|e| e.pictures.first()).cloned() else {
            self.skin_store.without.push(id);
            return;
        };
        let cache = self.root.join("cache");
        let load = thread(move || (id, keep_picture(&cache, &picture)));
        self.skin_store.beside = load.ok();
    }

    fn poll_store_work(&mut self) {
        self.show_work();
        let Some(work) = &self.skin_store.work else {
            return;
        };
        let result = match work.done.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err("Something went wrong. Try again.".into()),
        };
        let (id, removing) = (work.id.clone(), work.removing);
        self.skin_store.work = None;
        self.show_work();
        self.scan_themes();
        self.read_own_skins();
        self.dirty.mark_render();
        if let Err(why) = result {
            // The list may name a file that was replaced since: ask for it again next time.
            self.skin_store.asked = None;
            if why != words(&fetch::Error::Cancelled) {
                self.store_warning("skin_work", &why, &id);
            }
            return self.ui.flash(why);
        }
        let event = if removing {
            "skin_removed"
        } else {
            "skin_installed"
        };
        let fields = json!({"skin": id});
        self.log.emit(Level::Info, "skins", event, "", None, fields);
        let there = self.ui.themes.iter().any(|t| t.id == id);
        if self.model.settings.theme == id {
            // The new version shows at once; a removed one gives Reborn's own look.
            let next = if there { id } else { String::new() };
            let _ = self.effect(Effect::SetTheme(next));
        }
        self.ui
            .flash(if removing { "Removed" } else { "Downloaded" });
    }

    fn store_warning(&self, event: &str, why: &str, id: &str) {
        let fields = json!({"skin": id});
        self.log
            .emit(Level::Warn, "skins", event, why, None, fields);
    }

    /// Fetch the picture the open page shows, and let go of it after.
    fn poll_store_picture(&mut self) {
        // A film's picture is in the same texture.
        let film = self.ui.video.width > 0;
        let wanted = self.ui.store_picture(&self.model).filter(|_| !film);
        if let Some(Ok((what, picture))) = answer(&mut self.skin_store.picture) {
            let renderer = self
                .graphics
                .as_mut()
                .filter(|_| wanted.as_ref() == Some(&what));
            if let Some(renderer) = renderer {
                let shown = picture.is_some_and(|(w, h, rgba)| renderer.video(&rgba, w, h).is_ok());
                if shown {
                    self.remember_picture(&what);
                    self.ui.store.picture = Some(what);
                    self.dirty.mark_render();
                } else {
                    self.skin_store.failed = Some((what, Instant::now()));
                }
            }
        }
        let Some(wanted) = wanted else {
            self.skin_store.failed = None;
            if self.ui.store.picture.take().is_some() && !film {
                if let Some(renderer) = self.graphics.as_mut() {
                    renderer.forget_video();
                }
            }
            return;
        };
        let online = self.ui.online() || self.headless;
        let failed = self.skin_store.failed.as_ref();
        let wait =
            failed.is_some_and(|(what, at)| *what == wanted && (!online || at.elapsed() < RETRY));
        let there = self.ui.store.picture.as_ref() == Some(&wanted);
        if there || wait || self.skin_store.picture.is_some() {
            return;
        }
        if wanted.1 == reborn_ui::SHIPPED_PICTURE {
            let small = self.ui.skin_pictures.get(&wanted.0);
            let file = small.and_then(|small| reborn_platform::skin_pictures::large(small));
            self.skin_store.picture = thread(move || {
                let decode = |file: PathBuf| reborn_media::decode_image(&file, 480, 360).ok();
                (wanted, file.and_then(decode))
            })
            .ok();
            return;
        }
        let entry = self
            .skin_store
            .catalog
            .as_ref()
            .and_then(|c| c.skin(&wanted.0));
        let Some(picture) = entry.and_then(|e| e.pictures.get(wanted.1)).cloned() else {
            return;
        };
        let cache = self.root.join("cache");
        self.skin_store.picture = thread(move || (wanted, load_picture(&cache, &picture))).ok();
    }

    /// A skin's first picture is in the cache now: its small one can be made from it.
    fn remember_picture(&mut self, (id, index): &(String, usize)) {
        let catalog = self.skin_store.catalog.as_ref();
        let picture = catalog.and_then(|c| c.skin(id)?.pictures.first());
        if let Some(picture) = picture.filter(|_| *index == 0) {
            let file = picture_file(&self.root.join("cache"), picture);
            self.ui.store.files.insert(id.clone(), file);
        }
    }

    /// Once a start, when Internal Storage is there: finish what a power cut left, and copy a
    /// shipped skin in use to Skins, so that it stays when a later Reborn no longer ships it.
    fn tend_skins(&mut self) {
        if self.skin_store.tended || !self.platform_observed || self.headless {
            return;
        }
        self.skin_store.tended = true;
        // Settings shows the skin in use and counts the others before Skins is opened.
        self.scan_themes();
        let place = self.internal_skins();
        let id = self.model.settings.theme.clone();
        let used = self.ui.themes.iter().find(|t| t.id == id);
        let shipped = used
            .map(|t| t.dir.clone())
            .filter(|dir| dir.starts_with(skins::SHIPPED));
        let log = self.log.clone();
        let _ = thread(move || {
            let kept = place.change(|skins| {
                install::recover(skins);
                shipped.map_or(Ok(false), |from| install::keep_shipped(&from, skins, &id))
            });
            if let Err(why) = kept {
                let fields = json!({"skin": id});
                log.emit(Level::Warn, "skins", "skin_keep", &why, None, fields);
            }
        });
    }
}

#[cfg(test)]
#[path = "skin_store_tests.rs"]
mod tests;
