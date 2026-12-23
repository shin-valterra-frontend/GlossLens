//! M0 audio probe. Subcommands:
//!   tone   --dev NAME --freq HZ --amp A --secs S [--burst MS]   test source application
//!   tap    --dev NAME --src PID [--master]                      tap point + self-exclusion test
//!   replay --dev NAME --src PID --freq HZ --prefill MS --fill MS [--lowlat] [--secs S]
//!                                                               delay added by our own mixer
//!   comp   --dev NAME --src PID                                 inverse gain fidelity
//!   duck   --src PID --db DB --journal FILE --hold S            hold a duck (kill it to test recovery)
//!   recover --journal FILE                                      what the app does at start-up
//!   vol    --dev NAME --src PID [--set V]                       read or set a session volume
use audio_capture::*;
use mixer::render;
use std::collections::VecDeque;
use std::f32::consts::TAU;
use std::sync::{atomic::{AtomicBool, AtomicU64, Ordering::*}, Arc, Mutex};
use std::time::Duration;
use windows::core::{Result, GUID};
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::System::Com::CLSCTX_ALL;

fn sine(freq: f32, amp: f32, burst_ms: u32) -> impl FnMut(&mut [f32]) {
    let mut n = 0u64;
    let per = burst_ms as u64 * 48;
    move |b| for s in b.chunks_mut(2) {
        let on = per == 0 || n % per < 240; // 5 ms burst
        let v = if on { amp * (TAU * ((n as f64 * freq as f64 / SR as f64).fract() as f32)).sin() } else { 0.0 };
        s[0] = v; s[1] = v; n += 1;
    }
}

/// Amplitude of `freq` in mono samples, in dBFS.
fn level(x: &[f32], freq: f32) -> f32 {
    if x.is_empty() { return f32::NEG_INFINITY; }
    let (mut re, mut im, mut w) = (0f64, 0f64, 0f64);
    for (i, v) in x.iter().enumerate() {
        let h = 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / x.len() as f64).cos();
        let a = std::f64::consts::TAU * freq as f64 * i as f64 / SR as f64;
        re += *v as f64 * h * a.cos(); im += *v as f64 * h * a.sin(); w += h;
    }
    (20.0 * (2.0 * (re * re + im * im).sqrt() / w).max(1e-9).log10()) as f32
}

type Buf = Arc<Mutex<Vec<f32>>>;
fn collector(b: &Buf) -> impl FnMut(&[f32]) + Send + 'static {
    let b = b.clone();
    move |x| b.lock().unwrap().extend(x.chunks(2).map(|s| s[0]))
}
fn sample(b: &Buf) { b.lock().unwrap().clear(); }

