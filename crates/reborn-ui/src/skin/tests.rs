//! The skin compiler and interpreter over in-memory packages (the UI crate
//! performs no I/O; reading folders is tested in the app's `skins` module).
use super::*;
use crate::{Item, Ui};
use reborn_core::{AppModel, Effect, PlaybackState, Screen, Source, Track};
use std::collections::HashMap;

/// The size a PNG, JPEG or WebP file names in its header, or text "WxH".
fn picture_size(b: &[u8]) -> Option<(u32, u32)> {
    let le = |at: usize| Some(u32::from(*b.get(at)?) | u32::from(*b.get(at + 1)?) << 8);
    let be = |at: usize| Some(u32::from(*b.get(at)?) << 8 | u32::from(*b.get(at + 1)?));
    if b.get(1..4) == Some(b"PNG") {
        return Some((be(18)?, be(22)?));
    }
    if b.starts_with(&[0xFF, 0xD8]) {
        let mut at = 2;
        // The first frame header (SOF); C4, C8 and CC are other segments.
        while !matches!(b.get(at + 1)?, 0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF) {
            at += 2 + be(at + 2)? as usize;
        }
        return Some((be(at + 7)?, be(at + 5)?));
    }
    match b.get(8..16) {
        Some(b"WEBPVP8 ") => return Some((le(26)? & 0x3FFF, le(28)? & 0x3FFF)),
        Some(b"WEBPVP8L") => {
            let bits = le(21)? | le(23)? << 16;
            return Some(((bits & 0x3FFF) + 1, (bits >> 14 & 0x3FFF) + 1));
        }
        Some(b"WEBPVP8X") => return Some((le(24)? + 1, le(27)? + 1)),
        _ => {}
    }
    let (w, h) = std::str::from_utf8(b).ok()?.trim().split_once('x')?;
    Some((w.parse().ok()?, h.parse().ok()?))
}

/// A skin package in memory. Pictures are files (read by size, filled with
/// one colour) or text "WxH".
#[derive(Default)]
struct Mem(HashMap<String, Vec<u8>>);

impl Mem {
    fn with(mut self, name: &str, bytes: &[u8]) -> Self {
        self.0.insert(name.into(), bytes.to_vec());
        self
    }
}

impl Files for Mem {
    fn read(&self, name: &str, limit: u64) -> Result<Vec<u8>, String> {
        let b = self.0.get(name).ok_or("is missing")?;
        if b.len() as u64 > limit {
            return Err("is too large".into());
        }
        Ok(b.clone())
    }
    fn picture(&self, name: &str, max_w: u32, max_h: u32) -> Result<(u32, u32, Vec<u8>), String> {
        let b = self.0.get(name).ok_or("is missing")?;
        let (w, h) = picture_size(b).ok_or("not a picture")?;
        if w > max_w || h > max_h {
            return Err("too large".into());
        }
        Ok((w, h, [10, 20, 30, 255].repeat((w * h) as usize)))
    }
}

const CLASSIC: &str = include_str!("../../../../skins/classic/skin.json");
/// Every shipped skin's manifest.
const SHIPPED: [&str; 13] = [
    include_str!("../../../../skins/big-type/skin.json"),
    include_str!("../../../../skins/bunny-bow/skin.json"),
    include_str!("../../../../skins/cassette/skin.json"),
    include_str!("../../../../skins/gilded-grove/skin.json"),
    include_str!("../../../../skins/classic/skin.json"),
    include_str!("../../../../skins/luna-xp/skin.json"),
    include_str!("../../../../skins/neon/skin.json"),
    include_str!("../../../../skins/paper/skin.json"),
    include_str!("../../../../skins/pixel-quest/skin.json"),
    include_str!("../../../../skins/terminal/skin.json"),
    include_str!("../../../../skins/walkman/skin.json"),
    include_str!("../../../../skins/winamp/skin.json"),
    include_str!("../../../../skins/zune/skin.json"),
];

fn classic_files() -> Mem {
    macro_rules! file {
        ($m:expr, $name:literal) => {
            $m.with(
                $name,
                include_bytes!(concat!("../../../../skins/classic/", $name)),
            )
        };
    }
    let m = Mem::default();
    let m = file!(m, "fonts/OpenSans-Bold.ttf");
    let m = file!(m, "fonts/OpenSans-Regular.ttf");
    let m = file!(m, "fonts/OpenSans-SemiBold.ttf");
    let m = file!(m, "images/titlebar.png");
    let m = file!(m, "images/highlight.png");
    let m = file!(m, "images/track.png");
    let m = file!(m, "images/fill.png");
    let m = file!(m, "images/battery.png");
    let m = file!(m, "images/battery_fill.png");
    file!(m, "images/battery_low.png")
}

fn classic() -> Skin {
    compile("classic", CLASSIC, &classic_files()).expect("Classic compiles")
}

/// A small valid skin with `screens` (a JSON object) as its layouts.
fn manifest(screens: &str) -> String {
    format!(
        r##"{{"format": 1, "name": "Test", "author": "Tester",
  "palette": {{"bg": "#FFFFFF", "text": "#000000", "accent": "#2A69D2"}},
  "colors": {{"white": "#FFFFFF"}},
  "images": {{"bar": "images/bar.png"}},
  "parts": {{"bar": [{{"type": "image", "x": 0, "y": 0, "w": 480, "h": 30, "image": "bar"}}]}},
  "screens": {screens}}}"##
    )
}

const LIST: &str = r##"{"list": [
  {"type": "part", "name": "bar"},
  {"type": "text", "x": 0, "y": 0, "w": 480, "h": 30, "text": "{screen}", "align": "center"},
  {"type": "list", "x": 0, "y": 30, "w": 480, "rows": 4, "row_height": 40,
   "row": [{"type": "text", "x": 10, "y": 0, "w": 300, "h": 40, "text": "{label}"}],
   "focused": [{"type": "rect", "x": 0, "y": 0, "w": 480, "h": 40, "color": "accent"},
               {"type": "text", "x": 10, "y": 0, "w": 300, "h": 40, "text": "{label}", "color": "white"}]}
]}"##;

fn files() -> Mem {
    Mem::default().with("images/bar.png", b"8x30")
}

fn compile_test(screens: &str) -> Result<Skin, String> {
    compile("test", &manifest(screens), &files())
}

/// What is wrong with `screens`: the message that refuses the skin, or else its warnings (a name
/// this Reborn does not know only warns: a skin for a newer Reborn still loads). Fails if neither.
fn trouble(screens: &str) -> String {
    warned(compile_test(screens), screens)
}

fn warned(result: Result<Skin, String>, what: &str) -> String {
    match result {
        Err(error) => error,
        Ok(skin) => {
            assert!(!skin.warnings.is_empty(), "no problem found in {what}");
            skin.warnings.join("; ")
        }
    }
}

fn model(screen: Screen) -> AppModel {
    let mut m = AppModel {
        screen,
        ..Default::default()
    };
    m.sources = vec![Source {
        id: "internal".into(),
        kind: reborn_core::MediaSource::Internal,
        root: "/data/music".into(),
        online: true,
        mount: "internal".into(),
        mount_id: None,
    }];
    m
}

fn library(n: usize) -> Vec<Track> {
    (0..n)
        .map(|i| Track {
            id: i as i64,
            source_id: "internal".into(),
            title: format!("Song {i:02}"),
            artist: "Artist".into(),
            album: "Album".into(),
            path: format!("/data/music/a/{i}.flac").into(),
            duration_ms: 200_000,
            online: true,
            ..Default::default()
        })
        .collect()
}

fn skinned(skin: Skin) -> Ui {
    Ui {
        skin: Some(std::rc::Rc::new(skin)),
        ..Default::default()
    }
}

/// Now Playing with the first of `tracks` playing at 30 s.
fn playing_at_30_s(tracks: &[Track]) -> AppModel {
    let mut m = model(Screen::NowPlaying);
    m.replace_queue(tracks.to_vec(), 0).unwrap();
    m.position_ms = 30_000;
    m
}

#[test]
fn the_seek_screen_picks_a_time_and_seeks_only_on_select() {
    let mut ui = skinned(classic());
    let mut tracks = library(2);
    tracks[0].duration_ms = 72_000;
    let mut m = playing_at_30_s(&tracks);
    ui.start_scrub(&mut m, &tracks);
    assert_eq!(ui.scrub_target(&m), Some(30_000));
    // One detent is a second; the song plays on where it was.
    assert_eq!(
        ui.action(&mut m, &tracks, reborn_core::Action::WheelClockwise(1)),
        Effect::None
    );
    assert_eq!(ui.scrub_target(&m), Some(31_000));
    assert_eq!(m.position_ms, 30_000);
    // The skin's layout shows the picked time, not the playing one.
    let skin = ui.skin.clone().unwrap();
    let s = super::draw::Scene {
        ui: &ui,
        m: &m,
        tracks: &tracks,
        skin: &skin,
        has_art: false,
        interactive: true,
        page: None,
        sheet: None,
        message: None,
        opacity: 1.,
        native: None,
        keys: &[SCRUB_LAYOUT],
        label_end: std::cell::Cell::new(None),
        rows: std::cell::OnceCell::new(),
    };
    assert_eq!(s.screen_text(Var::Elapsed), "0:31");
    assert_eq!(s.screen_text(Var::Remaining), "-0:41");
    assert_eq!(
        ui.action(&mut m, &tracks, reborn_core::Action::Select),
        Effect::SeekTo(31_000)
    );
    assert_eq!(ui.scrub_target(&m), None);
}

#[test]
fn back_leaves_the_seek_screen_without_seeking_and_a_station_opens_its_options() {
    let mut ui = skinned(classic());
    let tracks = library(2);
    let mut m = playing_at_30_s(&tracks);
    ui.start_scrub(&mut m, &tracks);
    ui.action(
        &mut m,
        &tracks,
        reborn_core::Action::WheelCounterClockwise(2),
    );
    assert_eq!(ui.scrub_target(&m), Some(27_000));
    assert_eq!(
        ui.action(&mut m, &tracks, reborn_core::Action::Back),
        Effect::None
    );
    assert_eq!(ui.scrub_target(&m), None);
    assert_eq!(m.screen, Screen::NowPlaying);
    // A song of unknown length has nothing to seek in.
    let mut endless = library(1);
    endless[0].duration_ms = 0;
    let mut m = playing_at_30_s(&endless);
    ui.start_scrub(&mut m, &endless);
    assert_eq!(ui.scrub_target(&m), None);
}

#[test]
fn storage_usage_gets_a_row_only_in_a_skin_that_draws_it() {
    let tracks = library(1);
    let m = model(Screen::Storage);
    let has_row = |ui: &Ui| {
        crate::pages::page(ui, &m, &tracks)
            .rows
            .iter()
            .any(|r| r.key == STORAGE_USAGE_LAYOUT)
    };
    assert!(has_row(&skinned(classic())));
    assert!(!has_row(&Ui::default()));
    let mut usage = model(Screen::Storage);
    usage.navigation.filter = crate::pages::STORAGE_USAGE.into();
    assert!(crate::pages::page(&skinned(classic()), &usage, &tracks)
        .rows
        .is_empty());
    assert_eq!(crate::screens::screen_title(&usage), "Storage Usage");
}

#[test]
fn the_classic_skin_compiles_cleanly_and_fits_its_atlas() {
    let skin = classic();
    assert_eq!(skin.name, "Classic");
    assert!(skin.warnings.is_empty(), "{:?}", skin.warnings);
    for key in [
        "home",
        "list",
        "page",
        "now_playing",
        "sheet",
        "toast",
        "volume",
        "cover_flow",
        "album",
        SCRUB_LAYOUT,
        STORAGE_USAGE_LAYOUT,
    ] {
        assert!(skin.layout(key).is_some(), "{key}");
    }
    assert_eq!(skin.atlas_width, 1024);
    assert!(skin.atlas_height <= 1024 && skin.atlas_height.is_power_of_two());
    assert_eq!(skin.atlas.len(), skin.atlas_width * skin.atlas_height * 4);
    assert_eq!(skin.fonts.len(), 6);
    for font in &skin.fonts {
        for g in font.glyphs.values() {
            assert!(usize::from(g.src[0] + g.src[2]) <= skin.atlas_width);
            assert!(usize::from(g.src[1] + g.src[3]) <= skin.atlas_height);
        }
        assert!(font.glyphs.contains_key(&'é') && font.glyphs.contains_key(&'…'));
    }
}

