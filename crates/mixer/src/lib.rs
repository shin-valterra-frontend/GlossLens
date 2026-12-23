//! Output side: event-driven WASAPI render, duck ramp and inverse gain.
use audio_capture::{com, device, fmt, CONVERT, SR};
use std::sync::atomic::{AtomicBool, Ordering::*};
use windows::core::Result;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::CLSCTX_ALL;
use windows::Win32::System::Threading::*;

pub fn db_to_gain(db: f32) -> f32 { 10f32.powf(db / 20.0) }

/// Undo a session gain on captured float samples. Clamped to full scale: a session that just
/// appeared is not ducked yet, and would otherwise reach the ASR up to 60 dB too loud.
pub fn compensate(samples: &mut [f32], session_gain: f32) {
    let g = 1.0 / session_gain;
    for s in samples { *s = (*s * g).clamp(-1.0, 1.0); }
}

/// Gain at `t_ms` of a ramp that is linear in dB.
pub fn ramp_gain(from_db: f32, to_db: f32, dur_ms: u32, t_ms: u32) -> f32 {
    let k = if dur_ms == 0 { 1.0 } else { (t_ms as f32 / dur_ms as f32).min(1.0) };
    db_to_gain(from_db + (to_db - from_db) * k)
}

/// Speeds speech up without raising its pitch (WSOLA), 48 kHz mono.
pub struct Tempo { rate: f32, buf: Vec<f32>, pos: f64, tail: Vec<f32> }
const HOP: usize = 720; const SEEK: usize = 240;
impl Tempo {
    pub fn new(rate: f32) -> Self { Self { rate, buf: vec![], pos: 0.0, tail: vec![] } }
    pub fn push(&mut self, x: &[f32]) -> Vec<f32> {
        if self.rate <= 1.001 { return x.to_vec(); }
        self.buf.extend(x); let mut out = vec![];
        while self.pos as usize + 2 * HOP + SEEK <= self.buf.len() {
            let p = self.pos as usize;
            let s = if self.tail.is_empty() { p } else {
                (p.saturating_sub(SEEK)..=p + SEEK).step_by(4).max_by(|a, b| {
                    let c = |s: usize| { let (mut n, mut e) = (0f32, 1e-9f32); for k in (0..HOP).step_by(4) { let v = self.buf[s + k]; n += v * self.tail[k]; e += v * v; } n / e.sqrt() };
                    c(*a).total_cmp(&c(*b)) }).unwrap() };
            if self.tail.is_empty() { out.extend(&self.buf[s..s + HOP]); }
            else { for k in 0..HOP { let w = k as f32 / HOP as f32; out.push(self.tail[k] * (1.0 - w) + self.buf[s + k] * w); } }
            self.tail = self.buf[s + HOP..s + 2 * HOP].to_vec();
            self.pos += HOP as f64 * self.rate as f64;
        }
        let cut = (self.pos as usize).saturating_sub(SEEK).min(self.buf.len()); self.buf.drain(..cut); self.pos -= cut as f64;
        out
    }
    pub fn finish(&mut self) -> Vec<f32> { std::mem::take(&mut self.tail) }
}

/// Render on the calling thread. `fill_ms` caps queued audio (0 = fill the whole buffer).
pub fn render(dev: &str, fill_ms: f32, lowlat: bool, stop: &AtomicBool, mut f: impl FnMut(&mut [f32])) { unsafe {
    com();
    let mut task = 0;
    let _ = AvSet(&mut task);
    let c: IAudioClient3 = device(dev).unwrap().Activate(CLSCTX_ALL, None).unwrap();
    let ev = CreateEventW(None, false, false, None).unwrap();
    if lowlat {
        let mf = c.GetMixFormat().unwrap();
        let (mut d, mut fu, mut mi, mut ma) = (0, 0, 0, 0);
        c.GetSharedModeEnginePeriod(mf, &mut d, &mut fu, &mut mi, &mut ma).unwrap();
        let (ch, sr) = ((*mf).nChannels, (*mf).nSamplesPerSec);
        println!("engine period default {d} min {mi} frames; mix {ch}ch {sr}Hz");
        assert!(ch == 2 && sr == SR, "lowlat test needs a 48k stereo mix format");
        c.InitializeSharedAudioStream(AUDCLNT_STREAMFLAGS_EVENTCALLBACK, mi, mf, None).unwrap();
    } else {
        c.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_EVENTCALLBACK | CONVERT, 0, 0, &fmt(), None).unwrap();
    }
    c.SetEventHandle(ev).unwrap();
    let size = c.GetBufferSize().unwrap();
    let cap = if fill_ms > 0.0 { ((fill_ms * 48.0) as u32).min(size) } else { size };
    let rc: IAudioRenderClient = c.GetService().unwrap();
    c.Start().unwrap();
    while !stop.load(Relaxed) {
        let pad = c.GetCurrentPadding().unwrap();
        if pad < cap {
            let n = cap - pad;
            let p = rc.GetBuffer(n).unwrap() as *mut f32;
            f(std::slice::from_raw_parts_mut(p, n as usize * 2));
            rc.ReleaseBuffer(n, 0).unwrap();
        }
        WaitForSingleObject(ev, 100);
    }
    let _ = c.Stop();
}}

#[allow(non_snake_case)]
unsafe fn AvSet(t: &mut u32) -> Result<HANDLE> { AvSetMmThreadCharacteristicsW(windows::core::w!("Pro Audio"), t) }


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inverse_gain_is_transparent_down_to_minus_60_db() {
        let src: Vec<f32> = (0..4800).map(|i| (i as f32 * 0.13).sin() * 0.01).collect();
        let g = db_to_gain(-60.0);
        let mut x: Vec<f32> = src.iter().map(|s| s * g).collect();
        compensate(&mut x, g);
        assert!(src.iter().zip(&x).all(|(a, b)| (a - b).abs() < 1e-7));
    }
    #[test]
    fn unducked_newcomer_is_limited() {
        let mut x = [0.5f32, -0.5];
        compensate(&mut x, db_to_gain(-60.0));
        assert_eq!(x, [1.0, -1.0]);
    }
    #[test]
    fn tempo_shortens_but_keeps_pitch() {
        let f = 220.0; let x: Vec<f32> = (0..96000).map(|i| (std::f32::consts::TAU * f * i as f32 / 48000.0).sin()).collect();
        let mut t = Tempo::new(1.25); let mut y: Vec<f32> = x.chunks(5000).flat_map(|c| t.push(c)).collect(); y.extend(t.finish());
        assert!((x.len() as f32 / y.len() as f32 - 1.25).abs() < 0.04, "{}", y.len());
        let z = y.windows(2).filter(|w| w[0] < 0.0 && w[1] >= 0.0).count() as f32 / (y.len() as f32 / 48000.0);
        assert!((z - f).abs() < 6.0, "{z}");
    }
    #[test]
    fn ramp_reaches_target_and_stays() {
        assert_eq!(ramp_gain(0.0, -12.0, 80, 0), 1.0);
        assert!((ramp_gain(0.0, -12.0, 80, 40) - db_to_gain(-6.0)).abs() < 1e-6);
        assert_eq!(ramp_gain(0.0, -12.0, 80, 500), db_to_gain(-12.0));
        assert_eq!(ramp_gain(0.0, -12.0, 0, 0), db_to_gain(-12.0));
    }
}
