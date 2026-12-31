//! What the shipped skins and Reborn's own two looks look like (`tools/skins/pictures.py`):
//! `<id>.webp` is the whole screen, `<id>-small.webp` the same squeezed into a thumbnail's square.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Where they lie on the player.
pub const INSTALLED: &str = "/usr/share/reborn/skin-pictures";
const SMALL: &str = "-small.webp";

/// The small pictures in `folder`, by the skin's id; Reborn's own look has none.
pub fn small(folder: &Path) -> BTreeMap<String, PathBuf> {
    let files = std::fs::read_dir(folder).into_iter().flatten().flatten();
    let small = files.filter_map(|file| {
        let name = file.file_name();
        let id = name.to_str()?.strip_suffix(SMALL)?;
        let id = if id == "reborn" { "" } else { id };
        Some((id.to_owned(), file.path()))
    });
    small.collect()
}

/// The whole screen beside a small picture.
pub fn large(small: &Path) -> Option<PathBuf> {
    let id = small.file_name()?.to_str()?.strip_suffix(SMALL)?;
    Some(small.with_file_name(format!("{id}.webp")))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every shipped skin and both of Reborn's looks have both sizes in the repository.
    #[test]
    fn every_look_that_comes_with_reborn_has_its_pictures() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let pictures = small(&root.join("skin-pictures"));
        let skins = std::fs::read_dir(root.join("skins")).unwrap().flatten();
        let mut looks: Vec<String> = skins
            .filter(|entry| entry.path().is_dir())
            .map(|entry| entry.file_name().into_string().unwrap())
            .collect();
        looks.extend([String::new(), "reborn-light".to_owned()]);
        for look in looks {
            let file = pictures.get(&look);
            let file = file.unwrap_or_else(|| panic!("no picture of {look:?}"));
            assert!(large(file).unwrap().is_file(), "{look:?}");
        }
    }
}
