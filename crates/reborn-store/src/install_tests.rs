use super::*;
use std::{io::Write, path::PathBuf};

pub(crate) struct Temp(pub PathBuf);
impl Temp {
    pub fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("reborn-store-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(crate) fn pack(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut tar = tar::Builder::new(vec![]);
    for (name, bytes) in files {
        let mut header = tar::Header::new_ustar();
        header.set_size(bytes.len() as u64);
        header.set_mode(0o644);
        tar.append_data(&mut header, name, *bytes).unwrap();
    }
    let mut gzip = flate2::write::GzEncoder::new(vec![], flate2::Compression::default());
    gzip.write_all(&tar.into_inner().unwrap()).unwrap();
    gzip.finish().unwrap()
}

fn entry(revision: u32, gzip: &[u8]) -> Entry {
    Entry {
        id: "neon".into(),
        name: "Neon".into(),
        revision,
        sha256: sha256(gzip),
        size: gzip.len() as u64,
        unpacked: 1000,
        ..Entry::default()
    }
}
fn fine(_: &Path) -> Result<(), String> {
    Ok(())
}
fn listed(dir: &Path) -> Vec<String> {
    let mut names: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    names
}

#[test]
fn install_update_edit_and_remove() {
    let t = Temp::new("life");
    let skins = t.0.join("Skins");
    let one = pack(&[("skin.json", b"{\"a\":1}"), ("images/a.png", b"a")]);
    install(&skins, &entry(1, &one), &one, &fine).unwrap();
    let dir = skins.join("neon");
    assert_eq!(receipt(&dir).unwrap().revision, 1);
    assert!(!edited(&dir));
    fs::write(dir.join("Thumbs.db"), "x").unwrap();
    assert!(!edited(&dir), "a computer's own file is no change");
    fs::write(dir.join("skin.json"), "{\"a\":2}").unwrap();
    assert!(edited(&dir));
    let two = pack(&[("skin.json", b"{\"a\":3}")]);
    install(&skins, &entry(2, &two), &two, &fine).unwrap();
    assert_eq!(
        listed(&dir),
        ["skin.json", "store.json"],
        "nothing of the old one stays"
    );
    assert_eq!(listed(&skins), ["neon"]);
    remove(&skins, "neon").unwrap();
    assert!(listed(&skins).is_empty());
    for bad in ["", "..", ".store-x", "a/b"] {
        assert!(remove(&skins, bad).is_err());
    }
}

#[test]
fn a_damaged_or_refused_package_leaves_the_installed_skin_alone() {
    let t = Temp::new("refused");
    let one = pack(&[("skin.json", b"one")]);
    install(&t.0, &entry(1, &one), &one, &fine).unwrap();
    let two = pack(&[("skin.json", b"two")]);
    let offered = entry(2, &two);
    let mut damaged = two.clone();
    *damaged.last_mut().unwrap() ^= 1;
    assert!(install(&t.0, &offered, &damaged, &fine)
        .unwrap_err()
        .contains("damaged"));
    let refuse = |_: &Path| Err("text cannot be read".to_owned());
    assert_eq!(
        install(&t.0, &offered, &two, &refuse),
        Err("text cannot be read".into())
    );
    let evil = pack(&[("skin.json", b"two"), ("x.sh", b"")]);
    assert!(install(&t.0, &entry(2, &evil), &evil, &fine).is_err());
    assert_eq!(fs::read(t.0.join("neon/skin.json")).unwrap(), b"one");
    assert_eq!(listed(&t.0), ["neon"]);
}

#[test]
fn a_power_cut_leaves_the_old_skin_or_the_new_one() {
    let t = Temp::new("cut");
    // Between the two renames: the old one is aside, the new one not in place.
    fs::create_dir_all(t.0.join(".store-old-neon")).unwrap();
    fs::write(t.0.join(".store-old-neon/skin.json"), "old").unwrap();
    fs::create_dir_all(t.0.join(".store-new-neon")).unwrap();
    // After both, before the clean-up; and a removal cut short.
    fs::create_dir_all(t.0.join("paper")).unwrap();
    fs::create_dir_all(t.0.join(".store-old-paper")).unwrap();
    fs::create_dir_all(t.0.join(".store-gone-zune")).unwrap();
    recover(&t.0);
    assert_eq!(listed(&t.0), ["neon", "paper"]);
    assert_eq!(fs::read(t.0.join("neon/skin.json")).unwrap(), b"old");
}

#[test]
fn a_shipped_skin_is_kept_once_with_its_revision() {
    let t = Temp::new("keep");
    let (shipped, skins) = (t.0.join("neon"), t.0.join("Skins"));
    fs::create_dir_all(&shipped).unwrap();
    fs::write(shipped.join("skin.json"), "{}").unwrap();
    fs::write(shipped.join(LISTING), "{\"revision\": 4}").unwrap();
    assert_eq!(keep_shipped(&shipped, &skins, "neon"), Ok(true));
    let dir = skins.join("neon");
    assert_eq!(receipt(&dir).unwrap().revision, 4);
    assert!(!edited(&dir));
    assert_eq!(listed(&dir), ["skin.json", "store.json"]);
    assert_eq!(keep_shipped(&shipped, &skins, "neon"), Ok(false));
}

#[test]
fn a_receipt_counts_only_for_its_own_folder() {
    let t = Temp::new("receipt");
    let one = pack(&[("skin.json", b"one")]);
    install(&t.0, &entry(1, &one), &one, &fine).unwrap();
    fs::rename(t.0.join("neon"), t.0.join("MyNeon")).unwrap();
    assert!(
        receipt(&t.0.join("MyNeon")).is_none(),
        "a copy under another name is the owner's"
    );
}
