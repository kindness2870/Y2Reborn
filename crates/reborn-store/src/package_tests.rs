use super::*;
use crate::install::tests::{pack, Temp};
use tar::EntryType;

fn unpack_into(name: &str, gzip: &[u8], limit: u64) -> Result<BTreeMap<String, String>, String> {
    let t = Temp::new(name);
    unpack(&SKIN, gzip, limit, &t.0)
}

#[test]
fn a_plain_package_unpacks_with_its_hashes() {
    let t = Temp::new("plain");
    let gzip = pack(&[("skin.json", b"{}"), ("images/a b.png", b"png")]);
    let files = unpack(&SKIN, &gzip, 100, &t.0).unwrap();
    assert_eq!(files["images/a b.png"], crate::sha256(b"png"));
    assert_eq!(fs::read(t.0.join("images/a b.png")).unwrap(), b"png");
}

#[test]
fn files_a_skin_does_not_need_refuse_the_package() {
    for name in [
        "run.sh",
        "lib.so",
        "images/.hidden.png",
        "other.json",
        "a/b/c/d.png",
        "store.json",
        "x.png ",
        "noext",
    ] {
        let gzip = pack(&[("skin.json", b"{}"), (name, b"x")]);
        assert!(unpack_into("kinds", &gzip, 100).is_err(), "{name}");
    }
    assert!(
        unpack_into("none", &pack(&[("a.png", b"x")]), 100).is_err(),
        "no skin.json"
    );
    let twice = pack(&[("skin.json", b"{}"), ("A.png", b"x"), ("a.png", b"y")]);
    assert!(unpack_into("twice", &twice, 100).is_err());
}

/// A package with one raw header, as an attacker would write it (the tar crate's own writer refuses).
fn raw(name: &str, kind: EntryType, link: &str) -> Vec<u8> {
    let mut header = tar::Header::new_ustar();
    header.set_entry_type(kind);
    header.set_size(0);
    header.as_mut_bytes()[..name.len()].copy_from_slice(name.as_bytes());
    header.as_mut_bytes()[157..157 + link.len()].copy_from_slice(link.as_bytes());
    header.set_cksum();
    let mut gzip = flate2::write::GzEncoder::new(vec![], flate2::Compression::fast());
    gzip.write_all(header.as_bytes()).unwrap();
    gzip.write_all(&[0; 1024]).unwrap();
    gzip.finish().unwrap()
}

#[test]
fn paths_outside_links_and_devices_refuse_the_package() {
    for name in [
        "../a.png",
        "/etc/a.png",
        "images/../../a.png",
        "a//b.png",
        "./a.png",
    ] {
        assert!(
            unpack_into("path", &raw(name, EntryType::Regular, ""), 100).is_err(),
            "{name}"
        );
    }
    use EntryType::*;
    for kind in [
        Symlink,
        Link,
        Char,
        Block,
        Fifo,
        Directory,
        GNULongName,
        XHeader,
        XGlobalHeader,
    ] {
        let error = unpack_into("kind", &raw("a.png", kind, "/etc/passwd"), 100).unwrap_err();
        assert!(error.contains("not a plain file"), "{kind:?}: {error}");
    }
}

#[test]
fn a_bomb_stops_at_the_announced_size() {
    let big = vec![0; 3_000_000];
    let gzip = pack(&[("skin.json", b"{}"), ("a.png", &big)]);
    assert!(gzip.len() < 10_000);
    assert!(unpack_into("bomb", &gzip, 1000)
        .unwrap_err()
        .contains("larger than announced"));
    let many: Vec<(String, &[u8])> = (0..200).map(|i| (format!("{i}.png"), &b"x"[..])).collect();
    let many: Vec<(&str, &[u8])> = many.iter().map(|(n, b)| (n.as_str(), *b)).collect();
    assert!(unpack_into("many", &pack(&many), 10_000)
        .unwrap_err()
        .contains("too many"));
    let whole = pack(&[("skin.json", b"{}"), ("a.png", b"abcdef")]);
    assert!(unpack_into("cut", &whole[..whole.len() / 2], 100).is_err());
}
