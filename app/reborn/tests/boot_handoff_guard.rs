//! Boot hand-off guard. The early splash keeps the display, showing real
//! startup progress, until Reborn has rendered its first complete UI frame.
//! That frame is presented under the full boot cover and dissolves at once.
//! Reborn must never present a static logo of its own and then keep it up while
//! the rest of startup runs: that is what held the logo for seconds before.
use std::{fs, path::Path};

/// The startup and main loop (`run`, main_loop.rs) first, then the rest of the app's runtime
/// (main.rs and the `Runtime` methods), so a needle is found in the main loop where it has one.
fn main_source() -> String {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = vec![src.join("main_loop.rs")];
    sources(&src.join("main_loop"), &mut files);
    files.push(src.join("main.rs"));
    let mut runtime = vec![];
    sources(&src.join("runtime"), &mut runtime);
    runtime.sort();
    files.extend(runtime);
    files
        .iter()
        .map(|file| fs::read_to_string(file).unwrap())
        .collect::<Vec<_>>()
        .join("\n")
}

/// The `.rs` files below `dir`.
fn sources(dir: &Path, files: &mut Vec<std::path::PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            sources(&path, files);
        } else if path.extension().is_some_and(|e| e == "rs") {
            files.push(path);
        }
    }
}

fn at(source: &str, needle: &str) -> usize {
    source
        .find(needle)
        .unwrap_or_else(|| panic!("the main loop no longer contains {needle:?}"))
}

#[test]
fn every_reported_milestone_is_a_known_boot_phase() {
    let source = main_source();
    let known = reborn_ui::BOOT_PHASES
        .iter()
        .map(|p| p.token)
        .collect::<Vec<_>>();
    let mut reported = vec![];
    for line in source.lines() {
        if let Some(rest) = line
            .trim()
            .strip_prefix("startup_phase(&log, process_started, \"")
        {
            reported.push(rest.split('"').next().unwrap().to_owned());
        }
    }
    for phase in [
        "model_restored",
        "graphics_ready",
        "storage_ready",
        "library_workers_ready",
        "core_services_ready",
        "audio_ready",
        "radio_workers_ready",
        "runtime_ready",
    ] {
        assert!(
            reported.iter().any(|r| r == phase),
            "{phase} is not reported"
        );
    }
    for token in &reported {
        assert!(
            known.contains(&token.as_str()),
            "{token} is reported but missing from reborn_ui::BOOT_PHASES"
        );
    }
    // Reported in the order the table (and so the bar) expects.
    let order = reported
        .iter()
        .map(|t| known.iter().position(|k| k == t).unwrap())
        .collect::<Vec<_>>();
    assert!(order.windows(2).all(|w| w[0] < w[1]), "{reported:?}");
    assert!(source.contains("boot_milestone(\"ready\")"));
}

#[test]
fn first_presented_frame_is_the_real_ui_under_the_boot_cover() {
    let source = main_source();
    for forbidden in ["boot_screen(", "boot_failure_screen(", "boot_mark_frame("] {
        assert!(
            !source.contains(forbidden),
            "Reborn must not present a static boot screen itself ({forbidden})"
        );
    }
    let start = at(&source, "first_frame_presented = false;");
    let frame = at(&source, "let mut draw = rt.ui.draw(");
    let cover = at(&source, "reborn_ui::boot_transition(");
    let render = at(&source, "g.render(&draw)");
    let ready = at(&source, "contract::application_ready()");
    assert!(start < frame && frame < cover && cover < render && render < ready);
    // The workers are all started before the first frame, never after the hand-off.
    assert!(at(&source, "\"runtime_ready\"") < render);
    // Platform readiness is only announced after the first frame was presented.
    assert_eq!(source.matches("contract::application_ready()").count(), 1);
    // With a renderer, a fade step is consumed only after its frame was presented.
    let consume = source.rfind("rt.boot_fade -= 1;").unwrap();
    assert!(render < consume && consume < ready);
    assert!(source[render..consume].contains("} else {"));
}

#[test]
fn the_dissolve_is_short_and_not_a_fixed_hold() {
    let ms = u64::from(reborn_ui::BOOT_FADE_FRAMES) * 34;
    assert!((150..=500).contains(&ms), "{ms} ms");
    let source = main_source();
    // After an app there is no boot screen to dissolve: the first frame is the page itself.
    assert!(source.contains("boot_fade: if booting"));
    assert!(source.contains("reborn_ui::BOOT_FADE_FRAMES"));
    assert!(!source.contains("boot_fade: 6"));
}
