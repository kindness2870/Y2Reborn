use super::*;
use crate::skin::SkinInfo;
use crate::WifiStatus;
use reborn_core::skin_store::StoreWork;
use reborn_core::Action;
use reborn_graphics::Tex;

fn skin(id: &str, revision: u32) -> StoreSkin {
    StoreSkin {
        id: id.into(),
        name: id.to_uppercase(),
        author: "Mia".into(),
        description: "A long evening in purple, with a pink line under every song.".into(),
        revision,
        size: 132_272,
        swatch: Some((0x120822FF, 0xFF4FD8FF)),
        pictures: vec!["Now Playing".into(), "Home".into()],
        ..StoreSkin::default()
    }
}

fn own(id: &str, revision: u32) -> OwnSkin {
    OwnSkin {
        id: id.into(),
        revision,
        removable: true,
        ..OwnSkin::default()
    }
}

/// The picker of a player on Wi-Fi with "mine" (old, from the store) and "hand" (copied).
fn player() -> (Ui, AppModel) {
    let (mut ui, mut m) = (Ui::default(), AppModel::default());
    m.screen = Screen::Theme;
    ui.wifi.status = WifiStatus::Connected("home".into());
    ui.themes = ["hand", "mine"]
        .map(|id| SkinInfo {
            id: id.into(),
            name: id.to_uppercase(),
            ..SkinInfo::default()
        })
        .into();
    ui.store.list = StoreList::Ready;
    ui.store.skins = vec![skin("mine", 2), skin("neon", 1)];
    ui.store.own = vec![own("hand", 0), own("mine", 1)];
    (ui, m)
}

fn keys(ui: &Ui, m: &AppModel) -> Vec<String> {
    ui.rows(m, &[]).into_iter().map(|r| r.key).collect()
}

fn select(ui: &mut Ui, m: &mut AppModel, key: &str) -> Effect {
    let keys = keys(ui, m);
    m.navigation.focus = keys
        .iter()
        .position(|k| k == key)
        .unwrap_or_else(|| panic!("{key} not in {keys:?}"));
    ui.model_action(m, Action::Select)
}

#[test]
fn a_skin_is_found_downloaded_and_used() {
    let (mut ui, mut m) = player();
    let opened = select(&mut ui, &mut m, STORE);
    assert_eq!(opened, Effect::Store(StoreRequest::Open));
    assert_eq!(crate::screens::screen_title(&m), "Skins › Get Skins");
    select(&mut ui, &mut m, "skins:id:neon");
    assert_eq!(ui.store_picture(&m), Some(("neon".into(), 0)));
    assert_eq!(
        select(&mut ui, &mut m, "skin_get:neon"),
        Effect::Store(StoreRequest::Install("neon".into()))
    );
    ui.store.work = Some(StoreWork {
        id: "neon".into(),
        bytes: 66_136,
        size: 132_272,
    });
    assert_eq!(ui.rows(&m, &[])[0].secondary, "50 %");
    assert_eq!(
        select(&mut ui, &mut m, "skin_cancel"),
        Effect::Store(StoreRequest::Cancel)
    );
    ui.store.work = None;
    ui.store.own.push(own("neon", 1));
    assert_eq!(
        select(&mut ui, &mut m, "theme_set:neon"),
        Effect::SetTheme("neon".into())
    );
}

#[test]
fn an_update_asks_before_it_replaces_changed_files() {
    let (mut ui, mut m) = player();
    select(&mut ui, &mut m, STORE);
    assert_eq!(ui.rows(&m, &[])[0].secondary, "Update available");
    select(&mut ui, &mut m, "skins:id:mine");
    assert!(keys(&ui, &m).contains(&"skin_get:mine".into()));
    ui.store.own[1].edited = true;
    select(&mut ui, &mut m, "skins:replace:mine");
    assert_eq!(
        select(&mut ui, &mut m, "skin_get:mine"),
        Effect::Store(StoreRequest::Install("mine".into()))
    );
    assert_eq!(m.navigation.filter, "skins:id:mine", "back on its page");
}

