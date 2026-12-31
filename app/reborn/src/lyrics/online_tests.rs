use super::*;
use std::os::unix::fs::symlink;

struct Service {
    root: PathBuf,
    online: Online,
}
impl Service {
    fn new(name: &str, reply: &str) -> Self {
        let root =
            std::env::temp_dir().join(format!("reborn-online-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let script = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../crates/reborn-platform/tests/stand-ins/curl"
        );
        symlink(script, root.join("curl")).unwrap();
        let online = Online {
            client: Client::new(root.join("curl").display().to_string()),
            ..Online::new(root.join("lyrics"))
        };
        let service = Self { root, online };
        service.answers(reply);
        service
    }
    fn answers(&self, reply: &str) {
        fs::write(self.root.join("reply.json"), reply).unwrap();
        let _ = fs::remove_file(self.root.join("body"));
    }
    fn asked(&self) -> bool {
        self.root.join("body").exists()
    }
    fn find(&mut self, ask: Ask) -> State {
        self.online.find(&song(), ask, &|| false)
    }
}
impl Drop for Service {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}
fn song() -> Track {
    Track {
        artist: "Ann".into(),
        title: "Home".into(),
        duration_ms: 60_000,
        online: true,
        path: "/m/a.mp3".into(),
        codec: "mp3".into(),
        ..Track::default()
    }
}
const FOUND: &str = "{\"syncedLyrics\":\"[00:01.00]Hello\\n[00:02.00]World\"}\n200 ";

#[test]
fn found_lyrics_are_kept_and_shown_without_wifi() {
    let mut service = Service::new("keep", FOUND);
    assert!(matches!(service.find(Ask::No), State::Missing));
    assert!(matches!(service.find(Ask::NoWifi), State::NoWifi));
    assert!(!service.asked(), "off or without Wi-Fi nothing is sent");
    let State::Ready(lyrics) = service.find(Ask::Yes) else {
        panic!("not found");
    };
    assert!(lyrics.online && lyrics.document.synced);
    assert_eq!(lyrics.document.lines.len(), 2);
    service.answers("\n500 ");
    assert!(matches!(service.find(Ask::NoWifi), State::Ready(_)));
    assert!(matches!(service.find(Ask::No), State::Ready(_)));
    assert!(!service.asked());
}

#[test]
fn wrong_lyrics_stay_away() {
    let mut service = Service::new("wrong", FOUND);
    service.find(Ask::Yes);
    service.online.reject(&song());
    service.answers(FOUND);
    assert!(matches!(service.find(Ask::Yes), State::Unknown));
    assert!(!service.asked());
}

#[test]
fn an_unknown_song_is_asked_about_again_after_two_weeks() {
    let mut service = Service::new("unknown", "{}\n404 ");
    assert!(matches!(service.find(Ask::Yes), State::Unknown));
    service.answers(FOUND);
    assert!(matches!(service.find(Ask::Yes), State::Unknown));
    assert!(!service.asked());
    let question = Question::of(&song()).unwrap();
    for day in [
        crate::for_you::unix_now() - ASK_AGAIN_S - 1,
        crate::for_you::unix_now() + 86_400,
    ] {
        service.online.keep(&question, &Kept::Unknown(day));
        assert!(matches!(service.find(Ask::Yes), State::Ready(_)), "{day}");
    }
}

#[test]
fn a_service_that_wants_quiet_gets_it() {
    let mut service = Service::new("quiet", "busy\n429 30");
    assert!(matches!(service.find(Ask::Yes), State::NoAnswer));
    service.answers(FOUND);
    assert!(matches!(service.find(Ask::Yes), State::NoAnswer));
    assert!(!service.asked(), "not before the time it named");
    service.online.not_before = None;
    assert!(matches!(service.find(Ask::Yes), State::Ready(_)));
}

#[test]
fn a_failure_is_not_remembered() {
    let mut service = Service::new("failure", "\n000 ");
    assert!(matches!(service.find(Ask::Yes), State::NoAnswer));
    service.answers(FOUND);
    assert!(matches!(service.find(Ask::Yes), State::Ready(_)));
}
