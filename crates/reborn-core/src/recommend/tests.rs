use super::super::{
    facts::Facts,
    outside::{asks, links, suggest, Answer, Answers, Ask, Kind, Named, Suggestion},
    taste::{Heard, Said, Taste},
    DAY,
};
use super::*;
use crate::{
    listening::{flag, Began, Ended, Origin, Play, Song as Note},
    Track,
};

const NOW: i64 = 1_800_000_000;

fn track(id: i64, artist: &str, title: &str, album: &str, genre: &str) -> Track {
    Track {
        id,
        path: format!("/m/{artist}/{album}/{title}.mp3").into(),
        filename: format!("{title}.mp3"),
        artist: artist.into(),
        album_artist: artist.into(),
        title: title.into(),
        album: album.into(),
        genre: genre.into(),
        duration_ms: 200_000,
        codec: "mp3".into(),
        online: true,
        ..Track::default()
    }
}

/// Six rock and six jazz artists of ten songs each (ids 0 to 119).
fn library() -> Vec<Track> {
    let mut out = vec![];
    for a in 0..12i64 {
        let (genre, name) = if a < 6 {
            ("Rock", "Rock")
        } else {
            ("Jazz", "Jazz")
        };
        for s in 0..10i64 {
            let album = format!("Album {a}-{}", s / 4);
            out.push(track(
                a * 10 + s,
                &format!("{name} {a}"),
                &format!("Song {a}-{s}"),
                &album,
                genre,
            ));
        }
    }
    out
}

struct World {
    tracks: Vec<Track>,
    notes: Vec<Note>,
    plays: Vec<Heard>,
    said: Said,
}
impl World {
    fn new(tracks: Vec<Track>) -> Self {
        Self {
            notes: tracks.iter().map(Note::of).collect(),
            tracks,
            plays: vec![],
            said: Said::default(),
        }
    }
    fn play(&mut self, song: usize, days_ago: i64, session: u32, change: impl Fn(&mut Play)) {
        let mut play = Play {
            at: NOW - days_ago * DAY + self.plays.len() as i64,
            heard_ms: 200_000,
            end_ms: 200_000,
            duration_ms: 200_000,
            ended: Ended::Finished,
            session,
            ..Play::default()
        };
        change(&mut play);
        self.plays.push(Heard::of(song as u32, &play));
    }
    fn skip(&mut self, song: usize, session: u32) {
        self.play(song, 1, session, |p| {
            p.heard_ms = 5_000;
            p.ended = Ended::Next;
        });
    }
    fn read(&self) -> (Facts, Taste) {
        let mut facts = Facts::of(&self.tracks);
        let mut plays = self.plays.clone();
        plays.sort_by_key(|p| p.at);
        let taste = Taste::read(&mut facts, &self.notes, &plays, self.said.clone(), NOW);
        (facts, taste)
    }
}
fn mixer<'a>(facts: &'a Facts, taste: &'a Taste, links: &'a Links) -> Mixer<'a> {
    Mixer {
        facts,
        taste,
        links,
        now: NOW,
        day: NOW / DAY,
    }
}
fn like(facts: &Facts, taste: &Taste, song: usize) -> f32 {
    taste
        .songs
        .get(&facts.songs[song].work)
        .map_or(0., |t| t.like())
}

#[test]
fn a_skip_counts_against_a_song_but_a_search_does_not() {
    let mut w = World::new(library());
    w.play(0, 1, 1, |_| {});
    w.play(1, 1, 1, |p| p.began = Began::Picked);
    // One skip on its own.
    w.skip(2, 2);
    w.play(3, 1, 2, |_| {});
    // Four in a row: looking for something.
    for song in 4..8 {
        w.skip(song, 3);
    }
    // Paused half way: nothing said.
    w.play(8, 1, 4, |p| {
        p.heard_ms = 40_000;
        p.ended = Ended::Stopped;
    });
    let (facts, taste) = w.read();
    let like = |s| like(&facts, &taste, s);
    assert!(like(1) > like(0), "a picked song says more");
    assert!(like(0) > 0. && like(2) < 0.);
    assert!(like(2) < like(4), "a search is not a verdict");
    assert_eq!(like(8), 0.);
}

#[test]
fn a_day_on_repeat_does_not_outweigh_weeks_and_an_empty_room_counts_little() {
    let mut w = World::new(library());
    for _ in 0..30 {
        w.play(0, 1, 1, |p| p.origin = Origin::Album);
    }
    for day in 1..15 {
        w.play(10, day, 100 + day as u32, |_| {});
    }
    w.play(20, 1, 200, |p| {
        p.idle_s = 20_000;
        p.flags = flag::SCREEN_OFF;
    });
    w.play(30, 1, 201, |_| {});
    let (facts, taste) = w.read();
    let like = |s| like(&facts, &taste, s);
    assert!(like(10) > like(0));
    assert!(like(20) < like(30));
}

