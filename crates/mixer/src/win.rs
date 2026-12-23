//! Windows: event-driven WASAPI render.
use audio_capture::{com, device, fmt, CONVERT, SR};
use std::sync::atomic::{AtomicBool, Ordering::*};
use windows::core::Result;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::CLSCTX_ALL;
use windows::Win32::System::Threading::*;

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
