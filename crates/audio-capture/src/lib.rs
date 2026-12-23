//! Sound of the computer and of microphones, and ducking of other apps.
//!
//! Windows, M0 finding: the process loopback tap sits AFTER session volume and mute, BEFORE the endpoint
//! master volume. So the source is ducked through its session volume and the ASR signal is
//! multiplied by the inverse gain, which is lossless on float32.
//!
//! macOS: ScreenCaptureKit gives the mix of all other apps, which nothing the app does to the volume changes.
#[cfg(windows)] mod duck;
#[cfg(windows)] mod win;
#[cfg(windows)] pub use {duck::Ducker, win::*};
#[cfg(target_os = "macos")] mod mac;
#[cfg(target_os = "macos")] pub use mac::*;

pub const SR: u32 = 48000;

pub enum Src { Proc(u32, bool), Endpoint(String),
    /// A microphone: the first USB one (USB-C included), else the Windows default. `Some(name)` forces one.
    Mic(Option<String>) }

/// 48 kHz stereo to 16 kHz mono with a 48-tap low-pass, so that nothing above 8 kHz folds back.
pub struct Decimator { h: Vec<f32>, buf: Vec<f32> }
impl Default for Decimator { fn default() -> Self {
    let n = 48; let fc = 7200.0 / 48000.0;
    let mut h: Vec<f32> = (0..n).map(|i| { let x = i as f32 - (n - 1) as f32 / 2.0; let t = std::f32::consts::TAU * i as f32 / (n - 1) as f32;
        2.0 * fc * { let a = std::f32::consts::TAU * fc * x; a.sin() / a } * (0.54 - 0.46 * t.cos()) }).collect();
    let s: f32 = h.iter().sum(); h.iter_mut().for_each(|v| *v /= s);
    Self { h, buf: vec![] }
}}
impl Decimator {
    pub fn push(&mut self, stereo: &[f32]) -> Vec<f32> {
        self.buf.extend(stereo.chunks_exact(2).map(|s| (s[0] + s[1]) * 0.5));
        let mut out = vec![]; let mut i = 0;
        while i + self.h.len() <= self.buf.len() { out.push(self.h.iter().zip(&self.buf[i..]).map(|(a, b)| a * b).sum()); i += 3; }
        self.buf.drain(..i.min(self.buf.len())); out
    }
}

/// Any sample rate to another, stereo, by straight lines between samples.
pub struct Rate { step: f64, at: f64, last: [f32; 2] }
impl Rate {
    pub fn new(from: u32, to: u32) -> Self { Self { step: from as f64 / to as f64, at: 1.0, last: [0.0; 2] } }
    pub fn push(&mut self, stereo: &[f32]) -> Vec<f32> {
        if self.step == 1.0 { return stereo.to_vec(); }
        let n = stereo.len() / 2; let mut out = vec![];       // frame 0 is the last one of the block before
        while (self.at as usize) < n || (self.at as usize == n && self.at.fract() == 0.0) {
            let i = self.at as usize; let k = self.at.fract() as f32;
            for c in 0..2 { let v = |j: usize| if j == 0 { self.last[c] } else { stereo[(j - 1) * 2 + c] }; out.push(v(i) * (1.0 - k) + if k > 0.0 { v(i + 1) * k } else { 0.0 }); }
            self.at += self.step;
        }
        self.at -= n as f64; if n > 0 { self.last = [stereo[n * 2 - 2], stereo[n * 2 - 1]]; } out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn level(f: f32) -> f32 {
        let x: Vec<f32> = (0..48000).flat_map(|i| [(std::f32::consts::TAU * f * i as f32 / 48000.0).sin(); 2]).collect();
        let mut d = Decimator::default(); let y: Vec<f32> = x.chunks(960).flat_map(|c| d.push(c)).collect();
        assert!((y.len() as i32 - 16000).abs() < 20);
        (y.iter().map(|v| v * v).sum::<f32>() / y.len() as f32).sqrt() * 2f32.sqrt()
    }
    #[test]
    fn decimator_keeps_speech_and_blocks_aliases() { assert!((level(1000.0) - 1.0).abs() < 0.02); assert!(level(12000.0) < 0.01); }
    #[test]
    fn rate_change_keeps_the_tone_across_blocks() {
        let x: Vec<f32> = (0..44100).flat_map(|i| [(std::f32::consts::TAU * 440.0 * i as f32 / 44100.0).sin(); 2]).collect();
        let mut r = Rate::new(44100, 48000); let y: Vec<f32> = x.chunks(1022).flat_map(|c| r.push(c)).collect();
        assert!((y.len() as i32 / 2 - 48000).abs() < 4, "{}", y.len());
        assert!(y.chunks_exact(2).enumerate().all(|(i, s)| (s[0] - (std::f32::consts::TAU * 440.0 * i as f32 / 48000.0).sin()).abs() < 0.01));
    }
}