#[test]
fn strict_validation_names_the_problem() {
    let cases = [
        (
            r##"{"list": [{"type": "rect", "w": 1, "h": 1, "color": "text", "image": "bar"}]}"##,
            "has no field \"image\"",
        ),
        (
            r##"{"list": [{"type": "rect", "w": 1, "h": 1, "color": "text", "colour": "red"}]}"##,
            "unknown field \"colour\"",
        ),
        (
            r##"{"list": [{"type": "sparkle"}]}"##,
            "unknown type \"sparkle\"",
        ),
        (
            r##"{"list": [{"type": "rect", "w": 1, "h": 1, "color": "#12345"}]}"##,
            "unknown colour",
        ),
        (
            r##"{"list": [{"type": "rect", "w": 1, "h": 1, "color": "text", "if": "playing & dancing"}]}"##,
            "unknown condition \"dancing\"",
        ),
        (
            r##"{"list": [{"type": "rect", "w": 1, "h": 1, "color": "text", "if": "focused"}]}"##,
            "only known inside list rows",
        ),
        (
            r##"{"list": [{"type": "text", "w": 1, "h": 1, "text": "{label}"}]}"##,
            "only known inside list rows",
        ),
        (
            r##"{"list": [{"type": "text", "w": 1, "h": 1, "text": "{lyrics}"}]}"##,
            "unknown value \"{lyrics}\"",
        ),
        (
            r##"{"list": [{"type": "text", "w": 1, "h": 1, "text": "x", "font": "Comic"}]}"##,
            "no font named \"Comic\"",
        ),
        (
            r##"{"list": [{"type": "image", "w": 1, "h": 1, "image": "nope"}]}"##,
            "no image named \"nope\"",
        ),
        (
            r##"{"list": [{"type": "part", "name": "nope"}]}"##,
            "no part named \"nope\"",
        ),
        (
            r##"{"list": [{"type": "icon", "size": 10, "icon": "rocket"}]}"##,
            "unknown icon",
        ),
        (
            r##"{"list": [{"type": "list", "w": 10, "rows": 0, "row_height": 20, "row": []}]}"##,
            "\"rows\" is 1 to 24",
        ),
        (
            r##"{"list": [{"type": "list", "w": 10, "rows": 2, "row_height": 20, "row": []}]}"##,
            "needs at least one element",
        ),
        (
            r##"{"list": [{"type": "art", "size": 10, "source": "row"}]}"##,
            "only for list rows",
        ),
        (r##"{"lyrics": []}"##, "unknown screen \"lyrics\""),
        (
            r##"{"list": [{"type": "rect", "w": -1, "h": 1, "color": "text"}]}"##,
            "negative size",
        ),
        (
            r##"{"list": [{"type": "image", "w": 9, "h": 9, "image": "bar", "slice": [4, 1, 4, 1]}]}"##,
            "leaves no middle",
        ),
        (
            r##"{"list": [{"type": "rect", "w": "wide", "h": 1, "color": "text"}]}"##,
            "invalid type",
        ),
    ];
    for (screens, needle) in cases {
        let error = trouble(screens);
        assert!(error.contains(needle), "{needle:?} not in {error:?}");
    }
    assert!(compile_test(LIST).is_ok());
}

#[test]
fn the_indicators_own_fields_warn_on_other_elements() {
    // "gap", "dim" and "charge" belong to "indicators" alone: a skin that names one on a text is
    // told so (and the field is left out), as with any other field in the wrong place.
    for field in [r#""gap": 4"#, r#""dim": "text""#, r#""charge": "accent""#] {
        let screens =
            format!(r#"{{"list": [{{"type": "text", "w": 1, "h": 1, "text": "x", {field}}}]}}"#);
        let error = trouble(&screens);
        let name = field.split('"').nth(1).unwrap_or_default();
        assert!(
            error.contains(&format!("\"text\" has no field \"{name}\"")),
            "{error}"
        );
    }
}

#[test]
fn a_slice_wider_than_any_picture_is_refused_on_loading() {
    // The insets are 16-bit: 65535 + 2 must not wrap round to 1 and pass as leaving a middle,
    // nor stop the loading on an overflow.
    for slice in ["[65535, 0, 2, 0]", "[0, 65535, 0, 2]"] {
        let screens = format!(
            r#"{{"list": [{{"type": "image", "w": 9, "h": 9, "image": "bar", "slice": {slice}}}]}}"#
        );
        let error = compile_test(&screens).expect_err(&screens);
        assert!(error.contains("leaves no middle"), "{error}");
    }
}

#[test]
fn files_are_named_inside_the_skin_and_within_limits() {
    for (file, needle) in [
        ("../outside.png", "must be a path inside"),
        ("/etc/passwd", "must be a path inside"),
        ("images/./bar.png", "must be a path inside"),
        ("images/missing.png", "is missing"),
        ("images/huge.png", "cannot be used"),
    ] {
        let text = manifest(LIST).replace("images/bar.png", file);
        let error = compile("t", &text, &files().with("images/huge.png", b"481x10")).unwrap_err();
        assert!(error.contains(needle), "{file}: {error}");
    }
    assert!(relative_name("fonts/a.ttf") && !relative_name("a//b") && !relative_name(""));
}

#[test]
fn unreadable_palettes_and_other_formats_are_refused() {
    let text = manifest(LIST);
    let with = |a: &str, b: &str| compile("t", &text.replace(a, b), &files());
    assert!(with("\"#000000\"", "\"#EEEEEE\"")
        .unwrap_err()
        .contains("contrast"));
    let warned = with("\"#000000\"", "\"#777777\"").unwrap();
    assert!(warned.warnings.iter().any(|w| w.contains("contrast")));
    assert!(with("\"format\": 1", "\"format\": 2")
        .unwrap_err()
        .contains("format 2"));
    assert!(with("\"bg\"", "\"wallpaper\"")
        .unwrap_err()
        .contains("unknown token"));
}

#[test]
fn parts_cannot_include_themselves() {
    let text = manifest(r##"{"list": [{"type": "part", "name": "loop"}]}"##).replace(
        r##""parts": {"##,
        r##""parts": {"loop": [{"type": "part", "name": "loop"}], "##,
    );
    assert!(compile("t", &text, &files())
        .unwrap_err()
        .contains("includes itself"));
}

#[test]
fn describe_reads_the_header_and_flags_other_formats() {
    let info = describe(
        "neon",
        "/x/neon".into(),
        Ok(r#"{"format": 9, "name": "Neon Nights", "author": "A", "screens": {}}"#),
    );
    assert_eq!(info.name, "Neon Nights");
    assert!(info.problem.unwrap().contains("format 9"));
    let info = describe("broken", "/x".into(), Err("skin.json is missing".into()));
    assert_eq!(info.name, "broken");
    assert!(info.problem.is_some());
    assert!(valid_id("Classic 2") && !valid_id("../x") && !valid_id(".hidden"));
}

#[test]
fn a_skin_draws_its_layout_with_one_focus_and_atlas_bounded_quads() {
    let mut ui = skinned(classic());
    let skin = ui.skin.clone().unwrap();
    let tracks = library(30);
    for screen in [
        Screen::Home,
        Screen::Tracks,
        Screen::Settings,
        Screen::Update,
    ] {
        let mut m = model(screen);
        m.navigation.focus = 1;
        let quads = ui.draw(&m, &tracks, false);
        assert_eq!(crate::focus_target_count(&quads), 1, "{screen:?}");
        for q in quads.iter().filter(|q| q.tex == reborn_graphics::Tex::Skin) {
            assert!(usize::from(q.src[0] + q.src[2]) <= skin.atlas_width);
            assert!(usize::from(q.src[1] + q.src[3]) <= skin.atlas_height);
        }
        assert!(
            quads.iter().any(|q| q.tex == reborn_graphics::Tex::Skin),
            "{screen:?}"
        );
    }
    // The background is the skin's, and Classic's fixed accent replaces the cover's.
    let quads = ui.draw(&model(Screen::Home), &tracks, false);
    assert_eq!(quads[0].color, 0xFFFF_FFFF);
    ui.accent = 0xFF00_00FF;
    assert_eq!(ui.accent(), 0x2A69_D2FF);
}

#[test]
fn the_list_scrolls_by_the_skins_row_count() {
    let mut ui = skinned(compile_test(LIST).unwrap());
    let tracks = library(30);
    let mut m = model(Screen::Tracks);
    for _ in 0..6 {
        ui.action(&mut m, &tracks, reborn_core::Action::NavigateDown);
    }
    assert_eq!(m.navigation.focus, 6);
    // Four rows: the window starts three above the focus.
    assert_eq!(m.navigation.scroll, 3);
    let quads = ui.draw(&m, &tracks, false);
    assert_eq!(crate::focus_target_count(&quads), 1);
}

/// Y2Reborn #131: a film plays on Now Playing in every skin, as Reborn draws it: the picture on
/// black, untinted, also in a skin with its own Now Playing layout.
#[test]
fn a_film_shows_its_picture_in_any_skin() {
    let mut ui = skinned(classic());
    let mut m = model(Screen::NowPlaying);
    let mut film = library(1);
    film[0].codec = "h264/aac".into();
    m.replace_queue(film, 0).unwrap();
    m.playback = PlaybackState::Playing;
    ui.video = crate::views_videos::VideoPicture {
        width: 480,
        height: 270,
        subtitle: String::new(),
    };
    let quads = ui.draw(&m, &[], false);
    let picture: Vec<_> = quads
        .iter()
        .filter(|q| q.tex == reborn_graphics::Tex::Video)
        .collect();
    assert_eq!(picture.len(), 1, "the film's picture is drawn");
    assert_eq!(
        picture[0].color,
        theme::color::TEXT,
        "not tinted by the skin's palette"
    );
    assert!(
        quads.iter().any(|q| q.color == 0x0000_00FF && q.w >= 480.),
        "on black"
    );
    // A song still uses the skin's own Now Playing.
    let mut song = model(Screen::NowPlaying);
    song.replace_queue(library(1), 0).unwrap();
    assert!(!ui
        .draw(&song, &[], false)
        .iter()
        .any(|q| q.tex == reborn_graphics::Tex::Video));
}

#[test]
fn screens_a_skin_leaves_out_are_drawn_by_reborn_in_its_palette() {
    let ui = skinned(compile_test(LIST).unwrap());
    let mut m = model(Screen::NowPlaying);
    m.replace_queue(library(2), 0).unwrap();
    m.playback = PlaybackState::Playing;
    let quads = ui.draw(&m, &[], false);
    let text_rgb = theme::color::TEXT >> 8;
    assert!(
        !quads
            .iter()
            .any(|q| q.tex != reborn_graphics::Tex::Art && q.color >> 8 == text_rgb),
        "Reborn's text colour is replaced by the skin's"
    );
    assert!(
        quads.iter().any(|q| q.color == 0x0000_00FF),
        "black text on white"
    );
    assert_eq!(crate::focus_target_count(&quads), 1);
}

#[test]
fn cover_flow_shelf_fades_into_a_light_skin_background() {
    // Y2Reborn #57: the shelf under the covers is a warped quad drawn with
    // its corner colours; they follow the palette as plain quads do.
    let ui = Ui {
        motion_fixed: true,
        ..skinned(compile_test(LIST).unwrap())
    };
    let tracks = library(3);
    let quads = ui.draw(&model(Screen::Albums), &tracks, false);
    let shelves: Vec<_> = quads
        .iter()
        .filter(|q| q.tex == reborn_graphics::Tex::Solid)
        .filter_map(|q| q.warp)
        .collect();
    assert!(!shelves.is_empty(), "Cover Flow draws its shelf");
    let bg_rgb = theme::color::BG >> 8;
    for w in &shelves {
        assert!(
            w.colors.iter().all(|c| c >> 8 != bg_rgb),
            "no corner keeps Reborn's dark background: {:08X?}",
            w.colors
        );
    }
    assert!(
        shelves
            .iter()
            .any(|w| w.colors[2] == 0xFFFF_FFFF && w.colors[0] == 0xFFFF_FF00),
        "the shelf fades from clear to the skin's white background"
    );
    // Artwork keeps its own tint.
    let mut c = crate::canvas::Canvas::default();
    c.draw.push(reborn_graphics::Quad {
        tex: reborn_graphics::Tex::Art,
        warp: Some(reborn_graphics::Warp {
            corners: [[0., 0.]; 4],
            colors: [theme::color::BG; 4],
        }),
        ..reborn_graphics::Quad::rect(0., 0., 1., 1., theme::color::BG)
    });
    remap(&mut c, 0, &ui.skin.as_ref().unwrap().palette, 0x2A69_D2FF);
    assert_eq!(c.draw[0].warp.unwrap().colors, [theme::color::BG; 4]);
}

#[test]
fn every_theme_grey_takes_the_skins_colour() {
    // Y2Reborn #76: 9.2.3 brightened MUTED and DIM, the table kept the old
    // values, and the greys stayed light on light skins such as Bunny Bow.
    let p = &super::Palette {
        bg: 0xFFE4_EFFF,
        text: 0x6B24_50FF,
        muted: 0x8E3D_6BFF,
        dim: 0xA0_5A84FF,
        ..super::Palette::default()
    };
    let mut c = crate::canvas::Canvas::default();
    for colour in [theme::color::TEXT, theme::color::MUTED, theme::color::DIM] {
        c.draw
            .push(reborn_graphics::Quad::rect(0., 0., 1., 1., colour));
    }
    remap(&mut c, 0, p, 0x2A69_D2FF);
    let got: Vec<u32> = c.draw.iter().map(|q| q.color).collect();
    assert_eq!(got, [p.text, p.muted, p.dim]);
}

/// Round artist pictures (Artists, Search) mask their corners in the colour of what is under
/// them; on the focus row, in a skin that leaves the screen to Reborn, that is the skin's glass
/// over its background, not Reborn's own dark grey.
#[test]
fn round_artist_pictures_take_the_skins_focus_row_at_their_corners() {
    use crate::components::{FOCUS_FILL, FOCUS_OVER_BG};
    let corners = |p: &super::Palette| {
        let mut c = crate::canvas::Canvas::default();
        for colour in [FOCUS_FILL, FOCUS_OVER_BG] {
            c.draw
                .push(reborn_graphics::Quad::rect(0., 0., 1., 1., colour));
        }
        remap(&mut c, 0, p, 0x2A69_D2FF);
        let row = c.draw[0].color;
        let over = theme::mix(p.bg, row, (row & 0xFF) as f32 / 255.);
        (c.draw[1].color, over)
    };
    let (corner, row) = corners(&super::Palette {
        bg: 0xFFE4_EFFF,
        glass: 0x6B24_50FF,
        ..super::Palette::default()
    });
    assert_eq!(corner, row);
    // Reborn's own palette keeps Reborn's own colour.
    assert_eq!(
        corners(&super::Palette::default()),
        (FOCUS_OVER_BG, FOCUS_OVER_BG)
    );
}

#[test]
fn without_a_skin_nothing_changes() {
    let ui = Ui::default();
    let tracks = library(5);
    let quads = ui.draw(&model(Screen::Home), &tracks, false);
    assert_eq!(quads[0].color, theme::color::BG);
    assert!(!quads.iter().any(|q| q.tex == reborn_graphics::Tex::Skin));
}

#[test]
fn the_picker_lists_skins_and_selecting_one_asks_for_it() {
    let mut ui = Ui {
        themes: vec![
            SkinInfo {
                id: "classic".into(),
                name: "Classic".into(),
                author: "Reborn".into(),
                ..Default::default()
            },
            SkinInfo {
                id: "broken".into(),
                name: "Broken".into(),
                problem: Some("Made for skin format 9".into()),
                ..Default::default()
            },
        ],
        ..Default::default()
    };
    let tracks = library(1);
    let mut m = model(Screen::Settings);
    let rows = ui.rows(&m, &tracks);
    let theme_row = rows.iter().position(|r| r.key == "theme").expect("Skins");
    assert_eq!(rows[theme_row].label, "Skins");
    assert_eq!(rows[theme_row].secondary, "Reborn");
    m.navigation.focus = theme_row;
    assert!(matches!(
        ui.action(&mut m, &tracks, reborn_core::Action::Select),
        Effect::ScanThemes
    ));
    assert_eq!(m.screen, Screen::Theme);
    let rows: Vec<Item> = ui.rows(&m, &tracks);
    assert_eq!(
        (&*rows[0].key, &*rows[0].label),
        ("skins:store", "Get Skins")
    );
    assert_eq!(m.navigation.focus, 1, "opens on the skin in use");
    assert_eq!(rows[1].key, "theme_set:");
    assert_eq!(rows[1].kind, crate::RowKind::Check(true));
    // Reborn's own look in light colours comes next (Y2Linux #112).
    assert_eq!(rows[2].key, "theme_set:reborn-light");
    assert_eq!(rows[2].label, "Reborn Light");
    assert_eq!(rows[2].kind, crate::RowKind::Check(false));
    assert_eq!(rows[3].secondary, "");
    // A skin that can't be used says so, and Select shows the whole reason (Y2Linux #161).
    assert!(rows[4].enabled && rows[4].secondary.starts_with("Unavailable · Press Select"));
    m.navigation.focus = 4;
    assert_eq!(
        ui.action(&mut m, &tracks, reborn_core::Action::Select),
        Effect::None
    );
    assert_eq!(m.screen, Screen::ValueDetail);
    assert!(m
        .navigation
        .filter
        .contains("can't be used: Made for skin format 9"));
    ui.action(&mut m, &tracks, reborn_core::Action::Back);
    m.navigation.focus = 3;
    match ui.action(&mut m, &tracks, reborn_core::Action::Select) {
        Effect::SetTheme(id) => assert_eq!(id, "classic"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_overlays_use_the_skins_layouts() {
    let mut ui = skinned(classic());
    let tracks = library(3);
    let mut m = model(Screen::Settings);
    m.navigation.modal = Some(reborn_core::Modal::Confirm(
        reborn_core::ConfirmAction::ResetSettings,
    ));
    let quads = ui.draw(&m, &tracks, false);
    assert_eq!(crate::focus_target_count(&quads), 1);
    // The Classic dialog box is white, not recoloured.
    assert!(quads
        .iter()
        .any(|q| q.color == 0xFFFF_FFFF && q.w >= 300. && q.h >= 200.));
    m.navigation.modal = None;
    ui.flash("Settings reset");
    let quads = ui.draw(&m, &tracks, false);
    assert!(
        quads.iter().any(|q| q.color == 0x2B2E_33EB),
        "Classic toast"
    );
}

#[test]
fn display_fonts_can_carry_only_ascii_and_text_can_be_lowercased() {
    let files = classic_files().with("images/bar.png", b"8x30");
    let text = manifest(
        r##"{"list": [{"type": "text", "w": 400, "h": 60, "text": "{screen}", "font": "huge", "case": "lower"}]}"##,
    )
    .replace(
        r##""images":"##,
        r##""fonts": {"huge": {"file": "fonts/OpenSans-Bold.ttf", "size": 64, "charset": "ascii"}}, "images":"##,
    );
    let skin = compile("t", &text, &files).unwrap();
    let huge = &skin.fonts[0];
    assert!(huge.glyphs.contains_key(&'a') && !huge.glyphs.contains_key(&'é'));
    let quads = skinned(skin).draw(&model(Screen::Settings), &library(1), false);
    assert!(quads.iter().any(|q| q.tex == reborn_graphics::Tex::Skin));
    let bad = text.replace("\"ascii\"", "\"klingon\"");
    assert!(compile("t", &bad, &files)
        .unwrap_err()
        .contains("latin or ascii"));
    let bad = text.replace("\"lower\"", "\"title\"");
    assert!(compile("t", &bad, &files)
        .unwrap_err()
        .contains("normal, upper or lower"));
}

#[test]
fn up_next_marks_the_song_playing_not_the_row_at_the_play_position() {
    // A marker beside the row playing; the history and headings come first (#60).
    let screens = LIST.replace(
        r#""row": [{"type": "text""#,
        r#""row": [{"type": "rect", "if": "current", "x": 400, "y": 0, "w": 10, "h": 40, "color": "accent"},
                   {"type": "text""#,
    );
    let ui = skinned(compile_test(&screens).unwrap());
    let tracks = library(8);
    let mut m = model(Screen::Queue);
    m.queue = tracks[2..8].to_vec();
    m.queue_entry_ids = (0..6).map(|i| reborn_core::QueueEntryId(100 + i)).collect();
    m.queue_position = 1;
    m.history = tracks[..2]
        .iter()
        .map(|t| reborn_core::queue::HistoryEntry {
            source_id: t.source_id.clone(),
            path: t.path.clone(),
        })
        .collect();
    m.navigation.focus = 0;
    let marks: Vec<f32> = ui
        .draw(&m, &tracks, false)
        .iter()
        .filter(|q| q.x == 400. && q.w == 10.)
        .map(|q| q.y)
        .collect();
    // The History heading, its two songs, then the song playing: row 3.
    assert_eq!(marks, vec![30. + 3. * 40.]);
}

#[test]
fn skins_say_when_the_sleep_timer_runs() {
    // #29: `{sleep}` and `"if": "sleep"`; every shipped skin joins it to its output line.
    let screens = r##"{"now_playing": [
  {"type": "text", "if": "!sleep", "x": 0, "y": 300, "w": 480, "h": 30, "text": "{output}"},
  {"type": "text", "if": "sleep", "x": 0, "y": 300, "w": 480, "h": 30, "text": "{output} · {sleep}"}
]}"##;
    let ui = skinned(compile_test(screens).unwrap());
    let tracks = library(4);
    let mut m = model(Screen::NowPlaying);
    m.queue = tracks.clone();
    let text = |ui: &Ui, m: &AppModel| crate::tests::drawn_text(&ui.draw(m, &tracks, false));
    assert!(!text(&ui, &m).contains("Sleeps"));
    m.sleep_timer = Some(reborn_core::SleepTimer {
        choice: reborn_core::SleepChoice::Minutes(30),
        until: Some(std::time::Instant::now() + std::time::Duration::from_secs(9 * 60 + 10)),
        item: m.sleep_item(),
    });
    assert!(
        text(&ui, &m).contains("Sleeps in 10 min"),
        "{}",
        text(&ui, &m)
    );
    for json in SHIPPED {
        assert!(
            json.contains("{output} · {sleep}"),
            "a shipped skin without the timer"
        );
    }
}

#[test]
fn a_skins_heart_follows_the_song_playing_and_the_library() {
    // Every shipped skin shows its heart with `"if": "favorite"`, asked on every Now Playing
    // frame. The same id under another source (a card read under an earlier id) is another
    // song.
    let screens = r##"{"now_playing": [
  {"type": "text", "if": "favorite", "x": 0, "y": 300, "w": 480, "h": 30, "text": "Loved"}
]}"##;
    let mut ui = skinned(compile_test(screens).unwrap());
    ui.playlists
        .set_lists(vec![reborn_core::playlist::Playlist {
            path: "/data/music/Playlists/Favorites.m3u8".into(),
            name: "Favorites".into(),
            entries: vec![reborn_core::playlist::PlaylistEntry {
                location: "../a/2.flac".into(),
                ..Default::default()
            }],
            stamp: (1, 1),
            ..Default::default()
        }]);
    let mut tracks = library(4);
    let mut other = tracks[2].clone();
    other.source_id = "sd-old".into();
    other.path = "/media/sd/a/2.flac".into();
    let mut m = model(Screen::NowPlaying);
    m.queue = vec![other.clone(), tracks[2].clone(), tracks[1].clone()];
    tracks.insert(0, other);
    let loved = |m: &AppModel, tracks: &[Track]| {
        crate::tests::drawn_text(&ui.draw(m, tracks, false)).contains("Loved")
    };
    assert!(!loved(&m, &tracks), "the other copy is not in Favorites");
    m.queue_position = 1;
    assert!(loved(&m, &tracks), "this song is");
    m.queue_position = 2;
    assert!(!loved(&m, &tracks), "the next one is not");
    // A library published again in another order: the song is found where it now stands.
    m.queue_position = 1;
    let moved: Vec<Track> = tracks.iter().rev().cloned().collect();
    assert!(loved(&m, &moved));
}

#[test]
fn the_eq_flag_is_on_while_a_headphone_profile_plays() {
    let screens = r##"{"now_playing": [
  {"type": "text", "if": "eq", "x": 0, "y": 300, "w": 480, "h": 30, "text": "Equalizer"}
]}"##;
    let ui = skinned(compile_test(screens).unwrap());
    let tracks = library(4);
    let mut m = model(Screen::NowPlaying);
    m.queue = tracks.clone();
    let text = |m: &AppModel| crate::tests::drawn_text(&ui.draw(m, &tracks, false));
    assert!(!text(&m).contains("Equalizer"));
    let profile = "Filter 1: ON PK Fc 100 Hz Gain 3 dB Q 1\n";
    m.settings.eq_profile = Some(reborn_core::eq::parse("HD 650", profile).unwrap());
    m.settings.eq_profile_on = true;
    assert!(text(&m).contains("Equalizer"), "{}", text(&m));
}

#[test]
fn indicators_show_charging_and_the_radios_right_to_left_and_close_up() {
    // Y2Linux #70, #73: skins showed only the battery and the clock.
    let screens = r##"{"now_playing": [
  {"type": "indicators", "x": 440, "y": 7, "size": 16, "gap": 4,
   "color": "#101010", "dim": "#888888", "charge": "#00AA00"}
]}"##;
    let mut ui = skinned(compile_test(screens).unwrap());
    let mut m = model(Screen::NowPlaying);
    // The centre of the icon drawn in one colour, if any.
    let centre = |ui: &Ui, m: &AppModel, colour: u32| {
        let quads: Vec<_> = ui
            .draw(m, &[], false)
            .into_iter()
            .filter(|q| q.color == colour)
            .collect();
        (!quads.is_empty())
            .then(|| quads.iter().map(|q| q.x + q.w / 2.).sum::<f32>() / quads.len() as f32)
    };
    let (on, dim, charge) = (0x1010_10FF, 0x8888_88FF, 0x00AA_00FF);
    assert_eq!(
        centre(&ui, &m, on),
        None,
        "radios off, not charging: nothing"
    );
    m.platform.battery.charging = reborn_core::platform::ChargingState::Charging;
    ui.bluetooth.powered = true;
    ui.bluetooth.devices = vec![crate::BluetoothDeviceView {
        connected: true,
        ..Default::default()
    }];
    // #73: Wi-Fi on but not connected shows nothing (it was dim, and read as connected).
    ui.wifi.powered = true;
    ui.wifi.status = crate::WifiStatus::Disconnected;
    assert_eq!(centre(&ui, &m, dim), None, "no dim radios");
    let (bolt, bluetooth) = (
        centre(&ui, &m, charge).unwrap(),
        centre(&ui, &m, on).unwrap(),
    );
    assert!((bolt - 432.).abs() < 2., "{bolt}");
    assert!((bluetooth - 412.).abs() < 2., "{bluetooth}");
    // Connected: Wi-Fi left of Bluetooth (both in `color`: their middle is 402).
    ui.wifi.status = crate::WifiStatus::Connected("Home".into());
    assert!((centre(&ui, &m, on).unwrap() - 402.).abs() < 2.);
    // Not charging: the radios move into the bolt's place.
    m.platform.battery.charging = reborn_core::platform::ChargingState::OnBattery;
    assert!((centre(&ui, &m, on).unwrap() - 422.).abs() < 2.);
    // Bluetooth on without a device: only Wi-Fi.
    ui.bluetooth.devices.clear();
    assert!((centre(&ui, &m, on).unwrap() - 432.).abs() < 2.);
    for json in SHIPPED {
        assert!(
            json.contains(r#""type": "indicators""#),
            "a shipped skin without status icons"
        );
    }
}