fn tap(dev: String, src: u32, master: bool, f_src: f32, f_self: f32, amp: f32) -> Result<()> {
    let stop = Arc::new(AtomicBool::new(false));
    let (inc, exc, end): (Buf, Buf, Buf) = Default::default();
    let (s2, d2) = (stop.clone(), dev.clone());
    let me = std::thread::spawn(move || render(&d2, 0.0, false, &s2, sine(f_self, amp, 0)));
    let js = [capture(Src::Proc(src, false), stop.clone(), collector(&inc)),
        capture(Src::Proc(std::process::id(), true), stop.clone(), collector(&exc)),
        capture(Src::Endpoint(dev.clone()), stop.clone(), collector(&end))];
    let v = session_volume(&dev, src)?;
    let ep: IAudioEndpointVolume = unsafe { device(&dev)?.Activate(CLSCTX_ALL, None)? };
    let none = std::ptr::null::<GUID>();
    unsafe {
        let (v0, m0) = (v.GetMasterVolume()?, v.GetMute()?);
        let (e0, em0) = (ep.GetMasterVolumeLevelScalar()?, ep.GetMute()?);
        println!("| state | include src: src dB | exclude self: src dB | exclude self: SELF dB | endpoint: src dB | endpoint: SELF dB |");
        let row = |name: &str| {
            std::thread::sleep(Duration::from_millis(400));
            for b in [&inc, &exc, &end] { sample(b); }
            std::thread::sleep(Duration::from_millis(700));
            let g = |b: &Buf, f| level(&b.lock().unwrap(), f);
            println!("| {name} | {:.1} | {:.1} | {:.1} | {:.1} | {:.1} |",
                g(&inc, f_src), g(&exc, f_src), g(&exc, f_self), g(&end, f_src), g(&end, f_self));
        };
        row("baseline 1.0");
        for db in [-12.0f32, -18.0, -40.0] { v.SetMasterVolume(10f32.powf(db / 20.0), none)?; row(&format!("session {db} dB")); }
        v.SetMasterVolume(0.0, none)?; row("session volume 0");
        v.SetMasterVolume(1.0, none)?; v.SetMute(true, none)?; row("session MUTE");
        v.SetMute(m0.as_bool(), none)?; v.SetMasterVolume(v0, none)?; row("session restored");
        if master {
            ep.SetMasterVolumeLevelScalar(0.3, none)?; row("endpoint master 0.3");
            ep.SetMute(true, none)?; row("endpoint MUTE");
            ep.SetMute(em0.as_bool(), none)?; ep.SetMasterVolumeLevelScalar(e0, none)?; row("endpoint restored");
        }
    }
    stop.store(true, Relaxed);
    for j in js { j.join().unwrap(); }
    me.join().unwrap();
    Ok(())
}

fn replay(dev: String, _src: u32, freq: f32, prefill: f32, fill: f32, lowlat: bool, secs: u64) {
    let stop = Arc::new(AtomicBool::new(false));
    let ring: Arc<Mutex<VecDeque<f32>>> = Default::default();
    let under = Arc::new(AtomicU64::new(0));
    let (r1, r2, u2) = (ring.clone(), ring.clone(), under.clone());
    let j1 = capture(Src::Proc(std::process::id(), true), stop.clone(), move |x| r1.lock().unwrap().extend(x));
    let (s2, d2) = (stop.clone(), dev.clone());
    let pre = (prefill * 96.0) as usize;
    let j2 = std::thread::spawn(move || {
        let mut primed = false;
        render(&d2, fill, lowlat, &s2, |b| {
            let mut q = r2.lock().unwrap();
            if !primed && q.len() >= pre.max(b.len()) { primed = true;
                let keep = pre.max(b.len()); let drop = (q.len() - keep) & !1; q.drain(..drop); }
            if primed && q.len() < b.len() { u2.fetch_add(1, Relaxed); }
            for s in b.iter_mut() { *s = if primed { q.pop_front().unwrap_or(0.0) * 0.5 } else { 0.0 }; }
        });
    });
    std::thread::sleep(Duration::from_millis(500));
    let rec: Buf = Default::default();
    let j3 = capture(Src::Endpoint(dev), stop.clone(), collector(&rec));
    let u0 = under.load(Relaxed);
    std::thread::sleep(Duration::from_secs(secs));
    stop.store(true, Relaxed);
    for j in [j1, j2, j3] { j.join().unwrap(); }
    // Burst onsets from a 1 ms sliding level at `freq`.
    let x = rec.lock().unwrap();
    let env: Vec<f32> = x.chunks_exact(48).map(|c| level(c, freq)).collect();
    let peak = env.iter().cloned().fold(f32::MIN, f32::max);
    let mut on = vec![]; let mut last = -100i64;
    for (i, e) in env.iter().enumerate() { if *e > peak - 14.0 { if i as i64 - last > 3 { on.push((i, 0)); } last = i as i64; } }
    // Refine onset to sample accuracy.
    let th = 10f32.powf((peak - 14.0) / 20.0);
    let t: Vec<f64> = on.iter().map(|(i, _)| { let a = i.saturating_sub(1) * 48;
        (a..(a + 144).min(x.len())).find(|k| x[*k].abs() > th).unwrap_or(i * 48) as f64 / 48.0 }).collect();
    let mut d: Vec<f64> = t.windows(2).map(|w| w[1] - w[0]).filter(|v| *v < 240.0).collect();
    d.sort_by(|a, b| a.total_cmp(b));
    if d.is_empty() { println!("no replay pairs; onsets {}", t.len()); return; }
    println!("prefill {prefill} fill {fill} lowlat {lowlat}: pairs {} median {:.1} ms min {:.1} max {:.1}, underruns {}",
        d.len(), d[d.len() / 2], d[0], d[d.len() - 1], under.load(Relaxed) - u0);
}

