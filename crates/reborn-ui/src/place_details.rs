//! What the panel of a settings page says about rows that are no plain setting: a network, a device, a
//! sound preset, a country's time, an update. `views_places` shows it in Reborn's own look and
//! `skin::halves` in every skin's.
use crate::{
    pages::{self, Page},
    settings_help, time_zone,
    views_places::Details,
    BluetoothDeviceView, Item, NetworkView, RowKind, Ui, WifiStatus,
};
use reborn_core::{clock, platform::NetworkSecurity, AppModel, Screen};

/// What stands at the end of a row, where that is no switch, check or chevron.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mark {
    /// A network's signal, 0 to 4 bars.
    Signal(u8),
    /// Something is under way.
    Busy,
    /// Connected.
    Tick,
}

fn network<'a>(ui: &'a Ui, key: &str) -> Option<&'a NetworkView> {
    let mut networks = ui.wifi.networks.iter();
    match key.strip_prefix("saved:") {
        Some(id) => networks.find(|n| n.saved_id.is_some_and(|saved| saved.to_string() == id)),
        None => {
            let ssid = key.strip_prefix("ssid:")?;
            networks.find(|n| n.ssid == ssid)
        }
    }
}

/// A row's state line that says it is on its way ("Connecting…").
fn under_way(row: &Item) -> bool {
    row.secondary.ends_with('…')
}

pub(crate) fn mark(ui: &Ui, m: &AppModel, row: &Item) -> Option<Mark> {
    match m.screen {
        Screen::Wifi if row.key == "wifi_scan" => ui.wifi.scan.active().then_some(Mark::Busy),
        Screen::Wifi => {
            let network = network(ui, &row.key)?;
            Some(match under_way(row) {
                true => Mark::Busy,
                false => Mark::Signal(if network.visible {
                    network.bars.min(4)
                } else {
                    0
                }),
            })
        }
        Screen::Bluetooth if row.key == "bt_scan" => {
            ui.bluetooth.scan.active().then_some(Mark::Busy)
        }
        Screen::Bluetooth => {
            let device = ui.device(Some(&row.key))?;
            if under_way(row) {
                Some(Mark::Busy)
            } else {
                device.usable_audio().then_some(Mark::Tick)
            }
        }
        _ => None,
    }
}

/// A connection stands: its line is in the accent.
pub(crate) fn connected(m: &AppModel, row: &Item) -> bool {
    matches!(m.screen, Screen::Wifi | Screen::Bluetooth) && row.secondary.starts_with("Connected")
}

fn busy(ui: &Ui, device: &BluetoothDeviceView) -> bool {
    ui.bluetooth_busy()
        .is_some_and(|(name, _)| name == device.name)
}

fn fact(name: &str, value: impl Into<String>) -> (String, String) {
    (name.to_owned(), value.into())
}

/// What is said about a row of a page of this kind; `None`: it is a plain setting.
pub(crate) fn of(ui: &Ui, m: &AppModel, page: &Page, row: &Item) -> Option<Details> {
    // Off, or an update waiting: the page's own message beside what can be done about it.
    let own = ["update_notifications", "whats_new"].contains(&row.key.as_str());
    if let Some(hero) = page.hero.as_ref().filter(|_| !own) {
        return Some(Details {
            title: hero.title.clone(),
            words: vec![hero.body.clone()],
            ..Details::default()
        });
    }
    let mut out = match m.screen {
        Screen::Wifi => wifi(ui, row)?,
        Screen::Bluetooth => bluetooth(ui, m, row)?,
        Screen::Equalizer => equalizer(ui, m, row),
        Screen::TimeZone => zone(ui, m, row)?,
        _ => return None,
    };
    out.title = row.label.clone();
    Some(out)
}

fn wifi(ui: &Ui, row: &Item) -> Option<Details> {
    let status = pages::wifi_status_line(ui).unwrap_or_default();
    if row.key == "wifi_power" {
        let name = ui.wifi.status.network()?;
        let state = match &ui.wifi.status {
            WifiStatus::Connecting(_) | WifiStatus::GettingAddress(_) => "Connecting…",
            WifiStatus::NoInternet(_) => "No internet",
            _ => "Connected",
        };
        return Some(Details {
            value: name.to_owned(),
            facts: vec![fact("Status", state)],
            foot: status,
            ..Details::default()
        });
    }
    let network = network(ui, &row.key)?;
    let mut facts = vec![];
    if network.visible {
        let signal = match network.bars {
            0 | 1 => "Weak",
            2 => "Fair",
            _ => "Strong",
        };
        facts.push(fact("Signal", signal));
    }
    let password = match network.security {
        NetworkSecurity::Password => "Needed",
        NetworkSecurity::Open => "None",
        NetworkSecurity::Unsupported(_) => "",
    };
    if !password.is_empty() {
        facts.push(fact("Password", password));
    }
    let foot = match (status.is_empty(), network.saved_id) {
        (false, _) => status,
        (true, Some(_)) => "Hold Select for options.".to_owned(),
        (true, None) if row.enabled => "Select to connect.".to_owned(),
        (true, None) => String::new(),
    };
    Some(Details {
        value: row.secondary.clone(),
        facts,
        foot,
        ..Details::default()
    })
}

