use super::*;
use reborn_core::{lyrics, Track};

fn fixture() -> (Ui, AppModel) {
    let mut model = AppModel {
        screen: Screen::Lyrics,
        playback: PlaybackState::Playing,
        ..AppModel::default()
    };
    model.queue = vec![Track {
        id: 1,
        source_id: "internal".into(),
        path: "/music/Homeward.mp3".into(),
        title: "Homeward".into(),
        online: true,
        ..Track::default()
    }];
    let mut ui = Ui::default();
    let text = (0..20)
        .map(|n| format!("[00:{n:02}]Original line {n}\n"))
        .collect::<String>();
    let prepared = Arc::new(Prepared::new(lyrics::parse(text.as_bytes()).unwrap()));
    ui.lyrics.publish(
        Some(Key::new(model.current().unwrap(), &[])),
        State::Ready(prepared),
    );
    (ui, model)
}

#[test]
fn menu_select_opens_lyrics_and_back_returns_to_now_playing() {
    let (mut ui, mut model) = fixture();
    model.screen = Screen::NowPlaying;
    assert_eq!(
        ui.action(&mut model, &[], Action::ContextMenu),
        Effect::None
    );
    model.navigation.modal_focus = ui
        .context_rows(&model, &[])
        .iter()
        .position(|row| row.key == "lyrics")
        .expect("Now Playing contains Lyrics");
    assert_eq!(ui.action(&mut model, &[], Action::Select), Effect::None);
    assert_eq!(model.screen, Screen::Lyrics);
    assert!(model.navigation.modal.is_none());
    ui.action(&mut model, &[], Action::Back);
    assert_eq!(model.screen, Screen::NowPlaying);
}

#[test]
fn playback_buttons_and_browsing_keep_separate_semantics() {
    let (mut ui, mut model) = fixture();
    model.position_ms = 10_000;
    ui.draw(&model, &[], false);
    assert_eq!(
        ui.action(&mut model, &[], Action::PlayPause),
        Effect::TogglePlayback
    );
    assert_eq!(
        ui.action(&mut model, &[], Action::NextTrack),
        Effect::NextTrack
    );
    assert_eq!(
        ui.action(&mut model, &[], Action::SeekBackward),
        Effect::Seek(-1)
    );
    assert_eq!(
        ui.action(&mut model, &[], Action::WheelClockwise(3)),
        Effect::None
    );
    assert_eq!(ui.lyrics.picked.get().map(|p| p.0), Some(13));
    assert_eq!(model.position_ms, 10_000);
    model.screen = Screen::NowPlaying;
    assert!(matches!(
        ui.action(&mut model, &[], Action::WheelClockwise(1)),
        Effect::AdjustVolume(_) | Effect::Seek(_)
    ));
}

#[test]
fn active_line_is_pure_audio_position_and_stale_tracks_never_render() {
    let (ui, mut model) = fixture();
    model.position_ms = 9000;
    assert_eq!(ui.lyrics.active(&model), Some(9));
    model.playback = PlaybackState::Paused;
    assert_eq!(ui.lyrics.active(&model), Some(9));
    model.position_ms = 2000;
    assert_eq!(ui.lyrics.active(&model), Some(2));
    let shown = crate::tests::drawn_text(&ui.draw(&model, &[], false));
    assert!(shown.contains("Original line"));
    model.queue[0].path = "/music/Another.mp3".into();
    let shown = crate::tests::drawn_text(&ui.draw(&model, &[], false));
    assert!(shown.contains("No lyrics found"));
    assert!(!shown.contains("Original line"));
}

#[test]
fn reduced_motion_centers_immediately_and_long_lines_wrap_before_drawing() {
    let (mut ui, mut model) = fixture();
    ui.ui_motion = false;
    model.position_ms = 10_000;
    let prepared = ui.lyrics.prepared(&model).unwrap();
    let target = prepared.target(Some(10));
    ui.draw(&model, &[], false);
    assert_eq!(ui.lyrics.shown.get(), target);
    assert!(!ui.motion.settling());
    let text =
        "One original sentence travelling gently across the small screen without losing its words.";
    let doc = lyrics::parse(format!("[00:01]{text}").as_bytes()).unwrap();
    let prepared = Prepared::new(doc);
    let rows: Vec<_> = prepared.entries.iter().flat_map(|e| &e.rows).collect();
    assert!(rows.len() > 1);
    let words: Vec<_> = rows.iter().map(|r| r.text.as_str()).collect();
    assert_eq!(words.join(" "), text);
    assert!(rows
        .iter()
        .all(|row| text::width(Face::S25, &row.text) <= TEXT_W));
}

