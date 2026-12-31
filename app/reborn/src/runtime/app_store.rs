//! The app store's work (docs/APP-STORE.md): the signed list, and an app on its way to the platform,
//! which installs it. Each on a thread of its own; the main loop collects the results.
use super::skin_store::{answer, no_older, replace, thread, words, LIST_BROKEN};
use crate::*;
use reborn_core::apps::{AppRequest, Permission, StoreApp};
use reborn_core::skin_store::{StoreList, StoreWork};
use reborn_store::apps::{self, AppCatalog, AppEntry};
use reborn_store::{catalog::Key, fetch};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::{atomic::Ordering, Arc};

/// The list is asked for again after this long.
const FRESH: Duration = Duration::from_secs(10 * 60);
const LIST: &str = "app-store.signed";
/// The highest list number seen: an older one is refused, so nobody can hide a withdrawal.
const SERIAL: &str = "state/app-store.json";
/// Where a download is unpacked for the platform.
const WORK: &str = "cache/app-store";
/// What the player's own storage has to keep beside a download (the platform keeps 64 MB too).
const KEEP_FREE: u64 = 80 * 1024 * 1024;

type Installed = Result<Option<reborn_core::apps::Apps>, String>;

#[derive(Default)]
pub(crate) struct AppStore {
    catalog: Option<AppCatalog>,
    asked: Option<Instant>,
    list: Option<Receiver<Result<AppCatalog, String>>>,
    cached: Option<Receiver<Option<AppCatalog>>>,
    /// The list of the last time was looked for at this start.
    read: bool,
    work: Option<Work>,
    /// Update All: the ones still to come.
    waiting: std::collections::VecDeque<String>,
}

struct Work {
    id: String,
    size: u64,
    progress: Arc<fetch::Progress>,
    done: Receiver<Installed>,
}

impl AppStore {
    /// Something is on its way: the player stays awake for it.
    pub(crate) fn busy(&self) -> bool {
        self.work.is_some() || !self.waiting.is_empty()
    }
}

fn trusted(bytes: &[u8], root: &Path, keys: &[Key]) -> Result<AppCatalog, String> {
    let list = AppCatalog::read(bytes, keys).map_err(|_| LIST_BROKEN.to_owned())?;
    no_older(&root.join(SERIAL), list.serial)?;
    Ok(list)
}

fn fetch_list(root: &Path) -> Result<AppCatalog, String> {
    let bytes = fetch::catalog(&fetch::APPS, &fetch::Progress::default())
        .map_err(|e| words(&e).to_owned())?;
    let list = trusted(&bytes, root, apps::KEYS)?;
    let _ = replace(&root.join("cache").join(LIST), &bytes);
    Ok(list)
}

fn cached_list(root: &Path) -> Option<AppCatalog> {
    let bytes = fs::read(root.join("cache").join(LIST)).ok()?;
    trusted(&bytes, root, apps::KEYS).ok()
}

/// Download `entry` and unpack it below `root`; the folder to install from.
fn bring(entry: &AppEntry, root: &Path, progress: &fetch::Progress) -> Result<PathBuf, String> {
    let work = root.join(WORK);
    // What a power cut left.
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).map_err(|e| format!("couldn't be saved ({e})"))?;
    // The unpacked files are there twice for a moment.
    let free = reborn_platform::free_bytes(&work)?;
    if free < KEEP_FREE + 2 * entry.unpacked {
        return Err("Not enough free space on the player.".into());
    }
    let gzip = fetch::file(
        &fetch::APPS,
        &entry.package,
        &entry.sha256,
        entry.size,
        progress,
    )
    .map_err(|e| words(&e).to_owned())?;
    let folder = work.join(&entry.id);
    apps::unpack(entry, &gzip, &folder)?;
    Ok(folder)
}

fn offered(entry: &AppEntry) -> StoreApp {
    let known: Vec<Permission> = entry
        .permissions
        .iter()
        .filter_map(|name| Permission::named(name))
        .collect();
    StoreApp {
        id: entry.id.clone(),
        name: entry.name.clone(),
        author: entry.author.clone(),
        description: entry.description.clone(),
        version: entry.version.clone(),
        revision: entry.revision,
        size: entry.size,
        // One this player can't name can't be shown to the owner either.
        too_new: entry.api > client::APP_INTERFACE || known.len() != entry.permissions.len(),
        permissions: known,
    }
}

impl Runtime {
    /// Ask for the list when it is due.
    pub(crate) fn open_app_store(&mut self) -> Result<(), String> {
        let fresh = self.app_store.asked.is_some_and(|at| at.elapsed() < FRESH);
        if fresh || self.app_store.list.is_some() || !(self.ui.online() || self.headless) {
            return Ok(());
        }
        let root = self.root.clone();
        self.app_store.list = Some(thread(move || fetch_list(&root))?);
        self.ui.app_store.list = StoreList::Loading;
        Ok(())
    }

    pub(crate) fn cancel_app(&mut self) {
        self.app_store.waiting.clear();
        self.ui.app_store.waiting = 0;
        if let Some(work) = &self.app_store.work {
            work.progress.cancel.store(true, Ordering::Relaxed);
        }
    }

    /// Update All: the first now, each next one once the one before it is installed.
    pub(crate) fn update_apps(&mut self, ids: Vec<String>) -> Result<(), String> {
        if self.app_store.busy() {
            return Err("Another app is on its way. Wait for it.".into());
        }
        let mut ids = std::collections::VecDeque::from(ids);
        let Some(first) = ids.pop_front() else {
            return Ok(());
        };
        self.get_app(first)?;
        self.app_store.waiting = ids;
        self.ui.app_store.waiting = self.app_store.waiting.len();
        Ok(())
    }