#[test]
fn versions_share_one_taste_and_favorites_count_without_a_play() {
    let mut tracks = library();
    tracks.push(track(500, "Rock 0", "Song 0-0 (Live)", "Live", "Rock"));
    let mut w = World::new(tracks);
    w.play(0, 2, 1, |_| {});
    let (facts, _) = w.read();
    w.said.loved.insert(facts.songs[15].work);
    let (facts, taste) = w.read();
    assert_eq!(facts.songs[120].work, facts.songs[0].work);
    assert!(taste.artist(facts.songs[15].lead()) > 0.);
    assert!(like(&facts, &taste, 15) > 0.3);
}

#[test]
fn the_lists_hold_what_they_say() {
    let mut w = World::new(library());
    // Rock now, some of it half a year ago, jazz never.
    for song in 0..8 {
        for day in [1, 3, 5] {
            w.play(song * 7, day, day as u32, |_| {});
        }
    }
    for song in 0..8 {
        for day in [200, 210, 220] {
            w.play(song * 7 + 3, day, day as u32, |p| p.began = Began::Picked);
        }
    }
    let (facts, taste) = w.read();
    let none = Links::new();
    let lists = mixer(&facts, &taste, &none).lists();
    let list = |key: &str| lists.iter().find(|l| l.key == key).unwrap();
    let repeat = &list("repeat").songs;
    assert!(repeat.iter().all(|id| id % 7 == 0));
    let forgotten = &list("rediscover").songs;
    assert!(
        forgotten.iter().all(|id| (id - 3) % 7 == 0),
        "{forgotten:?}"
    );
    let heard: Vec<i64> = repeat.iter().chain(forgotten).copied().collect();
    let new = &list("new").songs;
    assert!(new.iter().all(|id| !heard.contains(id)));
    // Mostly the artists that are liked.
    let rock = new.iter().filter(|id| **id < 60).count();
    assert!(rock * 2 > new.len(), "{rock} of {}", new.len());
    // The same day makes the same lists.
    assert_eq!(lists, mixer(&facts, &taste, &none).lists());
}

#[test]
fn daily_mixes_keep_kinds_apart_and_artists_from_following_themselves() {
    let mut w = World::new(library());
    for artist in 0..12usize {
        let session = if artist < 6 { 1 } else { 2 };
        for song in 0..4 {
            w.play(artist * 10 + song, 10, session, |_| {});
        }
    }
    let (facts, taste) = w.read();
    let none = Links::new();
    let mixer = mixer(&facts, &taste, &none);
    let mixes: Vec<_> = mixer
        .lists()
        .into_iter()
        .filter(|l| l.key.starts_with("mix"))
        .collect();
    assert_eq!(mixes.len(), 2, "{mixes:?}");
    for mix in &mixes {
        let rock = mix.songs.iter().filter(|id| **id < 60).count();
        assert!(rock == 0 || rock == mix.songs.len(), "one kind in a mix");
        assert!(mix.songs.windows(2).all(|w| w[0] / 10 != w[1] / 10));
        let heard = mix.songs.iter().filter(|id| **id % 10 < 4).count();
        assert!(heard > 0 && heard < mix.songs.len(), "known and new");
        assert_eq!(mix.about.split(", ").count(), 3);
    }
}

#[test]
fn a_mix_goes_with_its_song_and_works_without_tags() {
    let w = World::new(library());
    let (facts, taste) = w.read();
    let none = Links::new();
    let mix = mixer(&facts, &taste, &none).start(&[65], &[66], 30, 7);
    assert_eq!(mix.len(), 30);
    assert!(mix.iter().all(|id| *id >= 60 && *id != 65 && *id != 66));
    // Last.fm knows what tags do not: Rock 0 goes with Jazz 6 here.
    let by_name = |n: &str| facts.names.find(n).unwrap();
    let link = [(
        super::super::taste::pair(by_name("Rock 0"), by_name("Jazz 6")),
        1.,
    )];
    let linked = Links::from(link);
    let mix = mixer(&facts, &taste, &linked).start(&[0], &[], 30, 7);
    assert!(mix.iter().any(|id| (60..70).contains(id)));

    let plain: Vec<Track> = (0..40)
        .map(|i| track(i, "", &format!("Track {i}"), "", ""))
        .collect();
    let w = World::new(plain);
    let (facts, taste) = w.read();
    let mix = mixer(&facts, &taste, &none).start(&[3], &[], 25, 7);
    assert_eq!(mix.len(), 25);
    assert!(!mix.contains(&3));
}

#[test]
fn less_like_this_and_songs_always_skipped_stay_out() {
    let mut w = World::new(library());
    for n in 0..4 {
        w.skip(1, 10 + n);
    }
    w.play(5, 9, 1, |_| {});
    let (facts, _) = w.read();
    w.said.less.insert(facts.songs[2].work);
    let (facts, taste) = w.read();
    let none = Links::new();
    for salt in 0..20 {
        let mix = mixer(&facts, &taste, &none).start(&[0], &[], 50, salt);
        assert!(!mix.contains(&1) && !mix.contains(&2));
    }
}