#[test]
fn select_plays_from_the_line_the_wheel_picked() {
    let (mut ui, mut model) = fixture();
    model.position_ms = 10_000;
    ui.draw(&model, &[], false);
    // Nothing picked: nothing to play from.
    let select = |ui: &mut Ui, m: &mut AppModel| ui.action(m, &[], Action::Select);
    assert_eq!(select(&mut ui, &mut model), Effect::None);
    ui.action(&mut model, &[], Action::WheelCounterClockwise(2));
    // The time line says where Select would jump to.
    let shown = crate::tests::drawn_text(&ui.draw(&model, &[], false));
    assert!(shown.contains("0:08"), "{shown}");
    assert_eq!(select(&mut ui, &mut model), Effect::SeekTo(8000));
    assert!(ui.lyrics.picked.get().is_none());
    // It stops at the first and the last line.
    ui.action(&mut model, &[], Action::WheelCounterClockwise(90));
    assert_eq!(select(&mut ui, &mut model), Effect::SeekTo(0));
    ui.action(&mut model, &[], Action::WheelClockwise(90));
    assert_eq!(select(&mut ui, &mut model), Effect::SeekTo(19_000));
}

#[test]
fn back_or_waiting_lets_a_picked_line_go() {
    let (mut ui, mut model) = fixture();
    model.screen = Screen::NowPlaying;
    ui.open_lyrics(&mut model);
    ui.action(&mut model, &[], Action::WheelClockwise(1));
    assert!(!ui.lyrics.expire_pick(), "picked just now");
    ui.action(&mut model, &[], Action::Back);
    assert!(ui.lyrics.picked.get().is_none());
    assert_eq!(model.screen, Screen::Lyrics);
    ui.action(&mut model, &[], Action::Back);
    assert_eq!(model.screen, Screen::NowPlaying);
    if let Some(before) = Instant::now().checked_sub(PICK_FOR) {
        ui.lyrics.picked.set(Some((3, before)));
        assert!(ui.lyrics.expire_pick());
        assert!(!ui.lyrics.expire_pick());
    }
}

#[test]
fn a_seek_or_the_next_song_lets_a_picked_line_go() {
    let (mut ui, mut model) = fixture();
    ui.draw(&model, &[], false);
    ui.action(&mut model, &[], Action::WheelClockwise(1));
    model.position_ms = 1000;
    ui.draw(&model, &[], false);
    assert!(ui.lyrics.picked.get().is_some(), "the song only plays on");
    model.position_ms = 12_000;
    ui.draw(&model, &[], false);
    assert!(ui.lyrics.picked.get().is_none());
    ui.action(&mut model, &[], Action::WheelClockwise(1));
    model.generation += 1;
    ui.draw(&model, &[], false);
    assert!(ui.lyrics.picked.get().is_none());
}

#[test]
fn untimed_lyrics_scroll_and_have_no_line_to_play_from() {
    let (mut ui, mut model) = fixture();
    let mut text = "First words\n\nSecond verse\n".to_owned();
    text.push_str(&"More words\n".repeat(30));
    let document = lyrics::parse_tag(text.as_bytes()).unwrap();
    assert!(!document.synced);
    ui.lyrics.state = State::Ready(Arc::new(Prepared::new(document)));
    ui.draw(&model, &[], false);
    ui.action(&mut model, &[], Action::WheelClockwise(3));
    assert_eq!(ui.lyrics.manual.get(), Some(3. * PITCH));
    assert!(ui.lyrics.picked.get().is_none());
    assert_eq!(ui.action(&mut model, &[], Action::Select), Effect::None);
}

#[test]
fn a_break_fills_until_the_words_return() {
    let text = "[00:01]Words\n[00:10]♪\n[00:20]More\n[00:30]\n";
    let prepared = Prepared::new(lyrics::parse(text.as_bytes()).unwrap());
    let is_break: Vec<_> = prepared.entries.iter().map(|e| e.rows.is_empty()).collect();
    assert_eq!(is_break, [false, true, false, true]);
    assert_eq!(prepared.passed(1, 10_000, 40_000), 0.);
    assert_eq!(prepared.passed(1, 15_000, 40_000), 0.5);
    // The last one runs to the end of the song, whose length may be unknown.
    assert_eq!(prepared.passed(3, 35_000, 40_000), 0.5);
    assert_eq!(prepared.passed(3, 35_000, 0), 1.);
}

