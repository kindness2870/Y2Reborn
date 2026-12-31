//! Every counter and subsystem the code names is one the log knows. An unknown name is dropped without
//! a word: six counters (Bluetooth dropouts among them) were counted into nothing until 10.5.
use reborn_observability::{METRICS, SUBSYSTEMS};
use std::{collections::BTreeSet, fs, path::Path};

fn sources(folder: &Path, out: &mut Vec<String>) {
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() && name != "target" && name != "tests" && !name.ends_with("_tests") {
            sources(&path, out);
        } else if name.ends_with(".rs") && !name.contains("tests") {
            let text = fs::read_to_string(&path).unwrap();
            // A file's own tests name unknown ones on purpose.
            out.push(
                text.split("#[cfg(test)]\nmod tests")
                    .next()
                    .unwrap()
                    .to_owned(),
            );
        }
    }
}

/// The first string argument after `call`, with the level argument of `emit` skipped.
fn named(text: &str, call: &str, skip: bool) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for (at, _) in text.match_indices(call) {
        let mut rest = text[at + call.len()..].trim_start();
        if skip {
            let Some(comma) = rest.find(',') else {
                continue;
            };
            if !rest[..comma].contains("Level::") {
                continue;
            }
            rest = rest[comma + 1..].trim_start();
        }
        if let Some(name) = rest.strip_prefix('"').and_then(|r| r.split('"').next()) {
            found.insert(name.to_owned());
        }
    }
    found
}

#[test]
fn every_name_the_code_logs_under_is_known() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut texts = Vec::new();
    for folder in ["app", "crates"] {
        sources(&root.join(folder), &mut texts);
    }
    let (mut counters, mut subsystems) = (BTreeSet::new(), BTreeSet::new());
    for text in &texts {
        // `log.add(` and `gauge(`: other types have an `add` of their own, without a counter's name.
        for call in ["log.add(", ".gauge(", "log.metric("] {
            counters.extend(named(text, call, false));
        }
        subsystems.extend(named(text, ".emit(", true));
        subsystems.extend(named(text, "health_set(", false));
    }
    assert!(counters.len() > 30 && subsystems.len() > 20);
    let unknown: Vec<_> = counters
        .iter()
        .filter(|n| !METRICS.contains(&n.as_str()))
        .collect();
    assert!(unknown.is_empty(), "counters nobody keeps: {unknown:?}");
    // Health has parts of its own (`logging`, `avrcp`); an event's subsystem must be known.
    let events: BTreeSet<String> = texts
        .iter()
        .flat_map(|t| {
            let mut names = named(t, ".emit(", true);
            for call in ["rt.fail(", "self.fail(", ".refused("] {
                names.extend(named(t, call, false));
            }
            names
        })
        .collect();
    let unknown: Vec<_> = events
        .iter()
        .filter(|n| !SUBSYSTEMS.contains(&n.as_str()))
        .collect();
    assert!(unknown.is_empty(), "events nobody writes: {unknown:?}");
    // And the other way round: a subsystem that never says anything is a blind spot, and each has
    // its line in the logging standard.
    let silent: Vec<_> = SUBSYSTEMS
        .iter()
        .filter(|n| !events.contains(**n))
        .collect();
    assert!(silent.is_empty(), "subsystems that log nothing: {silent:?}");
    let standard = fs::read_to_string(root.join("docs/architecture/logging.md")).unwrap();
    let missing: Vec<_> = SUBSYSTEMS
        .iter()
        .filter(|n| !standard.contains(&format!("| `{n}` |")))
        .collect();
    assert!(
        missing.is_empty(),
        "no line in docs/architecture/logging.md: {missing:?}"
    );
}