#[test]
fn album_songs_are_numbered_in_skins_as_on_reborns_album_page() {
    // Y2Linux #75: skins showed each album song with the album's cover and no number.
    let row = r##"[{"type": "text", "if": "numbered", "x": 0, "y": 0, "w": 60, "h": 30, "text": "#{track_number}"},
                 {"type": "text", "if": "!numbered", "x": 60, "y": 0, "w": 300, "h": 30, "text": "{label}"}]"##;
    let list = format!(
        r##"{{"type": "list", "x": 0, "y": 0, "w": 480, "rows": 8, "row_height": 30, "row": {row}, "focused": {row}}}"##
    );
    let screens = format!(r##"{{"album": [{list}], "list": [{list}]}}"##);
    let ui = skinned(compile_test(&screens).unwrap());
    let mut tracks = library(3);
    for (i, t) in tracks.iter_mut().enumerate() {
        t.track = i as u32 + 1;
        t.album_artist = "Artist".into();
    }
    let mut m = model(Screen::Album);
    m.navigation.filter = "album:Artist\u{1f}Album".into();
    let text = crate::tests::drawn_text(&ui.draw(&m, &tracks, false));
    assert!(text.contains("#1") && text.contains("#3"), "{text}");
    assert!(
        text.contains("Play"),
        "Play and Shuffle keep their label: {text}"
    );
    // Songs is not an album: its rows keep the label.
    m.screen = Screen::Tracks;
    m.navigation.filter.clear();
    let text = crate::tests::drawn_text(&ui.draw(&m, &tracks, false));
    assert!(!text.contains('#') && text.contains("Song 01"), "{text}");
    for json in SHIPPED {
        assert!(
            json.contains(r#""if": "numbered""#),
            "a shipped skin without numbers"
        );
    }
}

#[test]
fn bitrate_shows_in_skins_and_song_info() {
    // Y2Linux #87: `{bitrate}` next to `{quality}`, and Song Info's format line.
    let screens = r##"{"now_playing": [
  {"type": "text", "x": 0, "y": 300, "w": 480, "h": 30, "text": "{quality} · {bitrate}"}
]}"##;
    let ui = skinned(compile_test(screens).unwrap());
    let mut tracks = library(2);
    tracks[0].codec = "mp3".into();
    tracks[0].sample_rate = 44_100;
    tracks[0].bitrate = 319_874;
    let mut m = model(Screen::NowPlaying);
    m.queue = tracks.clone();
    let text = crate::tests::drawn_text(&ui.draw(&m, &tracks, false));
    assert!(text.contains("MP3 · 44.1 kHz · 320 kbps"), "{text}");
    m.screen = Screen::TrackInfo;
    let page = crate::pages::page(&crate::Ui::default(), &m, &tracks);
    let format = |page: &crate::pages::Page| {
        page.facts
            .iter()
            .find(|(label, _)| label == "Format")
            .map(|(_, value)| value.clone())
    };
    assert_eq!(format(&page).as_deref(), Some("MP3 · 44.1 kHz · 320 kbps"));
    // Unknown (0): no number, and nothing in the skin field.
    tracks[0].bitrate = 0;
    m.queue = tracks.clone();
    let page = crate::pages::page(&crate::Ui::default(), &m, &tracks);
    assert_eq!(format(&page).as_deref(), Some("MP3 · 44.1 kHz"));
}

