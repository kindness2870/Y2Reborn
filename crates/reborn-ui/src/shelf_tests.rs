//! Audiobooks, Podcasts and Videos browsed alike (`shelves`).
use crate::{shelves, Item, Ui};
use reborn_core::{Action, AppModel, BookStart, Effect, MediaSource, Screen, Source, Track};

fn file(id: i64, path: &str, codec: &str) -> Track {
    let mut t = Track {
        id,
        source_id: if path.starts_with("/sd") { "sd" } else { "int" }.into(),
        path: path.into(),
        filename: path.rsplit('/').next().unwrap_or_default().into(),
        codec: codec.into(),
        duration_ms: 3_600_000,
        size: 1000 + id as u64,
        online: true,
        ..Default::default()
    };
    t.title = t.filename.rsplit_once('.').unwrap().0.into();
    reborn_core::books::mark(&mut t);
    t
}

fn source(id: &str, root: &str, kind: MediaSource) -> Source {
    Source {
        id: id.into(),
        kind,
        root: root.into(),
        online: true,
        mount: String::new(),
        mount_id: None,
    }
}

fn model(screen: Screen, filter: &str) -> AppModel {
    let mut m = AppModel {
        screen,
        ..Default::default()
    };
    m.navigation.filter = filter.into();
    m.sources = vec![
        source("int", "/int", MediaSource::Internal),
        source("sd", "/sd", MediaSource::SdCard("sd".into())),
    ];
    m.library.tracks = [
        ("/int/Videos/Trip.mp4", "h264/aac"),
        ("/int/Videos/Show/Episode 10.mp4", "h264/aac"),
        ("/int/Videos/Show/Episode 2.mp4", "h264/aac"),
        ("/sd/Videos/Show/Extra.mp4", "h264/aac"),
        ("/int/Videos/New.mkv", "hevc/aac"),
        ("/int/Podcasts/Daily News/1.mp3", "mp3"),
        ("/int/Podcasts/Daily News/2.mp3", "mp3"),
        ("/int/Audiobooks/Ende/Momo/1.mp3", "mp3"),
        ("/int/Audiobooks/Ende/Momo/2.mp3", "mp3"),
        ("/int/Audiobooks/Dune.m4b", "aac"),
    ]
    .into_iter()
    .enumerate()
    .map(|(i, (path, codec))| file(i as i64 + 1, path, codec))
    .collect();
    for t in &mut m.library.tracks[7..9] {
        t.artist = "Michael Ende".into();
    }
    m
}

fn rows(ui: &Ui, m: &AppModel) -> Vec<Item> {
    ui.rows(m, &m.library.tracks)
}
fn labels(ui: &Ui, m: &AppModel) -> Vec<String> {
    rows(ui, m).into_iter().map(|r| r.label).collect()
}
fn choose(ui: &mut Ui, m: &mut AppModel, label: &str) -> Effect {
    let at = labels(ui, m).iter().position(|l| l == label);
    m.navigation.focus = at.unwrap_or_else(|| panic!("{label} not on {:?}", labels(ui, m)));
    ui.model_action(m, Action::Select)
}
fn menu(ui: &mut Ui, m: &mut AppModel) -> Vec<String> {
    ui.model_action(m, Action::ContextMenu);
    ui.modal_rows_public(m, &m.library.tracks)
        .into_iter()
        .map(|r| r.label)
        .collect()
}
fn choose_in_menu(ui: &mut Ui, m: &mut AppModel, label: &str) -> Effect {
    let at = menu(ui, m).iter().position(|l| l == label);
    m.navigation.modal_focus = at.unwrap_or_else(|| panic!("no {label}"));
    ui.model_action(m, Action::Select)
}
fn members(effect: Effect) -> (usize, Vec<usize>) {
    match effect {
        Effect::PlayCollection {
            selected, members, ..
        } => (selected, members),
        other => panic!("a film plays: {other:?}"),
    }
}

