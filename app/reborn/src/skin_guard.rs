//! A skin that ends Reborn while it starts must not lock the player: after two starts that didn't
//! last, Reborn's own look is used until the owner chooses a skin again.
use std::{fs, path::Path, time::Duration};

const FILE: &str = "state/skin-start.json";
const TRIES: u32 = 2;
/// A start that lasted this long was a good one.
pub const LASTED: Duration = Duration::from_secs(20);

#[derive(serde::Serialize, serde::Deserialize, Default)]
struct Starts {
    skin: String,
    starts: u32,
}

/// Count a start with `skin`; `false`: don't use it.
pub fn may_start(root: &Path, skin: &str) -> bool {
    let path = root.join(FILE);
    let before: Starts = fs::read(&path)
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default();
    let starts = if before.skin == skin {
        before.starts
    } else {
        0
    };
    if starts >= TRIES {
        return false;
    }
    let now = Starts {
        skin: skin.into(),
        starts: starts + 1,
    };
    // Without the note the skin is used as ever.
    if let Ok(text) = serde_json::to_vec(&now) {
        let _ = crate::runtime::replace_file(&path, &text);
    }
    true
}

/// The start lasted, Reborn ended as it should, or a skin was chosen by hand.
pub fn fine(root: &Path) {
    let _ = fs::remove_file(root.join(FILE));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_skin_that_ends_two_starts_waits_for_a_new_choice() {
        let root = std::env::temp_dir().join(format!("reborn-guard-{}", std::process::id()));
        fs::create_dir_all(root.join("state")).unwrap();
        assert!(may_start(&root, "neon") && may_start(&root, "neon"));
        assert!(!may_start(&root, "neon") && !may_start(&root, "neon"));
        assert!(may_start(&root, "paper"), "another skin is not to blame");
        assert!(may_start(&root, "neon"));
        fine(&root);
        assert!(may_start(&root, "neon") && may_start(&root, "neon"));
        fs::remove_dir_all(root).unwrap();
    }
}
