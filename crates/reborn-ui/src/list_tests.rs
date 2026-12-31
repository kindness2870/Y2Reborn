//! What list rows do beside opening (`list_actions`), and how Browsing orders the lists.
use crate::{list_actions, Item, Ui};
use reborn_core::{
    Action, AppModel, BrowsingSwitch, ConfirmAction, Effect, Modal, Screen, ShuffleMode, Track,
};

fn song(id: i64, title: &str, artist: &str, album: &str, album_artist: &str, genre: &str) -> Track {
    Track {
        id,
        source_id: "int".into(),
        title: title.into(),
        artist: artist.into(),
        album: album.into(),
        album_artist: album_artist.into(),
        genre: genre.into(),
        path: format!("/int/{album}/{title}.mp3").into(),
        filename: format!("{title}.mp3"),
        codec: "mp3".into(),
        duration_ms: 60_000,
        online: true,
        ..Default::default()
    }
}

fn model(screen: Screen, filter: &str) -> AppModel {
    let mut m = AppModel {
        screen,
        ..Default::default()
    };
    m.navigation.filter = filter.into();
    m.library.tracks = vec![
        song(1, "The Court", "Ann;Bob", "First", "Ann; Cleo", "Pop"),
        song(2, "Dawn", "Bob", "Second", "Bob", "Rock"),
        song(3, "Zebra", "Bob", "Second", "Bob", "Rock"),
    ];
    m
}
fn rows(ui: &Ui, m: &AppModel) -> Vec<Item> {
    ui.rows(m, &m.library.tracks)
}
fn labels(ui: &Ui, m: &AppModel) -> Vec<String> {
    rows(ui, m).into_iter().map(|r| r.label).collect()
}
fn focus(ui: &Ui, m: &mut AppModel, label: &str) {
    let at = labels(ui, m).iter().position(|l| l == label);
    m.navigation.focus = at.unwrap_or_else(|| panic!("{label} not on {:?}", labels(ui, m)));
}
fn menu(ui: &Ui, m: &AppModel) -> Vec<String> {
    let rows = ui.modal_rows_public(m, &m.library.tracks);
    rows.into_iter().map(|r| r.label).collect()
}
fn hold_and_choose(ui: &mut Ui, m: &mut AppModel, row: &str, choice: &str) -> Effect {
    focus(ui, m, row);
    ui.model_action(m, Action::ContextMenu);
    let at = menu(ui, m).iter().position(|l| l == choice);
    m.navigation.modal_focus = at.unwrap_or_else(|| panic!("{choice} not in {:?}", menu(ui, m)));
    ui.model_action(m, Action::Select)
}

#[test]
fn go_to_artist_asks_which_when_a_song_has_several() {
    let mut ui = Ui::default();
    let mut m = model(Screen::Tracks, "");
    hold_and_choose(&mut ui, &mut m, "The Court", "Go to Artist");
    assert_eq!(menu(&ui, &m), ["Ann", "Bob", "Cleo"]);
    let (title, _) = crate::screens::context_song(&ui, &m, &m.library.tracks);
    assert_eq!(title.as_deref(), Some("The Court"));
    m.navigation.modal_focus = 2;
    ui.model_action(&mut m, Action::Select);
    assert_eq!(m.screen, Screen::Artist);
    assert_eq!(m.navigation.filter, "albumartist:Cleo");
    assert!(labels(&ui, &m).contains(&"First".to_owned()));
    // One artist: straight to the page.
    let mut m = model(Screen::Tracks, "");
    hold_and_choose(&mut ui, &mut m, "Dawn", "Go to Artist");
    assert_eq!((m.screen, m.navigation.modal), (Screen::Artist, None));
    // From Now Playing too.
    let mut m = model(Screen::NowPlaying, "");
    m.replace_queue(m.library.tracks.clone(), 0).unwrap();
    ui.model_action(&mut m, Action::ContextMenu);
    let at = menu(&ui, &m).iter().position(|l| l == "Go to Artist");
    m.navigation.modal_focus = at.unwrap();
    ui.model_action(&mut m, Action::Select);
    assert_eq!(menu(&ui, &m), ["Ann", "Bob", "Cleo"]);
}