#[test]
fn every_shelf_opens_on_a_start_page_with_continue_first() {
    let ui = Ui::default();
    let mut films = model(Screen::Videos, "");
    assert_eq!(
        labels(&ui, &films),
        ["All Videos", "Folders", "Recently Added"]
    );
    let trip = "/int/Videos/Trip.mp4";
    films.library.films.record(trip, 3_600_000, 1_800_000, 5);
    let first = rows(&ui, &films).remove(0);
    assert_eq!(
        (first.label.as_str(), first.secondary.as_str()),
        ("Continue", "Trip · 30 min left")
    );
    let podcasts = model(Screen::Audiobooks, "podcasts");
    assert_eq!(
        labels(&ui, &podcasts),
        ["Shows", "Latest Episodes", "Folders"]
    );
    let books = model(Screen::Audiobooks, "");
    assert_eq!(
        labels(&ui, &books),
        ["Books", "Authors", "Folders", "Recently Added"]
    );
    assert_eq!(
        rows(&ui, &books)[0].secondary,
        "2 books",
        "no podcast among them"
    );
}

#[test]
fn an_unknown_page_of_a_saved_session_is_the_start_page() {
    let ui = Ui::default();
    let m = model(Screen::Videos, "track:12");
    assert_eq!(labels(&ui, &m)[0], "All Videos");
}

#[test]
fn folders_put_both_storages_together_and_count_in_number_order() {
    let mut ui = Ui::default();
    let mut m = model(Screen::Videos, "folders");
    let top = rows(&ui, &m);
    let shown: Vec<(&str, &str)> = top
        .iter()
        .map(|r| (r.label.as_str(), r.secondary.as_str()))
        .collect();
    assert_eq!(
        shown[..2],
        [
            ("Show", "2 videos · Internal Storage"),
            ("Show", "1 video · SD Card")
        ]
    );
    assert_eq!((shown[2].0, shown[3].0), ("New", "Trip"));
    choose(&mut ui, &mut m, "Show");
    assert_eq!(labels(&ui, &m), ["Episode 2", "Episode 10"]);
    assert_eq!(crate::screens::screen_title(&m), "Show");
    // The folder plays on, in its order.
    let (selected, folder) = members(choose(&mut ui, &mut m, "Episode 2"));
    assert_eq!((selected, folder), (2, vec![2, 1]));
}

#[test]
fn a_book_of_many_files_is_one_row_of_its_folder() {
    let mut ui = Ui::default();
    let mut m = model(Screen::Audiobooks, "folders");
    assert_eq!(labels(&ui, &m), ["Ende", "Dune"]);
    choose(&mut ui, &mut m, "Ende");
    assert_eq!(labels(&ui, &m), ["Momo"]);
    ui.model_action(&mut m, Action::Select);
    assert_eq!(m.screen, Screen::Book);
}

#[test]
fn a_film_goes_on_from_continue_with_its_folder_around_it() {
    let mut ui = Ui::default();
    let mut m = model(Screen::Videos, "");
    let film = "/int/Videos/Show/Episode 10.mp4";
    m.library.films.record(film, 3_600_000, 600_000, 1);
    let (selected, folder) = members(choose(&mut ui, &mut m, "Continue"));
    assert_eq!((selected, folder), (1, vec![2, 1]));
    assert_eq!(m.screen, Screen::NowPlaying);
    // Pressed again while it plays: it goes on, it does not start over.
    m.replace_queue(vec![m.library.tracks[1].clone()], 0)
        .unwrap();
    m.playback = reborn_core::PlaybackState::Paused;
    m.screen = Screen::Videos;
    m.navigation.filter.clear();
    assert_eq!(choose(&mut ui, &mut m, "Continue"), Effect::TogglePlayback);
}

