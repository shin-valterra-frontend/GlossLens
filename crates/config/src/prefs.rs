//! What the user chose. Saved to `data/user_prefs.toml` on every change; a damaged file just means defaults.
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    /// Language of the buttons and messages. What is translated and read out stays Vietnamese.
    pub lang: String,
    pub look: String, pub font: String, pub voice: String,
    /// Every speaker gets a voice of their own gender; the chosen voice goes to the first one it fits.
    pub match_voices: bool,
    /// Language for replies in microphone mode: "auto" answers in the last foreign language heard.
    pub reply: String,
    /// Two foreign languages heard together: each is translated into the other, Vietnamese stands by.
    pub pair: bool,
    /// "Giọng của tôi": the owner's own voice for English speech, from a local sample. Off by default.
    pub clone: bool,
    /// Subtitle glass palette: 0 dark green, 1 light blue, 2 warm amber.
    pub style: u8,
    /// Subtitle background, -100 solid dark, 0 clear, 100 solid light. High contrast in Windows is always solid dark.
    pub tone: i8,
    /// Light card with dark text. Kept because close to 0 it depends on which side the slider came from.
    pub light: bool,
    /// How much of the other apps' sound stays while the voice speaks, 0 to 100. Nothing means the automatic level.
    pub keep: Option<u8>,
    /// Loudness of the Vietnamese voice, 0 to 100.
    pub loud: u8,
    /// Width and height of the subtitle card in logical pixels. The type size follows from them.
    pub size: (f32, f32),
    /// The same for the reading glass, and its place on the desktop.
    pub lens: (f32, f32), pub lens_at: Option<(i32, i32)>,
    /// Reading: 0 translation over the original, 1 both, 2 the original alone.
    pub view: u8, /** leave out a site's navigation */ pub skip_menus: bool,
    /// Reading: how what matters stands out (see `emph::STYLES` in the app), whether numbers, names and main ideas do, and whether the buttons for it are open.
    pub emphasis: u8, pub stress: [bool; 3], pub strip: bool,
    /// The same three for the subtitles.
    pub sub_emphasis: u8, pub sub_stress: [bool; 3], pub sub_strip: bool,
    /// Top-left corner of the subtitle card on the desktop, in physical pixels.
    pub card: Option<(i32, i32)>,
}
impl Default for Prefs { fn default() -> Self {
    Self { lang: "vi".into(), look: "blue".into(), font: "bevietnam".into(), voice: String::new(), match_voices: true, reply: "auto".into(), pair: true, clone: false, style: 0, tone: 0, light: false, keep: None, loud: 100, size: (900.0, 102.0), lens: (760.0, 520.0), lens_at: None, view: 0, skip_menus: true, emphasis: 0, stress: [true, true, false], strip: true, sub_emphasis: 0, sub_stress: [true; 3], sub_strip: false, card: None } } }

pub const SIZE_MIN: (f32, f32) = (280.0, 56.0);
pub const SIZE_MAX: (f32, f32) = (1380.0, 300.0);
/// Any size the user drags to, kept inside what still looks right.
pub fn card_size(w: f32, h: f32) -> (f32, f32) {
    if !w.is_finite() || !h.is_finite() { return (900.0, 102.0); }
    (w.clamp(SIZE_MIN.0, SIZE_MAX.0), h.clamp(SIZE_MIN.1, SIZE_MAX.1))
}

/// The reading glass is taller; below its smallest size no paragraph fits.
pub fn lens_size(w: f32, h: f32) -> (f32, f32) { if !w.is_finite() || !h.is_finite() { return (760.0, 520.0); } (w.max(480.0), h.max(160.0)) }

impl Prefs {
    /// How what matters stands out, which of numbers, names and ideas do, and whether the buttons for it are open: on a page or in the subtitles.
    pub fn marks(&self, reading: bool) -> (u8, [bool; 3], bool) { if reading { (self.emphasis, self.stress, self.strip) } else { (self.sub_emphasis, self.sub_stress, self.sub_strip) } }
    pub fn marks_mut(&mut self, reading: bool) -> (&mut u8, &mut [bool; 3], &mut bool) { if reading { (&mut self.emphasis, &mut self.stress, &mut self.strip) } else { (&mut self.sub_emphasis, &mut self.sub_stress, &mut self.sub_strip) } }
    pub fn load(p: &Path) -> Self {
        let mut s: Self = std::fs::read_to_string(p).ok().and_then(|t| toml::from_str(&t).ok()).unwrap_or_default();
        // Older files had one scale for both and an on/off switch for the glass.
        #[derive(Deserialize)] struct Old { glass: Option<bool>, scale: Option<f32>, size: Option<(f32, f32)> }
        let old = std::fs::read_to_string(p).ok().and_then(|t| toml::from_str::<Old>(&t).ok());
        if let Some(Old { scale: Some(k), size: None, .. }) = old { s.size = (900.0 * k, 102.0 * k); }
        s.size = card_size(s.size.0, s.size.1); s.lens = lens_size(s.lens.0, s.lens.1); s.view = s.view.min(2); if s.emphasis > 8 { s.emphasis = 0; } if s.sub_emphasis > 6 { s.sub_emphasis = 0; }
        s.tone = s.tone.clamp(-100, 100); s.keep = s.keep.map(|k| k.min(100)); s.loud = s.loud.min(100);
        if s.tone == 0 && old.is_some_and(|o| o.glass == Some(false)) { s.tone = -100; }
        s
    }
    pub fn save(&self, p: &Path) {
        let tmp = p.with_extension("tmp");
        if let Ok(t) = toml::to_string(self) { if std::fs::write(&tmp, t).is_ok() { let _ = std::fs::rename(&tmp, p); } }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip_and_damage() {
        let p = std::env::temp_dir().join(format!("kd-prefs-{}.toml", std::process::id()));
        let a = Prefs { look: "jade".into(), size: (640.0, 180.0), keep: Some(40), loud: 70, card: Some((-1200, 40)), ..Default::default() };
        a.save(&p); assert_eq!(Prefs::load(&p), a);
        for (t, want) in [("scale = 0.9", (810.0, 91.8)), ("size = [5000.0, 5.0]", (SIZE_MAX.0, SIZE_MIN.1)), ("size = [nan, 90.0]", (900.0, 102.0))] { std::fs::write(&p, t).unwrap(); let z = Prefs::load(&p).size; assert!((z.0 - want.0).abs() < 0.01 && (z.1 - want.1).abs() < 0.01, "{z:?}"); }
        std::fs::write(&p, "\u{0}{{{").unwrap(); assert_eq!(Prefs::load(&p), Prefs::default());
        for (text, want) in [("glass = false", -100), ("glass = true", 0), ("tone = 35", 35), ("tone = 120", 100), ("tone = 9000", 0), ("", 0)] { std::fs::write(&p, text).unwrap(); assert_eq!(Prefs::load(&p).tone, want, "{text}"); }
        for (tone, light) in [(-100, false), (7, true), (-7, true), (100, true)] { let a = Prefs { tone, light, ..Default::default() }; a.save(&p); assert_eq!(Prefs::load(&p), a); }
        let _ = std::fs::remove_file(&p);
    }
}
