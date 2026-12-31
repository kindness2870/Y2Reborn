use super::*;
use reborn_core::listening::{Began, Ended};
use reborn_platform::lastfm::{Client, Credentials};
use std::{fs, os::unix::fs::PermissionsExt, path::Path};

const NOW: i64 = 1_800_000_000;
const DAY: i64 = 86_400;

/// A library of 1000 songs by five artists, as the player keeps it, and a worker beside it.
fn world(label: &str) -> (PathBuf, Vec<Track>, Handle) {
    let root = std::env::temp_dir().join(format!("reborn-for-you-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("state")).unwrap();
    let (_, tracks) = reborn_library::benchmark::database(&root, 1000).unwrap();
    fs::rename(root.join("library.sqlite"), root.join("library.db")).unwrap();
    let handle = Handle::spawn(root.clone()).unwrap();
    (root, tracks, handle)
}
fn context() -> Context {
    Context {
        library: 1,
        now: NOW,
        day: NOW / DAY,
        ..Context::default()
    }
}
/// The next answer that is `wanted`; a failure ends the test.
fn answer<T>(handle: &Handle, wanted: impl Fn(Reply) -> Option<T>) -> T {
    loop {
        match handle
            .replies
            .recv_timeout(Duration::from_secs(20))
            .unwrap()
        {
            Reply::Failed(why) => panic!("{why}"),
            reply => {
                if let Some(found) = wanted(reply) {
                    return found;
                }
            }
        }
    }
}
fn view(handle: &Handle, ready: impl Fn(&ForYou) -> bool) -> ForYou {
    answer(handle, |reply| match reply {
        Reply::View(view) if ready(&view) => Some(view),
        _ => None,
    })
}
fn hear(handle: &Handle, track: &Track, days_ago: i64, nth: i64) {
    handle.send(Job::Play {
        song: Song::of(track),
        play: Play {
            at: NOW - days_ago * DAY + nth * 200,
            heard_ms: 180_000,
            end_ms: 180_000,
            duration_ms: 180_000,
            began: Began::Picked,
            ended: Ended::Finished,
            ..Play::default()
        },
        started_ms: 0,
        clock: Clock {
            unix: Some(NOW),
            mono_ms: 0,
        },
    });
}
/// Three artists in one sitting, on three days.
fn listen(handle: &Handle, tracks: &[Track]) {
    for day in 1..4 {
        for n in 0..5 {
            for (place, artist) in [0, 200, 400].into_iter().enumerate() {
                let nth = n * 3 + place as i64;
                hear(handle, &tracks[artist + n as usize * 11], day, nth);
            }
        }
    }
}

#[test]
fn plays_become_lists_and_mixes_and_a_cleared_history_forgets_them() {
    let (root, tracks, handle) = world("lists");
    handle.send(Job::Open {
        ctx: context(),
        quiet: false,
    });
    let empty = view(&handle, |v| v.phase == Phase::Ready);
    assert!(empty.lists.is_empty() && empty.plays == 0);

    listen(&handle, &tracks);
    handle.send(Job::Open {
        ctx: context(),
        quiet: false,
    });
    let made = view(&handle, |v| !v.lists.is_empty());
    assert_eq!(made.plays, 45);
    let repeat = made.list("repeat").unwrap();
    assert_eq!(repeat.songs.len(), 15);
    assert!(made.list("mix1").is_some() && made.list("new").is_some());

    // A play more is counted at the next look, and the lists follow while there are few.
    hear(&handle, &tracks[600], 0, 0);
    handle.send(Job::Open {
        ctx: context(),
        quiet: false,
    });
    view(&handle, |v| v.plays == 46 && v.phase == Phase::Ready);

    // Less Like This takes a song out of the list on screen at once.
    let gone = repeat.songs[0];
    let song = tracks.iter().find(|t| t.id == gone).unwrap();
    handle.send(Job::Mark {
        song: Song::of(song),
        kind: MarkKind::Less,
        name: String::new(),
        at: NOW,
    });
    let less = view(&handle, |_| true);
    assert!(!less.list("repeat").unwrap().songs.contains(&gone));

    handle.send(Job::Mix {
        ctx: context(),
        seeds: vec![tracks[0].id],
        without: vec![tracks[1].id],
        purpose: Purpose::KeepPlaying(9),
        salt: 1,
    });
    let songs = answer(&handle, |reply| match reply {
        Reply::Mix { songs, purpose } => {
            assert_eq!(purpose, Purpose::KeepPlaying(9));
            Some(songs)
        }
        _ => None,
    });
    assert_eq!(songs.len(), KEEP_LEN);
    assert!(!songs.contains(&tracks[0].id) && !songs.contains(&gone));

    handle.send(Job::Clear);
    let cleared = view(&handle, |_| true);
    assert!(cleared.lists.is_empty());
    handle.settle(Duration::from_secs(5));
    // The last job is told as done a moment before it is counted off; sleep asks again too.
    let rests = (0..500).any(|_| {
        std::thread::sleep(Duration::from_millis(10));
        handle.quiesce()
    });
    assert!(rests);
    assert!(root.join("state/listening.db").exists());
    let _ = fs::remove_dir_all(root);
}

/// A curl that answers every question to Last.fm with one unknown artist or song.
fn last_fm(root: &Path) -> Client {
    let curl = root.join("curl");
    fs::write(
        &curl,
        r##"#!/bin/sh
body=$(cat)
echo x >> "$(dirname "$0")/asked"
case "$body" in
*artist.getSimilar*) echo '{"similarartists":{"artist":[{"name":"Korn","match":"0.9","url":"https://www.last.fm/music/Korn"}]}}';;
*artist.getTopTracks*) echo '{"toptracks":{"track":[{"name":"Hit","artist":{"name":"Korn"},"url":""}]}}';;
*getRecentTracks*) echo '{"recenttracks":{"track":[{"artist":{"#text":"Artist 0001"},"album":{"#text":""},"name":"Track 00201","date":{"uts":"1700000000"}}],"@attr":{"totalPages":"1"}}}';;
*) echo '{"error":6,"message":"not found"}';;
esac
"##,
    )
    .unwrap();
    fs::set_permissions(&curl, fs::Permissions::from_mode(0o755)).unwrap();
    Client {
        curl: curl.display().to_string(),
        ..Client::new(Credentials {
            api_key: "0123456789abcdef0123456789abcdef".into(),
            shared_secret: "fedcba9876543210fedcba9876543210".into(),
            reads: true,
        })
    }
}

