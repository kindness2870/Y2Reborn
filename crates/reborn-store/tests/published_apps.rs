//! The published apps as a player takes them: signed with the store's own key, whole, and each the
//! one its entry says.
use reborn_store::apps::{self, AppCatalog};
use std::{fs, path::Path};

#[test]
fn every_published_app_reads_and_unpacks() {
    let store = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../site/apps/store");
    let list =
        AppCatalog::read(&fs::read(store.join("catalog.signed")).unwrap(), apps::KEYS).unwrap();
    // The store may be empty: it opened so.
    let book = fs::read(store.join("published.json")).unwrap();
    let book: serde_json::Value = serde_json::from_slice(&book).unwrap();
    assert_eq!(list.apps.len(), book["apps"].as_object().unwrap().len());
    let work = std::env::temp_dir().join(format!("reborn-published-apps-{}", std::process::id()));
    let _ = fs::remove_dir_all(&work);
    fs::create_dir_all(&work).unwrap();
    for app in &list.apps {
        let gzip = fs::read(store.join(&app.package)).unwrap();
        apps::unpack(app, &gzip, &work.join(&app.id)).unwrap();
        assert!(work.join(&app.id).join("manifest.json").is_file());
    }
    fs::remove_dir_all(work).unwrap();
}