#[test]
fn year_page_names_and_the_scrollbar_condition_in_skins() {
    // Y2Reborn #135 `{year}`, #144 an album's and artist's page name, #138 `scrollbar`.
    let row = r##"[{"type": "text", "x": 0, "y": 0, "w": 300, "h": 30, "text": "{label}"},
                 {"type": "text", "if": "scrollbar", "x": 300, "y": 0, "w": 100, "h": 30, "text": "BAR"}]"##;
    let list = |rows: usize| {
        format!(
            r##"{{"type": "list", "x": 0, "y": 40, "w": 480, "rows": {rows}, "row_height": 30, "row": {row}, "focused": {row},
                "scrollbar": {{"x": 474, "w": 4, "track": "accent", "thumb": "accent"}}}}"##
        )
    };
    let title =
        r##"{"type": "text", "x": 0, "y": 0, "w": 480, "h": 30, "text": "[{page_title}]"}"##;
    let screens = format!(
        r##"{{"now_playing": [{{"type": "text", "x": 0, "y": 300, "w": 480, "h": 30, "text": "({{year}})"}}],
             "album": [{title}, {}], "list": [{title}, {}]}}"##,
        list(8),
        list(1)
    );
    let ui = skinned(compile_test(&screens).unwrap());
    let mut tracks = library(3);
    for t in &mut tracks {
        t.album_artist = "Artist".into();
        t.album = "Album".into();
    }
    tracks[0].year = 2018;
    let mut m = model(Screen::NowPlaying);
    m.queue = tracks.clone();
    let text = crate::tests::drawn_text(&ui.draw(&m, &tracks, false));
    assert!(text.contains("(2018)"), "{text}");
    m.queue = tracks[1..].to_vec();
    let text = crate::tests::drawn_text(&ui.draw(&m, &tracks, false));
    assert!(text.contains("()"), "no year, nothing: {text}");
    // The album's page is named after it; five rows in eight: no scrollbar.
    m.screen = Screen::Album;
    m.navigation.filter = "album:Artist\u{1f}Album".into();
    let text = crate::tests::drawn_text(&ui.draw(&m, &tracks, false));
    assert!(text.contains("[Album]") && !text.contains("BAR"), "{text}");
    // Another list of more rows than it shows: its rows know the scrollbar is there.
    m.screen = Screen::Artist;
    m.navigation.filter = "artist:Artist".into();
    let text = crate::tests::drawn_text(&ui.draw(&m, &tracks, false));
    assert!(text.contains("[Artist]") && text.contains("BAR"), "{text}");
    m.screen = Screen::Tracks;
    m.navigation.filter.clear();
    let text = crate::tests::drawn_text(&ui.draw(&m, &tracks, false));
    assert!(
        text.contains("[Songs]"),
        "other screens keep their title: {text}"
    );
}

#[test]
fn an_albums_page_leads_with_its_year_and_plays_all() {
    // Y2Linux #125: the album's page as album lists, "2019 · 3 songs · …"; Y2Reborn #145.
    let ui = crate::Ui::default();
    let mut tracks = library(3);
    for t in &mut tracks {
        t.album_artist = "Artist".into();
        t.album = "Album".into();
        t.year = 2019;
    }
    tracks[1].year = 2021;
    let mut m = model(Screen::Album);
    m.navigation.filter = "album:Artist\u{1f}Album".into();
    let rows = ui.rows(&m, &tracks);
    assert_eq!(
        (rows[0].label.as_str(), rows[1].label.as_str()),
        ("Play All", "Shuffle All")
    );
    assert!(
        rows[0].secondary.starts_with("2019 · 3 songs · "),
        "{}",
        rows[0].secondary
    );
    for t in &mut tracks {
        t.year = 0;
    }
    let rows = crate::Ui::default().rows(&m, &tracks);
    assert!(
        rows[0].secondary.starts_with("3 songs · "),
        "{}",
        rows[0].secondary
    );
}

#[test]
fn a_skins_cover_flow_captions_glide_with_the_covers() {
    // Y2Reborn #112: a skin's own captions ride under the incoming cover and fade in, like
    // Reborn's own (#71); at rest they stand where the skin put them.
    let screens = r##"{"cover_flow": [
  {"type": "native", "part": "screen", "captions": false},
  {"type": "text", "x": 0, "y": 255, "w": 480, "h": 30, "text": "{flow_title}"}
]}"##;
    let ui = skinned(compile_test(screens).unwrap());
    let mut tracks = library(3);
    for (i, t) in tracks.iter_mut().enumerate() {
        t.album = format!("Album {i}");
        t.album_artist = "Nightjar".into();
    }
    let mut m = model(Screen::Albums);
    let caption = |quads: &[reborn_graphics::Quad]| {
        let glyphs = quads.iter().filter(|q| {
            matches!(q.tex, reborn_graphics::Tex::Font(_)) && (255. ..285.).contains(&q.y)
        });
        let (x, alpha) = glyphs.fold((f32::MAX, 0), |(x, a), q| {
            (x.min(q.x), a.max(q.color & 0xFF))
        });
        (x, alpha)
    };
    let (rest, rest_alpha) = caption(&ui.draw(&m, &tracks, false));
    // One step right: the next album's text starts under its cover, to the right, fainter.
    m.navigation.focus = 1;
    let (moving, moving_alpha) = caption(&ui.draw(&m, &tracks, false));
    assert!(
        moving > rest + 60.,
        "rides with the cover: {rest} -> {moving}"
    );
    assert!(
        moving_alpha < rest_alpha,
        "fades in: {rest_alpha} -> {moving_alpha}"
    );
}

#[test]
fn cover_flow_follows_the_skin_captions_and_cover_shape() {
    // Y2Reborn #100: a skin draws Cover Flow's captions in its own fonts and chooses its covers'
    // corners; every shipped skin does both.
    let screens = r##"{"cover_flow": [
  {"type": "native", "part": "screen", "captions": false},
  {"type": "text", "x": 0, "y": 255, "w": 480, "h": 30, "text": "<{flow_title}>"},
  {"type": "text", "x": 0, "y": 286, "w": 480, "h": 24, "text": "[{flow_artist}]"},
  {"type": "text", "x": 0, "y": 313, "w": 480, "h": 22, "text": "({flow_detail})"}
]}"##;
    let skin = compile_test(screens).unwrap();
    assert!(!skin.square_covers, "rounded unless asked");
    let ui = skinned(skin);
    assert!(ui.round_covers());
    let mut tracks = library(3);
    for t in &mut tracks {
        t.album = "Zephyr".into();
        t.album_artist = "Nightjar".into();
    }
    let m = model(Screen::Albums);
    assert!(crate::cover_flow(&m));
    let text = crate::tests::drawn_text(&ui.draw(&m, &tracks, false));
    assert!(text.contains("<Zephyr>"), "{text}");
    assert!(text.contains("[Nightjar]"), "{text}");
    assert!(text.contains("(3 songs · 10 min)"), "{text}");
    assert_eq!(
        text.matches("Zephyr").count(),
        1,
        "Reborn's own captions stay off: {text}"
    );
    // Without "captions": false Reborn draws them, as before.
    let ui = skinned(
        compile_test(r##"{"cover_flow": [{"type": "native", "part": "screen"}]}"##).unwrap(),
    );
    let text = crate::tests::drawn_text(&ui.draw(&m, &tracks, false));
    assert!(
        text.contains("Zephyr") && text.contains("Nightjar"),
        "{text}"
    );
    // "cover_shape": square keeps the covers square; anything else is refused by name.
    let shaped = |shape: &str| {
        let text = manifest(LIST).replacen('{', &format!("{{\"cover_shape\": \"{shape}\", "), 1);
        compile("test", &text, &files())
    };
    assert!(shaped("square").unwrap().square_covers);
    assert!(!skinned(shaped("square").unwrap()).round_covers());
    assert!(!shaped("rounded").unwrap().square_covers);
    assert!(shaped("oval").unwrap_err().contains("cover_shape \"oval\""));
}

