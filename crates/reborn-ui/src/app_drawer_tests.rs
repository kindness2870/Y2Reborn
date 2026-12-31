use super::*;
use reborn_core::{
    apps::{AppRequest, Apps},
    Action, Effect,
};

fn model(count: usize) -> AppModel {
    let app = |n: usize| App {
        id: format!("app{n}"),
        name: format!("App {n}"),
        ..App::default()
    };
    let mut m = AppModel::default();
    let offered = App {
        from: Some("/media/sd/Apps/chess".into()),
        ..app(99)
    };
    m.platform.snapshot.apps = Some(Apps {
        apps: (0..count).map(app).chain([offered]).collect(),
        ..Apps::default()
    });
    m.screen = Screen::Home;
    m
}

fn labels(ui: &Ui, m: &AppModel) -> Vec<String> {
    let rows = page(ui, m).rows;
    rows.into_iter().map(|r| r.label).collect()
}

#[test]
fn holding_back_on_home_shows_the_drawer_and_elsewhere_goes_home() {
    let (mut ui, mut m) = (Ui::default(), model(2));
    ui.action(&mut m, &[], Action::Home);
    assert!(ui.on_drawer(&m));
    assert_eq!(
        labels(&ui, &m),
        ["Reborn", "App 0", "App 1", "App 99", "Get Apps", "Manage"],
        "what is only on a storage comes after the installed ones"
    );
    ui.action(&mut m, &[], Action::Home);
    assert_eq!(m.screen, Screen::Home);
    ui.action(&mut m, &[], Action::Home);
    ui.action(&mut m, &[], Action::Back);
    assert_eq!(m.screen, Screen::Home);
    m.screen = Screen::Settings;
    ui.action(&mut m, &[], Action::Home);
    assert_eq!(m.screen, Screen::Home);
}

#[test]
fn the_wheel_chooses_an_app_which_select_opens() {
    let (mut ui, mut m) = (Ui::default(), model(2));
    ui.open_drawer(&mut m, None);
    ui.action(&mut m, &[], Action::WheelClockwise(1));
    ui.action(&mut m, &[], Action::WheelClockwise(1));
    assert_eq!(m.navigation.focus, 2);
    let effect = ui.action(&mut m, &[], Action::Select);
    assert_eq!(effect, Effect::Apps(AppRequest::Open("app1".into())));
    let menu = |ui: &mut Ui, m: &mut AppModel, label: &str| {
        ui.action(m, &[], Action::ContextMenu);
        let rows = ui.modal_rows_public(m, &[]);
        m.navigation.modal_focus = rows.iter().position(|r| r.label == label).unwrap();
        ui.action(m, &[], Action::Select)
    };
    assert_eq!(menu(&mut ui, &mut m, "Open"), effect);
    menu(&mut ui, &mut m, "About This App");
    assert_eq!(m.navigation.filter, "apps:id:app1");
}

#[test]
fn an_app_that_was_left_has_the_focus() {
    let (ui, mut m) = (Ui::default(), model(9));
    ui.open_drawer(&mut m, Some("app7"));
    assert_eq!(m.navigation.focus, 8);
    ui.open_drawer(&mut m, Some("gone"));
    assert_eq!(m.navigation.focus, 0);
}

#[test]
fn the_wheel_goes_along_the_top_row_then_the_bottom_row_then_to_the_next_page() {
    for index in 0..40 {
        let (x, y) = place(index);
        let x = x - (index / PER_PAGE) as f32 * WIDTH;
        assert!(x >= 0. && x + TILE <= WIDTH, "{index}: {x}");
        assert!(y >= 0. && y + TILE < HEIGHT - 50.);
        let (next_x, next_y) = place(index + 1);
        match index % PER_PAGE {
            3 => assert!(next_y > y, "down to the bottom row"),
            7 => assert!(next_x > x && next_y < y, "the next page's top row"),
            _ => assert_eq!(next_y, y, "{index}: along the row"),
        }
    }
}

