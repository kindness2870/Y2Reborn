use super::*;

const DAY: i64 = 86_400;
const NOW: i64 = 1_800_000_000;

fn file(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("reborn-history-{label}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("listening.db")
}
fn song(title: &str) -> Song {
    Song {
        path: format!("/m/{title}.mp3"),
        artist: "Artist".into(),
        title: title.into(),
        album: "Album".into(),
        duration_ms: 200_000,
        ..Song::default()
    }
}
fn play(at: i64) -> Play {
    Play {
        at,
        heard_ms: 200_000,
        end_ms: 200_000,
        duration_ms: 200_000,
        ended: Ended::Finished,
        ..Play::default()
    }
}
fn clock(unix: i64) -> Clock {
    Clock {
        unix: Some(unix),
        mono_ms: 0,
    }
}

#[test]
fn plays_come_back_with_their_songs_and_sittings() {
    let path = file("roundtrip");
    let mut h = History::open(&path).unwrap();
    h.add(&song("One"), &play(NOW), 0, clock(NOW)).unwrap();
    h.add(&song("Two"), &play(NOW + 200), 0, clock(NOW))
        .unwrap();
    drop(h);
    // A restart in between: still the same sitting, then another.
    let mut h = History::open(&path).unwrap();
    h.add(&song("One"), &play(NOW + 500), 0, clock(NOW))
        .unwrap();
    h.add(&song("One"), &play(NOW + 9_000), 0, clock(NOW))
        .unwrap();
    let r = h.record(NOW + 10_000).unwrap();
    assert_eq!(r.songs.len(), 2);
    let sessions: Vec<u32> = r.plays.iter().map(|p| p.session).collect();
    assert_eq!(sessions, [1, 1, 1, 2]);
    assert_eq!(r.plays[3].song, r.plays[0].song);
    assert!(r.plays.iter().all(|p| p.ended == Ended::Finished));
}

#[test]
fn a_play_before_the_clock_was_set_gets_its_time_later() {
    let mut h = History::open(&file("clock")).unwrap();
    let unknown = Clock {
        unix: None,
        mono_ms: 210_000,
    };
    h.add(&song("One"), &play(0), 10_000, unknown).unwrap();
    let known = Clock {
        unix: Some(NOW),
        mono_ms: 1_010_000,
    };
    h.add(&song("Two"), &play(NOW - 200), 810_000, known)
        .unwrap();
    let r = h.record(NOW).unwrap();
    assert_eq!(r.plays[0].at, NOW - 1_000);
    assert_eq!(r.plays[0].session, r.plays[1].session);
}

#[test]
fn a_moved_or_retagged_file_keeps_its_plays() {
    let mut h = History::open(&file("moved")).unwrap();
    h.add(&song("One"), &play(NOW), 0, clock(NOW)).unwrap();
    let moved = Song {
        path: "/sd/One.flac".into(),
        ..song("One")
    };
    h.add(&moved, &play(NOW + 300), 0, clock(NOW)).unwrap();
    let retagged = Song {
        path: "/sd/One.flac".into(),
        genre: "Rock".into(),
        ..song("One (Live)")
    };
    h.add(&retagged, &play(NOW + 600), 0, clock(NOW)).unwrap();
    let r = h.record(NOW).unwrap();
    assert_eq!(r.songs.len(), 1);
    assert_eq!(r.songs[0].genre, "Rock");
    assert_eq!(r.plays.len(), 3);
}

#[test]
fn less_like_this_ends_when_the_song_is_chosen_again() {
    let mut h = History::open(&file("less")).unwrap();
    h.mark(&song("One"), MarkKind::Less, "", NOW).unwrap();
    h.mark(&song("Two"), MarkKind::Less, "", NOW).unwrap();
    h.mark(&song("Three"), MarkKind::Less, "", NOW).unwrap();
    assert_eq!(h.record(NOW).unwrap().less.len(), 3);
    h.mark(&song("Two"), MarkKind::Loved, "", NOW + 5).unwrap();
    let mut picked = play(NOW + 10);
    picked.began = Began::Picked;
    h.add(&song("One"), &picked, 0, clock(NOW)).unwrap();
    // It only came up: that takes nothing back.
    h.add(&song("Three"), &play(NOW + 300), 0, clock(NOW))
        .unwrap();
    let less = h.record(NOW).unwrap().less;
    assert_eq!(less, HashSet::from([keys::work("Artist", "Three")]));
}

#[test]
fn an_import_joins_the_players_songs_and_replaces_the_one_before() {
    let mut h = History::open(&file("import")).unwrap();
    let mut counted = song("One");
    counted.before = 7;
    h.seed(&[counted.clone()]).unwrap();
    h.seed(&[counted]).unwrap();
    h.add(&song("One"), &play(NOW), 0, clock(NOW)).unwrap();
    assert_eq!(h.record(NOW).unwrap().songs[0].before, 7);
    assert_eq!(h.first_own_play().unwrap(), Some(NOW));
    let heard = |title: &str, at| {
        let song = Song {
            artist: "ARTIST".into(),
            title: title.into(),
            ..Song::default()
        };
        (song, at)
    };
    let list = vec![
        heard("one", NOW - DAY),
        heard("Elsewhere", NOW - DAY + 200),
        heard("Elsewhere", NOW - 9 * DAY),
    ];
    assert_eq!(h.import(list.clone(), 60).unwrap(), 3);
    assert_eq!(h.import(list, 60).unwrap(), 3);
    let r = h.record(NOW).unwrap();
    assert_eq!((r.songs.len(), r.plays.len()), (2, 4));
    assert_eq!(r.songs[0].before, 0, "Last.fm has these plays");
    assert!(r.plays.windows(2).all(|p| p[0].at <= p[1].at));
    assert_eq!(r.plays[1].session, r.plays[2].session);
    assert_ne!(r.plays[2].session, r.plays[3].session);
}

#[test]
fn the_wishlist_outlives_a_cleared_history() {
    let path = file("clear");
    let mut h = History::open(&path).unwrap();
    let wish = Suggestion {
        artist: "Korn".into(),
        ..Suggestion::default()
    };
    let no = Suggestion {
        artist: "Nobody".into(),
        ..Suggestion::default()
    };
    h.say(&wish, Some(Outside::Wished), NOW).unwrap();
    h.say(&no, Some(Outside::NotInterested), NOW).unwrap();
    h.add(&song("Secret"), &play(NOW), 0, clock(NOW)).unwrap();
    h.keep_answer("similar", NOW, &Answer::default()).unwrap();
    assert_eq!(h.answers().unwrap().len(), 1);
    let (wishes, refused) = h.said().unwrap();
    assert_eq!((wishes.len(), refused.len()), (1, 1));
    h.clear().unwrap();
    assert_eq!(h.plays().unwrap(), 0);
    assert_eq!(h.said().unwrap(), (vec![wish.clone()], HashSet::new()));
    h.say(&wish, None, NOW).unwrap();
    assert!(h.said().unwrap().0.is_empty());
    drop(h);
    let left = std::fs::read(&path).unwrap();
    assert!(!left.windows(6).any(|w| w == b"Secret"));
}

#[test]
fn a_damaged_file_is_set_aside() {
    let path = file("damaged");
    std::fs::write(&path, vec![7u8; 8192]).unwrap();
    let h = History::open(&path).unwrap();
    assert_eq!(h.plays().unwrap(), 0);
    assert!(path.with_extension("db.damaged").exists());
}