#[test]
fn a_films_menu_has_only_what_a_film_can_do() {
    let mut ui = Ui::default();
    let mut m = model(Screen::Videos, "all");
    let trip = "/int/Videos/Trip.mp4";
    m.library.films.record(trip, 3_600_000, 1_800_000, 5);
    let row = rows(&ui, &m).pop().unwrap();
    assert_eq!(
        (row.secondary.as_str(), row.progress),
        ("30 min left", Some(500))
    );
    m.navigation.focus = 4;
    assert_eq!(
        menu(&mut ui, &mut m),
        [
            "Continue",
            "Start Over",
            "Go to Folder",
            "Mark as Watched",
            "Forget Progress",
            "Delete…"
        ]
    );
    let (title, line) = crate::screens::context_song(&ui, &m, &m.library.tracks);
    assert_eq!(title.as_deref(), Some("Trip"));
    assert_eq!(line, "30 min left · 1 h");
    ui.model_action(&mut m, Action::Back);
    assert_eq!(
        choose_in_menu(&mut ui, &mut m, "Mark as Watched"),
        Effect::SetFilmWatched(trip.into(), true)
    );
    m.library.films.set_watched(trip, true, 6);
    assert_eq!(rows(&ui, &m)[4].secondary, "Watched");
    // Go to Folder: the film chosen among those beside it.
    choose_in_menu(&mut ui, &mut m, "Go to Folder");
    assert_eq!(m.navigation.filter, "folder:/int/Videos");
    let at = m.navigation.focus;
    assert_eq!(labels(&ui, &m)[at], "Trip");
    // One the player cannot show has nothing to play or mark; it can only go.
    m.navigation.focus = labels(&ui, &m).iter().position(|l| l == "New").unwrap();
    assert_eq!(menu(&mut ui, &mut m), ["Delete…"]);
}

#[test]
fn a_playing_film_has_no_album_artist_or_lyrics() {
    let mut ui = Ui::default();
    let mut m = model(Screen::NowPlaying, "");
    m.replace_queue(vec![m.library.tracks[0].clone()], 0)
        .unwrap();
    assert_eq!(
        menu(&mut ui, &mut m),
        [
            "Up Next",
            "Sleep Timer",
            "Repeat",
            "Start Over",
            "Go to Folder"
        ]
    );
    m.navigation.modal_focus = 3;
    assert_eq!(ui.model_action(&mut m, Action::Select), Effect::SeekTo(0));
}

#[test]
fn a_show_lists_what_was_begun_then_the_newest() {
    let mut ui = Ui::default();
    let mut m = model(Screen::Audiobooks, "podcasts");
    choose(&mut ui, &mut m, "Shows");
    let show = rows(&ui, &m).remove(0);
    assert_eq!(
        (show.label.as_str(), show.secondary.as_str()),
        ("Daily News", "2 episodes · 2 new")
    );
    choose(&mut ui, &mut m, "Daily News");
    assert_eq!(crate::screens::screen_title(&m), "Daily News");
    assert_eq!(labels(&ui, &m), ["2", "1"], "the newest first");
    let books = reborn_core::books::books(&m.library.tracks);
    let first = books.iter().find(|b| b.title == "1").unwrap();
    let tracks = m.library.tracks.clone();
    m.library.shelf.record(first, &tracks, 0, 2_400_000, 1., 9);
    let begun = rows(&ui, &m).remove(0);
    assert_eq!(
        (begun.label.as_str(), begun.secondary.as_str()),
        ("1", "20 min left")
    );
    // Podcasts' start page goes on with it; Audiobooks does not.
    m.navigation.filter = "podcasts".into();
    assert_eq!(
        choose(&mut ui, &mut m, "Continue"),
        Effect::PlayBook(first.key.clone(), BookStart::Resume)
    );
    m.screen = Screen::Audiobooks;
    m.navigation.filter.clear();
    assert_eq!(labels(&ui, &m)[0], "Books");
}

#[test]
fn a_books_menu_goes_to_its_author_and_its_folder() {
    let mut ui = Ui::default();
    let mut m = model(Screen::Audiobooks, "all");
    m.navigation.focus = labels(&ui, &m).iter().position(|l| l == "Momo").unwrap();
    choose_in_menu(&mut ui, &mut m, "Go to Author");
    assert_eq!(crate::screens::screen_title(&m), "Michael Ende");
    assert_eq!(labels(&ui, &m), ["Momo"]);
    choose_in_menu(&mut ui, &mut m, "Go to Folder");
    assert_eq!(m.navigation.filter, "folder:/int/Audiobooks/Ende");
}