/// Lower the source session, undo it with inverse gain on the captured float signal, and
/// report what is lost. Then ramp 0 -> -12 dB over 80 ms and check compensation tracking.
fn comp(dev: String, src: u32, freq: f32) -> Result<()> { unsafe {
    let stop = Arc::new(AtomicBool::new(false));
    let b: Buf = Default::default();
    let j = capture(Src::Proc(std::process::id(), true), stop.clone(), collector(&b));
    let v = session_volume(&dev, src)?;
    let none = std::ptr::null::<GUID>();
    let v0 = v.GetMasterVolume()?;
    println!("| session dB | captured dB | after inverse gain dB | residual (noise+distortion) dBFS after gain |");
    for db in [0.0f32, -12.0, -18.0, -40.0, -60.0, -80.0] {
        v.SetMasterVolume(10f32.powf(db / 20.0), none)?;
        std::thread::sleep(Duration::from_millis(400)); sample(&b); std::thread::sleep(Duration::from_millis(800));
        let raw = b.lock().unwrap()[..24000].to_vec();
        let g = 10f32.powf(-db / 20.0);
        let x: Vec<f32> = raw.iter().map(|s| s * g).collect();
        // Least-squares sine fit; the remainder is noise + distortion.
        let w = std::f64::consts::TAU * freq as f64 / SR as f64;
        let (mut cc, mut ss, mut cs, mut xc, mut xs) = (0f64, 0f64, 0f64, 0f64, 0f64);
        for (i, q) in x.iter().enumerate() { let (s, c) = (w * i as f64).sin_cos(); let q = *q as f64;
            cc += c * c; ss += s * s; cs += c * s; xc += q * c; xs += q * s; }
        let det = cc * ss - cs * cs; let (a, d) = ((xc * ss - xs * cs) / det, (xs * cc - xc * cs) / det);
        let r = x.iter().enumerate().map(|(i, q)| { let (s, c) = (w * i as f64).sin_cos();
            (*q as f64 - a * c - d * s).powi(2) }).sum::<f64>() / x.len() as f64;
        println!("| {db} | {:.2} | {:.2} | {:.1} |", level(&raw, freq), level(&x, freq), 10.0 * r.max(1e-20).log10());
    }
    v.SetMasterVolume(1.0, none)?; std::thread::sleep(Duration::from_millis(400));
    sample(&b);
    let t0 = std::time::Instant::now();
    let mut cmd = vec![(0f64, 0f32)];
    std::thread::sleep(Duration::from_millis(300));
    for i in 1..=8 { let db = -1.5 * i as f32; v.SetMasterVolume(10f32.powf(db / 20.0), none)?;
        cmd.push((t0.elapsed().as_secs_f64() * 1000.0, db)); std::thread::sleep(Duration::from_millis(10)); }
    std::thread::sleep(Duration::from_millis(400));
    let x = b.lock().unwrap().clone();
    let base = level(&x[..9600], freq);
    let env: Vec<f32> = x.chunks_exact(192).map(|c| { let r = (c.iter().map(|s| s * s).sum::<f32>() / c.len() as f32).sqrt();
        20.0 * (r * std::f32::consts::SQRT_2).max(1e-9).log10() - base }).collect();
    let want = |t: f64| cmd.iter().rev().find(|c| c.0 <= t).map(|c| c.1).unwrap_or(0.0);
    let (mut best, mut at) = (f32::MAX, 0);
    for lag in -60..120 { let e = env.iter().enumerate().map(|(i, e)| (e - want(i as f64 * 4.0 - lag as f64)).abs()).fold(0f32, f32::max);
        if e < best { best = e; at = lag; } }
    println!("ramp 0 to -12 dB in 80 ms: with a fixed {at} ms alignment the worst 4 ms gain error is {best:.2} dB");
    v.SetMasterVolume(v0, none)?;
    println!("session volume restored to {}", v.GetMasterVolume()?);
    stop.store(true, Relaxed); j.join().unwrap();
    Ok(())
}}