#[test]
fn an_empty_audiobook_shelf_shows_its_empty_state_not_an_empty_cover_flow() {
    // With Cover Flow on and the card holding the books taken out, Audiobooks takes the empty
    // state as Albums does (and Reborn's own drawing), not a glide of no covers.
    let screens = LIST.replacen(
        '{',
        r#"{"cover_flow": [{"type": "native", "part": "screen"}], "#,
        1,
    );
    let ui = skinned(compile_test(&screens).unwrap());
    let skin = ui.skin.as_deref().expect("skinned");
    let layout = |m: &AppModel, tracks: &[Track]| {
        crate::screens::skin_layout(skin, &ui, m, tracks).map(|(key, _, _)| key)
    };
    let mut books = library(1);
    books[0].path = "/data/music/Hörbücher/Momo/01.mp3".into();
    books[0].book = reborn_core::books::is_book(&books[0]);
    let mut m = model(Screen::Audiobooks);
    m.navigation.filter = "all".into();
    assert!(crate::cover_flow(&m));
    assert_eq!(layout(&m, &books), Some("cover_flow"));
    for screen in [Screen::Albums, Screen::Audiobooks] {
        assert_ne!(
            layout(&model(screen), &[]),
            Some("cover_flow"),
            "{screen:?}"
        );
    }
    for json in SHIPPED {
        assert!(
            json.contains(r#""cover_flow": ["#),
            "a shipped skin without Cover Flow"
        );
        assert!(
            json.contains(r#""cover_shape": ""#),
            "a shipped skin without a cover shape"
        );
    }
}

#[test]
fn the_guides_example_skins_together_use_every_part_of_the_engine() {
    // docs/skins.md teaches with Ember, Poster and Console. Between them they show every element
    // field, text value, condition and fixed value, so a skin maker can see each one at work; a
    // feature added to the engine belongs in one of them too.
    let examples = [
        include_str!("../../../../docs/skin-example/Ember/skin.json"),
        include_str!("../../../../docs/skin-example/Poster/skin.json"),
        include_str!("../../../../docs/skin-example/Console/skin.json"),
    ];
    let mut used: std::collections::BTreeSet<String> = Default::default();
    fn walk(v: &serde_json::Value, used: &mut std::collections::BTreeSet<String>) {
        match v {
            serde_json::Value::Object(map) => {
                if let Some(kind) = map.get("type").and_then(|t| t.as_str()) {
                    for (key, value) in map {
                        used.insert(format!("{kind}.{key}"));
                        if let Some(text) = value.as_str() {
                            used.insert(format!("{kind}.{key}={text}"));
                            let words = text.split(|c: char| !(c.is_ascii_lowercase() || c == '_'));
                            if key == "if" {
                                used.extend(words.map(|w| format!("if {w}")));
                            } else if key == "text" {
                                for rest in text.split('{').skip(1) {
                                    used.insert(format!("{{{}}}", rest.split('}').next().unwrap()));
                                }
                            }
                        }
                    }
                }
                map.values().for_each(|v| walk(v, used));
            }
            serde_json::Value::Array(items) => items.iter().for_each(|v| walk(v, used)),
            _ => {}
        }
    }
    for json in examples {
        let value: serde_json::Value = serde_json::from_str(json).unwrap();
        walk(&value, &mut used);
    }
    let mut missing = vec![];
    let kinds = [
        "rect",
        "gradient",
        "image",
        "text",
        "icon",
        "bar",
        "art",
        "list",
        "group",
        "part",
        "native",
        "indicators",
    ];
    for kind in kinds {
        for field in compile::fields(kind).unwrap() {
            // `dim` on indicators is still read but no longer drawn.
            if !(kind == "indicators" && *field == "dim")
                && !used.contains(&format!("{kind}.{field}"))
            {
                missing.push(format!("{kind}.{field}"));
            }
        }
    }
    missing.extend(
        VARS.iter()
            .map(|(name, _, _)| format!("{{{name}}}"))
            .filter(|v| !used.contains(v)),
    );
    missing.extend(
        FLAGS
            .iter()
            .map(|(name, _, _)| format!("if {name}"))
            .filter(|v| !used.contains(v)),
    );
    for fixed in [
        "bar.value=progress",
        "bar.value=volume",
        "bar.value=battery",
        "bar.value=brightness",
        "bar.value=level",
        "bar.value=level_bass",
        "bar.value=level_mid",
        "bar.value=level_high",
        "art.source=current",
        "art.source=row",
        "list.source=rows",
        "list.source=facts",
        "list.source=sheet",
        "native.part=screen",
        "native.part=status",
        "text.align=left",
        "text.align=center",
        "text.align=right",
        "text.case=upper",
        "text.case=lower",
        "bar.fill_mode=reveal",
        "bar.fill_mode=tile",
    ] {
        if !used.contains(fixed) {
            missing.push(fixed.into());
        }
    }
    assert!(missing.is_empty(), "no example skin shows: {missing:?}");
}

/// Quads drawn in a skin's colour `color` (exact).
fn coloured(quads: &[reborn_graphics::Quad], color: u32) -> Vec<&reborn_graphics::Quad> {
    quads.iter().filter(|q| q.color == color).collect()
}

/// Y2Reborn #186: any element but a list can be turned about its middle or a named point; it is
/// drawn as a warped quad, so pictures, text and covers turn with it.
#[test]
fn elements_turn_about_their_middle_or_their_origin() {
    let skin = compile_test(
        r##"{"now_playing": [
          {"type": "rect", "x": 100, "y": 100, "w": 40, "h": 20, "color": "#FF0000", "angle": 90},
          {"type": "rect", "x": 300, "y": 100, "w": 40, "h": 20, "color": "#00FF00", "angle": 90, "origin": [300, 100]}
        ]}"##,
    )
    .unwrap();
    let ui = skinned(skin);
    let quads = ui.draw(&model(Screen::NowPlaying), &[], false);
    let red = coloured(&quads, 0xFF00_00FF);
    let w = red[0].warp.expect("turned").corners;
    // Its middle (120, 110) stays; the 40 x 20 box now stands 20 wide and 40 tall.
    let close = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).abs() < 0.01 && (a[1] - b[1]).abs() < 0.01;
    assert!(close(w[0], [130., 90.]), "{w:?}");
    assert!((red[0].w - 20.).abs() < 0.01 && (red[0].h - 40.).abs() < 0.01);
    let green = coloured(&quads, 0x00FF_00FF);
    let w = green[0].warp.unwrap().corners;
    assert!(
        close(w[0], [300., 100.]) && close(w[1], [300., 140.]),
        "{w:?}"
    );
    for (screens, problem) in [
        (
            r##"{"list": [{"type": "list", "x": 0, "y": 0, "w": 10, "rows": 1, "row_height": 10, "angle": 5, "row": [{"type": "text", "w": 10, "h": 10, "text": "{label}"}]}]}"##,
            "has no field \"angle\"",
        ),
        (
            r##"{"list": [{"type": "rect", "w": 1, "h": 1, "color": "text", "origin": [0, 0]}]}"##,
            "\"origin\" needs \"angle\"",
        ),
        (
            r##"{"list": [{"type": "rect", "w": 1, "h": 1, "color": "text", "angle": 400}]}"##,
            "-360 to 360",
        ),
    ] {
        let error = trouble(screens);
        assert!(error.contains(problem), "{error}");
    }
}

/// Y2Reborn #186: a cover rounds to a circle at half its size (corners beyond the largest mask).
#[test]
fn a_cover_with_half_its_size_as_radius_is_a_circle() {
    let skin = compile_test(
        r##"{"now_playing": [{"type": "art", "x": 0, "y": 40, "size": 200, "radius": 100}]}"##,
    )
    .unwrap();
    let ui = skinned(skin);
    let quads = ui.draw(&model(Screen::NowPlaying), &[], false);
    // Four corners of 100 px in the background colour, one in each quarter.
    let corners: Vec<_> = quads
        .iter()
        .filter(|q| q.tex == reborn_graphics::Tex::Mask && q.w == 100. && q.h == 100.)
        .collect();
    assert_eq!(corners.len(), 4);
}