#[test]
fn album_artists_stand_beside_artists_and_a_joined_tag_is_split() {
    let mut ui = Ui::default();
    let mut m = model(Screen::Music, "");
    focus(&ui, &mut m, "Album Artists");
    ui.model_action(&mut m, Action::Select);
    assert_eq!(crate::screens::screen_title(&m), "Album Artists");
    assert_eq!(labels(&ui, &m), ["Ann", "Bob", "Cleo"]);
    // Only album artists wanted: Artists is that list already.
    let mut m = model(Screen::Music, "");
    m.settings.artists_list = reborn_core::ArtistsList::AlbumArtists;
    assert!(!labels(&ui, &m).contains(&"Album Artists".to_owned()));
    // The two lists are the same: one row is enough.
    let mut m = model(Screen::Music, "");
    m.library.tracks.remove(0);
    assert!(!labels(&ui, &m).contains(&"Album Artists".to_owned()));
}

#[test]
fn favorite_artists_come_first() {
    let mut ui = Ui::default();
    let mut m = model(Screen::Artists, "");
    assert_eq!(labels(&ui, &m), ["Ann", "Bob"]);
    assert_eq!(
        hold_and_choose(&mut ui, &mut m, "Bob", "Add to Favorites"),
        Effect::SetFavoriteArtist("Bob".into(), true)
    );
    m.settings.favorite_artist("Bob", true);
    let first = rows(&ui, &m).remove(0);
    assert_eq!(
        (first.label.as_str(), first.secondary.as_str()),
        ("Bob", "Favorite · 2 albums")
    );
    assert_eq!(
        hold_and_choose(&mut ui, &mut m, "Bob", "Remove from Favorites"),
        Effect::SetFavoriteArtist("Bob".into(), false)
    );
}

#[test]
fn whole_albums_artists_and_genres_are_chosen_together() {
    let mut ui = Ui::default();
    let mut m = model(Screen::Genres, "");
    hold_and_choose(&mut ui, &mut m, "Rock", "Select…");
    focus(&ui, &mut m, "Pop");
    ui.model_action(&mut m, Action::Select);
    assert_eq!(ui.list_title(&m), "2 Selected");
    ui.model_action(&mut m, Action::ContextMenu);
    let (title, _) = crate::screens::context_song(&ui, &m, &m.library.tracks);
    assert_eq!(title.as_deref(), Some("2 Genres"));
    let at = menu(&ui, &m).iter().position(|l| l == "Add to Queue");
    m.navigation.modal_focus = at.unwrap();
    assert_eq!(
        ui.model_action(&mut m, Action::Select),
        Effect::AddToQueueCollection(vec![1, 2, 0])
    );
    // A song of two chosen artists comes once.
    let mut m = model(Screen::Artists, "");
    hold_and_choose(&mut ui, &mut m, "Ann", "Select…");
    focus(&ui, &mut m, "Bob");
    ui.model_action(&mut m, Action::Select);
    ui.model_action(&mut m, Action::ContextMenu);
    m.navigation.modal_focus = 0;
    match ui.model_action(&mut m, Action::Select) {
        Effect::PlayNextCollection(songs) => assert_eq!(songs.len(), 3),
        other => panic!("{other:?}"),
    }
}

#[test]
fn genres_by_size_and_names_as_written() {
    let mut ui = Ui::default();
    let mut m = model(Screen::Genres, "");
    assert_eq!(labels(&ui, &m), ["Pop", "Rock"]);
    *m.settings.browsing(BrowsingSwitch::GenresBySize) = true;
    assert_eq!(labels(&ui, &m), ["Rock", "Pop"]);
    let mut m = model(Screen::Tracks, "");
    m.settings.hide_play_rows = true;
    assert_eq!(labels(&ui, &m), ["The Court", "Dawn", "Zebra"]);
    let letter = |ui: &Ui, m: &AppModel, at| ui.row_letter(m, &m.library.tracks, at);
    assert_eq!(letter(&ui, &m, 0), Some('C'));
    m.settings.sort_articles = true;
    assert_eq!(labels(&ui, &m), ["Dawn", "The Court", "Zebra"]);
    ui.invalidate_catalog();
    assert_eq!(letter(&ui, &m, 1), Some('T'));
    // The switches of the Sorting page.
    let mut m = model(Screen::Customize, crate::customize::SORTING);
    focus(&ui, &mut m, "Sort Genres");
    assert_eq!(
        ui.model_action(&mut m, Action::Select),
        Effect::SetBrowsing(BrowsingSwitch::GenresBySize, true)
    );
}