fn main() {
    com();
    let a: Vec<String> = std::env::args().collect();
    let get = |k: &str, d: &str| a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)).cloned().unwrap_or(d.into());
    let num = |k: &str, d: &str| get(k, d).parse::<f32>().unwrap();
    let has = |k: &str| a.iter().any(|x| x == k);
    let dev = get("--dev", "CABLE Input");
    match a.get(1).map(|s| s.as_str()) {
        Some("tone") => {
            println!("{}", std::process::id());
            let stop = Arc::new(AtomicBool::new(false));
            let (s, secs) = (stop.clone(), num("--secs", "30"));
            std::thread::spawn(move || { std::thread::sleep(Duration::from_secs_f32(secs)); s.store(true, Relaxed) });
            render(&dev, 0.0, false, &stop, sine(num("--freq", "997"), num("--amp", "0.1"), num("--burst", "0") as u32));
        }
        Some("tap") => tap(dev, num("--src", "0") as u32, has("--master"), num("--freq", "997"), num("--self", "1499"), num("--amp", "0.1")).unwrap(),
        Some("duck") => {
            let mut d = Ducker::new(get("--journal", "duck.journal").into(), Some(num("--src", "0") as u32)).unwrap();
            let g = mixer::db_to_gain(num("--db", "-12"));
            for t in (0..=80).step_by(10) { d.set_gain(g.powf(t as f32 / 80.0)).unwrap(); std::thread::sleep(Duration::from_millis(10)); }
            let end = std::time::Instant::now() + Duration::from_secs_f32(num("--hold", "3"));
            while std::time::Instant::now() < end { std::thread::sleep(Duration::from_millis(100)); d.refresh().unwrap(); }
        }
        Some("recover") => {
            let mut d = Ducker::new(get("--journal", "duck.journal").into(), None).unwrap();
            println!("still waiting for apps not running: {}", d.pending());
            let _ = d.refresh();
        }
        Some("vol") => unsafe {
            let v = session_volume(&dev, num("--src", "0") as u32).unwrap();
            if has("--set") { v.SetMasterVolume(num("--set", "1"), std::ptr::null()).unwrap(); }
            println!("{:.3}", v.GetMasterVolume().unwrap());
        },
        Some("heard") => {
            // Loudest 50 ms that one app sends to the speakers during --secs, after its session volume.
            let b: Buf = Default::default(); let stop = Arc::new(AtomicBool::new(false));
            let j = capture(Src::Proc(num("--src", "0") as u32, false), stop.clone(), collector(&b));
            std::thread::sleep(Duration::from_secs_f32(num("--secs", "5"))); stop.store(true, Relaxed); j.join().unwrap();
            let r = b.lock().unwrap().chunks(2400).map(|c| (c.iter().map(|v| v * v).sum::<f32>() / c.len() as f32).sqrt()).fold(0f32, f32::max);
            println!("{:.1} dBFS", 20.0 * r.max(1e-9).log10());
        }
        Some("comp") => comp(dev, num("--src", "0") as u32, num("--freq", "997")).unwrap(),
        Some("replay") => replay(dev, num("--src", "0") as u32, num("--freq", "997"), num("--prefill", "10"), num("--fill", "0"), has("--lowlat"), num("--secs", "6") as u64),
        _ => eprintln!("tone | tap | comp | replay"),
    }
}
