//! Apps: the platform installs, opens and removes them; each request runs on its own thread.
use crate::*;
use reborn_core::apps::{AppRequest, Apps};
use std::sync::mpsc::{sync_channel, Receiver};

/// The last frame of an app's opening page reaches the panel within this.
const LAST_FRAME: Duration = Duration::from_millis(60);
/// The first frame after an app waits this long for the list of apps.
const LISTED_WITHIN: Duration = Duration::from_millis(500);

/// How a request went (`None`: only the list was asked for), and the apps there are after it.
pub(crate) type AppReply = Receiver<(Option<(AppRequest, Result<(), String>)>, Option<Apps>)>;

/// The apps at the start, before the first platform observation: the drawer has them at once.
pub(crate) fn list_apps() -> AppReply {
    let (tx, rx) = sync_channel(1);
    let _ = thread::Builder::new().name("apps".into()).spawn(move || {
        let _ = tx.send((None, client::apps()));
    });
    rx
}

impl Runtime {
    pub(crate) fn apps_request(&mut self, request: AppRequest) -> Result<(), String> {
        match &request {
            AppRequest::Store => return self.open_app_store(),
            AppRequest::Get(id) => return self.get_app(id.clone()),
            AppRequest::Update(ids) => return self.update_apps(ids.clone()),
            AppRequest::Cancel => {
                self.cancel_app();
                return Ok(());
            }
            AppRequest::Open(id) => {
                if let Some(why) = self.app_taken_back(id) {
                    return Err(format!("Removed from the store: {why}"));
                }
            }
            _ => {}
        }
        // One download or installation at a time.
        if self.model.platform.apps_busy || self.app_store.busy() {
            return Err("Try again in a moment.".into());
        }
        let opens = matches!(request, AppRequest::Open(_));
        if let AppRequest::Open(id) = &request {
            self.ui.start_launch(&self.model, id);
            self.dirty.mark_render();
        }
        // An app starts with everything saved: Reborn is told to end when it opens.
        self.checkpoint();
        let (tx, rx) = sync_channel(1);
        thread::Builder::new()
            .name("apps".into())
            .spawn(move || {
                if opens {
                    // Its page grows meanwhile; what is shown then stays until the app draws.
                    thread::sleep(reborn_ui::LAUNCH + LAST_FRAME);
                }
                let result = client::app_request(&request);
                let _ = tx.send((Some((request, result)), client::apps()));
            })
            .map_err(|e| e.to_string())?;
        self.apps_reply = Some(rx);
        self.model.platform.apps_busy = true;
        Ok(())
    }

    /// The owner left an app with Back held: its tile among the others, without a frame of Home.
    pub(crate) fn after_app(&mut self) {
        let Ok(left) = std::env::var("Y2_SESSION_APPS") else {
            return;
        };
        let list = self.apps_reply.as_ref();
        if let Some((_, apps)) = list.and_then(|r| r.recv_timeout(LISTED_WITHIN).ok()) {
            self.apps_reply = None;
            self.model.platform.snapshot.apps = apps;
        }
        self.ui.open_drawer(&mut self.model, Some(&left));
    }

    /// Said once, on Home, on a player with apps: nothing on Home shows the way to them.
    fn tell_of_drawer(&mut self) {
        if self.model.settings.knows_drawer || self.headless {
            return;
        }
        let opened = self.ui.on_drawer(&self.model);
        if !opened && !self.ui.can_tell_of_drawer(&self.model) {
            return;
        }
        if !opened {
            self.ui.tell_of_drawer();
            self.dirty.mark_render();
        }
        self.model.settings.knows_drawer = true;
        self.checkpoint();
    }

    pub(crate) fn poll_apps(&mut self) {
        self.tell_of_drawer();
        if self.ui.end_launch(false) {
            self.dirty.mark_render();
        }
        let Some((done, apps)) = self.apps_reply.as_ref().and_then(|r| r.try_recv().ok()) else {
            return;
        };
        self.apps_reply = None;
        self.dirty.mark_render();
        let platform = &mut self.model.platform;
        platform.snapshot.apps = apps.or(platform.snapshot.apps.take());
        let Some((request, result)) = done else {
            return;
        };
        platform.apps_busy = false;
        match result {
            Ok(()) => match request {
                AppRequest::Install(_) => self.ui.flash("Installed"),
                AppRequest::Remove(_) => self.ui.flash("Removed"),
                AppRequest::Open(_)
                | AppRequest::Home(_)
                | AppRequest::Store
                | AppRequest::Get(_)
                | AppRequest::Update(_)
                | AppRequest::Cancel => {}
            },
            Err(why) => {
                self.ui.end_launch(true);
                self.ui.flash(why)
            }
        }
    }
}
