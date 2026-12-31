use super::*;

/// The published store: signed with the real key.
fn published() -> Vec<u8> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../site/skins/store/catalog.signed");
    fs::read(path).unwrap()
}

fn root(name: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("reborn-store-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(root.join("state")).unwrap();
    fs::create_dir_all(root.join("cache")).unwrap();
    root
}

#[test]
fn an_older_or_changed_list_is_refused() {
    let root = root("serial");
    let bytes = published();
    let list = trusted(&bytes, &root, catalog::KEYS).unwrap();
    assert!(
        trusted(&bytes, &root, catalog::KEYS).is_ok(),
        "the same again"
    );
    let newer = json!({"serial": list.serial + 1}).to_string();
    fs::write(root.join(SERIAL), newer).unwrap();
    assert!(trusted(&bytes, &root, catalog::KEYS).is_err());
    fs::write(root.join(SERIAL), "{}").unwrap();
    let mut changed = bytes;
    let last = changed.len() - 10;
    changed[last] ^= 1;
    assert!(trusted(&changed, &root, catalog::KEYS).is_err());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn the_pages_get_colours_pictures_and_what_a_skin_needs() {
    let list = Catalog::read(&published(), catalog::KEYS).unwrap();
    let mut entry = list.skin("neon").unwrap().clone();
    let shown = offered(&entry);
    assert!(shown
        .swatch
        .is_some_and(|(bg, tint)| bg != tint && bg & 0xFF == 0xFF));
    assert_eq!(shown.pictures[0], "Now Playing");
    assert_eq!(shown.needs, None);
    entry.needs = "99.0".into();
    assert_eq!(offered(&entry).needs.as_deref(), Some("99.0"));
}

#[test]
fn only_the_oldest_pictures_leave_the_cache() {
    let root = root("cache");
    let cache = root.join("cache");
    let put = |name: String, age: u64| {
        let file = fs::File::create(cache.join(name)).unwrap();
        file.set_modified(std::time::SystemTime::now() - Duration::from_secs(age))
            .unwrap();
    };
    for age in 0..PICTURES_KEPT as u64 + 3 {
        put(format!("{PICTURE}{age}.webp"), age);
    }
    put("cover.jpg".into(), 99_999);
    forget_old_pictures(&cache);
    assert_eq!(fs::read_dir(&cache).unwrap().count(), PICTURES_KEPT);
    assert!(cache.join("cover.jpg").exists() && cache.join(format!("{PICTURE}0.webp")).exists());
    fs::remove_dir_all(root).unwrap();
}
