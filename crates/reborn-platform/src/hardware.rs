//! The player's own devices by the names the platform gives them (Y2Reborn #260; Y2Linux
//! docs/developer/PROGRAMS.md): links in one directory, so no chip is named here. A device the
//! player does not have has no link.
use std::fs;
use std::path::{Path, PathBuf};

pub const DIRECTORY: &str = "/run/y2/hardware";
pub const HEADPHONE_SWITCH: &str = "headphone-switch";
pub const HEADPHONE_STATE: &str = "headphone-state";
pub const DAC_HOLD: &str = "dac-hold";
pub const VIBRATION: &str = "vibration";
pub const FM: &str = "fm";

pub fn path(name: &str) -> PathBuf {
    Path::new(DIRECTORY).join(name)
}

/// The files the tuner needs from the owner, there or not.
pub fn fm_firmware(directory: &Path) -> Vec<PathBuf> {
    fs::read_dir(directory)
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter(|e| e.file_name().to_string_lossy().starts_with("fm-firmware"))
        .map(|e| e.path())
        .collect()
}
