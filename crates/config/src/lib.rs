//! Reads `runtime.toml` once at start-up. Out-of-range values are rejected here.
use serde::Deserialize;
mod prefs;
pub use prefs::{card_size, lens_size, Prefs, SIZE_MAX, SIZE_MIN};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Runtime { pub audio: Audio, pub tts_queue: TtsQueue, pub tts_voice: TtsVoice }

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Audio {
    pub asr_tap_mode: TapMode,
    pub duck_db: f32,
    pub mute_db: f32,
    pub duck_attack_ms: u32,
    pub duck_release_ms: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TapMode { SessionDuckInverseGain }

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TtsQueue { pub max_age_ms: u32, pub tempo_max: f32, pub drop_policy: DropPolicy }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DropPolicy { DropAudioKeepSub }

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TtsVoice { pub default: String, pub precision: Precision, pub voices: Vec<Voice> }
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Voice { pub name: String, pub gender: Gender, pub region: Region, pub precision: Option<Precision>, /** syllables a minute */ pub pace: Option<u32>, /** how it sounds, for people */ pub style: Option<String> }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Precision { Int8, Fp32 }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Gender { Male, Female }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Region { North, Central, South }

impl Runtime {
    pub fn parse(s: &str) -> Result<Self, String> {
        let r: Self = toml::from_str(s).map_err(|e| e.to_string())?;
        // M0 verified inverse gain down to -80 dB; a real mute would starve the ASR.
        for (n, v) in [("duck_db", r.audio.duck_db), ("mute_db", r.audio.mute_db)] {
            if !(-80.0..=0.0).contains(&v) { return Err(format!("{n} must be between -80 and 0, got {v}")); }
        }
        if !(1.0..=1.25).contains(&r.tts_queue.tempo_max) { return Err("tempo_max must be between 1.0 and 1.25".into()); }
        if !r.tts_voice.voices.iter().any(|v| v.name == r.tts_voice.default) { return Err("default voice is not in the list".into()); }
        Ok(r)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const FILE: &str = include_str!("../../../runtime.toml");
    #[test]
    fn shipped_file_is_valid() {
        let r = Runtime::parse(FILE).unwrap();
        assert_eq!(r.audio.asr_tap_mode, TapMode::SessionDuckInverseGain);
        assert_eq!(r.tts_queue.max_age_ms, 5000);
    }
    #[test]
    fn default_voice_is_southern_and_both_genders_are_offered() {
        let v = Runtime::parse(FILE).unwrap().tts_voice;
        assert_eq!(v.voices.iter().find(|x| x.name == v.default).unwrap().region, Region::South);
        for g in [Gender::Male, Gender::Female] { assert!(v.voices.iter().any(|x| x.gender == g && x.region == Region::South)); }
    }
    #[test]
    fn real_mute_and_typos_are_rejected() {
        assert!(Runtime::parse(&FILE.replace("mute_db = -60.0", "mute_db = -200.0")).is_err());
        assert!(Runtime::parse(&FILE.replace("max_age_ms", "max_agee_ms")).is_err());
    }
}
