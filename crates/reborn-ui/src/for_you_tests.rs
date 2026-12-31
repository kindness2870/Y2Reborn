use super::*;
use crate::Action;
use reborn_core::recommend::{MadeList, Wish};
use std::sync::Arc;

fn song(kind: Kind, artist: &str, name: &str) -> Suggestion {
    Suggestion {
        kind,
        artist: artist.into(),
        name: name.into(),
        why: "Because you like Artist.".into(),
        url: String::new(),
    }
}
fn track(id: i64, title: &str) -> Track {
    Track {
        id,
        title: title.into(),
        artist: "Artist".into(),
        path: format!("/m/{title}.mp3").into(),
        duration_ms: 200_000,
        codec: "mp3".into(),
        online: true,
        ..Track::default()
    }
}
fn world(filter: &str) -> (Ui, AppModel) {
    let mut ui = Ui::default();
    ui.lastfm.reads = true;
    let mut m = AppModel {
        screen: Screen::Music,
        ..AppModel::default()
    };
    m.navigation.filter = filter.into();
    m.settings.outside_music = true;
    m.library.tracks = (0..6).map(|i| track(i, &format!("Song {i}"))).collect();
    m.for_you = Arc::new(ForYou {
        phase: Phase::Ready,
        lists: vec![MadeList {
            key: "repeat".into(),
            title: "On Repeat".into(),
            songs: vec![4, 99, 1],
            ..MadeList::default()
        }],
        artists: vec![song(Kind::Artist, "Korn", "")],
        songs: vec![song(Kind::Song, "Korn", "Hit")],
        wishes: vec![Wish {
            what: song(Kind::Album, "Korn", "Issues"),
            arrived: true,
        }],
        ..ForYou::default()
    });
    (ui, m)
}
fn labels(ui: &Ui, m: &AppModel) -> Vec<String> {
    let rows = ui.rows(m, &m.library.tracks);
    rows.into_iter().map(|r| r.label).collect()
}
fn select(ui: &mut Ui, m: &mut AppModel, label: &str) -> Effect {
    m.navigation.focus = labels(ui, m).iter().position(|l| l == label).unwrap();
    ui.model_action(m, Action::Select)
}

#[test]
fn a_list_plays_its_songs_in_its_order_without_those_that_are_gone() {
    let (mut ui, mut m) = world(PAGE);
    assert_eq!(labels(&ui, &m), ["On Repeat", "Music You Don't Have"]);
    assert_eq!(select(&mut ui, &mut m, "On Repeat"), Effect::None);
    assert_eq!(m.screen, Screen::Tracks);
    assert!(showing(&m));
    let Effect::PlayCollection {
        members,
        origin,
        source,
        ..
    } = select(&mut ui, &mut m, "Song 1")
    else {
        panic!("a song plays in its list");
    };
    assert_eq!((members, source.as_str()), (vec![4, 1], "On Repeat"));
    assert_eq!(origin.unwrap().filter, "for:repeat");
}

#[test]
fn a_new_list_replaces_the_one_on_screen() {
    let (ui, mut m) = world("for:repeat");
    m.screen = Screen::Tracks;
    assert!(labels(&ui, &m).contains(&"Song 4".to_owned()));
    let mut next = ForYou::clone(&m.for_you);
    next.generation += 1;
    next.lists[0].songs = vec![2];
    m.for_you = Arc::new(next);
    assert!(!labels(&ui, &m).contains(&"Song 4".to_owned()));
    assert!(labels(&ui, &m).contains(&"Song 2".to_owned()));
}

#[test]
fn a_suggestion_is_wished_for_kept_and_dismissed() {
    let (mut ui, mut m) = world(OUTSIDE);
    assert_eq!(labels(&ui, &m), ["Artists", "Albums", "Songs", "Wishlist"]);
    select(&mut ui, &mut m, "Songs");
    select(&mut ui, &mut m, "Hit");
    let key = m.for_you.songs[0].key();
    assert_eq!(item(&m).map(Suggestion::key), Some(key.clone()));
    // Adding it leaves the code on screen; not interested leaves the page.
    let wish = select(&mut ui, &mut m, "Add to Wishlist");
    assert_eq!(wish, Effect::ForYou(Request::Wish(key.clone())));
    assert!(item(&m).is_some());
    let no = select(&mut ui, &mut m, "Not Interested");
    assert_eq!(no, Effect::ForYou(Request::Dismiss(key)));
    assert_eq!(m.navigation.filter, "for_you:song");
}

#[test]
fn nothing_is_suggested_until_it_is_turned_on() {
    let (mut ui, mut m) = world(OUTSIDE);
    m.settings.outside_music = false;
    assert_eq!(labels(&ui, &m), ["Turn On", "Wishlist"]);
    let page = page(&ui, &m);
    assert!(page.hero.unwrap().body.contains("sent to Last.fm"));
    assert_eq!(
        select(&mut ui, &mut m, "Turn On"),
        Effect::ForYou(Request::SetOutside(true))
    );
}

#[test]
fn without_last_fms_answers_only_the_players_own_music_is_there() {
    let (mut ui, mut m) = world(PAGE);
    ui.lastfm.reads = false;
    ui.lastfm.user = Some("listener".into());
    assert_eq!(labels(&ui, &m), ["On Repeat"]);
    m.screen = Screen::SettingsLibrary;
    m.navigation.filter = HISTORY.into();
    assert_eq!(
        labels(&ui, &m),
        ["Learn from What I Play", "Clear Listening History…"]
    );
}

#[test]
fn every_page_draws_and_the_code_leads_to_last_fm() {
    let (ui, mut m) = world(PAGE);
    let filters = [
        "for_you:artist",
        "for_you:album",
        "for_you:song",
        WISHES,
        OUTSIDE,
        PAGE,
    ];
    for filter in filters {
        m.navigation.filter = filter.into();
        assert!(
            !ui.draw(&m, &m.library.tracks, false).is_empty(),
            "{filter}"
        );
    }
    let what = song(Kind::Song, "Sigur Rós", "Hoppípolla & More");
    assert_eq!(
        what.page(),
        "https://www.last.fm/music/Sigur+R%C3%B3s/_/Hopp%C3%ADpolla+%26+More"
    );
}

#[test]
fn less_like_this_stands_only_where_the_player_chose() {
    let (_, mut m) = world("for:repeat");
    m.screen = Screen::Tracks;
    assert!(offers_less(&m));
    m.navigation.filter.clear();
    assert!(!offers_less(&m));
    m.screen = Screen::NowPlaying;
    m.replace_queue(vec![track(1, "Song 1")], 0).unwrap();
    assert!(!offers_less(&m));
    m.go_on_with(vec![track(2, "Song 2")]);
    m.jump_to(1);
    assert!(offers_less(&m), "Keep Playing chose it");
}
