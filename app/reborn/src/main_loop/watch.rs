//! What the owner hears or sees go wrong without an error: sound that breaks off again and again
//! (kept as an incident with what surrounded it) and a screen that draws slowly.
use crate::{runtime::queue::output_kind, Runtime};
use reborn_core::Screen;
use reborn_observability::{Level, Observer};
use reborn_platform::{bluetooth::Status as Bluetooth, wifi::Status as Wifi};
use serde_json::{json, Value};
use std::{
    collections::VecDeque,
    path::Path,
    time::{Duration, Instant},
};

/// This many breaks within [`WINDOW`] are an incident; a single one happens at a wake or a scan.
const BREAKS: f64 = 3.;
const WINDOW: Duration = Duration::from_secs(60);
/// The next incident is written this long after one.
const AGAIN: Duration = Duration::from_secs(600);
/// Where the platform reads incidents (its session's logs, there on the player only).
const SESSION_LOGS: &str = "/data/logs/session";

/// Counts the breaks of the last minute.
#[derive(Default)]
pub(super) struct Dropouts {
    /// When, and how many so far.
    seen: VecDeque<(Instant, f64)>,
    last: Option<Instant>,
    incidents: u64,
}

impl Dropouts {
    /// How many breaks the last minute had, if that is an incident now.
    fn incident(&mut self, total: f64, now: Instant) -> Option<f64> {
        if self.seen.back().is_none_or(|(_, count)| *count != total) {
            self.seen.push_back((now, total));
        }
        // The first entry is what there was before the window.
        while self
            .seen
            .get(1)
            .is_some_and(|(at, _)| now.saturating_duration_since(*at) > WINDOW)
        {
            self.seen.pop_front();
        }
        let first = self.seen.front().map_or(total, |(_, count)| *count);
        let breaks = total - first;
        let quiet = self
            .last
            .is_some_and(|at| now.saturating_duration_since(at) < AGAIN);
        if breaks < BREAKS || quiet {
            return None;
        }
        self.last = Some(now);
        self.incidents += 1;
        Some(breaks)
    }

    pub(super) fn look(&mut self, rt: &Runtime, log: &Observer, total: f64) {
        let Some(breaks) = self.incident(total, Instant::now()) else {
            return;
        };
        let output = output_kind(&rt.model.output);
        let track = rt.model.current();
        let evidence = json!({
            "output": output,
            "bluetooth": bluetooth(&rt.bt_state),
            "wifi": wifi(&rt.wifi_state),
            "screen_off": rt.model.screen_off,
            "scanning": rt.model.library.scanning,
            "radio": track.is_some_and(|t| t.is_radio()),
            "file": track.map(|t| {
                json!({"codec":t.codec,"rate":t.sample_rate,"bitrate":t.bitrate})
            }),
            "metrics": log.metrics(),
        });
        let session = Path::new(SESSION_LOGS);
        let folder = if rt.root == Path::new("/data/reborn") && session.is_dir() {
            session.to_owned()
        } else {
            rt.root.join("logs")
        };
        let detail = format!("{breaks} breaks in a minute on {output}");
        log.incident(&folder, "audio_dropout", self.incidents, &detail, evidence);
    }
}

/// The headset link as numbers and codecs: the state itself names every headset the player knows.
fn bluetooth(state: &Bluetooth) -> Value {
    json!({
        "powered": state.powered,
        "discovering": state.discovering,
        "service": state.service,
        "connected": state.devices.iter().filter(|d| d.connected).count(),
        "settling": state.devices.iter().any(|d| d.settling),
        "codecs": state.pcms.iter().map(|p| &p.codec).collect::<Vec<_>>(),
    })
}

/// Wi-Fi shares the antenna with the headset: on, connected, scanning. The state names the networks.
fn wifi(state: &Wifi) -> Value {
    json!({
        "enabled": state.enabled,
        "state": state.state,
        "networks_near": state.networks.len(),
    })
}

/// A frame slower than this is seen (three of the panel's).
const SLOW: Duration = Duration::from_millis(50);
/// Slow frames on one screen before it is written down.
const SLOW_FRAMES: u32 = 10;

/// The frames of the screen that shows.
#[derive(Default)]
pub(super) struct Frames {
    screen: Option<Screen>,
    shown: u32,
    slow: u32,
    worst: Duration,
}

impl Frames {
    pub(super) fn shown(&mut self, screen: &Screen, took: Duration, log: &Observer) {
        if self.screen.as_ref() != Some(screen) {
            self.left(log);
            *self = Self {
                screen: Some(*screen),
                ..Self::default()
            };
            // A screen's first frame builds its lists.
            return;
        }
        self.shown += 1;
        if took > SLOW {
            self.slow += 1;
            self.worst = self.worst.max(took);
        }
    }

    /// The owner left a screen: say if it was slow.
    fn left(&self, log: &Observer) {
        if self.slow < SLOW_FRAMES {
            return;
        }
        log.emit(
            Level::Info,
            "graphics",
            "slow_screen",
            "",
            None,
            json!({"screen":self.screen,"frames":self.shown,"slow":self.slow,
                "worst_ms":self.worst.as_millis() as u64}),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_breaks_in_a_minute_are_an_incident_and_one_now_and_then_is_not() {
        let start = Instant::now();
        let at = |s: u64| start + Duration::from_secs(s);
        let mut breaks = Dropouts::default();
        assert_eq!(breaks.incident(0., at(0)), None);
        // One every 40 s for ten minutes.
        for n in 1..15u32 {
            assert_eq!(
                breaks.incident(f64::from(n), at(u64::from(n) * 40)),
                None,
                "{n}"
            );
        }
        assert_eq!(breaks.incident(15., at(700)), None);
        assert_eq!(breaks.incident(18., at(705)), Some(4.));
        // Going on: the next record after ten minutes.
        assert_eq!(breaks.incident(30., at(710)), None);
        assert_eq!(breaks.incident(40., at(1400)), Some(10.));
    }

    #[test]
    fn an_incident_names_no_headset_and_no_network() {
        let headset = json!({"path":"/org/bluez/hci0/dev_AA","name":"Anna's Buds",
            "address":"AA:BB:CC:DD:EE:FF","paired":true,"connected":true,"audio":true});
        let mut state = Bluetooth {
            powered: true,
            name: Some("Anna's Y2".into()),
            ..Bluetooth::default()
        };
        state.devices.push(serde_json::from_value(headset).unwrap());
        let net = Wifi {
            enabled: true,
            ssid: "Anna's Home".into(),
            ..Wifi::default()
        };
        let text = format!("{}{}", bluetooth(&state), wifi(&net));
        assert!(!text.contains("Anna") && !text.contains("AA"), "{text}");
        assert!(text.contains("\"connected\":1"));
    }

    #[test]
    fn a_slow_screen_is_written_when_it_is_left() {
        let dir = std::env::temp_dir().join(format!("reborn-frames-{}", std::process::id()));
        let log = Observer::new(&dir).unwrap();
        let mut frames = Frames::default();
        for _ in 0..12 {
            frames.shown(&Screen::Tracks, Duration::from_millis(80), &log);
        }
        assert!(log.events(5, Some("graphics"), None, None).is_empty());
        frames.shown(&Screen::Home, Duration::from_millis(9), &log);
        let event = log.events(1, Some("graphics"), None, None).remove(0);
        let slow = event.fields.get("slow").cloned();
        assert_eq!(
            (event.event.as_str(), slow),
            ("slow_screen", Some(json!(11)))
        );
        // The log's writer may still be at work in it.
        let _ = std::fs::remove_dir_all(dir);
    }
}
