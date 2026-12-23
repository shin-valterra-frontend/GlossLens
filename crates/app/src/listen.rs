//! Sound in: PC audio or microphone -> speech worker -> subtitles and the voice queue.
use crate::{speak::Say, state::*};
use audio_capture::*;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Child, Command, Stdio};
use std::sync::{atomic::{AtomicBool, Ordering::*}, mpsc::*, Arc, Mutex};
use std::time::{Duration, Instant};

pub fn worker(s: &Shared, file: &str) -> std::io::Result<Child> {
    use std::os::windows::process::CommandExt;
    let err = std::fs::File::create(s.root.join(format!("data/{file}.log")))?;
    // A packaged copy brings its own Python, models and translator; on the development PC the installed ones are used.
    let own = s.root.join("python/python.exe"); let packed = own.is_file();
    let mut c = Command::new(if packed { own.as_path() } else { std::path::Path::new("python") });
    if packed { for k in ["PYTHONHOME", "PYTHONPATH"] { c.env_remove(k); } c.env("PYTHONNOUSERSITE", "1").env("PYTHONDONTWRITEBYTECODE", "1").env("HF_HUB_CACHE", s.root.join("models/hub")); }
    let child = c.args(["-X", "utf8"]).arg(s.root.join("workers").join(file)).env("KD_LIVE", s.live_file()).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(err)
        .creation_flags(0x0800_0000 /* no console window */).spawn()?;
    die_with_us(&child); Ok(child)
}

/// Ties a worker, and whatever it starts, to this process: Windows ends them all when the app is gone, even after a crash.
fn die_with_us(c: &Child) {
    use std::os::windows::io::AsRawHandle; use windows::Win32::{Foundation::HANDLE, System::JobObjects::*};
    static JOB: std::sync::OnceLock<usize> = std::sync::OnceLock::new();
    unsafe {
        let j = *JOB.get_or_init(|| { let Ok(j) = CreateJobObjectW(None, None) else { return 0 };
            let mut l = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default(); l.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_BREAKAWAY_OK;
            let _ = SetInformationJobObject(j, JobObjectExtendedLimitInformation, &l as *const _ as *const _, std::mem::size_of_val(&l) as u32); j.0 as usize });
        if j != 0 { let _ = AssignProcessToJobObject(HANDLE(j as *mut _), HANDLE(c.as_raw_handle())); }
    }
}

/// Keeps a capture running for the chosen source; reopens it when the source changes or the device disappears.
fn capture_loop(s: Arc<Shared>, tx: SyncSender<Vec<f32>>) {
    let mic_name = std::env::var("KD_MIC").ok(); let mut wait = 300;
    while !s.quit.load(Relaxed) {
        if !s.on.load(Relaxed) { std::thread::sleep(Duration::from_millis(50)); continue; }
        let mic = s.mic.load(Relaxed); let stop = Arc::new(AtomicBool::new(false));
        let (s2, tx2, mut dec) = (s.clone(), tx.clone(), Decimator::default());
        let src = if mic { Src::Mic(mic_name.clone()) } else { Src::Proc(std::process::id(), true) };
        let r = try_capture(src, stop.clone(), move |x| {
            let mut x = x.to_vec();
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
        if let Err(e) = session(&s, &rx, &say) { s.log(format!("speech worker: {e}")); }
        s.asr_ready.store(false, Relaxed);
        if s.quit.load(Relaxed) { break; }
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
                    { let mut q = s2.cues.lock().unwrap();
                      if v["same"].as_bool().unwrap_or(false) && !s2.mic.load(Relaxed) && !s2.told.swap(true, Relaxed) { q.push_back((id, "Tiếng gốc đã là tiếng Việt,\nnên app chỉ hiện chữ, không đọc lại.".into())); }
                      if c.is_empty() { q.push_back((id, text.clone())); } else { q.extend(c.into_iter().map(|c| (id, c))); } }
                    s2.edit(|_| {});
                    // Speech that is already Vietnamese is shown but not read out again.
                    let lang = v["lang"].as_str().unwrap_or("vi").to_string(); // not "vi": an answer for the other person, always spoken
                    if lang != "vi" || (s2.voice_on() && !v["same"].as_bool().unwrap_or(false)) { let _ = say.send(Say { id, text, end, lang }); }
                }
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
    while !s.quit.load(Relaxed) && !dead.load(Relaxed) {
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
    let t = Instant::now(); while child.try_wait()?.is_none() { if t.elapsed() > Duration::from_secs(4) { let _ = child.kill(); } std::thread::sleep(Duration::from_millis(30)); }
    let _ = reader.join(); Ok(())
}

pub fn read_frame(r: &mut impl Read) -> std::io::Result<(u32, i32, Vec<f32>)> {
    let mut h = [0; 8]; r.read_exact(&mut h)?;
    let (id, n) = (u32::from_le_bytes(h[..4].try_into().unwrap()), i32::from_le_bytes(h[4..].try_into().unwrap()));
    let mut b = vec![0; n.clamp(0, 48000 * 60) as usize * 4]; r.read_exact(&mut b)?;
    Ok((id, n, b.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect()))
}
