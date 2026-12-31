use super::*;
use ed25519_compact::{KeyPair, Seed};

const KEY_NAME: &str = "test";

fn pair() -> KeyPair {
    KeyPair::from_seed(Seed::new([7; 32]))
}
fn keys() -> Vec<Key> {
    let public = crate::hex(pair().pk.as_ref());
    vec![(KEY_NAME, Box::leak(public.into_boxed_str()))]
}
fn sign_with(magic: &str, name: &str, body: &str) -> Vec<u8> {
    let signature = pair().sk.sign(format!("{magic}\n{body}"), None);
    let line = format!("{MAGIC} {name} {}\n", crate::hex(signature.as_ref()));
    [line.as_bytes(), body.as_bytes()].concat()
}
fn sign(body: &str) -> Vec<u8> {
    sign_with(MAGIC, KEY_NAME, body)
}
fn entry(id: &str) -> serde_json::Value {
    serde_json::json!({"id": id, "name": id.to_uppercase(), "revision": 2, "package": format!("{id}/2.tar.gz"),
        "sha256": "ab".repeat(32), "size": 10, "unpacked": 20,
        "pictures": [{"path": "neon/a.webp", "sha256": "cd".repeat(32)}, {"path": "../x", "sha256": "00"}]})
}
fn document(skins: Vec<serde_json::Value>) -> String {
    serde_json::json!({"schema": 1, "serial": 5, "skins": skins,
        "withdrawn": [{"id": "bad", "revision": 3, "reason": "A copied logo\u{7}"}]})
    .to_string()
}

#[test]
fn a_signed_catalogue_reads_and_unsound_entries_are_left_out() {
    let mut escape = entry("escape");
    escape["package"] = "../../etc/passwd".into();
    let mut large = entry("large");
    large["size"] = (PACKAGE_MAX + 1).into();
    let mut hash = entry("hash");
    hash["sha256"] = "zz".into();
    let skins = vec![
        entry("zebra"),
        escape,
        large,
        hash,
        entry("Upper"),
        entry("a/b"),
        entry("neon"),
        entry("neon"),
    ];
    let catalog = Catalog::read(&sign(&document(skins)), &keys()).unwrap();
    let ids: Vec<_> = catalog.skins.iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["neon", "zebra"]);
    assert_eq!(catalog.serial, 5);
    assert_eq!(
        catalog.skin("neon").unwrap().pictures.len(),
        1,
        "the escaping picture is gone"
    );
    assert_eq!(catalog.withdrawn("bad", 3).unwrap().reason, "A copied logo");
    assert!(
        catalog.withdrawn("bad", 4).is_none(),
        "a repaired revision is fine"
    );
}

#[test]
fn nothing_but_an_intact_catalogue_of_a_trusted_key_is_read() {
    let body = document(vec![entry("neon")]);
    let good = sign(&body);
    assert!(Catalog::read(&good, &keys()).is_ok());
    for at in [good.len() - 5, 40] {
        let mut changed = good.clone();
        changed[at] ^= 1;
        assert!(Catalog::read(&changed, &keys()).is_err(), "byte {at}");
    }
    assert_eq!(Catalog::read(&good, KEYS), Err("unknown key"));
    assert_eq!(
        Catalog::read(&sign_with("other/1", KEY_NAME, &body), &keys()),
        Err("wrong signature")
    );
    assert_eq!(
        Catalog::read(&sign("{\"schema\":2,\"serial\":1,\"skins\":[]}"), &keys()),
        Err("made for a newer Reborn")
    );
    for junk in [
        &b""[..],
        b"\n",
        b"y2reborn-skins/1 test\n{}",
        b"<html>\n</html>",
    ] {
        assert!(Catalog::read(junk, &keys()).is_err());
    }
}

#[test]
fn the_built_in_keys_are_keys() {
    for (_, key) in KEYS {
        assert!(unhex::<32>(key).is_some());
    }
}

#[test]
fn needs_compares_versions_as_numbers() {
    let needs = |needs: &str, version: &str| {
        Entry {
            needs: needs.into(),
            ..Entry::default()
        }
        .runs_on(version)
    };
    assert!(needs("", "1.0.0-beta.9.3.77"));
    assert!(needs("1.0.0-beta.9.3.9", "1.0.0-beta.9.3.77"));
    assert!(!needs("1.0.0-beta.9.3.78", "1.0.0-beta.9.3.77"));
    assert!(needs("1.0.0-beta.9.3.78", "1.0.0"));
    assert!(!needs("1.0.0", "1.0.0-beta.9.9.9"));
    assert!(!needs("1.1.0", "1.0.0"));
}