fn bluetooth(ui: &Ui, m: &AppModel, row: &Item) -> Option<Details> {
    let status = pages::bluetooth_status(ui, m).unwrap_or_default();
    if row.key == "bt_power" {
        let playing = ui.bluetooth.devices.iter().find(|d| d.usable_audio())?;
        return Some(Details {
            value: playing.name.clone(),
            facts: vec![fact("Status", "Connected")],
            foot: status,
            ..Details::default()
        });
    }
    let device = ui.device(Some(&row.key))?;
    let mut facts = vec![];
    if let Some(codec) = device.codec.as_ref().filter(|_| device.usable_audio()) {
        facts.push(fact("Codec", codec.as_str()));
    }
    if device.saved_pairing() {
        let by_itself = if device.auto_connect { "On" } else { "Off" };
        facts.push(fact("Auto-connect", by_itself));
    }
    let foot = if busy(ui, device) {
        "Keep the headphones close.".to_owned()
    } else if !status.is_empty() {
        status
    } else if device.saved_pairing() {
        "Hold Select for options.".to_owned()
    } else {
        "Select to pair.".to_owned()
    };
    Some(Details {
        value: row.secondary.clone(),
        facts,
        foot,
        ..Details::default()
    })
}

/// A preset, a profile or a band, over the curve it gives. A headphone profile shows its filters'
/// response (without the preamp, as AutoEQ draws it) at the five band frequencies.
fn equalizer(ui: &Ui, m: &AppModel, row: &Item) -> Details {
    let saved = m.settings.eq_profile.as_ref();
    let key = row.key.as_str();
    let file = key
        .strip_prefix("eq_profile_file:")
        .and_then(|i| ui.eq_profiles.get(i.parse::<usize>().ok()?));
    let response = |p: &reborn_core::eq::EqProfile| {
        reborn_core::EQ_FREQUENCIES.map(|hz| {
            reborn_core::eq::response_db(&p.bands, f64::from(hz), 48_000.).clamp(-12., 12.) as f32
        })
    };
    let preset = pages::EQ_PRESETS
        .iter()
        .find(|(_, name, _)| key.strip_prefix("eq_preset:") == Some(name));
    let curve = match (preset, file) {
        (Some((_, _, gains)), _) => Some(gains.map(f32::from)),
        // A file that was not chosen yet has not been read.
        (None, Some(file)) => saved.filter(|p| p.name == file.name).map(response),
        (None, None) if key.starts_with("eq_profile") => saved.map(response),
        (None, None) if key == "eq_reset" => Some([0.; 5]),
        (None, None) => Some(pages::eq_gains(m).map(f32::from)),
    };
    let band = key
        .strip_prefix("eq_band:")
        .and_then(|i| m.settings.eq_bands.get(i.parse::<usize>().ok()?));
    let level = key
        .starts_with("eq_band:")
        .then(|| (band.map_or(0., |b| b.gain_db) + 12.) / 24.);
    let value = match row.kind {
        RowKind::Check(true) => "In use".to_owned(),
        _ => row.secondary.clone(),
    };
    Details {
        value,
        curve,
        level: level.map(|l| (l.clamp(0., 1.), false)),
        words: settings_help::hint(key)
            .into_iter()
            .map(str::to_owned)
            .collect(),
        ..Details::default()
    }
}

/// A country or a city: what time it is there.
fn zone(ui: &Ui, m: &AppModel, row: &Item) -> Option<Details> {
    let (place, zone) = if let Some(zone) = row.key.strip_prefix("tz_set:") {
        (row.secondary.clone(), zone)
    } else {
        let code = row.key.strip_prefix("tz_country:")?;
        let (_, _, zones) = clock::countries().iter().find(|(c, _, _)| *c == code)?;
        match time_zone::single_zone(zones) {
            Some(zone) => (row.secondary.clone(), zone),
            None => {
                return Some(Details {
                    value: row.secondary.clone(),
                    words: vec!["Select to choose a city.".to_owned()],
                    ..Details::default()
                })
            }
        }
    };
    let local = clock::zone(zone)?.local(time_zone::now(ui));
    let twelve = clock::twelve_hour(zone);
    let mut facts = vec![];
    if time_zone::clock_set(ui) {
        facts.push(fact("Date", clock::date_text(&local, twelve)));
    }
    if !place.is_empty() {
        facts.push(fact("Offset", place));
    }
    let chosen = row.kind == RowKind::Check(true);
    let foot = match (chosen, m.settings.zone_auto()) {
        (true, _) => "In use.",
        (false, true) => "Select to use this zone and turn Automatic off.",
        (false, false) => "Select to use this time zone.",
    };
    Some(Details {
        value: match time_zone::clock_set(ui) {
            true => clock::clock_text(&local, twelve),
            false => String::new(),
        },
        facts,
        foot: foot.to_owned(),
        ..Details::default()
    })
}

#[cfg(test)]
#[path = "place_details_tests.rs"]
mod tests;
