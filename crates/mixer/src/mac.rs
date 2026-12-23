//! macOS: Core Audio render on the default device.
use audio_capture::{gone, Rate, SR};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use std::sync::{atomic::{AtomicBool, Ordering::*}, Arc};

/// Plays what `f` writes, 48 kHz stereo, until `stop`. Panics when the device goes away; the caller opens it again.
pub fn render(_dev: &str, _fill_ms: f32, _lowlat: bool, stop: &AtomicBool, mut f: impl FnMut(&mut [f32]) + Send + 'static) {
    let d = cpal::default_host().default_output_device().expect("no output device"); let c = d.default_output_config().expect("output format"); let n = c.channels() as usize;
    let mut r = Rate::new(SR, c.sample_rate()); let mut ahead: std::collections::VecDeque<f32> = Default::default(); let mut block = vec![0.0; 256];
    let dead = Arc::new(AtomicBool::new(false)); let d2 = dead.clone();
    let s = d.build_output_stream(c.into(), move |out: &mut [f32], _: &_| for o in out.chunks_exact_mut(n) {
        while ahead.len() < 2 { block.fill(0.0); f(&mut block); ahead.extend(r.push(&block)); }
        let (a, b) = (ahead.pop_front().unwrap(), ahead.pop_front().unwrap()); o.fill(0.0); if n == 1 { o[0] = (a + b) / 2.0; } else { o[0] = a; o[1] = b; }
    }, move |e| if gone(&e) { d2.store(true, Relaxed); }, None).expect("output stream");
    s.play().expect("output start");
    while !stop.load(Relaxed) { assert!(!dead.load(Relaxed), "output device changed"); std::thread::sleep(std::time::Duration::from_millis(50)); }
}
