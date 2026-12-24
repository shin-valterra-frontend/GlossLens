//! Sound in: PC audio or microphone -> speech worker -> subtitles and the voice queue.
use crate::{speak::Say, state::*, sys};
use audio_capture::*;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::{atomic::{AtomicBool, Ordering::*}, mpsc::*, Arc, Mutex};
use std::time::{Duration, Instant};

/// Starts one of the Python helpers. An installed copy brings its own Python, models and translator; for development the system's are used.
pub fn worker(s: &Shared, file: &str) -> std::io::Result<Child> {
    let err = std::fs::File::create(s.root.join(format!("data/{file}.log")))?;
    let own = s.root.join(sys::PYTHON.0); let packed = own.is_file();
    let mut c = Command::new(if packed { own.as_path() } else { std::path::Path::new(sys::PYTHON.1) });
    if packed { for k in ["PYTHONHOME", "PYTHONPATH"] { c.env_remove(k); } c.env("PYTHONNOUSERSITE", "1").env("PYTHONDONTWRITEBYTECODE", "1").env("HF_HUB_CACHE", s.root.join("models/hub")); }
    c.args(["-X", "utf8"]).arg(s.root.join("workers").join(file)).env("KD_LIVE", s.live_file()).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(err);
    sys::spawn(&mut c)
}

/// Keeps a capture running for the chosen source; reopens it when the source changes or the device disappears.
fn capture_loop(s: Arc<Shared>, tx: SyncSender<Vec<f32>>) {
    let mic_name = std::env::var("KD_MIC").ok(); let mut wait = 300;
    while !s.quit.load(Relaxed) {
        if !s.on.load(Relaxed) { std::thread::sleep(Duration::from_millis(50)); continue; }
        let mic = s.mic.load(Relaxed); let stop = Arc::new(AtomicBool::new(false));
        let (s2, tx2, mut dec) = (s.clone(), tx.clone(), Decimator::default());
        let test = std::env::var_os("KD_EXIT").is_some(); let (mut blocks, mut loud) = (0u32, 0f32);
        // Test runs listen to the test's own player only, never to what the user is playing meanwhile.
        let only = std::env::var("KD_HEAR_PID").ok().and_then(|p| p.parse().ok());
        let src = if mic { Src::Mic(mic_name.clone()) } else if let Some(p) = only { Src::Proc(p, false) } else { Src::Proc(std::process::id(), true) };
        let r = try_capture(src, stop.clone(), move |x| {
            let mut x = x.to_vec();
            // Test runs only: how much was heard, about every five seconds.
            if test { blocks += x.len() as u32; loud = x.iter().fold(loud, |m, v| m.max(v.abs())); if blocks >= 480_000 { s2.log(format!("heard up to {loud:.4}")); (blocks, loud) = (0, 0.0); } }
            if mic {
                // Our own voice comes out of the speakers and into the microphone: do not listen to it.
                if s2.speaking.load(Relaxed) || s2.spoke_at.lock().unwrap().is_some_and(|t| t.elapsed() < Duration::from_millis(350)) { x.fill(1e-12); }   // silence, but speech.py can tell it from a quiet room
            } else { mixer::compensate(&mut x, s2.heard_gain()); }
            let _ = tx2.try_send(dec.push(&x));
        });
        match r {
            Ok(j) => {
                s.log(format!("capture started, mic={mic}")); wait = 300;
                s.status(if mic { "Đang nghe micro" } else { "Đang nghe tiếng máy tính" });
                while !j.is_finished() && s.on.load(Relaxed) && s.mic.load(Relaxed) == mic && !s.quit.load(Relaxed) { std::thread::sleep(Duration::from_millis(50)); }
                stop.store(true, Relaxed); let _ = j.join();
            }
            Err(e) => {
                s.log(format!("capture failed: {e}")); s.status(if mic { &e } else { "Đang khôi phục đường nghe" });
                std::thread::sleep(Duration::from_millis(wait)); wait = (wait * 2).min(3000);
            }
        }
    }
}

pub fn run(s: Arc<Shared>, say: Sender<Say>) {
    let (tx, rx) = sync_channel(200);
    { let s = s.clone(); std::thread::spawn(move || capture_loop(s, tx)); }
    let mut wait = 500;
    while !s.quit.load(Relaxed) {
        let t0 = Instant::now();
        if s.modes.resting() { std::thread::sleep(Duration::from_millis(100)); continue; }
        if let Err(e) = session(&s, &rx, &say) { s.log(format!("speech worker: {e}")); }
        s.asr_ready.store(false, Relaxed);
        if s.quit.load(Relaxed) { break; }
        if s.modes.resting() { s.log("listening gave its memory back"); continue; }
        if t0.elapsed() > Duration::from_secs(60) { wait = 500; }
        s.status("Đang khôi phục phần nhận diện"); std::thread::sleep(Duration::from_millis(wait)); wait = (wait * 2).min(10_000);
    }
}