/// Y2Reborn #141: a sprite sheet steps through its frames; the frame loop keeps drawing while one
/// is on screen and stops when none is.
#[test]
fn a_sprite_sheet_steps_its_frames_while_it_shows() {
    let sheet = files().with("images/dance.png", b"64x16");
    let text = manifest(
        r##"{"now_playing": [{"type": "image", "if": "playing", "x": 10, "y": 50, "w": 16, "h": 16, "image": "dance", "frames": 4, "fps": 15}]}"##,
    )
    .replace(r#""bar": "images/bar.png""#, r#""bar": "images/bar.png", "dance": "images/dance.png""#);
    let skin = compile("test", &text, &sheet).unwrap();
    let ui = skinned(skin);
    let mut m = model(Screen::NowPlaying);
    let tracks = library(1);
    m.queue = vec![tracks[0].clone()];
    m.queue_position = 0;
    m.playback = PlaybackState::Playing;
    let frame = |ui: &Ui, m: &AppModel| {
        let quads = ui.draw(m, &tracks, false);
        let q = quads
            .iter()
            .find(|q| q.tex == reborn_graphics::Tex::Skin && q.w == 16.);
        q.map(|q| q.src)
    };
    let first = frame(&ui, &m).expect("drawn");
    assert_eq!(first[2], 16, "one frame of the 64 px sheet");
    assert!(ui.animating());
    let mut seen = std::collections::BTreeSet::new();
    for _ in 0..40 {
        seen.insert(frame(&ui, &m).unwrap()[0]);
        std::thread::sleep(std::time::Duration::from_millis(17));
    }
    assert!(seen.len() >= 2, "it steps: {seen:?}");
    m.playback = PlaybackState::Paused;
    assert!(frame(&ui, &m).is_none());
    assert!(!ui.animating(), "no sheet on screen, no redraws");
    for (images, element, problem) in [
        ("64x16", r#""frames": 5"#, "not 5 frames"),
        ("64x16", r#""fps": 4"#, "\"fps\" needs \"frames\""),
        ("64x16", r#""frames": 4, "fps": 60"#, "\"fps\" is 0.5 to 15"),
        ("64x16", r#""frames": 1"#, "2 to 64"),
    ] {
        let files = files().with("images/dance.png", images.as_bytes());
        let text = manifest(&format!(
            r##"{{"now_playing": [{{"type": "image", "w": 16, "h": 16, "image": "dance", {element}}}]}}"##
        ))
        .replace(r#""bar": "images/bar.png""#, r#""bar": "images/bar.png", "dance": "images/dance.png""#);
        let error = compile("test", &text, &files).unwrap_err();
        assert!(error.contains(problem), "{error}");
    }
}

/// Y2Reborn #140: a bar's picture can be revealed as the value grows, or repeated along it.
#[test]
fn a_bar_reveals_or_tiles_its_fill_picture() {
    let files = files()
        .with("images/word.png", b"200x10")
        .with("images/dot.png", b"10x10");
    let text = manifest(
        r##"{"volume": [
          {"type": "bar", "x": 0, "y": 0, "w": 200, "h": 10, "value": "volume", "fill_image": "word", "fill_mode": "reveal"},
          {"type": "bar", "x": 0, "y": 20, "w": 200, "h": 20, "value": "volume", "fill_image": "dot", "fill_mode": "tile"}
        ]}"##,
    )
    .replace(
        r#""bar": "images/bar.png""#,
        r#""bar": "images/bar.png", "word": "images/word.png", "dot": "images/dot.png""#,
    );
    let skin = compile("test", &text, &files).unwrap();
    let word = skin.layout("volume").map(|l| match &l[0].el {
        El::Bar { fill_picture, .. } => fill_picture.unwrap().0,
        _ => unreachable!(),
    });
    let mut ui = skinned(skin);
    let mut m = model(Screen::Home);
    m.settings.volume = 25;
    ui.show_volume();
    let quads = ui.draw(&m, &[], false);
    let word = word.unwrap();
    // A quarter of the bar shows a quarter of the word, unstretched.
    let shown = quads
        .iter()
        .find(|q| q.tex == reborn_graphics::Tex::Skin && q.src[0] == word[0] && q.src[1] == word[1])
        .unwrap();
    assert_eq!((shown.w, shown.src[2]), (50., 50));
    // The dot (10 x 10) at the bar's 20 px height steps 20 px: 50 px fill = 3 copies, the last cut.
    let dots: Vec<_> = quads
        .iter()
        .filter(|q| q.tex == reborn_graphics::Tex::Skin && q.y == 20.)
        .collect();
    assert_eq!(dots.len(), 3);
    assert_eq!((dots[2].w, dots[2].src[2]), (10., 5));
    let error = compile_test(
        r##"{"volume": [{"type": "bar", "w": 10, "h": 10, "value": "volume", "fill_mode": "tile"}]}"##,
    )
    .unwrap_err();
    assert!(error.contains("needs \"fill_image\""), "{error}");
}

/// Y2Reborn #143: elements can depend on the screen under them (also in overlays) and on whether
/// the wheel or the volume buttons changed the volume.
#[test]
fn the_screen_and_the_volume_input_are_conditions() {
    let skin = compile_test(
        r##"{"volume": [
          {"type": "rect", "if": "screen_now_playing & volume_wheel", "x": 0, "y": 0, "w": 10, "h": 10, "color": "#FF0000"},
          {"type": "rect", "if": "!screen_now_playing & volume_buttons", "x": 0, "y": 0, "w": 10, "h": 10, "color": "#00FF00"},
          {"type": "rect", "if": "screen_list", "x": 0, "y": 0, "w": 10, "h": 10, "color": "#0000FF"}
        ],
        "now_playing": [{"type": "text", "w": 10, "h": 10, "text": "{title}"}],
        "list": [{"type": "text", "w": 10, "h": 10, "text": "{screen}"}]}"##,
    )
    .unwrap();
    let mut ui = skinned(skin);
    let tracks = library(3);
    let mut m = model(Screen::NowPlaying);
    m.queue = vec![tracks[0].clone()];
    m.queue_position = 0;
    // Fork: Reborn Default's Now Playing wheel scrubs; a layout that gives it the volume.
    {
        use reborn_core::buttons::{Command, Control, Gesture, Layer};
        let mut layout = m.settings.buttons.layout();
        layout.set(
            Layer::NowPlaying,
            Control::WheelForward,
            Gesture::Press,
            Some(Command::VolumeUp),
        );
        m.settings.buttons.save(layout);
    }
    let effect = ui.action(&mut m, &tracks, reborn_core::Action::WheelClockwise(1));
    assert!(matches!(effect, Effect::AdjustVolume(_)), "{effect:?}");
    assert!(ui.volume_wheel);
    ui.show_volume();
    let quads = ui.draw(&m, &tracks, false);
    assert_eq!(coloured(&quads, 0xFF00_00FF).len(), 1);
    assert!(coloured(&quads, 0x00FF_00FF).is_empty());
    let mut m = model(Screen::Tracks);
    ui.action(&mut m, &tracks, reborn_core::Action::VolumeUp);
    assert!(!ui.volume_wheel);
    let quads = ui.draw(&m, &tracks, false);
    assert!(coloured(&quads, 0xFF00_00FF).is_empty());
    assert_eq!(coloured(&quads, 0x00FF_00FF).len(), 1);
    assert_eq!(coloured(&quads, 0x0000_FFFF).len(), 1, "Songs is a list");
    let error = trouble(
        r##"{"list": [{"type": "rect", "if": "screen_volume", "w": 1, "h": 1, "color": "text"}]}"##,
    );
    assert!(
        error.contains("unknown condition \"screen_volume\""),
        "{error}"
    );
}

/// Y2Reborn #164: Reborn's icons in the skin's pictures, and its own picture for no cover.
#[test]
fn a_skin_can_draw_reborns_icons_and_the_missing_cover() {
    let files = files()
        .with("images/bt.png", b"16x16")
        .with("images/none.png", b"40x40");
    let text = manifest(
        r##"{"now_playing": [
          {"type": "icon", "x": 0, "y": 0, "size": 24, "icon": "bluetooth", "color": "#FF0000"},
          {"type": "art", "x": 100, "y": 100, "size": 120}
        ]}"##,
    )
    .replace(
        r#""bar": "images/bar.png""#,
        r#""bar": "images/bar.png", "bt": "images/bt.png", "no_cover": "images/none.png""#,
    )
    .replace(r#""parts":"#, r#""icons": {"bluetooth": "bt"}, "parts":"#);
    let skin = compile("test", &text, &files).unwrap();
    let ui = skinned(skin);
    let quads = ui.draw(&model(Screen::NowPlaying), &[], false);
    let icon = quads
        .iter()
        .find(|q| q.w == 24. && q.h == 24.)
        .expect("the icon");
    assert_eq!(
        (icon.tex, icon.color),
        (reborn_graphics::Tex::Skin, 0xFF00_00FF)
    );
    assert!(quads
        .iter()
        .any(|q| q.tex == reborn_graphics::Tex::Skin && q.w == 120. && q.x == 100.));
    let error = warned(
        compile(
            "test",
            &text.replace(r#""bluetooth": "bt""#, r#""teapot": "bt""#),
            &files,
        ),
        "teapot",
    );
    assert!(error.contains("unknown icon \"teapot\""), "{error}");
}

/// Y2Reborn #114: a skin's list glides like Reborn's own (one row more on each side) unless
/// Smooth Scrolling is off. Its focused row lands at once, highlight and light text together: in
/// 9.3.44 the highlight trailed alone, so the row left looked still selected and the new row's
/// white text sat on the plain background.
#[test]
fn a_skins_list_glides_and_smooth_scrolling_turns_it_off() {
    let tracks = library(30);
    let mut ui = skinned(compile_test(LIST).unwrap());
    ui.ui_motion = true;
    let mut m = model(Screen::Tracks);
    assert_eq!(focused_row(&mut ui, &m, &tracks), (30., 30.));
    ui.action(&mut m, &tracks, reborn_core::Action::NavigateDown);
    assert_eq!(
        focused_row(&mut ui, &m, &tracks),
        (70., 70.),
        "lands at once"
    );
    // The row below the window is drawn to slide in, hidden while the list rests.
    let quads = ui.draw(&m, &tracks, false);
    assert!(quads
        .iter()
        .any(|q| q.y >= 190. && q.y < 230. && q.color & 0xFF == 0));
    // At the last row the list scrolls: the other rows glide, the focused row keeps still.
    ui.action(&mut m, &tracks, reborn_core::Action::NavigateDown);
    ui.action(&mut m, &tracks, reborn_core::Action::NavigateDown);
    focused_row(&mut ui, &m, &tracks);
    ui.action(&mut m, &tracks, reborn_core::Action::NavigateDown);
    assert_eq!(
        focused_row(&mut ui, &m, &tracks),
        (150., 150.),
        "stays while scrolling"
    );
    assert!(ui.motion.settling(), "the rows glide");
    m.settings.smooth_scrolling = false;
    ui.action(&mut m, &tracks, reborn_core::Action::NavigateUp);
    assert_eq!(focused_row(&mut ui, &m, &tracks), (110., 110.), "jumps");
}

/// The focused row's highlight (the accent rect) and the top of its white text, as drawn now.
fn focused_row(ui: &mut Ui, m: &AppModel, tracks: &[Track]) -> (f32, f32) {
    let quads = ui.draw(m, tracks, false);
    let highlight = coloured(&quads, 0x2A69_D2FF)
        .iter()
        .find(|q| q.w == 480.)
        .map(|q| q.y)
        .expect("the highlight");
    let text = coloured(&quads, 0xFFFF_FFFF)
        .iter()
        .filter(|q| q.y >= 30. && q.x < 300.)
        .map(|q| q.y)
        .fold(f32::MAX, f32::min);
    // Glyphs sit inside their 40-px row: report the row they are in.
    (highlight, 30. + ((text - 30.) / 40.).floor() * 40.)
}

/// The shipped skins keep their focused row in a part (`row_focused`): it lands whole too.
#[test]
fn a_highlight_inside_a_part_lands_with_its_row() {
    let tracks = library(30);
    let skin = compile_test(
        r##"{"list": [{"type": "list", "x": 0, "y": 30, "w": 480, "rows": 4, "row_height": 40,
           "row": [{"type": "text", "x": 10, "y": 0, "w": 300, "h": 40, "text": "{label}"}],
           "focused": [{"type": "part", "name": "focused"}]}]}"##,
    )
    .unwrap_err();
    assert!(skin.contains("no part named"), "{skin}");
    let text = manifest(
        r##"{"list": [{"type": "list", "x": 0, "y": 30, "w": 480, "rows": 4, "row_height": 40,
           "row": [{"type": "text", "x": 10, "y": 0, "w": 300, "h": 40, "text": "{label}"}],
           "focused": [{"type": "part", "name": "focused"}]}]}"##,
    )
    .replace(
        r#""parts": {"#,
        r##""parts": {"focused": [{"type": "rect", "x": 0, "y": 0, "w": 480, "h": 40, "color": "accent"},
            {"type": "text", "x": 10, "y": 0, "w": 300, "h": 40, "text": "{label}", "color": "white"}], "##,
    );
    let mut ui = skinned(compile("test", &text, &files()).unwrap());
    ui.ui_motion = true;
    let mut m = model(Screen::Tracks);
    let accent = 0x2A69_D2FF;
    let y = |ui: &mut Ui, m: &AppModel| {
        let quads = ui.draw(m, &tracks, false);
        coloured(&quads, accent)
            .iter()
            .find(|q| q.w == 480.)
            .map(|q| q.y)
            .unwrap()
    };
    assert_eq!(y(&mut ui, &m), 30.);
    ui.action(&mut m, &tracks, reborn_core::Action::NavigateDown);
    assert_eq!(y(&mut ui, &m), 70., "lands with its row");
}

/// Y2Reborn #237: a hold menu (a skin's sheet list) over a scrolled list glides on its own spring.
/// Both lists shared one, so the sheet stood still while its highlight moved, its top row went
/// blank and the list under it moved with every turn of the wheel.
#[test]
fn a_sheet_over_a_scrolled_list_scrolls_apart_from_it() {
    let tracks = library(30);
    let skin = compile_test(
        r##"{"list": [{"type": "list", "x": 0, "y": 30, "w": 480, "rows": 4, "row_height": 40,
            "row": [{"type": "text", "x": 10, "y": 0, "w": 300, "h": 40, "text": "{label}"}],
            "focused": [{"type": "text", "x": 10, "y": 0, "w": 300, "h": 40, "text": "{label}"}]}],
          "sheet": [{"type": "list", "x": 40, "y": 200, "w": 400, "rows": 3, "row_height": 30,
            "source": "sheet",
            "row": [{"type": "text", "x": 10, "y": 0, "w": 300, "h": 30, "text": "{label}", "color": "#FF0000"}],
            "focused": [{"type": "rect", "x": 0, "y": 0, "w": 400, "h": 30, "color": "#00FF00"},
              {"type": "text", "x": 10, "y": 0, "w": 300, "h": 30, "text": "{label}", "color": "#FF0000"}]}]}"##,
    )
    .unwrap();
    let mut ui = skinned(skin);
    ui.ui_motion = true;
    let mut m = model(Screen::Tracks);
    m.navigation.focus = 12;
    let list = |quads: &[reborn_graphics::Quad]| -> Vec<(u32, u32)> {
        let mut ys: Vec<_> = coloured(quads, 0x0000_00FF)
            .iter()
            .filter(|q| q.y >= 30. && q.y < 190.)
            .map(|q| (q.x.to_bits(), q.y.to_bits()))
            .collect();
        ys.sort_unstable();
        ys
    };
    let under = list(&ui.draw(&m, &tracks, false));
    assert!(!under.is_empty());
    ui.action(&mut m, &tracks, reborn_core::Action::ContextMenu);
    assert!(
        ui.modal_rows_public(&m, &tracks).len() > 3,
        "a menu longer than its window"
    );
    ui.draw(&m, &tracks, false);
    for _ in 0..5 {
        ui.action(&mut m, &tracks, reborn_core::Action::NavigateDown);
        let quads = ui.draw(&m, &tracks, false);
        assert_eq!(list(&quads), under, "the list under the menu keeps still");
        let highlight = coloured(&quads, 0x00FF_00FF);
        assert!(!highlight.is_empty(), "the focused menu row shows");
        // Every menu row the window holds is drawn wholly inside it.
        let rows = coloured(&quads, 0xFF00_00FF);
        assert!(rows.iter().all(|q| q.y >= 199.5 && q.y + q.h <= 290.5));
    }
    // The menu settles (a shared spring pulled between two targets never did) with its top row
    // drawn; while a row glides, a skin hides the rows not wholly inside the window.
    let mut quads = ui.draw(&m, &tracks, false);
    for _ in 0..40 {
        if !ui.motion.settling() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
        quads = ui.draw(&m, &tracks, false);
    }
    assert!(!ui.motion.settling(), "the menu comes to rest");
    let rows = coloured(&quads, 0xFF00_00FF);
    assert!(rows.iter().any(|q| q.y < 230.), "the top row is not blank");
}

/// Y2Linux #223: Lowercase's home shows the highlighted entry large, above the menu. The two lists
/// shared one spring, which never came to rest and left rows lying over each other, and the wheel
/// scrolled by the first one's single row.
#[test]
fn two_lists_of_the_same_rows_scroll_by_the_long_one_and_come_to_rest() {
    let tracks = library(30);
    let skin = compile_test(
        r##"{"list": [
          {"type": "list", "x": 0, "y": 0, "w": 480, "rows": 1, "row_height": 90,
            "row": [{"type": "text", "x": 10, "y": 0, "w": 300, "h": 90, "text": "{label}", "color": "#FF0000"}]},
          {"type": "list", "x": 0, "y": 120, "w": 480, "rows": 6, "row_height": 40,
            "row": [{"type": "rect", "x": 0, "y": 0, "w": 200, "h": 40, "color": "#00FF00"}]}]}"##,
    )
    .unwrap();
    let mut ui = skinned(skin);
    ui.ui_motion = true;
    let mut m = model(Screen::Tracks);
    ui.draw(&m, &tracks, false);
    for _ in 0..3 {
        ui.action(&mut m, &tracks, reborn_core::Action::NavigateDown);
        ui.draw(&m, &tracks, false);
    }
    assert_eq!((m.navigation.focus, m.navigation.scroll), (3, 0));
    for _ in 0..4 {
        ui.action(&mut m, &tracks, reborn_core::Action::NavigateDown);
        ui.draw(&m, &tracks, false);
    }
    assert_eq!((m.navigation.focus, m.navigation.scroll), (7, 2));
    let mut quads = ui.draw(&m, &tracks, false);
    for _ in 0..40 {
        if !ui.motion.settling() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(25));
        quads = ui.draw(&m, &tracks, false);
    }
    assert!(!ui.motion.settling(), "the lists come to rest");
    let rows: Vec<f32> = coloured(&quads, 0x00FF_00FF).iter().map(|q| q.y).collect();
    assert_eq!(rows, [120., 160., 200., 240., 280., 320.]);
}

