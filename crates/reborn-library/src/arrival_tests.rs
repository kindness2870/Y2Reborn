use super::*;
use crate::{batch_tracked, list, open, Filter};
use reborn_core::Track;

fn library(name: &str) -> (std::path::PathBuf, Connection) {
    let path =
        std::env::temp_dir().join(format!("reborn-arrival-{name}-{}.db", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let c = open(&path).ok().unwrap();
    c.execute("INSERT INTO sources VALUES('sd','/media/sd',1)", [])
        .unwrap();
    (path, c)
}

fn song(name: &str, mtime: i64) -> Track {
    Track {
        source_id: "sd".into(),
        path: format!("/media/sd/{name}.m4a").into(),
        title: name.into(),
        mtime,
        ..Track::default()
    }
}

/// One scan that finds `songs` new or changed, in two batches; its stamp.
fn scan(c: &mut Connection, songs: &[Track]) -> i64 {
    let mut arrival = Arrival::of_scan(c, "sd").unwrap();
    for part in songs.chunks(songs.len().div_ceil(2)) {
        let stamp = arrival.stamp(c).unwrap();
        batch_tracked(c, part.to_vec(), 1, true, stamp).unwrap();
    }
    arrival.stamp(c).unwrap()
}

fn added(c: &Connection, name: &str) -> i64 {
    let all = list(
        c,
        &Filter {
            limit: 64,
            ..Filter::default()
        },
    )
    .unwrap();
    all.iter().find(|t| t.title == name).unwrap().added
}

#[test]
fn a_song_copied_with_its_old_date_arrives_now() {
    let (path, mut c) = library("old-date");
    assert_eq!(scan(&mut c, &[song("a", 50), song("b", 70)]), 0);
    assert_eq!((added(&c, "a"), added(&c, "b")), (0, 0), "a first scan");
    let stamp = scan(&mut c, &[song("bought", 10), song("too", 20)]);
    assert!(stamp > 70);
    assert_eq!((added(&c, "bought"), added(&c, "too")), (stamp, stamp));
    // New tags are no arrival; a song that was gone and came back is one.
    assert!(scan(&mut c, &[song("a", 90), song("bought", 95)]) > stamp);
    assert_eq!((added(&c, "a"), added(&c, "bought")), (0, stamp));
    c.execute("UPDATE tracks SET deleted=1 WHERE title='a'", [])
        .unwrap();
    let back = scan(&mut c, &[song("a", 90)]);
    assert_eq!(added(&c, "a"), back);
    drop(c);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn a_clock_that_is_behind_never_sorts_new_songs_down() {
    let (path, mut c) = library("clock");
    scan(&mut c, &[song("future", 9_000)]);
    assert_eq!(after_all(&c, 5).unwrap(), 9_001);
    assert_eq!(after_all(&c, 10_000).unwrap(), 10_000);
    drop(c);
    std::fs::remove_file(path).unwrap();
}

#[test]
fn a_library_from_before_gets_the_column_and_keeps_its_songs() {
    let (path, mut c) = library("before");
    scan(&mut c, &[song("a", 50)]);
    c.execute_batch("ALTER TABLE tracks DROP COLUMN added;")
        .unwrap();
    drop(c);
    let mut c = open(&path).ok().unwrap();
    assert_eq!(added(&c, "a"), 0);
    assert!(scan(&mut c, &[song("b", 10)]) > 50);
    drop(c);
    std::fs::remove_file(path).unwrap();
}