fn session(s: &Arc<Shared>, rx: &Receiver<Vec<f32>>, say: &Sender<Say>) -> std::io::Result<()> {
    let mut child = worker(s, "speech.py")?;
    let (mut stdin, stdout) = (child.stdin.take().unwrap(), child.stdout.take().unwrap());
    // (samples written, when): turns a position in the stream into a moment in time.
    let clock = Arc::new(Mutex::new((0u64, Instant::now()))); let dead = Arc::new(AtomicBool::new(false));
    let (s2, c2, d2, say) = (s.clone(), clock.clone(), dead.clone(), say.clone());
    let reader = std::thread::spawn(move || {
        for l in BufReader::new(stdout).lines().map_while(Result::ok) {
            let Ok(v) = serde_json::from_str::<serde_json::Value>(&l) else { continue };
            let text = v["text"].as_str().unwrap_or("").to_string(); let id = v["id"].as_u64().unwrap_or(0);
            let at = || { let c = c2.lock().unwrap(); c.1.checked_sub(Duration::from_secs_f64(c.0.saturating_sub(v["end"].as_u64().unwrap_or(0)) as f64 / 16000.0)).unwrap_or(c.1) };
            match v["t"].as_str().unwrap_or("") {
                "ready" => { s2.log("speech ready"); s2.asr_ready.store(true, Relaxed); s2.status(if s2.on.load(Relaxed) { "Đang nghe" } else { "" }); }
                _ if !s2.on.load(Relaxed) => {}
                "partial" => { if !text.is_empty() { *s2.heard_at.lock().unwrap() = Some(Instant::now()); } }
                "final" => { s2.log(format!("final {id} +{}ms [{}]{}", at().elapsed().as_millis(), v["lang"].as_str().unwrap_or(""), s2.quote(&text))); }
                "vi" if !text.is_empty() => {
                    let end = at(); s2.log(format!("vi    {id} +{}ms{}", end.elapsed().as_millis(), s2.quote(&text)));
                    let c: Vec<String> = v["cues"].as_array().map(|a| a.iter().filter_map(|c| c.as_str().map(String::from)).collect()).unwrap_or_default();
                    let ideas: Vec<String> = v["ideas"].as_array().map(|a| a.iter().filter_map(|c| c.as_str().map(String::from)).collect()).unwrap_or_default();
                    { let mut q = s2.cues.lock().unwrap();
                      if v["same"].as_bool().unwrap_or(false) && !s2.mic.load(Relaxed) && !s2.told.swap(true, Relaxed) { q.push_back((id, "Tiếng gốc đã là tiếng Việt,\nnên app chỉ hiện chữ, không đọc lại.".into(), vec![])); }
                      if c.is_empty() { q.push_back((id, text.clone(), ideas)); } else { q.extend(c.into_iter().map(|c| (id, c, ideas.clone()))); } }
                    *s2.speaker.lock().unwrap() = v["gender"].as_str().map(|g| (g == "male", v["sure"].as_bool().unwrap_or(false)));
                    s2.edit(|_| {});
                    // Speech that is already Vietnamese is shown but not read out again.
                    let lang = v["lang"].as_str().unwrap_or("vi").to_string(); // not "vi": an answer for the other person, always spoken
                    if lang != "vi" || (s2.voice_on() && !v["same"].as_bool().unwrap_or(false)) { let who = v["spk"].as_u64().map(|n| (n as u32, v["gender"].as_str().map(|g| g == "male"), v["sure"].as_bool().unwrap_or(false)));
                        let _ = say.send(Say { id, text, end, lang, who, asked: false, preview: 0 }); }
                }
                "skip" => { s2.log(format!("skip {id} [{}]: ngôn ngữ ngoài danh sách, không dịch, không đọc", v["lang"].as_str().unwrap_or("?"))); }
                "error" => { s2.log(format!("worker error: {text}")); s2.status(&text) }
                _ => {}
            }
        }
        d2.store(true, Relaxed);
    });
    let (mut n, mut t0, mut live) = (0u64, Instant::now(), false);
    let mut put = |x: &[f32], n: &mut u64| -> std::io::Result<()> {
        let b: Vec<u8> = x.iter().flat_map(|v| v.to_le_bytes()).collect(); stdin.write_all(&b)?; stdin.flush()?;
        *n += x.len() as u64; *clock.lock().unwrap() = (*n, Instant::now()); Ok(())
    };
    while !s.quit.load(Relaxed) && !dead.load(Relaxed) && !s.modes.resting() {
        let x = rx.recv_timeout(Duration::from_millis(60));
        if !s.asr_ready.load(Relaxed) { continue; }
        if !s.on.load(Relaxed) {
            if live { put(&[0.0; 16000], &mut n)?; live = false; } // closes the open sentence
            continue;
        }
        if !live { live = true; t0 = Instant::now(); }
        match x {
            Ok(x) => { put(&x, &mut n)?; t0 = Instant::now(); }
            // Nothing is playing, so Windows sends nothing. The worker still needs to hear the silence.
            Err(_) => { let k = (t0.elapsed().as_millis() as usize * 16).min(8000); put(&vec![0.0; k], &mut n)?; t0 = Instant::now(); }
        }
    }
    drop(stdin);
    let t = Instant::now(); while child.try_wait()?.is_none() { if t.elapsed() > Duration::from_secs(4) { sys::kill(&mut child); } std::thread::sleep(Duration::from_millis(30)); }
    sys::kill(&mut child); let _ = reader.join(); Ok(())
}

pub fn read_frame(r: &mut impl Read) -> std::io::Result<(u32, i32, Vec<f32>)> {
    let mut h = [0; 8]; r.read_exact(&mut h)?;
    let (id, n) = (u32::from_le_bytes(h[..4].try_into().unwrap()), i32::from_le_bytes(h[4..].try_into().unwrap()));
    let mut b = vec![0; n.clamp(0, 48000 * 60) as usize * 4]; r.read_exact(&mut b)?;
    Ok((id, n, b.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect()))
}