#[test]
fn holding_select_on_an_installed_skin_opens_its_page_to_remove_it() {
    let (mut ui, mut m) = player();
    m.navigation.focus = keys(&ui, &m)
        .iter()
        .position(|k| k == "theme_set:hand")
        .unwrap();
    ui.model_action(&mut m, Action::ContextMenu);
    // Copied by hand: no update, no pictures.
    assert_eq!(
        keys(&ui, &m),
        ["theme_set:hand", "skins:remove:hand"].map(String::from)
    );
    select(&mut ui, &mut m, "skins:remove:hand");
    assert_eq!(
        select(&mut ui, &mut m, "skin_remove:hand"),
        Effect::Store(StoreRequest::Remove("hand".into()))
    );
    // One of the system can't be removed.
    ui.store.own[0].removable = false;
    assert_eq!(keys(&ui, &m), ["theme_set:hand".to_owned()]);
}

#[test]
fn what_cannot_be_done_says_why() {
    let (mut ui, mut m) = player();
    m.navigation.filter = "skins:id:neon".into();
    ui.store.skins[1].needs = Some("9.9".into());
    assert!(!ui.rows(&m, &[])[0].enabled);
    assert!(page(&ui, &m).status.unwrap().contains("Needs Reborn 9.9"));
    ui.store.skins[1].needs = None;
    ui.wifi.status = WifiStatus::Disconnected;
    ui.store.own[1].withdrawn = Some("copied pictures".into());
    m.navigation.filter = "skins:id:mine".into();
    assert!(page(&ui, &m).status.unwrap().contains("copied pictures"));
    ui.store.skins.clear();
    m.navigation.filter = STORE.into();
    assert_eq!(keys(&ui, &m), ["wifi".to_owned()]);
    ui.wifi.status = WifiStatus::Connected("home".into());
    ui.store.list = StoreList::Failed("no answer".into());
    assert_eq!(keys(&ui, &m), ["skin_store".to_owned()]);
}

#[test]
fn without_wifi_the_way_there_stands_in_place_of_the_download() {
    let (mut ui, mut m) = player();
    ui.wifi.status = WifiStatus::Disconnected;
    select(&mut ui, &mut m, STORE);
    assert_eq!(keys(&ui, &m)[0], "wifi");
    select(&mut ui, &mut m, "skins:id:neon");
    assert_eq!(keys(&ui, &m), ["wifi", "skins:pictures:neon"]);
    select(&mut ui, &mut m, "wifi");
    assert_eq!(m.screen, Screen::Wifi);
    // Connected, and back on the skin's page.
    ui.wifi.status = WifiStatus::Connected("home".into());
    ui.model_action(&mut m, Action::Back);
    assert_eq!(keys(&ui, &m)[0], "skin_get:neon");
    // What is on the player needs no Wi-Fi.
    ui.wifi.status = WifiStatus::Disconnected;
    m.navigation.filter = "skins:id:hand".into();
    assert!(!keys(&ui, &m).contains(&"wifi".into()));
}

#[test]
fn a_chosen_skin_that_is_gone_leads_the_list() {
    let (mut ui, mut m) = player();
    m.settings.theme = "neon".into();
    let hint = crate::pages::page(&ui, &m, &[]).status.unwrap();
    assert!(hint.contains("Get Skins"), "{hint}");
    select(&mut ui, &mut m, STORE);
    assert_eq!(keys(&ui, &m)[0], "skins:id:neon");
}

#[test]
fn a_skin_that_kept_reborn_from_starting_says_so_in_the_picker() {
    let (mut ui, mut m) = player();
    m.settings.theme = "hand".into();
    ui.store.held_back = Some("hand".into());
    let row = |ui: &Ui, key: &str| {
        let rows = ui.rows(&m, &[]);
        rows.into_iter().find(|r| r.key == key).unwrap().secondary
    };
    assert!(row(&ui, "theme_set:hand").contains("Press Select to retry"));
    assert_eq!(row(&ui, "theme_set:mine"), "");
}

#[test]
fn the_wheel_turns_the_pictures_and_only_the_ready_one_is_drawn() {
    let (mut ui, mut m) = player();
    m.navigation.filter = "skins:pictures:neon".into();
    ui.store.picture = Some(("neon".into(), 0));
    let film = |ui: &Ui, m: &AppModel| {
        let frame = ui.draw(m, &[], false);
        frame.iter().filter(|q| q.tex == Tex::Video).count()
    };
    assert_eq!(film(&ui, &m), 1);
    ui.model_action(&mut m, Action::WheelClockwise(1));
    assert_eq!(ui.store_picture(&m), Some(("neon".into(), 1)));
    assert_eq!(film(&ui, &m), 0, "the first is not shown as the second");
    m.screen_off = true;
    assert_eq!(ui.store_picture(&m), None);
}