#[test]
fn a_button_opens_the_lyrics_of_a_song_only() {
    let command = Action::Command(reborn_core::buttons::Command::Lyrics);
    let (mut ui, mut model) = fixture();
    model.screen = Screen::Home;
    assert_eq!(ui.action(&mut model, &[], command), Effect::None);
    assert_eq!(model.screen, Screen::Lyrics);
    ui.action(&mut model, &[], Action::Back);
    assert_eq!(model.screen, Screen::Home);
    model.queue.clear();
    ui.action(&mut model, &[], command);
    assert_eq!(model.screen, Screen::Home);
    assert!(ui.notice.contains("Play a song"));
}

#[test]
fn the_empty_page_turns_find_lyrics_online_on() {
    let (mut ui, mut model) = fixture();
    ui.lyrics.state = State::Missing;
    // A song without an artist can't be asked about: no offer.
    assert_eq!(ui.action(&mut model, &[], Action::Select), Effect::None);
    model.queue[0].artist = "Reborn".into();
    model.queue[0].duration_ms = 45_000;
    let effect = ui.action(&mut model, &[], Action::Select);
    assert_eq!(effect, Effect::SetFindLyrics(true));
    assert!(matches!(ui.lyrics.state, State::Loading), "asks again");
}

struct NoFiles;
impl crate::skin::Files for NoFiles {
    fn read(&self, _: &str, _: u64) -> Result<Vec<u8>, String> {
        Err("unused".into())
    }
    fn picture(&self, _: &str, _: u32, _: u32) -> Result<(u32, u32, Vec<u8>), String> {
        Err("unused".into())
    }
}
#[test]
fn custom_skin_fallback_uses_its_palette_without_a_lyrics_variable() {
    let (mut ui, mut model) = fixture();
    model.position_ms = 5000;
    model.queue[0].duration_ms = 20_000;
    let skin = crate::skin::compile(
        "test",
        r##"{"format":1,"name":"Light",
        "palette":{"bg":"#FFFFFF","text":"#000000","muted":"#555555","accent":"#003399"}}
        "##,
        &NoFiles,
    )
    .unwrap();
    ui.skin = Some(std::rc::Rc::new(skin));
    let frame = ui.draw(&model, &[], false);
    assert_eq!(frame[0].color, 0xffffffff);
    assert!(frame.iter().any(|q| q.color == 0x003399ff));
    assert!(crate::tests::drawn_text(&frame).contains("Original line"));
    assert!(frame.iter().all(|q| q.x.is_finite() && q.y.is_finite()));
}

#[test]
fn only_lyrics_found_online_can_be_called_wrong() {
    let (mut ui, mut model) = fixture();
    ui.action(&mut model, &[], Action::ContextMenu);
    assert!(model.navigation.modal.is_none(), "the song's own lyrics");
    let State::Ready(prepared) = &ui.lyrics.state else {
        panic!("the fixture has lyrics");
    };
    let online = Prepared {
        online: true,
        ..Prepared::new(prepared.document.clone())
    };
    ui.lyrics.state = State::Ready(Arc::new(online));
    ui.action(&mut model, &[], Action::ContextMenu);
    let shown = crate::tests::drawn_text(&ui.draw(&model, &[], false));
    assert!(shown.contains("Wrong Lyrics"), "{shown}");
    let effect = ui.action(&mut model, &[], Action::Select);
    assert_eq!(effect, Effect::WrongLyrics);
    assert!(model.navigation.modal.is_none());
    assert_eq!(model.screen, Screen::Lyrics);
    // The next song's lyrics came while the menu was open: they are not the ones meant.
    ui.action(&mut model, &[], Action::ContextMenu);
    ui.lyrics.key.as_mut().unwrap().path = "/music/Next.mp3".into();
    assert_eq!(ui.action(&mut model, &[], Action::Select), Effect::None);
}

#[test]
fn a_page_without_lyrics_says_what_helps() {
    let (mut ui, mut model) = fixture();
    model.queue[0].artist = "Reborn".into();
    model.queue[0].duration_ms = 45_000;
    let mut shown = |state: State, find: bool| {
        ui.lyrics.state = state;
        model.settings.find_lyrics = find;
        crate::tests::drawn_text(&ui.draw(&model, &[], false))
    };
    assert!(shown(State::Missing, false).contains("Find Lyrics Online"));
    assert!(!shown(State::Missing, true).contains("Find Lyrics Online"));
    assert!(shown(State::NoWifi, true).contains("Connect to Wi-Fi"));
    assert!(shown(State::NoAnswer, true).contains("Couldn't look for lyrics"));
    assert!(shown(State::Instrumental, true).contains("Instrumental"));
    assert!(shown(State::Unknown, true).contains("No lyrics found"));
}
