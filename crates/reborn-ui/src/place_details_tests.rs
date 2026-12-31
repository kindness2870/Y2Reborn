use super::*;
use crate::{views_places::details, WifiProblem};
use reborn_core::platform::UpdatePhase;

fn player() -> (Ui, AppModel) {
    let mut ui = Ui {
        // 2026-10-12 03:31 UTC.
        clock_fixed: Some(1_791_775_896),
        ..Ui::default()
    };
    ui.wifi.available = true;
    ui.wifi.powered = true;
    ui.wifi.status = WifiStatus::Connected("Home".into());
    let network = |ssid: &str, bars, saved_id| NetworkView {
        ssid: ssid.into(),
        bars,
        security: NetworkSecurity::Password,
        saved_id,
        visible: true,
    };
    ui.wifi.networks = vec![network("Home", 4, Some(1)), network("Café", 1, None)];
    ui.bluetooth.available = true;
    ui.bluetooth.powered = true;
    let device = |name: &str, on: bool| BluetoothDeviceView {
        path: name.into(),
        address: name.into(),
        name: name.into(),
        paired: on,
        bonded: on,
        connected: on,
        audio_ready: on,
        codec: on.then(|| "LDAC".into()),
        connecting: false,
        auto_connect: true,
    };
    ui.bluetooth.devices = vec![device("Buds", true), device("Speaker", false)];
    (ui, AppModel::default())
}

/// The panel beside every row of the open page, by the row's key.
fn panels(ui: &Ui, m: &mut AppModel) -> Vec<(String, Details)> {
    let count = pages::page(ui, m, &[]).rows.len();
    (0..count)
        .map(|focus| {
            m.navigation.focus = focus;
            let page = pages::page(ui, m, &[]);
            assert!(crate::views_places::in_halves(m, &page), "{:?}", m.screen);
            let row = &page.rows[focus];
            (row.key.clone(), details(ui, m, &[], &page, row))
        })
        .collect()
}

fn of_key<'a>(panels: &'a [(String, Details)], key: &str) -> &'a Details {
    &panels.iter().find(|(k, _)| k == key).unwrap().1
}

/// Every list page of the settings stands in two halves, and says something about each row.
#[test]
fn every_list_page_explains_the_row_in_focus() {
    let (mut ui, mut m) = player();
    ui.lastfm.available = true;
    m.platform.snapshot.observed = true;
    m.platform.snapshot.enabled.push("ota".into());
    m.platform.snapshot.update.phase = UpdatePhase::UpToDate;
    for (screen, filter) in [
        (Screen::Wifi, ""),
        (Screen::Bluetooth, ""),
        (Screen::Equalizer, ""),
        (Screen::Equalizer, "custom"),
        (Screen::Balance, ""),
        (Screen::TimeZone, ""),
        (Screen::TimeZone, "country:US"),
        (Screen::DateTime, ""),
        (Screen::HomeMenu, ""),
        (Screen::LastFm, ""),
        (Screen::ErrorReports, ""),
        (Screen::Update, pages::SOFTWARE_UPDATE),
    ] {
        m.screen = screen;
        m.navigation.filter = filter.into();
        for (key, d) in panels(&ui, &mut m) {
            let said =
                !d.words.iter().all(String::is_empty) || !(d.facts.is_empty() && d.foot.is_empty());
            assert!(said, "{screen:?} {filter}: nothing beside {key}");
            assert!(!d.title.is_empty(), "{screen:?} {filter}: {key}");
        }
    }
    ui.lastfm.user = Some("mia".into());
    m.screen = Screen::LastFm;
    m.navigation.filter.clear();
    for (key, d) in panels(&ui, &mut m) {
        assert!(d.words.iter().any(|w| !w.is_empty()), "Last.fm: {key}");
    }
}

#[test]
fn a_network_and_a_device_say_how_they_stand() {
    let (mut ui, mut m) = player();
    m.screen = Screen::Wifi;
    let wifi = panels(&ui, &mut m);
    assert_eq!(of_key(&wifi, "wifi_power").value, "Home");
    let home = of_key(&wifi, "saved:1");
    assert_eq!(
        (home.value.as_str(), home.facts[0].1.as_str()),
        ("Connected", "Strong")
    );
    assert_eq!(of_key(&wifi, "ssid:Café").facts[0].1, "Weak");
    let row = |ui: &Ui, m: &AppModel, i: usize| pages::page(ui, m, &[]).rows[i].clone();
    assert_eq!(mark(&ui, &m, &row(&ui, &m, 1)), Some(Mark::Signal(4)));
    ui.wifi.status = WifiStatus::Connecting("Home".into());
    assert_eq!(mark(&ui, &m, &row(&ui, &m, 1)), Some(Mark::Busy));
    // What went wrong stays in sight on every row.
    ui.wifi.problem = Some(WifiProblem::WrongPassword);
    ui.wifi.problem_network = Some("Home".into());
    for (key, d) in panels(&ui, &mut m) {
        assert!(d.foot.contains("Check the password"), "{key}");
    }
    m.screen = Screen::Bluetooth;
    let bluetooth = panels(&ui, &mut m);
    assert_eq!(of_key(&bluetooth, "bt_device:Buds").facts[0].1, "LDAC");
    assert_eq!(
        of_key(&bluetooth, "bt_device:Speaker").foot,
        "Select to pair."
    );
    m.navigation.focus = 1;
    assert_eq!(mark(&ui, &m, &row(&ui, &m, 1)), Some(Mark::Tick));
}

/// Switched off, the switch stays where it is and the message stands beside it.
#[test]
fn a_radio_that_is_off_keeps_its_page() {
    let (mut ui, mut m) = player();
    ui.wifi.powered = false;
    m.screen = Screen::Wifi;
    let off = panels(&ui, &mut m);
    assert_eq!(off.len(), 1);
    assert_eq!(off[0].1.title, "Wi-Fi Is Off");
}

#[test]
fn a_preset_shows_its_curve_and_a_country_its_time() {
    let (ui, mut m) = player();
    m.screen = Screen::Equalizer;
    let presets = panels(&ui, &mut m);
    let bass = of_key(&presets, "eq_preset:bass");
    assert_eq!(bass.curve, Some([6., 4., 0., 0., 0.]));
    m.screen = Screen::TimeZone;
    let zones = panels(&ui, &mut m);
    assert_eq!(of_key(&zones, "tz_country:DE").value, "05:31");
    // Before the clock is set there is no time to show.
    let unset = Ui {
        clock_fixed: Some(86_400),
        ..Ui::default()
    };
    let zones = panels(&unset, &mut m);
    let germany = of_key(&zones, "tz_country:DE");
    assert_eq!((germany.value.as_str(), germany.facts.len()), ("", 1));
}

/// The row that installs says what is waiting; the switches under it keep their own words.
#[test]
fn an_update_is_explained_beside_what_can_be_done() {
    let (ui, mut m) = player();
    m.platform.snapshot.observed = true;
    m.platform.snapshot.enabled.push("ota".into());
    m.platform.snapshot.update.phase = UpdatePhase::ReadyToInstall;
    m.screen = Screen::Update;
    m.navigation.filter = pages::SOFTWARE_UPDATE.into();
    let update = panels(&ui, &mut m);
    assert_eq!(of_key(&update, "update_install").title, "Ready to Install");
    let notices = of_key(&update, "update_notifications");
    assert_eq!(notices.title, "Update Notifications");
}