#[test]
fn every_page_stays_on_the_screen() {
    let (mut ui, mut m) = player();
    ui.store.skins[0].name = "A Very Long Skin Name for Forty Letters".into();
    ui.store.skins[0].description = "word ".repeat(60);
    for filter in [
        STORE,
        "skins:id:mine",
        "skins:pictures:mine",
        "skins:remove:mine",
        "skins:replace:mine",
        "skins:id:gone",
    ] {
        m.navigation.filter = filter.into();
        for quad in ui.draw(&m, &[], false) {
            // The gallery's pictures run off the sides; its words do not.
            if filter == STORE && !matches!(quad.tex, Tex::Font(_)) {
                continue;
            }
            assert!(
                quad.x + quad.w <= 480.5 && quad.y + quad.h <= 360.5,
                "{filter}: {quad:?}"
            );
        }
    }
}

/// Skins stands still while others are tried, and each look has a picture where there is one.
#[test]
fn the_gallery_opens_on_the_skin_in_use_and_keeps_its_order() {
    let (mut ui, mut m) = player();
    m.settings.theme = "mine".into();
    m.screen = Screen::Settings;
    let at = keys(&ui, &m).iter().position(|k| k == "theme").unwrap();
    m.navigation.focus = at;
    // Its picture stands beside the place already: the store's, or the one Reborn came with.
    assert_eq!(ui.store_picture(&m), Some(("mine".into(), 0)));
    ui.skin_pictures
        .insert("mine".into(), "mine-small.webp".into());
    assert_eq!(ui.store_picture(&m), Some(("mine".into(), SHIPPED)));
    ui.model_action(&mut m, Action::Select);
    let order = keys(&ui, &m);
    let first = [STORE, "theme_set:mine", "theme_set:"];
    assert_eq!(order[..3], first);
    assert_eq!(m.navigation.focus, 1);
    let used = select(&mut ui, &mut m, "theme_set:hand");
    assert_eq!(used, Effect::SetTheme("hand".into()));
    m.settings.theme = "hand".into();
    assert_eq!(keys(&ui, &m), order, "nothing moves under the wheel");
    assert_eq!(ui.store_picture(&m), None, "copied by hand: its colours");
}

/// Get Skins is a gallery whose order stands while a skin arrives, with the next pictures fetched.
#[test]
fn get_skins_keeps_its_order_and_wants_the_pictures_beside() {
    let (mut ui, mut m) = player();
    ui.store.skins = ["mine", "neon", "paper", "zune"]
        .map(|id| skin(id, 2))
        .into();
    ui.store.own = vec![own("mine", 1), own("neon", 2)];
    select(&mut ui, &mut m, STORE);
    let order = keys(&ui, &m);
    let about = |id: &str| format!("{ABOUT}{id}");
    assert_eq!(
        order,
        ["mine", "paper", "zune", "neon"].map(about),
        "updates first, owned last"
    );
    m.navigation.focus = 1;
    assert_eq!(ui.store_picture(&m), Some(("paper".into(), 0)));
    assert_eq!(ui.store_neighbours(&m), ["zune", "mine", "neon"]);
    ui.store.files.insert("zune".into(), "zune.webp".into());
    assert_eq!(ui.store_neighbours(&m), ["mine", "neon"]);
    // It was downloaded: "On this player", and still where it was.
    ui.store.own.push(own("paper", 2));
    assert!(!ui.store_may_arrange(&m));
    assert_eq!(keys(&ui, &m), order);
    assert_eq!(ui.rows(&m, &[])[1].secondary, "On this player");
    m.navigation.filter = about("paper");
    assert!(!ui.store_may_arrange(&m), "back leads to the same skin");
    assert!(ui.store_neighbours(&m).is_empty());
}

/// Beside the middle a store skin's picture is cut out of its thumbnail's square.
#[test]
fn a_picture_on_the_player_is_drawn_beside_the_middle() {
    let (mut ui, mut m) = player();
    select(&mut ui, &mut m, STORE);
    m.navigation.focus = 0;
    ui.store.files.insert("neon".into(), "neon.webp".into());
    let key = reborn_core::logo_key("neon.webp");
    let drawn = |ui: &Ui| {
        let frame = ui.draw(&m, &[], false);
        frame.into_iter().find(|q| q.tex == Tex::Thumb(key))
    };
    assert!(drawn(&ui).is_none());
    assert_eq!(ui.take_wanted_icons().len(), 1);
    ui.set_resident_thumbs(vec![key]);
    assert_eq!(drawn(&ui).unwrap().src, [0, 512, 4096, 3072]);
}
