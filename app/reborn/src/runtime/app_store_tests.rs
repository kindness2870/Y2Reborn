use super::*;

/// The published store: signed with the real key.
fn published() -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../site/apps/store/catalog.signed");
    fs::read(path).unwrap()
}

#[test]
fn an_older_or_changed_list_is_refused() {
    let root = std::env::temp_dir().join(format!("reborn-app-list-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("state")).unwrap();
    let bytes = published();
    let list = trusted(&bytes, &root, apps::KEYS).unwrap();
    assert!(trusted(&bytes, &root, apps::KEYS).is_ok(), "the same again");
    let newer = json!({"serial": list.serial + 1}).to_string();
    fs::write(root.join(SERIAL), newer).unwrap();
    assert!(trusted(&bytes, &root, apps::KEYS).is_err());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn what_this_player_cannot_name_or_run_is_too_new() {
    let entry = AppEntry {
        id: "a".into(),
        api: client::APP_INTERFACE,
        permissions: vec!["files".into(), "sound".into()],
        ..AppEntry::default()
    };
    let shown = offered(&entry);
    assert_eq!(shown.permissions, [Permission::Files, Permission::Sound]);
    assert!(!shown.too_new);
    let newer = AppEntry {
        api: client::APP_INTERFACE + 1,
        ..entry.clone()
    };
    assert!(offered(&newer).too_new);
    let other = AppEntry {
        permissions: vec!["camera".into()],
        ..entry
    };
    assert!(offered(&other).too_new);
}
