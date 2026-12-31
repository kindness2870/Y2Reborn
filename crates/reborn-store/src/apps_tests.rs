use super::*;
use crate::catalog::KEYS as SKIN_KEYS;
use ed25519_compact::{KeyPair, Seed};
use std::path::PathBuf;

fn sign(magic: &str, body: &str) -> (Vec<u8>, Vec<Key>) {
    let pair = KeyPair::from_seed(Seed::new([9; 32]));
    let signature = pair.sk.sign(format!("{magic}\n{body}"), None);
    let line = format!("{magic} test {}\n", crate::hex(signature.as_ref()));
    let public: &'static str = Box::leak(crate::hex(pair.pk.as_ref()).into_boxed_str());
    (
        [line.as_bytes(), body.as_bytes()].concat(),
        vec![("test", public)],
    )
}

fn entry(id: &str) -> serde_json::Value {
    serde_json::json!({"id": id, "name": id.to_uppercase(), "revision": 2, "api": 2,
        "permissions": ["sound", "files"], "package": format!("{id}/2.tar.gz"),
        "sha256": "ab".repeat(32), "size": 10, "unpacked": 20})
}

/// A package of `files` and the entry that fits it.
fn packed(files: &[(&str, &str)]) -> (AppEntry, Vec<u8>) {
    let mut archive = tar::Builder::new(flate2::write::GzEncoder::new(
        Vec::new(),
        Default::default(),
    ));
    for (name, text) in files {
        let mut header = tar::Header::new_ustar();
        header.set_size(text.len() as u64);
        header.set_mode(0o644);
        header.as_ustar_mut().unwrap().name[..name.len()].copy_from_slice(name.as_bytes());
        header.set_cksum();
        archive.append(&header, text.as_bytes()).unwrap();
    }
    let gzip = archive.into_inner().unwrap().finish().unwrap();
    let mut entry: AppEntry = serde_json::from_value(entry("tool")).unwrap();
    entry.permissions.sort();
    entry.size = gzip.len() as u64;
    entry.sha256 = sha256(&gzip);
    entry.unpacked = files.iter().map(|(_, text)| text.len() as u64).sum();
    (entry, gzip)
}

fn place(name: &str) -> PathBuf {
    let place = std::env::temp_dir().join(format!("reborn-app-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&place);
    place
}

const MANIFEST_TEXT: &str =
    r#"{"id":"tool","api":2,"role":"app","exec":"tool","permissions":["sound","files"]}"#;

#[test]
fn a_catalogue_of_apps_is_signed_for_apps_and_offers_no_full_access() {
    let mut root = entry("root");
    root["permissions"] = serde_json::json!(["full_access"]);
    let mut path = entry("path");
    path["package"] = "../x".into();
    let body = serde_json::json!({"schema": 1, "serial": 4, "apps": [entry("tool"), root, path, {"id": "x"}],
        "withdrawn": [{"id": "bad", "revision": 3, "reason": "It\nsent files away"}]})
    .to_string();
    let (bytes, keys) = sign(MAGIC, &body);
    let list = AppCatalog::read(&bytes, &keys).unwrap();
    let ids: Vec<_> = list.apps.iter().map(|a| &*a.id).collect();
    assert_eq!((list.serial, ids), (4, vec!["tool"]));
    assert_eq!(list.withdrawn[0].reason, "It sent files away");
    // A list of skins is none of apps, whoever signed it.
    let (skins, keys) = sign("y2reborn-skins/1", &body);
    assert!(AppCatalog::read(&skins, &keys).is_err());
    assert_eq!(AppCatalog::read(&bytes, KEYS), Err("unknown key"));
    for (name, key) in KEYS {
        assert!(unhex::<32>(key).is_some(), "{name}");
        assert!(SKIN_KEYS.iter().all(|(_, skin)| skin != key));
    }
}

#[test]
fn a_package_is_unpacked_with_its_receipt() {
    let (entry, gzip) = packed(&[
        (MANIFEST, MANIFEST_TEXT),
        ("tool", "\u{7f}ELF"),
        ("assets/a.txt", "a"),
    ]);
    let into = place("good");
    unpack(&entry, &gzip, &into).unwrap();
    let receipt = fs::read_to_string(into.join(RECEIPT)).unwrap();
    assert_eq!(receipt, r#"{"id":"tool","revision":2}"#);
    assert_eq!(fs::read(into.join("assets/a.txt")).unwrap(), b"a");
    fs::remove_dir_all(into).unwrap();
}

#[test]
fn an_app_that_is_not_the_one_offered_leaves_nothing() {
    let more = MANIFEST_TEXT.replace("\"files\"", "\"files\",\"network\"");
    let home = MANIFEST_TEXT.replace("\"app\"", "\"home\"");
    let other = MANIFEST_TEXT.replace("\"tool\",\"api\"", "\"else\",\"api\"");
    for (why, files) in [
        ("permissions", vec![(MANIFEST, &*more)]),
        ("home", vec![(MANIFEST, &*home)]),
        ("id", vec![(MANIFEST, &*other)]),
        ("no manifest", vec![("tool", "x")]),
        (
            "own receipt",
            vec![(MANIFEST, MANIFEST_TEXT), (RECEIPT, "{}")],
        ),
        ("escape", vec![(MANIFEST, MANIFEST_TEXT), ("../x", "x")]),
        ("hidden", vec![(MANIFEST, MANIFEST_TEXT), (".x", "x")]),
        (
            "twice",
            vec![(MANIFEST, MANIFEST_TEXT), ("Tool", "x"), ("tool", "x")],
        ),
    ] {
        let (entry, gzip) = packed(&files);
        let into = place("bad");
        assert!(unpack(&entry, &gzip, &into).is_err(), "{why}");
        assert!(!into.exists(), "{why}");
    }
    let (entry, mut gzip) = packed(&[(MANIFEST, MANIFEST_TEXT)]);
    gzip[20] ^= 1;
    assert!(unpack(&entry, &gzip, &place("changed")).is_err());
}
