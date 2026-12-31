use super::*;

fn collection(selected: usize, shuffle: ShuffleMode) -> Effect {
    Effect::PlayCollection {
        selected,
        members: vec![4, 5, 6],
        shuffle,
        source: String::new(),
        origin: None,
    }
}

#[test]
fn what_was_pressed_explains_the_song_that_ends_and_the_next_one() {
    let of = |e: Effect| Cause::of(&e).map(|c| (c.ended, c.began));
    let chosen = |began| Some((Ended::Chosen, Some(began)));
    assert_eq!(of(Effect::NextTrack), Some((Ended::Next, None)));
    assert_eq!(of(collection(4, ShuffleMode::Off)), chosen(Began::Started));
    assert_eq!(of(collection(6, ShuffleMode::Off)), chosen(Began::Picked));
    assert_eq!(
        of(collection(4, ShuffleMode::Songs)),
        chosen(Began::Shuffle)
    );
    assert_eq!(of(Effect::PlayQueue(2)), chosen(Began::Picked));
    // The volume, a pause or a page say nothing about the next song.
    assert_eq!(of(Effect::AdjustVolume(1)), None);
    assert_eq!(of(Effect::TogglePlayback), None);
}

#[test]
fn a_song_nobody_chose_came_up_as_the_queue_says() {
    let song = |id: i64| Track {
        id,
        online: true,
        ..Track::default()
    };
    let mut m = AppModel::default();
    m.replace_queue(vec![song(1), song(2)], 0).unwrap();
    let first = m.queue_entry_ids[0];
    let second = m.queue_entry_ids[1];
    assert_eq!(came_up(&m, second, Some(first.0), 0), Began::Order);
    assert_eq!(came_up(&m, first, Some(first.0), 0), Began::Again);
    // The first song after a start goes on where the player was switched off.
    assert_eq!(came_up(&m, first, None, 90_000), Began::Resumed);
    assert_eq!(came_up(&m, first, None, 0), Began::Order);
    m.queue_next(vec![song(3)]).unwrap();
    let queued = m.queue_entry_ids[1];
    assert_eq!(came_up(&m, queued, Some(first.0), 0), Began::Queued);
    m.settings.set_shuffle_mode(ShuffleMode::Songs);
    assert_eq!(came_up(&m, second, Some(first.0), 0), Began::Shuffle);
}

#[test]
fn a_playlists_entry_is_found_as_a_file() {
    let dir = Path::new("/data/music/Playlists");
    let file = |location| lexical(dir, location);
    assert_eq!(file("../A/B/c.mp3"), Path::new("/data/music/A/B/c.mp3"));
    assert_eq!(file("./c.mp3"), Path::new("/data/music/Playlists/c.mp3"));
    assert_eq!(file("/sd/x.flac"), Path::new("/sd/x.flac"));
}
