//! Settings → Music & Storage, and its Wi-Fi Share page: the address and the code another device needs, or
//! why sharing is not running.
use super::*;

/// Settings → Music & Storage: the scan, the storages, Wi-Fi Share and Last.fm.
pub(super) fn page(ui: &Ui, m: &AppModel, tracks: &[Track]) -> Page {
    if m.navigation.filter == crate::SHARE {
        return share(ui);
    }
    // Short enough for the value column; the root row counts the songs too.
    let scan = if m.library.scanning {
        "Scanning…".to_owned()
    } else if m.library.error.is_some() {
        "Last scan interrupted".to_owned()
    } else {
        crate::components::count(ui.library_counts(m, tracks)[2], "song", "songs")
    };
    let storage = free_text(&m.platform.snapshot.storage.internal)
        .map(|t| t.split(" free").next().unwrap_or("").to_owned() + " free")
        .unwrap_or_default();
    if m.navigation.filter == crate::for_you::HISTORY {
        return crate::for_you::history(ui, m);
    }
    if m.navigation.filter == crate::list_actions::UNREAD {
        return Page::rows(crate::list_actions::unread_rows(m));
    }
    let mut unread = vec![];
    if !m.library.unread.is_empty() {
        let n = m.library.unread.len();
        let files = crate::components::count(n, "file", "files");
        unread.push(row("Unreadable Files", "unread_files", files).with_kind(RowKind::Chevron));
    }
    let mut rows = vec![
        disabled(
            row("Scan for Music", "scan_library", scan),
            !m.library.scanning,
        ),
        row("Storage", "storage", storage).with_kind(RowKind::Chevron),
        row("Wi-Fi Share", "wifi_share", "Copy music over Wi-Fi").with_kind(RowKind::Chevron),
        row("Find Lyrics Online", "find_lyrics", "")
            .with_kind(RowKind::Toggle(m.settings.find_lyrics)),
        row("Last.fm", "lastfm", lastfm_summary(ui, m)).with_kind(RowKind::Chevron),
        row(
            "Listening History",
            crate::for_you::HISTORY,
            if m.settings.learn { "On" } else { "Off" },
        )
        .with_kind(RowKind::Chevron),
    ];
    // Only while there are any: right under the scan that left them out.
    rows.splice(1..1, unread);
    let last = m.library.last_scan.as_ref().filter(|_| !m.library.scanning);
    Page {
        status: last.and_then(crate::components::left_out_note),
        ..Page::rows(rows)
    }
}

fn share(ui: &Ui) -> Page {
    let share = &ui.share;
    let online = matches!(
        ui.wifi.status,
        WifiStatus::Connected(_) | WifiStatus::NoInternet(_)
    );
    if !online {
        return Page::hero(
            "Connect to Wi-Fi",
            "Connect both devices to the same Wi-Fi network.",
        )
        .with_rows(vec![row("Connect to Wi-Fi", "radio_wifi", "")]);
    }
    if let Some(error) = &share.error {
        return Page::hero("Wi-Fi Share", error).with_rows(vec![row("Back", "share_stop", "")]);
    }
    if share.address.is_empty() {
        return Page::hero("Starting Wi-Fi Share…", "One moment.");
    }
    let activity = match (share.busy, share.received) {
        (true, _) => "Receiving…".to_owned(),
        (false, 0) => String::new(),
        (false, n) => crate::components::count(n as usize, "file received", "files received"),
    };
    Page {
        hero: Some(Hero {
            title: share.address.clone(),
            body: format!("Code {}", share.code),
        }),
        ..Page::rows(vec![row("Stop Sharing", "share_stop", activity)])
    }
}
