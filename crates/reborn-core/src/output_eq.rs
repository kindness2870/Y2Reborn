//! The equalizer per output (#222): the speaker, the headphone jack and each Bluetooth device
//! keep their own (preset, Custom bands, headphone profile). The four `eq_*` fields of `Settings`
//! hold the equalizer of the output in use (`eq_output`); the others wait in `output_eqs` and come
//! back when their output plays again, so everything that reads or changes the equalizer stays as
//! it was.
use crate::{eq, AudioOutput, EqBand, Settings};
use serde::{Deserialize, Serialize};

/// Outputs remembered besides the one in use, the least recently used dropped first.
pub const MAX_OUTPUT_EQS: usize = 32;
/// Bands a saved five-band equalizer keeps (the band editor takes indices below 8).
const SAVED_BANDS: usize = 8;

/// An output with an equalizer of its own.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum EqOutput {
    /// The built-in speaker: the jack output while nothing is plugged in (#28).
    Speaker,
    /// Headphones in the jack.
    Jack,
    /// One Bluetooth device, told apart by its address; the name is only shown.
    Bluetooth {
        address: String,
        /// The device's name, for the Equalizer's title. Never saved: it is often personal, and
        /// the device list gives it again whenever the device plays (Reborn starts on the jack).
        #[serde(skip)]
        name: String,
    },
}

impl EqOutput {
    /// The output playing: a Bluetooth device, else the speaker while the jack output routes
    /// there, else the jack. `name` gives a Bluetooth address's device name.
    pub fn current(output: &AudioOutput, speaker: bool, name: impl FnOnce(&str) -> String) -> Self {
        match output {
            AudioOutput::Bluetooth(address) => Self::Bluetooth {
                address: address.clone(),
                name: name(address),
            },
            AudioOutput::Wired if speaker => Self::Speaker,
            AudioOutput::Wired => Self::Jack,
        }
    }
    /// The same output: Bluetooth by address in any letter case (`rebornctl output` takes what is
    /// typed), whatever the name.
    pub fn is(&self, other: &Self) -> bool {
        match self {
            Self::Speaker => matches!(other, Self::Speaker),
            Self::Jack => matches!(other, Self::Jack),
            Self::Bluetooth { address, .. } => matches!(
                other,
                Self::Bluetooth { address: theirs, .. } if theirs.eq_ignore_ascii_case(address)
            ),
        }
    }
    /// What the Equalizer's title calls it.
    pub fn label(&self) -> &str {
        match self {
            Self::Speaker => "Speaker",
            Self::Jack => "Headphone Jack",
            Self::Bluetooth { name, .. } if !name.is_empty() => name,
            Self::Bluetooth { .. } => "Bluetooth",
        }
    }
    /// This output, with `known`'s name when it has none of its own (a device list without it for
    /// a moment must not blank a title).
    fn named_like(self, known: Option<&Self>) -> Self {
        match (self, known) {
            (Self::Bluetooth { address, name }, Some(Self::Bluetooth { name: old, .. }))
                if name.is_empty() =>
            {
                Self::Bluetooth {
                    address,
                    name: old.clone(),
                }
            }
            (out, _) => out,
        }
    }
}

/// One output's equalizer while another output plays: the four `eq_*` fields of `Settings`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputEq {
    pub output: EqOutput,
    #[serde(default)]
    pub eq_enabled: bool,
    #[serde(default)]
    pub eq_bands: Vec<EqBand>,
    #[serde(default)]
    pub eq_profile: Option<eq::EqProfile>,
    #[serde(default)]
    pub eq_profile_on: bool,
}