#[test]
fn without_play_all_the_play_button_plays_the_row() {
    let mut ui = Ui::default();
    let mut m = model(Screen::Artists, "");
    focus(&ui, &mut m, "Bob");
    assert_eq!(
        ui.model_action(&mut m, Action::PlayPause),
        Effect::TogglePlayback,
        "as ever while the rows are there"
    );
    m.settings.hide_play_rows = true;
    match ui.model_action(&mut m, Action::PlayPause) {
        Effect::PlayCollection {
            members, shuffle, ..
        } => assert_eq!((members.len(), shuffle), (3, ShuffleMode::Off)),
        other => panic!("{other:?}"),
    }
    // The album page: its songs from the top, and the button pauses the one playing.
    let mut m = model(Screen::Album, "album:Bob\u{1f}Second");
    m.settings.hide_play_rows = true;
    assert_eq!(labels(&ui, &m), ["Dawn", "Zebra"]);
    assert_eq!(ui.page_detail(&m, &m.library.tracks), "2 songs · 2:00");
    m.replace_queue(m.library.tracks[1..].to_vec(), 0).unwrap();
    assert_eq!(
        ui.model_action(&mut m, Action::PlayPause),
        Effect::TogglePlayback
    );
    // Settings has nothing to play.
    let mut m = model(Screen::Settings, "");
    m.settings.hide_play_rows = true;
    assert_eq!(
        ui.model_action(&mut m, Action::PlayPause),
        Effect::TogglePlayback
    );
}

#[test]
fn a_file_is_deleted_only_after_the_question() {
    let mut ui = Ui::default();
    let mut m = model(Screen::Tracks, "");
    let asked = hold_and_choose(&mut ui, &mut m, "Dawn", "Delete…");
    assert_eq!(asked, Effect::None);
    assert_eq!(
        m.navigation.modal,
        Some(Modal::Confirm(ConfirmAction::DeleteFile))
    );
    let (_, body) = ui.modal_copy(&m);
    assert!(
        body.starts_with("“Dawn.mp3” will be permanently deleted"),
        "{body}"
    );
    // The question opens on the answer that changes nothing.
    let first = menu(&ui, &m)[m.navigation.modal_focus].clone();
    assert_eq!(first, "Cancel");
    let at = menu(&ui, &m).iter().position(|l| l == "Delete").unwrap();
    m.navigation.modal_focus = at;
    assert_eq!(
        ui.model_action(&mut m, Action::Select),
        Effect::DeleteFile("/int/Second/Dawn.mp3".into())
    );
}

#[test]
fn unread_files_are_listed_and_can_be_deleted() {
    let mut ui = Ui::default();
    let mut m = model(Screen::SettingsLibrary, "");
    assert!(!labels(&ui, &m).contains(&"Unreadable Files".to_owned()));
    m.library.unread = vec!["/int/Old/Broken.flac".into()];
    focus(&ui, &mut m, "Unreadable Files");
    ui.model_action(&mut m, Action::Select);
    assert_eq!(m.navigation.filter, list_actions::UNREAD);
    let row = rows(&ui, &m).remove(0);
    assert_eq!(
        (row.label.as_str(), row.secondary.as_str()),
        ("Broken.flac", "Old")
    );
    hold_and_choose(&mut ui, &mut m, "Broken.flac", "Delete…");
    m.navigation.modal_focus = menu(&ui, &m).iter().position(|l| l == "Delete").unwrap();
    assert_eq!(
        ui.model_action(&mut m, Action::Select),
        Effect::DeleteFile("/int/Old/Broken.flac".into())
    );
}

#[test]
fn now_playing_can_leave_home() {
    let mut ui = Ui::default();
    let mut m = model(Screen::HomeMenu, "");
    focus(&ui, &mut m, "Now Playing");
    assert_eq!(
        ui.model_action(&mut m, Action::Select),
        Effect::SetHomeShown("now_playing".into(), false)
    );
    m.settings.show_on_home("now_playing", false);
    m.screen = Screen::Home;
    assert_eq!(labels(&ui, &m)[0], "Music");
    // It has no place to be moved to.
    m.screen = Screen::HomeMenu;
    focus(&ui, &mut m, "Now Playing");
    ui.model_action(&mut m, Action::ContextMenu);
    assert!(ui.home_moving.is_none());
}