#[test]
fn the_search_finds_videos_and_podcasts_in_sections_of_their_own() {
    let mut ui = Ui::default();
    let mut m = model(Screen::Search, "episode");
    let found = labels(&ui, &m);
    assert!(found.contains(&"Videos".to_owned()), "{found:?}");
    assert!(found.contains(&"Episode 2".to_owned()), "{found:?}");
    let (selected, folder) = members(choose(&mut ui, &mut m, "Episode 2"));
    assert_eq!((selected, folder), (2, vec![2, 1]));
    let mut m = model(Screen::Search, "daily");
    let found = labels(&ui, &m);
    assert!(found.contains(&"Podcasts".to_owned()), "{found:?}");
    assert!(!found.contains(&"Audiobooks".to_owned()), "{found:?}");
    choose(&mut ui, &mut m, "2");
    assert_eq!(m.screen, Screen::Book);
}

#[test]
fn an_empty_shelf_says_where_its_files_go() {
    let mut m = model(Screen::Audiobooks, "podcasts");
    m.library.tracks.clear();
    assert!(rows(&Ui::default(), &m).is_empty());
    let copy = crate::views_library::empty_catalog_copy(&m);
    assert!(copy.contains("folder named Podcasts"), "{copy}");
    let mut ui = Ui::default();
    assert_eq!(ui.model_action(&mut m, Action::Select), Effect::ScanLibrary);
}

#[test]
fn letters_step_through_the_a_to_z_lists_only() {
    let lettered = |filter: &str| shelves::lettered(&model(Screen::Videos, filter));
    assert!(lettered("all") && lettered("folder:/int/Videos"));
    assert!(!lettered("recent") && !lettered(""));
}

#[test]
fn every_place_on_home_opens() {
    let mut ui = Ui::default();
    let mut m = model(Screen::Home, "");
    m.settings.audiobooks_on_home = true;
    for (key, _) in reborn_core::HOME_PINNABLE {
        m.settings.pin_home(key, true);
    }
    let places = labels(&ui, &m);
    for place in ["Audiobooks", "Podcasts", "Videos", "Settings"] {
        assert!(
            places.iter().any(|p| p == place),
            "{place} not in {places:?}"
        );
    }
    for (at, place) in places.iter().enumerate() {
        m.navigation.focus = at;
        ui.model_action(&mut m, Action::Select);
        assert_ne!(m.screen, Screen::Home, "{place} opens nothing");
        m.screen = Screen::Home;
        m.navigation = Default::default();
        ui.keyboard = None;
    }
}

#[test]
fn a_film_without_tags_is_named_by_its_file_and_folder() {
    let mut film = model(Screen::Videos, "all").library.tracks[0].clone();
    assert!(film.is_video());
    film.title.clear();
    film.artist.clear();
    film.filename = "Trip vol. 2.mp4".into();
    film.path = "/int/Videos/Summer/Trip vol. 2.mp4".into();
    assert_eq!(crate::track_title(&film), "Trip vol. 2");
    assert_eq!(crate::track_by(&film), "Summer");
    film.title = film.filename.clone(); // As the scan stores it.
    assert_eq!(crate::track_title(&film), "Trip vol. 2");
    film.codec = "mp3".into();
    assert_eq!(crate::track_title(&film), "Trip vol. 2.mp4");
    assert_eq!(crate::track_by(&film), "Unknown");
    film.podcast = true;
    assert_eq!(crate::track_by(&film), "Summer", "an episode's show");
}

#[test]
fn the_search_preview_says_podcast_and_video() {
    let ui = Ui::default();
    let mut m = model(Screen::Search, "talk");
    let mut talk = m.library.tracks[0].clone();
    talk.codec = "mp3".into();
    talk.title = "Talk".into();
    talk.album = "Talk".into();
    talk.artist = "Host".into();
    talk.path = "/int/Podcasts/Show/Talk.mp3".into();
    reborn_core::books::mark(&mut talk);
    let mut film = m.library.tracks[0].clone();
    assert!(film.is_video());
    film.title = "Talk On Film".into();
    m.library.tracks = vec![talk, film];
    let found = ui.search_preview(&m, &m.library.tracks, 3);
    let kinds: Vec<_> = found
        .iter()
        .map(|r| r.secondary.split(" · ").next().unwrap_or_default())
        .collect();
    assert_eq!(kinds, ["Podcast", "Video"]);
}