#[test]
fn an_artists_mix_holds_the_artist_and_others() {
    let facts = Facts::of(&library());
    let (taste, links) = (Taste::default(), Links::default());
    let seeds: Vec<i64> = (0..10).collect();
    let mix = mixer(&facts, &taste, &links).start(&seeds, &[], 30, 1);
    let own = mix.iter().filter(|id| **id < 10).count();
    assert!(own >= 2 && own < mix.len() / 2, "{own} of {mix:?}");
    // A song's own mix does not hold it: it plays first.
    assert!(!mixer(&facts, &taste, &links)
        .start(&[3], &[], 50, 1)
        .contains(&3));
}

#[test]
fn an_intro_is_in_no_list() {
    let mut tracks = library();
    for t in tracks.iter_mut().filter(|t| t.id % 10 < 5) {
        t.duration_ms = 20_000;
    }
    let facts = Facts::of(&tracks);
    let (taste, links) = (Taste::default(), Links::default());
    let mix = mixer(&facts, &taste, &links).start(&[7], &[], 50, 1);
    assert!(
        !mix.is_empty() && mix.iter().all(|id| id % 10 >= 5),
        "{mix:?}"
    );
}

fn named(artist: &str, name: &str, score: f32) -> Named {
    Named {
        artist: artist.into(),
        name: name.into(),
        score,
        url: format!("https://www.last.fm/music/{artist}/_/{name}"),
    }
}
fn answers(list: Vec<(Ask, Vec<Named>)>) -> Answers {
    list.into_iter()
        .map(|(ask, names)| (ask.key(), (NOW, Answer { names })))
        .collect()
}
fn artist_of(name: &str) -> Ask {
    Ask::SimilarArtists(name.into())
}

#[test]
fn suggestions_leave_out_what_is_there_and_say_why() {
    let mut w = World::new(library());
    for (song, plays) in [(0, 5), (1, 3), (10, 4)] {
        for day in 0..plays {
            w.play(song, day, day as u32, |_| {});
        }
    }
    let (facts, taste) = w.read();
    let given = answers(vec![
        (
            artist_of("Rock 0"),
            vec![named("Limp Bizkit", "", 0.9), named("rock 1", "", 0.8)],
        ),
        (
            artist_of("Rock 1"),
            vec![named("Limp Bizkit", "", 0.7), named("Korn", "", 0.5)],
        ),
        (
            Ask::TopSongs("Rock 0".into()),
            vec![
                named("Rock 0", "Song 0-0 (Remastered)", 1.),
                named("Rock 0", "Missing Hit", 0.9),
            ],
        ),
        (
            Ask::TopAlbums("Rock 0".into()),
            vec![
                named("Rock 0", "Album 0-0 (Deluxe Edition)", 1.),
                named("Rock 0", "Song 0-1", 0.9),
                named("Rock 0", "(null)", 0.9),
                named("Rock 0", "Missing Album", 0.8),
            ],
        ),
    ]);
    let (artists, albums, songs) = suggest(&taste, &facts, &given, &HashSet::new());
    let titles = |list: &[Suggestion]| -> Vec<String> {
        list.iter().map(|s| s.title().to_owned()).collect()
    };
    assert_eq!(titles(&artists), ["Limp Bizkit", "Korn"]);
    assert_eq!(artists[0].why, "Because you like Rock 0 and Rock 1.");
    assert_eq!(titles(&albums), ["Missing Album"]);
    assert_eq!(titles(&songs), ["Missing Hit"]);
    assert_eq!(albums[0].kind, Kind::Album);

    let no = HashSet::from([artists[0].key()]);
    let (artists, ..) = suggest(&taste, &facts, &given, &no);
    assert_eq!(titles(&artists), ["Korn"]);
}

#[test]
fn only_what_is_missing_or_old_is_asked_for() {
    let mut w = World::new(library());
    w.play(0, 1, 1, |_| {});
    w.play(1, 1, 1, |_| {});
    let (facts, taste) = w.read();
    let all = asks(&taste, &facts, &Answers::new(), NOW);
    assert!(all.contains(&artist_of("Rock 0")));
    assert!(all.iter().any(|a| matches!(a, Ask::SimilarSongs { .. })));
    let given = answers(vec![(artist_of("Rock 0"), vec![])]);
    let rest = asks(&taste, &facts, &given, NOW);
    assert_eq!(rest.len(), all.len() - 1);
    assert_eq!(
        asks(&taste, &facts, &given, NOW + 40 * DAY).len(),
        all.len()
    );
    // Nothing is known about the listener: nothing is asked, so nothing is sent.
    let (facts, taste) = World::new(library()).read();
    assert!(asks(&taste, &facts, &Answers::new(), NOW).is_empty());
}

#[test]
fn links_join_the_players_own_artists() {
    let (facts, _) = World::new(library()).read();
    let given = answers(vec![(
        artist_of("Rock 0"),
        vec![named("Jazz 7", "", 0.6), named("Nobody Here", "", 0.9)],
    )]);
    let links = links(&facts.names, &given);
    assert_eq!(links.len(), 1);
    assert_eq!(links.values().copied().next(), Some(0.6));
}