#[test]
fn a_books_chapters_can_be_hidden() {
    use reborn_core::books::{books, ChapterMark};
    let mut ui = Ui::default();
    let mut m = model(Screen::Book, "");
    let mut dune = song(9, "Dune", "Herbert", "Dune", "Herbert", "");
    dune.path = "/int/Audiobooks/Dune.m4b".into();
    reborn_core::books::mark(&mut dune);
    m.library.tracks = vec![dune];
    let mark = |start_ms, title: &str| ChapterMark {
        start_ms,
        title: title.into(),
        end_ms: 0,
    };
    let path = m.library.tracks[0].path.clone();
    m.library
        .chapters
        .insert(path, vec![mark(0, "One"), mark(30_000, "Two")]);
    let key = books(&m.library.tracks)[0].key.clone();
    m.navigation.filter = key.clone();
    assert_eq!(labels(&ui, &m), ["Play", "Hide Chapters", "One", "Two"]);
    m.navigation.focus = 1;
    assert_eq!(
        ui.model_action(&mut m, Action::Select),
        Effect::SetBookChapters(key.clone(), false)
    );
    m.library.shelf.whole.insert(key.clone());
    assert_eq!(labels(&ui, &m), ["Play", "Show Chapters", "Dune"]);
    assert_eq!(
        ui.model_action(&mut m, Action::Select),
        Effect::SetBookChapters(key, true)
    );
}

#[test]
fn a_page_emptied_by_a_delete_goes_back() {
    let ui = Ui::default();
    let mut m = model(Screen::Artist, "artist:Ann");
    Ui::go(&mut m, Screen::Album, "album:Ann; Cleo\u{1f}First");
    let mut tracks = m.library.tracks.clone();
    ui.leave_empty_page(&mut m, &tracks);
    assert_eq!(m.screen, Screen::Album, "its song is still there");
    tracks.remove(0);
    ui.invalidate_catalog();
    m.navigation.history[0].screen = Screen::Artists;
    m.navigation.history[0].filter.clear();
    ui.leave_empty_page(&mut m, &tracks);
    assert_eq!(m.screen, Screen::Artists);
}

#[test]
fn back_stops_at_save_while_button_changes_are_not_saved() {
    let mut ui = Ui::default();
    let mut m = model(Screen::Settings, "");
    Ui::go(&mut m, Screen::Customize, crate::buttons_page::BUTTONS);
    let mut layout = m.settings.buttons.layout();
    layout.set(
        reborn_core::buttons::Layer::NowPlaying,
        reborn_core::buttons::Control::Select,
        reborn_core::buttons::Gesture::Press,
        Some(reborn_core::buttons::Command::Scrub),
    );
    ui.buttons.draft = Some(layout);
    ui.model_action(&mut m, Action::Back);
    assert_eq!(m.screen, Screen::Customize);
    assert_eq!(rows(&ui, &m)[m.navigation.focus].key, "btn_save");
    ui.model_action(&mut m, Action::Back);
    assert_eq!(m.screen, Screen::Settings, "never shut in");
}

#[test]
fn a_row_scrolled_out_leaves_nothing_over_the_title() {
    let mut ui = Ui {
        ui_motion: true,
        ..Default::default()
    };
    let mut m = model(Screen::Artists, "");
    m.library.tracks = (0..20)
        .map(|i| song(i, "Song", &format!("Artist {i:02}"), "Album", "", "Pop"))
        .collect();
    let tracks = m.library.tracks.clone();
    let title = |ui: &Ui, m: &AppModel| {
        let top = |q: &&reborn_graphics::Quad| q.y < 37. && q.x < 200. && q.color & 0xFF != 0;
        ui.draw(m, &tracks, false).iter().filter(top).count()
    };
    let at_the_top = title(&ui, &m);
    assert!(at_the_top > 0);
    for _ in 0..19 {
        ui.action(&mut m, &tracks, Action::NavigateDown);
    }
    let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
    ui.draw(&m, &tracks, false);
    while ui.motion.settling() && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(10));
        ui.draw(&m, &tracks, false);
    }
    assert!(!ui.motion.settling());
    assert_eq!(title(&ui, &m), at_the_top);
}

#[test]
fn an_episode_of_one_piece_is_named_once_and_offers_no_chapters() {
    use reborn_core::books::{books, Listening};
    let mut ui = Ui::default();
    let mut m = model(Screen::NowPlaying, "");
    let mut talk = song(9, "Talk", "Host", "Talk", "Host", "");
    talk.path = "/int/Podcasts/Show/Talk.mp3".into();
    reborn_core::books::mark(&mut talk);
    m.library.tracks = vec![talk.clone()];
    let tracks = m.library.tracks.clone();
    m.replace_queue(vec![talk], 0).unwrap();
    m.book = Some(Listening::new(&books(&tracks)[0], &tracks, 1.0));
    ui.model_action(&mut m, Action::ContextMenu);
    assert_eq!(menu(&ui, &m), ["Speed", "Sleep Timer", "Up Next"]);
}