#[test]
fn last_fm_is_asked_only_when_wanted_and_its_answers_are_kept() {
    let (root, tracks, handle) = world("outside");
    let client = last_fm(&root);
    listen(&handle, &tracks);
    let asked = || fs::read_to_string(root.join("asked")).map_or(0, |t| t.lines().count());
    handle.send(Job::Open {
        ctx: context(),
        quiet: false,
    });
    view(&handle, |v| v.phase == Phase::Ready);
    assert_eq!(asked(), 0, "turned off: nothing goes out");

    let ctx = Context {
        client: Some(client.clone()),
        outside: true,
        ..context()
    };
    let open = |quiet| Job::Open {
        ctx: ctx.clone(),
        quiet,
    };
    handle.send(open(false));
    let found = view(&handle, |v| {
        !v.artists.is_empty() && v.fetching == Fetching::Idle
    });
    assert_eq!(found.artists[0].artist, "Korn");
    assert!(found.songs.iter().any(|s| s.name == "Hit"));
    let once = asked();
    assert!(once > 5);

    // Wished for: out of the suggestions, on the wishlist.
    let key = found.artists[0].key();
    handle.send(Job::Say {
        key,
        said: Some(Outside::Wished),
        at: NOW,
    });
    let wished = view(&handle, |_| true);
    assert!(wished.artists.is_empty() && wished.wishes.len() == 1);
    assert!(!wished.wishes[0].arrived);

    // Wi-Fi came up again: not due, so nobody is asked.
    handle.send(open(true));
    handle.settle(Duration::from_secs(5));
    assert_eq!(asked(), once);

    handle.send(Job::Import {
        ctx: ctx.clone(),
        client,
        user: "listener".into(),
        zone_min: 0,
    });
    let imported = view(&handle, |v| matches!(v.importing, Importing::Done(_)));
    assert_eq!(imported.importing, Importing::Done(1));
    assert_eq!(imported.plays, 46);

    handle.send(Job::ForgetOutside);
    let off = view(&handle, |v| v.songs.is_empty());
    assert_eq!(off.wishes.len(), 1, "the wishlist is the listener's");
    let _ = fs::remove_dir_all(root);
}