/// Y2Reborn #221: when the atlas runs short, the small fonts that show names get Cyrillic first,
/// and the letters most languages use come before the rare ones. A Winamp copy with full Noto
/// fonts had Cyrillic only in its first three fonts by name, not in the list's.
#[test]
fn cyrillic_goes_to_the_list_fonts_first_when_room_is_short() {
    let files = classic_files().with("images/bar.png", b"8x30");
    let text = manifest(
        r##"{"list": [{"type": "text", "w": 400, "h": 60, "text": "{screen}", "font": "a_big"}]}"##,
    )
    .replace(
        r##""images":"##,
        r##""fonts": {
          "a_big": {"file": "fonts/OpenSans-Bold.ttf", "size": 36},
          "b_big": {"file": "fonts/OpenSans-Regular.ttf", "size": 36},
          "c_big": {"file": "fonts/OpenSans-SemiBold.ttf", "size": 36},
          "row": {"file": "fonts/OpenSans-Regular.ttf", "size": 15},
          "small": {"file": "fonts/OpenSans-Regular.ttf", "size": 11}}, "images":"##,
    );
    let skin = compile("t", &text, &files).unwrap();
    let cyrillic = |i: usize| skin.fonts[i].glyphs.contains_key(&'Ж');
    assert!(
        cyrillic(3) && cyrillic(4),
        "the row and small fonts have Cyrillic"
    );
    assert!(!cyrillic(0), "a large font is the one left without");
}

/// Y2Reborn #267 and #268: where the sound goes and an attached computer, as conditions.
#[test]
fn skins_know_the_output_and_an_attached_computer() {
    use reborn_core::{platform::UsbTransfer, AudioOutput};
    let skin = compile_test(
        r##"{"now_playing": [
          {"type": "rect", "if": "output_headphones", "x": 0, "y": 0, "w": 1, "h": 1, "color": "#FF0000"},
          {"type": "rect", "if": "output_speaker", "x": 0, "y": 0, "w": 1, "h": 1, "color": "#00FF00"},
          {"type": "rect", "if": "output_bluetooth", "x": 0, "y": 0, "w": 1, "h": 1, "color": "#0000FF"},
          {"type": "rect", "if": "usb", "x": 0, "y": 0, "w": 1, "h": 1, "color": "#FFFF00"},
          {"type": "rect", "if": "usb_copying", "x": 0, "y": 0, "w": 1, "h": 1, "color": "#00FFFF"}
        ]}"##,
    )
    .unwrap();
    let ui = skinned(skin);
    let shown = |m: &AppModel| {
        let quads = ui.draw(m, &[], false);
        [
            0xFF00_00FF,
            0x00FF_00FF,
            0x0000_FFFF,
            0xFFFF_00FF,
            0x00FF_FFFF,
        ]
        .map(|c| !coloured(&quads, c).is_empty())
    };
    let mut m = model(Screen::NowPlaying);
    m.platform.snapshot.usb = UsbTransfer::Disconnected;
    assert_eq!(shown(&m), [true, false, false, false, false]);
    m.speaker_active = true;
    assert_eq!(shown(&m), [false, true, false, false, false]);
    m.output = AudioOutput::Bluetooth("00:11:22:33:44:55".into());
    m.platform.snapshot.usb = UsbTransfer::Ready;
    assert_eq!(shown(&m), [false, false, true, true, false]);
    m.platform.snapshot.usb = UsbTransfer::Copying;
    assert_eq!(shown(&m), [false, false, true, true, true]);
    // Attached but the files are not open to it yet: as the status icons, no computer.
    m.platform.snapshot.usb = UsbTransfer::Starting;
    assert_eq!(shown(&m), [false, false, true, false, false]);
    // Only inside list rows: the rows' own conditions.
    let error = compile_test(
        r##"{"now_playing": [{"type": "rect", "if": "play_all", "w": 1, "h": 1, "color": "text"}]}"##,
    )
    .unwrap_err();
    assert!(error.contains("only known inside list rows"), "{error}");
}

/// Y2Reborn #253: Play All and Shuffle All rows show the skin's own pictures and can be told
/// apart; without the pictures they stay as before.
#[test]
fn play_all_and_shuffle_all_rows_take_the_skins_pictures() {
    let screens = r##"{"list": [
      {"type": "list", "x": 0, "y": 0, "w": 480, "rows": 4, "row_height": 50,
       "row": [{"type": "art", "source": "row", "x": 0, "y": 0, "size": 40},
               {"type": "rect", "if": "play_all", "x": 50, "y": 0, "w": 1, "h": 1, "color": "#FF0000"},
               {"type": "rect", "if": "shuffle_all", "x": 50, "y": 0, "w": 1, "h": 1, "color": "#00FF00"},
               {"type": "rect", "if": "row_art", "x": 60, "y": 0, "w": 1, "h": 1, "color": "#0000FF"}],
       "focused": [{"type": "art", "source": "row", "x": 0, "y": 0, "size": 40},
               {"type": "rect", "if": "play_all", "x": 50, "y": 0, "w": 1, "h": 1, "color": "#FF0000"},
               {"type": "rect", "if": "shuffle_all", "x": 50, "y": 0, "w": 1, "h": 1, "color": "#00FF00"},
               {"type": "rect", "if": "row_art", "x": 60, "y": 0, "w": 1, "h": 1, "color": "#0000FF"}]}
    ]}"##;
    let with_pictures = manifest(screens).replace(
        r#""images": {"bar": "images/bar.png"}"#,
        r#""images": {"bar": "images/bar.png", "play_all": "images/play.png", "shuffle_all": "images/shuffle.png"}"#,
    );
    let files = files()
        .with("images/play.png", b"40x40")
        .with("images/shuffle.png", b"40x40");
    let skin = compile("test", &with_pictures, &files).unwrap();
    let (play, shuffle) = (skin.play_all.unwrap(), skin.shuffle_all.unwrap());
    let mut tracks = library(3);
    for t in &mut tracks {
        t.album_artist = "Artist".into();
    }
    let mut m = model(Screen::Album);
    m.navigation.filter = "album:Artist\u{1f}Album".into();
    let quads = skinned(skin).draw(&m, &tracks, false);
    let at = |src: [u16; 4]| -> Vec<f32> {
        quads
            .iter()
            .filter(|q| q.tex == reborn_graphics::Tex::Skin && q.src == src)
            .map(|q| q.y)
            .collect()
    };
    assert_eq!(at(play), vec![0.], "Play All is the first row");
    assert_eq!(at(shuffle), vec![50.], "Shuffle All the second");
    let ys = |c: u32| coloured(&quads, c).iter().map(|q| q.y).collect::<Vec<_>>();
    assert_eq!(ys(0xFF00_00FF), vec![0.]);
    assert_eq!(ys(0x00FF_00FF), vec![50.]);
    // With a picture, the header rows have art; the songs have theirs as before.
    assert!(
        ys(0x0000_FFFF).starts_with(&[0., 50.]),
        "{:?}",
        ys(0x0000_FFFF)
    );
    // Without the pictures nothing changes: no skin picture in the rows, no art for the headers.
    let quads = skinned(compile_test(screens).unwrap()).draw(&m, &tracks, false);
    assert!(!quads
        .iter()
        .any(|q| q.tex == reborn_graphics::Tex::Skin && q.y < 100.));
    assert!(!coloured(&quads, 0x0000_FFFF).iter().any(|q| q.y < 100.));
}

/// Y2Linux #170: a spinning cover turns by the song's position (back when rewound, still when
/// paused) and keeps the screen drawing only while the song plays.
#[test]
fn a_spinning_cover_turns_by_the_songs_position() {
    let skin = compile_test(
        r##"{"now_playing": [
          {"type": "art", "x": 100, "y": 100, "size": 100, "radius": 50, "spin": 60}
        ]}"##,
    )
    .unwrap();
    let ui = skinned(skin);
    let tracks = library(1);
    let mut m = model(Screen::NowPlaying);
    m.queue = tracks.clone();
    m.playback = PlaybackState::Paused;
    let art = |ui: &Ui, m: &AppModel| {
        ui.draw(m, &tracks, true)
            .into_iter()
            .find(|q| q.tex == reborn_graphics::Tex::Art)
            .unwrap()
    };
    // 60 turns a minute: a quarter turn after 250 ms, about the cover's middle (150, 150).
    m.position_ms = 250;
    let w = art(&ui, &m).warp.expect("turned").corners;
    let close = |a: [f32; 2], b: [f32; 2]| (a[0] - b[0]).abs() < 0.5 && (a[1] - b[1]).abs() < 0.5;
    assert!(close(w[0], [200., 100.]), "{w:?}");
    assert!(!ui.animating(), "a paused cover rests");
    // A round cover's corner masks turn with it, exactly as drawn still (kept still they let its
    // corners out; read a texel in they made it an octagon), and eight background strips turned
    // with it cover its square edges, where the GPU blended the masks' edge texels and the border
    // showed through. Same cover without `spin`:
    let still = skinned(
        compile_test(
            r##"{"now_playing": [{"type": "art", "x": 100, "y": 100, "size": 100, "radius": 50}]}"##,
        )
        .unwrap(),
    );
    let of = |quads: &[reborn_graphics::Quad],
              tex: reborn_graphics::Tex|
     -> Vec<reborn_graphics::Quad> {
        quads
            .iter()
            .filter(|q| q.tex == tex && q.color == 0xFFFF_FFFF)
            .cloned()
            .collect()
    };
    let (turned, plain) = (ui.draw(&m, &tracks, true), still.draw(&m, &tracks, true));
    let masks = of(&turned, reborn_graphics::Tex::Mask);
    assert!(!masks.is_empty() && masks.iter().all(|q| q.warp.is_some()));
    assert_eq!(
        masks.iter().map(|q| q.src).collect::<Vec<_>>(),
        of(&plain, reborn_graphics::Tex::Mask)
            .iter()
            .map(|q| q.src)
            .collect::<Vec<_>>()
    );
    // The screen's own background is solid white too, but never turned.
    let turned_solid = |quads: &[reborn_graphics::Quad]| {
        of(quads, reborn_graphics::Tex::Solid)
            .into_iter()
            .filter(|q| q.warp.is_some())
            .count()
    };
    assert_eq!(turned_solid(&turned), 8);
    assert_eq!(turned_solid(&plain), 0);
    // A whole turn later it stands as at 250 ms; rewound, it turns back.
    m.position_ms = 1_250;
    assert!(close(art(&ui, &m).warp.unwrap().corners[0], [200., 100.]));
    m.position_ms = 750;
    let w = art(&ui, &m).warp.unwrap().corners;
    assert!(close(w[0], [100., 200.]), "{w:?}");
    m.playback = PlaybackState::Playing;
    art(&ui, &m);
    assert!(ui.animating(), "a playing cover turns on");
    // Out of range, and only on covers.
    for (screens, problem) in [
        (
            r##"{"now_playing": [{"type": "art", "size": 10, "spin": 500}]}"##,
            "-120 to 120",
        ),
        (
            r##"{"now_playing": [{"type": "rect", "w": 1, "h": 1, "color": "text", "spin": 3}]}"##,
            "has no field \"spin\"",
        ),
    ] {
        let error = trouble(screens);
        assert!(error.contains(problem), "{error}");
    }
}

/// Y2Linux #170: bars can show the music as heard (a VU meter), the loudest band or one band.
#[test]
fn bars_show_the_music_as_heard() {
    let skin = compile_test(
        r##"{"now_playing": [
          {"type": "bar", "value": "level", "x": 0, "y": 0, "w": 100, "h": 4, "fill": "#FF0000"},
          {"type": "bar", "value": "level_bass", "x": 0, "y": 10, "w": 100, "h": 4, "fill": "#00FF00"},
          {"type": "bar", "value": "level_mid", "x": 0, "y": 20, "w": 100, "h": 4, "fill": "#0000FF"},
          {"type": "bar", "value": "level_high", "x": 0, "y": 30, "w": 100, "h": 4, "fill": "#FFFF00"}
        ]}"##,
    )
    .unwrap();
    let mut ui = skinned(skin);
    let m = model(Screen::NowPlaying);
    let widths = |ui: &Ui| {
        let quads = ui.draw(&m, &[], false);
        [0xFF00_00FF, 0x00FF_00FF, 0x0000_FFFF, 0xFFFF_00FF].map(|c| {
            coloured(&quads, c)
                .first()
                .map_or(0., |q| (q.w * 10.).round() / 10.)
        })
    };
    assert_eq!(widths(&ui), [0.; 4], "nothing heard: empty meters");
    assert!(!ui.animating());
    ui.set_heard(Some(crate::Levels {
        bass: 0.25,
        mid: 0.5,
        high: 0.75,
    }));
    assert_eq!(widths(&ui), [75., 25., 50., 75.]);
    assert!(ui.animating(), "a meter moves while music is heard");
}