#[test]
fn an_app_moves_with_the_wheel_and_can_be_left_where_it_was() {
    let (mut ui, mut m) = (Ui::default(), model(3));
    ui.open_drawer(&mut m, Some("app0"));
    let start_move = |ui: &mut Ui, m: &mut AppModel| {
        m.navigation.context_key = Some("app_open:app0".into());
        ui.drawer_menu_action(m, MOVE);
    };
    start_move(&mut ui, &mut m);
    ui.action(&mut m, &[], Action::WheelClockwise(1));
    ui.action(&mut m, &[], Action::WheelClockwise(1));
    let moving = labels(&ui, &m);
    assert_eq!(moving[..4], ["Reborn", "App 1", "App 2", "App 0"]);
    ui.action(&mut m, &[], Action::Back);
    assert!(ui.on_drawer(&m) && m.navigation.focus == 1);
    start_move(&mut ui, &mut m);
    ui.action(&mut m, &[], Action::WheelClockwise(1));
    let Effect::SetAppOrder(order) = ui.action(&mut m, &[], Action::Select) else {
        panic!("placed");
    };
    assert_eq!(order, ["app1", "app0", "app2"]);
    m.settings.app_order = order;
    m.settings.app_order.insert(0, "gone".into());
    assert_eq!(labels(&ui, &m)[..3], ["Reborn", "App 1", "App 0"]);
}

#[test]
fn an_update_is_marked_and_stands_in_the_menu() {
    use reborn_core::apps::Permission;
    let (mut ui, mut m) = (Ui::default(), model(3));
    let apps = &mut m.platform.snapshot.apps.as_mut().unwrap().apps;
    apps.iter_mut().for_each(|app| app.revision = 1);
    let offer = |id: &str, permissions| StoreApp {
        id: id.into(),
        version: "2".into(),
        revision: 2,
        permissions,
        ..StoreApp::default()
    };
    ui.app_store.apps = vec![
        offer("app0", vec![]),
        offer("app1", vec![Permission::Network]),
    ];
    assert_eq!(updates(&ui, &m), 2);
    ui.open_drawer(&mut m, Some("app0"));
    ui.action(&mut m, &[], Action::ContextMenu);
    let rows = ui.modal_rows_public(&m, &[]);
    assert!(rows.iter().any(|r| r.key == "apps:get:app0"));
    // Update All leaves out what asks for more than was granted.
    let effect = ui.select_app(&mut m, "app_update_all");
    let only = AppRequest::Update(vec!["app0".into()]);
    assert_eq!(effect, Some(Effect::Apps(only)));
}

#[test]
fn the_way_to_the_drawer_is_told_on_a_quiet_home_only() {
    let (mut ui, mut m) = (Ui::default(), model(0));
    assert!(ui.can_tell_of_drawer(&m));
    m.screen = Screen::Settings;
    assert!(!ui.can_tell_of_drawer(&m));
    m.screen = Screen::Home;
    ui.tell_of_drawer();
    assert!(!ui.can_tell_of_drawer(&m), "something is being said");
    m.platform.snapshot.apps = None;
    ui.notice.clear();
    assert!(!ui.can_tell_of_drawer(&m), "a platform without apps");
}

#[test]
fn nothing_else_happens_while_an_app_opens() {
    let (mut ui, mut m) = (Ui::default(), model(1));
    ui.open_drawer(&mut m, Some("app0"));
    let before = ui.draw(&m, &[], false).len();
    ui.start_launch(&m, "app0");
    assert!(ui.draw(&m, &[], false).len() > before);
    ui.action(&mut m, &[], Action::Back);
    assert!(ui.on_drawer(&m));
    assert!(!ui.launched() && !ui.end_launch(false));
    assert!(ui.end_launch(true), "the platform refused");
    ui.action(&mut m, &[], Action::Back);
    assert_eq!(m.screen, Screen::Home);
}

#[test]
fn an_icon_is_asked_for_until_it_is_there() {
    let (mut ui, mut m) = (Ui::default(), model(1));
    if let Some(app) = m.platform.snapshot.apps.as_mut().unwrap().apps.first_mut() {
        app.icon = Some("/data/apps/app0/app/icon.png".into());
    }
    ui.open_drawer(&mut m, None);
    ui.draw(&m, &[], false);
    let wanted = ui.take_wanted_icons();
    assert_eq!(wanted.len(), 1);
    assert!(ui.is_icon(wanted[0].0));
    ui.set_resident_thumbs(wanted.iter().map(|(key, _)| *key));
    let frame = ui.draw(&m, &[], false);
    assert!(frame.iter().any(|q| q.tex == Tex::Thumb(wanted[0].0)));
    assert!(ui.take_wanted_icons().is_empty());
}

#[test]
fn a_letter_reads_on_its_tile_in_both_looks() {
    for tint in TINTS {
        for shown in [tint, light::light(tint)] {
            let contrast = 1.05 / (light::luminance(shown) + 0.05);
            assert!(contrast >= 3., "{shown:08X}: {contrast}");
        }
    }
}