    /// What Update All does after one app; whether another is on its way.
    fn next_update(&mut self) -> bool {
        let next = self.app_store.waiting.pop_front();
        self.ui.app_store.waiting = self.app_store.waiting.len();
        let Some(id) = next else { return false };
        match self.get_app(id) {
            Ok(()) => true,
            Err(why) => {
                self.cancel_app();
                self.ui.flash(why);
                true
            }
        }
    }

    pub(crate) fn get_app(&mut self, id: String) -> Result<(), String> {
        if self.app_store.work.is_some() || self.model.platform.apps_busy {
            return Err("Another app is on its way. Wait for it.".into());
        }
        let entry = self.app_store.catalog.as_ref().and_then(|c| c.app(&id));
        let Some(entry) = entry.filter(|e| !offered(e).too_new).cloned() else {
            return Err("This app is no longer in the store.".into());
        };
        let (root, size) = (self.root.clone(), entry.size);
        let progress = Arc::new(fetch::Progress::default());
        let shown = progress.clone();
        let done = thread(move || {
            let folder = bring(&entry, &root, &progress)?;
            let from = folder.to_string_lossy().into_owned();
            let result = client::app_request(&AppRequest::Install(from));
            let _ = fs::remove_dir_all(root.join(WORK));
            result.map(|()| client::apps())
        })?;
        self.app_store.work = Some(Work {
            id,
            size,
            progress: shown,
            done,
        });
        self.show_app_work();
        Ok(())
    }

    /// Why the store took back the installed app `id`, if it did: it isn't opened any more.
    pub(crate) fn app_taken_back(&self, id: &str) -> Option<String> {
        let app = self.model.platform.snapshot.apps.as_ref()?.installed(id)?;
        self.ui.app_store.withdrawn(app).map(str::to_owned)
    }

    fn show_apps_list(&mut self, list: AppCatalog) {
        self.ui.app_store.apps = list.apps.iter().map(offered).collect();
        let taken = list.withdrawn.iter();
        self.ui.app_store.withdrawn = taken
            .map(|w| (w.id.clone(), w.revision, w.reason.clone()))
            .collect();
        self.app_store.catalog = Some(list);
        self.dirty.mark_render();
    }

    fn show_app_work(&mut self) {
        let now = self.app_store.work.as_ref().map(|work| StoreWork {
            id: work.id.clone(),
            bytes: work.progress.bytes.load(Ordering::Relaxed),
            size: work.size,
        });
        if self.ui.app_store.work != now {
            self.ui.app_store.work = now;
            self.dirty.mark_render();
        }
    }

    /// Once a start: the list of the last time, which knows what was taken back.
    fn read_cached_apps(&mut self) {
        let there = self.model.platform.snapshot.apps.is_some();
        if there && !self.app_store.read {
            self.app_store.read = true;
            let root = self.root.clone();
            self.app_store.cached = thread(move || cached_list(&root)).ok();
        }
        if let Some(Ok(Some(list))) = answer(&mut self.app_store.cached) {
            if self.app_store.catalog.is_none() {
                self.show_apps_list(list);
            }
        }
    }

    pub(crate) fn poll_app_store(&mut self) {
        self.read_cached_apps();
        // The page opened without Wi-Fi: the list is asked for once there is some.
        let waiting = self.ui.app_store.list == StoreList::None;
        if waiting && self.ui.on_app_store_page(&self.model) && self.ui.online() {
            if let Err(why) = self.open_app_store() {
                self.ui.app_store.list = StoreList::Failed(why);
            }
        }
        if let Some(list) = answer(&mut self.app_store.list) {
            match list.unwrap_or_else(|()| Err(LIST_BROKEN.into())) {
                Ok(list) => {
                    self.app_store.asked = Some(Instant::now());
                    self.ui.app_store.list = StoreList::Ready;
                    self.show_apps_list(list);
                }
                Err(why) => {
                    self.app_warning("app_list", &why, "");
                    self.ui.app_store.list = StoreList::Failed(why);
                    self.dirty.mark_render();
                }
            }
        }
        self.poll_app_work();
    }

    fn poll_app_work(&mut self) {
        self.show_app_work();
        let Some(work) = &self.app_store.work else {
            return;
        };
        let result = match work.done.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err("Something went wrong. Try again.".into()),
        };
        let id = work.id.clone();
        self.app_store.work = None;
        self.show_app_work();
        self.dirty.mark_render();
        match result {
            Ok(apps) => {
                let snapshot = &mut self.model.platform.snapshot;
                snapshot.apps = apps.or(snapshot.apps.take());
                let fields = json!({"app": id});
                self.log
                    .emit(Level::Info, "apps", "app_installed", "", None, fields);
                if !self.next_update() {
                    self.ui.flash("Installed");
                }
            }
            Err(why) => {
                // The list may name a file that was replaced since: ask for it again next time.
                self.app_store.asked = None;
                self.cancel_app();
                if why != words(&fetch::Error::Cancelled) {
                    self.app_warning("app_work", &why, &id);
                }
                self.ui.flash(why);
            }
        }
    }

    fn app_warning(&self, event: &str, why: &str, id: &str) {
        let fields = json!({"app": id});
        self.log.emit(Level::Warn, "apps", event, why, None, fields);
    }
}

#[cfg(test)]
#[path = "app_store_tests.rs"]
mod tests;
