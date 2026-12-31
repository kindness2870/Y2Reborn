use std::{env, fs, path::PathBuf, process::Command};

/// Compiles `tests/gutter.c`, which includes the actual graphics.c, and runs
/// it: no DRM or GL device is touched.
#[test]
fn covers_reach_half_a_texel_into_their_clear_gutter() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let output = env::temp_dir().join(format!("reborn-gutter-{}", std::process::id()));
    fs::create_dir(&output).unwrap();
    let flags = Command::new("pkg-config")
        .args(["--cflags", "--libs", "libdrm", "gbm", "egl", "glesv2"])
        .output()
        .unwrap();
    assert!(flags.status.success());
    let binary = output.join("test");
    let compiled = Command::new("cc")
        .args([
            "-std=c11",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-fsanitize=undefined",
        ])
        .arg(root.join("tests/gutter.c"))
        .args(String::from_utf8(flags.stdout).unwrap().split_whitespace())
        .arg("-lm")
        .arg("-o")
        .arg(&binary)
        .output()
        .unwrap();
    assert!(
        compiled.status.success(),
        "{}",
        String::from_utf8_lossy(&compiled.stderr)
    );
    let run = Command::new(binary).output().unwrap();
    assert!(
        run.status.success(),
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
    fs::remove_dir_all(output).unwrap();
}
