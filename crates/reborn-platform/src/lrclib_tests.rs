use super::*;
use std::{fs, os::unix::fs::symlink, path::PathBuf};

fn song() -> Track {
    Track {
        artist: "Ann & \"Bob\"".into(),
        title: "Über\nuns".into(),
        album: "One".into(),
        duration_ms: 61_600,
        online: true,
        path: "/m/a.mp3".into(),
        codec: "mp3".into(),
        ..Track::default()
    }
}
/// The stand-in curl in a folder of its own, answering `reply`.
fn stand_in(name: &str, reply: &str) -> PathBuf {
    let folder = std::env::temp_dir().join(format!("reborn-lrclib-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&folder);
    fs::create_dir_all(&folder).unwrap();
    let script = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/stand-ins/curl");
    symlink(script, folder.join("curl")).unwrap();
    fs::write(folder.join("reply.json"), reply).unwrap();
    folder
}
fn ask(folder: &std::path::Path) -> Result<Answer, Error> {
    let client = Client::new(folder.join("curl").display().to_string());
    client.ask(&Question::of(&song()).unwrap(), &|| false)
}

#[test]
fn a_question_names_the_song_and_stays_off_the_command_line() {
    let folder = stand_in("ask", "{\"syncedLyrics\":\"[00:01.00]Hello\"}\n200 ");
    assert_eq!(ask(&folder), Ok(Answer::Lyrics("[00:01.00]Hello".into())));
    let body = fs::read_to_string(folder.join("body")).unwrap();
    assert_eq!(
        body,
        "url = \"https://lrclib.net/api/get?artist_name=Ann%20%26%20%22Bob%22&\
         track_name=%C3%9Cber%0Auns&duration=62&album_name=One\"\n"
    );
    let argv = fs::read_to_string(folder.join("argv")).unwrap();
    assert!(
        !argv.contains("Ann") && argv.contains("Y2Reborn/"),
        "{argv}"
    );
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn an_unknown_album_is_asked_for_again_without_it() {
    let folder = stand_in("again", "{\"statusCode\":404}\n404 ");
    assert_eq!(ask(&folder), Ok(Answer::Unknown));
    let last = fs::read_to_string(folder.join("body")).unwrap();
    assert!(!last.contains("album_name"), "{last}");
    fs::remove_dir_all(folder).unwrap();
}

#[test]
fn answers_are_read_for_what_they_are() {
    let known = |body: &str| read(format!("{body}\n200 ").as_bytes());
    assert_eq!(
        known(r#"{"plainLyrics":"Hello","syncedLyrics":null}"#),
        Ok(Answer::Lyrics("Hello".into()))
    );
    assert_eq!(
        known(r#"{"instrumental":true,"plainLyrics":null}"#),
        Ok(Answer::Instrumental)
    );
    assert_eq!(
        known(r#"{"syncedLyrics":"[00:00.00]♪\n[00:09.00]"}"#),
        Ok(Answer::Instrumental)
    );
    for sung in ["[00:01.00] 愛", "[00:01.00]99", "[Chorus]\nLa"] {
        assert!(has_words(sung), "{sung}");
    }
    assert_eq!(known("{}"), Ok(Answer::Unknown));
    assert_eq!(known("<html>"), Err(Error::Failed));
    assert_eq!(read(b"\n000 "), Err(Error::Failed));
    assert_eq!(read(b"\n500 "), Err(Error::Failed));
    assert_eq!(read(b""), Err(Error::Failed));
}

#[test]
fn a_full_service_says_how_long_to_wait() {
    let wait = |end: &str| match read(format!("busy\n{end}").as_bytes()) {
        Err(Error::Wait(time)) => time.as_millis(),
        other => panic!("{other:?}"),
    };
    assert_eq!(wait("429 10"), 13_000);
    assert_eq!(wait("503 1"), 1300);
    assert_eq!(wait("429 "), 78_000);
}

#[test]
fn only_tagged_songs_can_be_asked_about() {
    assert!(Question::of(&song()).is_some());
    let without = |change: fn(&mut Track)| {
        let mut track = song();
        change(&mut track);
        Question::of(&track).is_none()
    };
    assert!(without(|t| t.artist = " ".into()));
    assert!(without(|t| t.title.clear()));
    assert!(without(|t| t.book = true));
    assert!(without(|t| t.source_id = reborn_core::RADIO_SOURCE.into()));
    assert!(without(|t| t.duration_ms = 0));
    assert!(without(|t| t.duration_ms = 3_700_000));
}

#[test]
fn leaving_ends_the_question_at_once() {
    let child = Command::new("sleep")
        .arg("30")
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let started = std::time::Instant::now();
    assert_eq!(reply(child, &|| true), Err(Error::Cancelled));
    assert!(started.elapsed() < Duration::from_secs(5));
}

#[test]
fn guests_are_left_out_only_as_a_last_try() {
    let ways = |artist: &str, title: &str, album: &str| {
        let track = Track {
            artist: artist.into(),
            title: title.into(),
            album: album.into(),
            ..song()
        };
        Question::of(&track).unwrap().urls("")
    };
    assert_eq!(
        ways("Ann; Bob", "Home (feat. Cy)", "One"),
        [
            "?artist_name=Ann%3B%20Bob&track_name=Home%20%28feat.%20Cy%29&duration=62&album_name=One",
            "?artist_name=Ann%3B%20Bob&track_name=Home%20%28feat.%20Cy%29&duration=62",
            "?artist_name=Ann&track_name=Home&duration=62",
        ]
    );
    assert_eq!(ways("AC/DC", "Home", "One").len(), 2);
    assert_eq!(ways("Simon & Garfunkel", "Home", "").len(), 1);
    assert_eq!(first_artist("Ann FEAT. Bob"), "Ann");
    assert_eq!(first_artist("; Bob"), "; Bob");
    assert_eq!(without_guests("Größe (ft. X)"), "Größe");
    assert_eq!(without_guests("Defeat the Night"), "Defeat the Night");
}