impl Settings {
    /// Give the equalizer to `out`: the one playing is kept for its output and `out` gets its own
    /// back. An output heard for the first time keeps what was playing, so nothing sounds different
    /// until the listener changes it there. True when the output changed.
    pub fn follow_output_eq(&mut self, out: EqOutput) -> bool {
        if self.eq_output.as_ref().is_some_and(|now| now.is(&out)) {
            self.eq_output = Some(out.named_like(self.eq_output.as_ref()));
            return false;
        }
        let own = self
            .output_eqs
            .iter()
            .position(|e| e.output.is(&out))
            .map(|i| self.output_eqs.remove(i));
        let out = out.named_like(own.as_ref().map(|e| &e.output));
        if let Some(previous) = self.eq_output.take() {
            let kept = self.output_eq(previous);
            self.output_eqs.insert(0, kept);
            self.output_eqs.truncate(MAX_OUTPUT_EQS);
        }
        if let Some(own) = own {
            self.eq_enabled = own.eq_enabled;
            self.eq_bands = own.eq_bands;
            self.eq_profile = own.eq_profile;
            self.eq_profile_on = own.eq_profile_on;
        }
        self.eq_output = Some(out);
        true
    }
    /// Every stored equalizer within what the engine plays (a saved session may come from any
    /// build), each output once and the one in use not in the list.
    pub fn sanitize_eq(&mut self) {
        self.eq_bands.truncate(SAVED_BANDS);
        self.sanitize_eq_profile();
        let mut seen: Vec<EqOutput> = self.eq_output.iter().cloned().collect();
        self.output_eqs.retain_mut(|e| {
            if seen.iter().any(|s| s.is(&e.output)) {
                return false;
            }
            seen.push(e.output.clone());
            e.eq_bands.truncate(SAVED_BANDS);
            eq::sanitize_stored(&mut e.eq_profile, &mut e.eq_profile_on);
            true
        });
        self.output_eqs.truncate(MAX_OUTPUT_EQS);
    }
    /// The equalizer playing now, kept for `output`.
    fn output_eq(&self, output: EqOutput) -> OutputEq {
        OutputEq {
            output,
            eq_enabled: self.eq_enabled,
            eq_bands: self.eq_bands.clone(),
            eq_profile: self.eq_profile.clone(),
            eq_profile_on: self.eq_profile_on,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{flat_eq_bands, AppModel};

    const HD650: &str = "Filter 1: ON LSC Fc 105 Hz Gain 6.4 dB Q 0.70\n";

    fn bluetooth(address: &str, name: &str) -> EqOutput {
        EqOutput::Bluetooth {
            address: address.into(),
            name: name.into(),
        }
    }

    fn preset(s: &mut Settings, gains: [f32; 5]) {
        s.eq_bands = flat_eq_bands();
        for (band, gain) in s.eq_bands.iter_mut().zip(gains) {
            band.gain_db = gain;
        }
        s.eq_enabled = gains.iter().any(|g| *g != 0.);
        s.eq_profile_on = false;
    }

    fn gains(s: &Settings) -> Vec<f32> {
        s.eq_bands.iter().map(|b| b.gain_db).collect()
    }

    #[test]
    fn each_output_keeps_its_own_equalizer() {
        let mut s = Settings::default();
        assert!(s.follow_output_eq(EqOutput::Speaker));
        preset(&mut s, [0., 0., 0., 4., 6.]);
        assert!(s.follow_output_eq(EqOutput::Jack));
        preset(&mut s, [3., 1., -2., 0., 5.]);
        assert!(s.follow_output_eq(bluetooth("AA:BB:CC:DD:EE:01", "WH-1000XM4")));
        s.eq_profile = Some(eq::parse("HD 650", HD650).unwrap());
        s.eq_profile_on = true;
        let profile = s.active_eq();

        assert!(s.follow_output_eq(EqOutput::Speaker));
        assert_eq!(gains(&s), [0., 0., 0., 4., 6.]);
        assert!(s.eq_enabled && !s.eq_profile_on);
        assert!(s.follow_output_eq(EqOutput::Jack));
        assert_eq!(gains(&s), [3., 1., -2., 0., 5.]);
        assert!(!s.eq_profile_on);
        assert!(s.follow_output_eq(bluetooth("AA:BB:CC:DD:EE:01", "WH-1000XM4")));
        assert_eq!(s.active_eq(), profile);
        assert_eq!(s.output_eqs.len(), 2);
        // The same output again changes nothing.
        assert!(!s.follow_output_eq(bluetooth("AA:BB:CC:DD:EE:01", "WH-1000XM4")));
        assert_eq!(s.active_eq(), profile);
    }

    #[test]
    fn an_output_heard_first_starts_with_the_equalizer_playing() {
        let mut s = Settings::default();
        s.follow_output_eq(EqOutput::Jack);
        preset(&mut s, [6., 4., 0., 0., 0.]);
        let playing = s.active_eq();
        assert!(s.follow_output_eq(bluetooth("AA:BB:CC:DD:EE:02", "Car")));
        assert_eq!(s.active_eq(), playing);
        // From now on it is its own: a change there leaves the jack as it was.
        preset(&mut s, [0., 0., 0., 0., 0.]);
        s.follow_output_eq(EqOutput::Jack);
        assert_eq!(s.active_eq(), playing);
        s.follow_output_eq(bluetooth("AA:BB:CC:DD:EE:02", "Car"));
        assert_eq!(s.active_eq(), None);
    }

    #[test]
    fn an_older_session_keeps_its_equalizer_on_the_first_output() {
        let mut saved = serde_json::to_value(Settings::default()).unwrap();
        let object = saved.as_object_mut().unwrap();
        object.remove("eq_output");
        object.remove("output_eqs");
        object.insert("eq_enabled".into(), true.into());
        object.insert(
            "eq_bands".into(),
            serde_json::to_value(flat_eq_bands()).unwrap(),
        );
        let mut s: Settings = serde_json::from_value(saved).unwrap();
        s.eq_bands[0].gain_db = 6.;
        assert!(s.eq_output.is_none() && s.output_eqs.is_empty());
        let before = s.active_eq();
        assert!(s.follow_output_eq(EqOutput::Speaker));
        assert_eq!(s.active_eq(), before);
        assert!(matches!(s.eq_output, Some(EqOutput::Speaker)));
        assert!(s.output_eqs.is_empty());
    }

    #[test]
    fn bluetooth_is_matched_by_address_in_any_case_and_keeps_the_latest_name() {
        assert!(bluetooth("aa:bb:cc:dd:ee:03", "").is(&bluetooth("AA:BB:CC:DD:EE:03", "Buds")));
        let buds = bluetooth("AA:BB:CC:DD:EE:03", "Buds");
        assert!(!buds.is(&bluetooth("AA:BB:CC:DD:EE:04", "Buds")));
        assert!(!EqOutput::Speaker.is(&EqOutput::Jack));

        let mut s = Settings::default();
        s.follow_output_eq(bluetooth("AA:BB:CC:DD:EE:03", "Buds"));
        // Renamed: the title follows; no name for a moment: the last one stays.
        assert!(!s.follow_output_eq(bluetooth("aa:bb:cc:dd:ee:03", "Buds Pro")));
        assert_eq!(s.eq_output.as_ref().map(EqOutput::label), Some("Buds Pro"));
        assert!(!s.follow_output_eq(bluetooth("AA:BB:CC:DD:EE:03", "")));
        assert_eq!(s.eq_output.as_ref().map(EqOutput::label), Some("Buds Pro"));
        // Back from another output without its name: still the remembered one.
        s.follow_output_eq(EqOutput::Jack);
        s.follow_output_eq(bluetooth("AA:BB:CC:DD:EE:03", ""));
        assert_eq!(s.eq_output.as_ref().map(EqOutput::label), Some("Buds Pro"));
        assert_eq!(bluetooth("AA:BB:CC:DD:EE:03", "").label(), "Bluetooth");
        assert_eq!(EqOutput::Jack.label(), "Headphone Jack");
    }

    #[test]
    fn the_least_recently_used_output_goes_past_the_bound() {
        let mut s = Settings::default();
        let device =
            |i: usize| bluetooth(&format!("AA:BB:CC:DD:{:02X}:{:02X}", i / 256, i % 256), "");
        for i in 0..MAX_OUTPUT_EQS + 2 {
            s.follow_output_eq(device(i));
            preset(&mut s, [i as f32 % 12., 0., 0., 0., 0.]);
        }
        assert_eq!(s.output_eqs.len(), MAX_OUTPUT_EQS);
        // Device 0 was dropped (it starts with what plays), device 1 is still its own.
        assert!(!s.output_eqs.iter().any(|e| e.output.is(&device(0))));
        s.follow_output_eq(device(1));
        assert_eq!(gains(&s), [1., 0., 0., 0., 0.]);
    }

    #[test]
    fn the_output_is_the_speaker_only_while_the_jack_output_routes_there() {
        let no_name = |_: &str| String::new();
        assert!(matches!(
            EqOutput::current(&AudioOutput::Wired, true, no_name),
            EqOutput::Speaker
        ));
        assert!(matches!(
            EqOutput::current(&AudioOutput::Wired, false, no_name),
            EqOutput::Jack
        ));
        let out = EqOutput::current(&AudioOutput::Bluetooth("AA".into()), true, |a| {
            format!("name of {a}")
        });
        assert!(matches!(out, EqOutput::Bluetooth { ref name, .. } if name == "name of AA"));
    }

    #[test]
    fn sanitizing_cleans_every_remembered_equalizer() {
        let mut long = flat_eq_bands();
        long.extend(flat_eq_bands());
        let mut profile = eq::parse("HD 650", HD650).unwrap();
        profile.preamp_db = 3.;
        let entry = |output, profile: Option<eq::EqProfile>| OutputEq {
            output,
            eq_enabled: true,
            eq_bands: long.clone(),
            eq_profile_on: profile.is_some(),
            eq_profile: profile,
        };
        let output_eqs = vec![
            entry(EqOutput::Speaker, Some(profile.clone())),
            entry(EqOutput::Jack, None),
            entry(bluetooth("AA:BB:CC:DD:EE:05", ""), None),
            entry(bluetooth("aa:bb:cc:dd:ee:05", ""), None),
            entry(
                bluetooth("AA:BB:CC:DD:EE:06", ""),
                Some(eq::EqProfile {
                    bands: Vec::new(),
                    ..profile
                }),
            ),
        ];
        let mut s = Settings {
            eq_output: Some(EqOutput::Jack),
            output_eqs,
            ..Settings::default()
        };
        s.sanitize_eq();
        let kept: Vec<&str> = s.output_eqs.iter().map(|e| e.output.label()).collect();
        assert_eq!(kept, ["Speaker", "Bluetooth", "Bluetooth"]);
        assert!(s.output_eqs.iter().all(|e| e.eq_bands.len() == SAVED_BANDS));
        let speaker = &s.output_eqs[0];
        assert!(speaker.eq_profile_on);
        assert!(speaker
            .eq_profile
            .as_ref()
            .is_some_and(|p| p.preamp_db <= -6.));
        // An empty profile is dropped and off.
        assert!(s.output_eqs[2].eq_profile.is_none() && !s.output_eqs[2].eq_profile_on);
    }

    #[test]
    fn a_saved_session_keeps_every_output_equalizer_but_no_device_name() {
        let mut m = AppModel::default();
        m.settings.follow_output_eq(EqOutput::Speaker);
        preset(&mut m.settings, [0., 0., 0., 4., 6.]);
        m.settings
            .follow_output_eq(bluetooth("AA:BB:CC:DD:EE:07", "WH-1000XM4"));
        preset(&mut m.settings, [-2., 0., 4., 3., 0.]);
        let path =
            std::env::temp_dir().join(format!("reborn-output-eq-{}.json", std::process::id()));
        m.checkpoint(&path).unwrap();
        let saved = std::fs::read_to_string(&path).unwrap();
        let mut restored = AppModel::restore(&path).unwrap();
        std::fs::remove_file(path).unwrap();
        // The device's name stays off the disk; the address finds its equalizer.
        assert!(!saved.contains("WH-1000XM4") && saved.contains("AA:BB:CC:DD:EE:07"));
        let s = &mut restored.settings;
        assert!(s
            .eq_output
            .as_ref()
            .is_some_and(|o| o.is(&bluetooth("AA:BB:CC:DD:EE:07", ""))));
        assert_eq!(gains(s), [-2., 0., 4., 3., 0.]);
        s.follow_output_eq(EqOutput::Speaker);
        assert_eq!(gains(s), [0., 0., 0., 4., 6.]);
    }
}