/// A skin made for a newer Reborn loads here: what this one does not know is left out, with a
/// warning each (Classic Mono 1.3 was refused whole by 9.3.61 for `output_bluetooth`).
#[test]
fn names_from_a_newer_reborn_are_left_out_with_a_warning() {
    let skin = compile_test(
        r##"{"now_playing": [
          {"type": "rect", "if": "playing & hovering", "w": 10, "h": 10, "color": "#FF0000"},
          {"type": "rect", "if": "!hovering", "w": 10, "h": 10, "color": "#00FF00"},
          {"type": "rect", "if": "hovering | screen_now_playing", "w": 10, "h": 10, "color": "#0000FF"},
          {"type": "text", "w": 200, "h": 20, "text": "{title}{lyrics}", "glow": 3},
          {"type": "sparkle", "w": 10, "h": 10},
          {"type": "icon", "size": 10, "icon": "rocket"}
        ],
        "lyrics": []}"##,
    )
    .unwrap();
    let all = skin.warnings.join("\n");
    for name in [
        "\"hovering\"",
        "\"{lyrics}\"",
        "\"glow\"",
        "\"sparkle\"",
        "\"rocket\"",
        "\"lyrics\"",
    ] {
        assert!(all.contains(name), "{name} not in {all}");
    }
    let ui = skinned(skin);
    let tracks = library(1);
    let m = playing_at_30_s(&tracks);
    let quads = ui.draw(&m, &tracks, false);
    let count = |c: u32| quads.iter().filter(|q| q.color == c).count();
    assert_eq!(count(0xFF00_00FF), 0, "an unknown condition is false");
    assert_eq!(count(0x00FF_00FF), 1, "and its opposite true");
    assert_eq!(count(0x0000_FFFF), 1, "the other alternative still counts");
    // A whole manifest field from a newer Reborn warns too.
    let text = manifest(r#"{}"#).replacen('{', r#"{"sounds": {"click": "a.wav"},"#, 1);
    let skin = compile("test", &text, &files()).unwrap();
    assert!(
        skin.warnings.iter().any(|w| w.contains("\"sounds\"")),
        "{:?}",
        skin.warnings
    );
}

/// #165, #125: a `scroll` line too long for its box rests at its start, then moves; never
/// outside its box. A line that fits stays still.
#[test]
fn a_long_scrolling_line_moves_inside_its_box_and_a_short_one_rests() {
    let skin = |text: &str| {
        skinned(
            compile_test(&format!(
                r##"{{"now_playing": [{{"type": "text", "x": 100, "y": 50, "w": 120, "h": 24,
                    "text": "{text}", "color": "#FF0000", "scroll": true}}]}}"##
            ))
            .unwrap(),
        )
    };
    let tracks = library(1);
    let m = playing_at_30_s(&tracks);
    let red = |ui: &Ui| -> Vec<reborn_graphics::Quad> {
        ui.draw(&m, &tracks, false)
            .into_iter()
            .filter(|q| q.color == 0xFF00_00FF)
            .collect()
    };
    let long = skin("A title far too long to fit in a hundred and twenty pixels");
    let glyphs = red(&long);
    assert!(!glyphs.is_empty());
    assert!(
        glyphs.iter().all(|q| q.x >= 100. && q.x + q.w <= 220.5),
        "clipped to the box"
    );
    assert!(long.animating(), "it keeps moving");
    let short = skin("Short");
    assert!(!red(&short).is_empty());
    assert!(!short.animating(), "a line that fits rests");
    // Only one line scrolls; wrapped text is not moved.
    let wrapped = compile_test(
        r##"{"now_playing": [{"type": "text", "w": 50, "h": 40, "text": "{title}", "lines": 2,
            "scroll": true}]}"##,
    )
    .unwrap();
    assert!(!skinned(wrapped).draw(&m, &tracks, false).is_empty());
}

/// `pan`: the cover shows four fifths of itself, drifting; `source: "focused"` is the
/// highlighted row's cover, Now Playing's when the row has none.
#[test]
fn a_panning_cover_shows_part_of_itself_and_focused_follows_the_highlight() {
    let ui = skinned(
        compile_test(
            r##"{"now_playing": [{"type": "art", "x": 10, "y": 10, "size": 100, "pan": true}]}"##,
        )
        .unwrap(),
    );
    let tracks = library(1);
    let m = playing_at_30_s(&tracks);
    let art = ui
        .draw(&m, &tracks, true)
        .into_iter()
        .find(|q| q.tex == reborn_graphics::Tex::Art)
        .unwrap();
    let unit = reborn_graphics::CROP_UNIT;
    assert_eq!(art.src[2], (0.8 * unit) as u16 + 1);
    assert!(f32::from(art.src[0]) <= 0.2 * unit && f32::from(art.src[1]) <= 0.2 * unit);
    assert_eq!((art.x, art.w), (10., 100.), "the box stays");
    assert!(ui.animating());

    let mut tracks = library(4);
    for (i, t) in tracks.iter_mut().enumerate() {
        t.album = format!("Album {i}");
    }
    let mut ui = skinned(
        compile_test(
            r##"{"list": [
              {"type": "list", "x": 0, "y": 30, "w": 240, "rows": 4, "row_height": 40,
               "row": [{"type": "text", "x": 10, "y": 0, "w": 200, "h": 40, "text": "{label}"}]},
              {"type": "art", "x": 300, "y": 60, "size": 150, "source": "focused"}
            ]}"##,
        )
        .unwrap(),
    );
    ui.set_resident_thumbs(tracks.iter().map(crate::components::art_key));
    let shown = |ui: &Ui, focus: usize| {
        let mut m = model(Screen::Tracks);
        m.navigation.focus = focus;
        ui.draw(&m, &tracks, false)
            .into_iter()
            .find_map(|q| match q.tex {
                reborn_graphics::Tex::Thumb(key) if q.x == 300. => Some(key),
                _ => None,
            })
    };
    let keys: Vec<_> = (0..6).filter_map(|f| shown(&ui, f)).collect();
    assert!(keys.len() >= 2, "{keys:?}");
    assert!(
        keys.windows(2).any(|k| k[0] != k[1]),
        "it follows the highlight"
    );
    assert!(keys
        .iter()
        .all(|k| tracks.iter().any(|t| crate::components::art_key(t) == *k)));
}

#[test]
fn moving_texts_set_off_together_and_wait_for_the_longest() {
    // Y2Reborn #291: lines of different lengths drifted apart, each on its own round.
    let mut m = super::draw::Marquees::default();
    let (short, long) = (130., 400.);
    // Drawn together each frame (a tenth of a second here), as one screen draws its lines.
    let mut now = 0f32;
    let mut frame = |until: f32| {
        let mut shown = (0., 0.);
        while now <= until + 1e-3 {
            shown = (m.shift(1, short, now), m.shift(2, long, now));
            now += 0.1;
        }
        shown
    };
    assert_eq!(frame(0.), (0., 0.));
    assert_eq!(frame(1.9), (0., 0.), "both rest at their starts");
    assert_eq!(frame(3.), (30., 30.), "and set off together");
    // The short one has come round (2 s rest + 130 px at 30 px/s) and waits at its start.
    let (a, b) = frame(8.);
    assert_eq!(
        a, short,
        "the short line waits, one round on: its start again"
    );
    assert!(b > a && b < long);
    // The next round starts both together, once the longest has come round.
    let round = 2. + long / 30.;
    assert_eq!(frame(round + 0.5), (0., 0.));
    let (a, b) = frame(round + 3.);
    assert!((a - 30.).abs() <= 3. && a == b, "together again: {a} {b}");
}

/// Y2Reborn #289 and #290: the skin's pictures for a missing cover and for Shuffle All stand in
/// Cover Flow and the lists too, not only on Now Playing and the skin's own rows; a cover still
/// loading keeps the calm placeholder.
#[test]
fn cover_flow_and_lists_take_the_skins_missing_cover_and_shuffle_pictures() {
    let text = manifest(r##"{"now_playing": [{"type": "art", "x": 0, "y": 0, "size": 100}]}"##)
        .replace(
            r#""images": {"bar": "images/bar.png"}"#,
            r#""images": {"bar": "images/bar.png", "no_cover": "images/none.png", "shuffle_all": "images/shuffle.png"}"#,
        );
    let files = files()
        .with("images/none.png", b"40x40")
        .with("images/shuffle.png", b"40x40");
    let skin = compile("test", &text, &files).unwrap();
    let (none, shuffle) = (skin.no_cover.unwrap(), skin.shuffle_all.unwrap());
    let mut tracks = library(2);
    tracks[0].genre = "Rock".into();
    tracks[1].genre = "Rock".into();
    tracks[1].album = "Other".into();
    let mut ui = skinned(skin);
    // A genre's albums in Cover Flow: All Songs, Shuffle All, then the two albums.
    let mut m = model(Screen::Albums);
    m.navigation.filter = "genre:Rock".into();
    let uses = |ui: &Ui, m: &AppModel, src: [u16; 4]| {
        ui.draw(m, &tracks, false)
            .iter()
            .filter(|q| q.tex == reborn_graphics::Tex::Skin && q.src == src)
            .count()
    };
    assert!(
        uses(&ui, &m, shuffle) >= 2,
        "Shuffle All: cover and reflection"
    );
    assert_eq!(uses(&ui, &m, none), 0, "covers still loading");
    for t in &tracks {
        ui.mark_cover_missing(crate::components::art_key(t));
    }
    assert!(
        uses(&ui, &m, none) >= 4,
        "both albums: covers and reflections"
    );
    // The songs list draws the same picture for a song without a cover.
    let m = model(Screen::Tracks);
    assert!(uses(&ui, &m, none) >= 1, "the songs list");
    // A cover added later is looked for again: a found cover and a changed library end the
    // miss (Y2Reborn #289 follow-up: Songs kept the placeholder after Cover Flow had the cover).
    let first = crate::components::art_key(&tracks[0]);
    let rows = |ui: &Ui| uses(ui, &model(Screen::Tracks), none);
    let both = rows(&ui);
    ui.cover_found(first);
    assert!(
        rows(&ui) < both,
        "a found cover is no longer drawn as missing"
    );
    ui.forget_missing_covers();
    assert_eq!(
        rows(&ui),
        0,
        "after a library change every cover is looked for again"
    );
}

/// Y2Reborn #373: a page with a description shows fewer rows than the skin's first list has. The
/// steps up from the end counted that first list, and the page moved a row at once.
#[test]
fn going_up_from_the_end_the_page_stays_until_the_top_row_is_reached() {
    use reborn_core::Action::{NavigateDown, NavigateUp};
    let list = LIST.replace(
        "\"list\": [",
        "\"list\": [{\"type\": \"list\", \"x\": 0, \"y\": 40, \"w\": 480, \"rows\": 6, \"row_height\": 40,
          \"if\": \"!screen_library\", \"row\": [{\"type\": \"text\", \"x\": 10, \"y\": 0, \"w\": 300, \"h\": 40, \"text\": \"{label}\"}]},",
    );
    assert_ne!(list, LIST);
    let mut ui = skinned(compile_test(&list).unwrap());
    let mut m = model(Screen::SettingsLibrary);
    m.navigation.filter = crate::list_actions::UNREAD.into();
    m.library.unread = (0..12).map(|i| format!("/int/{i}.flac").into()).collect();
    let count = ui.row_count(&m, &[]);
    let shown = ui.visible_count(&m, &[]);
    assert_eq!(shown, 4, "the list drawn, not the skin's first");
    assert!(shown < count, "a page longer than the screen");
    let end = count - shown;
    for _ in 1..count {
        ui.action(&mut m, &[], NavigateDown);
    }
    for _ in 1..shown {
        assert_eq!(m.navigation.scroll, end, "the page stays");
        ui.action(&mut m, &[], NavigateUp);
    }
    assert_eq!(m.navigation.scroll, end);
    ui.action(&mut m, &[], NavigateUp);
    assert_eq!(m.navigation.scroll, end - 1, "and moves at its top row");
}

/// The files of a skin in this repository.
fn read_all(dir: &std::path::Path) -> Mem {
    let mut files = Mem::default();
    let mut folders = vec![dir.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).unwrap().flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else {
                let name = path.strip_prefix(dir).unwrap().to_str().unwrap();
                files = files.with(name, &std::fs::read(&path).unwrap());
            }
        }
    }
    files
}

/// The settings are Reborn's newest pages in every skin, made from its list: all skins that ship
/// or are in the store have them, and what they say comes from `views_places`.
#[test]
fn every_skin_has_the_newest_settings() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut seen = 0;
    for source in ["skins", "store-skins", "community-skins"] {
        for dir in std::fs::read_dir(root.join(source)).unwrap().flatten() {
            let Ok(text) = std::fs::read_to_string(dir.path().join("skin.json")) else {
                continue;
            };
            let id = dir.file_name().into_string().unwrap();
            let skin = compile(&id, &text, &read_all(&dir.path())).unwrap();
            assert!(skin.settings().is_some(), "{}: no settings", skin.id);
            let ui = skinned(skin);
            let shown = ui.visible_count(&model(Screen::Settings), &[]);
            assert!((3..=9).contains(&shown), "{shown} rows");
            assert!(ui.row_count(&model(Screen::Settings), &[]) >= shown);
            seen += 1;
        }
    }
    assert!(seen >= 40, "{seen} skins");
}

/// A page the skin names itself is still Reborn's: the settings would fall behind otherwise. A skin
/// without a list keeps its own.
#[test]
fn settings_come_from_the_list_and_not_from_an_old_page() {
    let own =
        r#""settings": [{"type": "text", "x": 0, "y": 0, "w": 480, "h": 30, "text": "mine"}]"#;
    let with_list = LIST.replacen("{\"list\"", &format!("{{{own}, \"list\""), 1);
    let ui = skinned(compile_test(&with_list).unwrap());
    let m = model(Screen::Settings);
    let skin = ui.skin.as_deref().unwrap();
    let key = |skin: &Skin| crate::screens::skin_layout(skin, &ui, &m, &[]).map(|l| l.0);
    assert_eq!(key(skin), Some("list"));
    let alone = compile_test(&format!("{{{own}}}")).unwrap();
    assert_eq!(key(&alone), Some("settings"));
}
