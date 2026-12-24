//! Sound out: voice queue -> voice worker -> speakers, and ducking of every other app meanwhile.
use crate::{listen::{read_frame, worker}, state::*, sys};
use mixer::{render, Tempo};
use std::collections::VecDeque;
use std::io::{BufReader, Write};
use std::sync::{atomic::{AtomicBool, Ordering::*}, mpsc::*, Arc, Mutex};
use std::time::{Duration, Instant};

pub struct Say { pub id: u64, pub text: String, pub end: Instant, pub lang: String,
    /// Number of the person who said it, whether it is a man, when that is known, and whether that is settled.
    pub who: Option<(u32, Option<bool>, bool)>, /** asked for by hand, so never too old */ pub asked: bool,
    /** a preview of a voice chosen by hand: 0 for none, else the number of the click; a newer one replaces it */ pub preview: u64 }
impl Say {
    pub fn asked(text: String) -> Self { Self { id: u32::MAX as u64, text, end: Instant::now(), lang: "vi".into(), who: None, asked: true, preview: 0 } }
    pub fn preview(text: String, lang: String, who: Option<(u32, Option<bool>, bool)>, seq: u64) -> Self { Self { id: u32::MAX as u64, text, end: Instant::now(), lang, who, asked: true, preview: seq } }
}
type Play = Arc<Mutex<VecDeque<f32>>>;

pub fn run(s: Arc<Shared>, rx: Receiver<Say>) {
    for v in sys::voices() { s.log(format!("giọng hệ thống: {v}")); }
    let play: Play = Default::default();
    { let (s, p) = (s.clone(), play.clone()); std::thread::spawn(move || output(s, p)); }
    { let s = s.clone(); if sys::CAN_DUCK { std::thread::spawn(move || sys::duck(s)); } }
    let mut wait = 500; let mut cast = tts::Cast::default();
    while !s.quit.load(Relaxed) {
        if let Err(e) = session(&s, &rx, &play, &mut cast) { s.log(format!("voice worker: {e}")); }
        if !s.quit.load(Relaxed) { std::thread::sleep(Duration::from_millis(wait)); wait = (wait * 2).min(10_000); }
    }
}

fn session(s: &Arc<Shared>, rx: &Receiver<Say>, play: &Play, cast: &mut tts::Cast) -> std::io::Result<()> {
    let mut child = worker(s, "tts.py")?;
    // The registry is read once per session; each language and gender is logged once when it falls back to a system voice.
    let reg = crate::voices::load(&s.root); let mut logged = std::collections::HashSet::new(); let mut piper: Option<Piper> = None; let mut own: Option<Piper> = None; let mut warm_failed = false;
    let (mut stdin, mut out) = (child.stdin.take().unwrap(), BufReader::new(child.stdout.take().unwrap()));
    let (ftx, frx) = channel();
    std::thread::spawn(move || while let Ok(f) = read_frame(&mut out) { if ftx.send(f).is_err() { break; } });
    let c = &s.cfg;
    let mut queue: VecDeque<Say> = VecDeque::new();
    let mut now: Option<(Say, Tempo, bool)> = None; let mut ready = false;
    // A preview chosen by hand is spoken even when listening is off; this holds until the last of it has played.
    let mut previewing = false;
    // The voices of the reply language are loaded before their first sentence, so that sentence does not wait for a cold model.
    let mut warmed_lang: Option<String> = None;
    while !s.quit.load(Relaxed) {
        while let Ok(x) = rx.try_recv() {
            // A new preview replaces the older previews, the reply waiting behind them and the sound now playing.
            if x.preview > 0 { previewing = true; queue.retain(|y| y.preview == 0); play.lock().unwrap().clear(); if now.take().is_some() { stdin.write_all(b"{\"cancel\": true}\n")?; stdin.flush()?; } }
            queue.push_back(x);
        }
        // "Giọng của tôi": the worker starts when the switch is on, so its models load before the first English reply.
        if s.prefs.lock().unwrap().clone { if own.is_none() && !warm_failed { match start_worker(s, &mut own, clone_start) { Ok(()) => s.log("clone worker warming up".to_string()), Err(e) => { warm_failed = true; s.log(format!("clone worker not started: {e}")); } } } }
        else { warm_failed = false; if let Some(mut c) = own.take() { sys::kill(&mut c.child); } }
        // The worker reports ready when its models are loaded; read that here, so a preview knows the worker can be used.
        // A Piper worker is started once a foreign language is the reply, so its first preview does not wait for a cold start.
        let reply_foreign = (["en", "zh", "de", "ja", "fr", "ko"]).contains(&s.prefs.lock().unwrap().reply.as_str());
        if reply_foreign && piper.is_none() { if let Err(e) = start_worker(s, &mut piper, piper_start) { s.log(format!("piper not started: {e}")); } }
        let reply_now = s.prefs.lock().unwrap().reply.clone();
        if FOREIGN_REPLY.contains(&reply_now.as_str()) && piper.is_some() && warmed_lang.as_deref() != Some(reply_now.as_str()) {
            let ready_set = s.piper_ok.lock().unwrap().clone(); let ready = |id: &str| ready_set.as_ref().is_some_and(|set| set.contains(id));
            if let Some(p) = piper.as_mut() { for male in [Some(true), Some(false)] { if let Ok(id) = crate::voices::usable(&reg, &reply_now, male, &ready) {
                let _ = writeln!(p.stdin, "{}", serde_json::json!({"id": 0, "text": "ok", "voice": id})); let _ = p.stdin.flush(); s.log(format!("piper warm {id}")); } } }
            warmed_lang = Some(reply_now);
        }
        // Each worker reports ready when its models are loaded; read that here, so a preview knows the worker can be used.
        for w in [piper.as_mut(), own.as_mut()].into_iter().flatten() { if !w.ready { while let Ok((_, n, _)) = w.frames.try_recv() { if n == -1 { w.ready = true; } } } }
        // A preview chosen by hand plays even when the app is not listening: only the other sounds are dropped then.
        if previewing && !queue.iter().any(|y| y.preview > 0) && now.is_none() && play.lock().unwrap().is_empty() { previewing = false; }
        if !s.may_speak() && !previewing {
            if now.take().is_some() { stdin.write_all(b"{\"cancel\": true}\n")?; stdin.flush()?; }
            queue.clear(); play.lock().unwrap().clear();
        }
        // Synthesis is faster than speech: start the next sentence just before this one ends, so its speed is decided late.
        let left = play.lock().unwrap().len() as u32 / 48;
        // With a microphone the app deafens itself while it speaks, so it waits for a pause instead of cutting people off.
        let polite = !s.mic.load(Relaxed) || s.heard_at.lock().unwrap().is_none_or(|t| t.elapsed() > Duration::from_millis(1100));
        if ready && now.is_none() && left < PREFETCH_MS && polite { if let Some(mut x) = queue.pop_front() {
            // Clauses of one person that are already waiting are read in one go: it sounds more natural and takes less time.
            while !x.asked && x.lang == "vi" && queue.front().is_some_and(|y| !y.asked && y.lang == "vi" && y.who.map(|w| w.0) == x.who.map(|w| w.0) && x.text.len() + y.text.len() < 220)
                && x.end.elapsed().as_millis() < c.tts_queue.max_age_ms as u128 { let y = queue.pop_front().unwrap(); x.text = format!("{} {}", x.text, y.text); x.who = y.who; }
            let age = x.end.elapsed().as_millis() as u32 + left;
            let age = if x.lang == "vi" && !x.asked { age } else { 0 }; // an answer is never dropped
            match tts::decide(age, if x.asked { 0 } else { queue.len() }, c.tts_queue.max_age_ms, c.tts_queue.tempo_max) {
                tts::Decision::DropAudioKeepSub => { s.log(format!("voice {} dropped, age {age}ms", x.id)); s.edit(|t| if t.id == x.id { t.skipped = true }); }
                tts::Decision::Speak { .. } if x.lang != "vi" => {
                    let male = x.who.and_then(|w| w.1);
                    let p = s.prefs.lock().unwrap().clone();
                    // "Giọng của tôi" speaks English only; other languages say so once and keep the usual voices.
                    // Until the worker has loaded its models it is not used: a preview falls back to the system voice and says so.
                    let warming = x.preview > 0 && p.clone && x.lang == "en" && !own.as_ref().is_some_and(|w| w.ready);
                    if warming { fallback(s, &mut logged, &x.lang, male, "clone_warming"); }
                    let clone_ok = p.clone && !warming && (x.lang == "en" || { fallback(s, &mut logged, &x.lang, male, "clone_unsupported"); false }) && {
                        match worker_sentence(s, &mut own, clone_start, (CLONE_FIRST_TIMEOUT_MS, CLONE_TIMEOUT_MS), x.id as u32, &x.text, "") {
                            Ok(a) => { s.log(format!("reply {} in {}, {} ms of sound, clone", x.id, x.lang, a.len() / 48)); play.lock().unwrap().extend(a); true }
                            Err(e) => { fallback(s, &mut logged, &x.lang, male, &format!("clone_error:{e}")); false }
                        }
                    };
                    // The Piper voice of the registry when it is enabled; otherwise, or when Piper fails, the system voice.
                    let ready_set = s.piper_ok.lock().unwrap().clone(); let ready = |id: &str| ready_set.as_ref().is_some_and(|set| set.contains(id));
                    let sent = clone_ok || match crate::voices::usable(&reg, &x.lang, male, &ready) {
                        Ok(id) => match piper_sentence(s, &mut piper, x.id as u32, &x.text, &id) {
                            Ok(a) => { s.log(format!("latency {} end_to_audio_ms {}", x.id, x.end.elapsed().as_millis())); s.log(format!("reply {} in {}, {} ms of sound, piper {id}", x.id, x.lang, a.len() / 48)); play.lock().unwrap().extend(a); true }
                            Err(e) => { fallback(s, &mut logged, &x.lang, male, &format!("piper_error:{e}")); false }
                        },
                        Err(reason) => { fallback(s, &mut logged, &x.lang, male, &reason); false }
                    };
                    if !sent { match foreign(&x.text, &x.lang, male) {
                    Ok(a) => { s.log(format!("reply {} in {}, {} ms of sound", x.id, x.lang, a.len() / 48)); play.lock().unwrap().extend(a); }
                    Err(e) => { s.log(format!("reply voice: {e}")); s.edit(|t| { t.vi.clear(); t.status = e }); }
                    } }
                },
                tts::Decision::Speak { tempo } => {
                    let p = s.prefs.lock().unwrap().clone(); let all = &c.tts_voice.voices; let mut n = all.iter().position(|v| v.name == p.voice).unwrap();
                    if let (true, Some((who, man, sure))) = (p.match_voices, x.who) {
                        let male: Vec<_> = all.iter().map(|v| v.precision.is_none_or(|q| q == c.tts_voice.precision).then_some(v.gender == config::Gender::Male)).collect();
                        n = cast.voice(&male, n, who, man, sure);
                        // The gate: a settled speaker must not hear a voice of the other gender. Logged so that a mismatch can be found in data/app.log.
                        if sure && man != Some(all[n].gender == config::Gender::Male) { s.log(format!("giọng {} khác giới với người nói {who}", all[n].name)); }
                    }
                    let v = &all[n];
                    // Behind already: a slow reader goes at least as fast as the others, within the same limit.
                    let tempo = if age > 1200 { (tempo * (240.0 / v.pace.unwrap_or(240) as f32).max(1.0)).min(c.tts_queue.tempo_max) } else { tempo };
                    let prec = match v.precision.unwrap_or(c.tts_voice.precision) { config::Precision::Int8 => "int8", config::Precision::Fp32 => "fp32" };
                    s.log(format!("voice {} start, age {age}ms, tempo {tempo:.2}, waiting {}, {}, person {:?}", x.id, queue.len(), v.name, x.who));
                    writeln!(stdin, "{}", serde_json::json!({"id": x.id as u32, "text": x.text, "voice": v.name, "precision": prec}))?; stdin.flush()?;
                    now = Some((x, Tempo::new(tempo), false));
                }
            }
        } }
        if now.is_none() && queue.is_empty() && play.lock().unwrap().is_empty() && !s.speaking.load(Relaxed) && s.asked_at.lock().unwrap().is_none_or(|t| t.elapsed() > Duration::from_millis(400)) { if s.sampling.swap(false, Relaxed) { s.edit(|_| {}); } }
        match frx.recv_timeout(Duration::from_millis(15)) {
            Ok((_, -1, _)) => { ready = true; s.log("voice ready"); }
            Ok((id, n, a)) => if let Some((x, t, heard)) = now.as_mut().filter(|x| x.0.id as u32 == id) {
                if n > 0 {
                    if !*heard { *heard = true; s.log(format!("voice {id} first audio, +{}ms from end of speech", x.end.elapsed().as_millis())); }
                    let y = t.push(&a); play.lock().unwrap().extend(y);
                } else { let y = t.finish(); play.lock().unwrap().extend(y); now = None; }
            },
            Err(RecvTimeoutError::Timeout) => {}
            Err(_) => { sys::kill(&mut child); return Err(std::io::Error::other("stopped")); }
        }
    }
    drop(stdin); std::thread::sleep(Duration::from_millis(200)); sys::kill(&mut child); Ok(())
}

/// Audio still to play, in ms, below which the next sentence starts synthesis. One sentence is synthesized at a time (VRAM and the worker are shared), but it starts while the current one is still playing.
const PREFETCH_MS: u32 = 1000;
const FOREIGN_REPLY: [&str; 6] = ["en", "zh", "de", "ja", "fr", "ko"];
/// The Piper worker is a separate process (GPL-3.0 code, kept out of this binary). Its frames arrive on a channel so that a stall can be timed out.
const PIPER_TIMEOUT_MS: u64 = 8000;
/// The first sentence of a new worker: the models are read from disk then.
const PIPER_FIRST_TIMEOUT_MS: u64 = 40000;
/** `used`: the voices this worker has already spoken with; a voice loads its model at its first sentence. */
struct Piper { child: std::process::Child, stdin: std::process::ChildStdin, frames: Receiver<(u32, i32, Vec<f32>)>, ready: bool, used: std::collections::HashSet<String> }
/// A worker never outlives the speech loop: when the loop ends, its process tree is ended too.
impl Drop for Piper { fn drop(&mut self) { sys::kill(&mut self.child); } }

/// One sentence with a Piper voice of the registry, at 48 kHz mono. A failure or a stall stops the worker; the next sentence starts a new one.
fn piper_sentence(s: &Arc<Shared>, piper: &mut Option<Piper>, id: u32, text: &str, voice: &str) -> Result<Vec<f32>, String> {
    worker_sentence(s, piper, piper_start, (PIPER_FIRST_TIMEOUT_MS, PIPER_TIMEOUT_MS), id, text, voice)
}

fn piper_start(s: &Shared) -> std::io::Result<std::process::Child> { worker(s, "piper_worker.py") }

/// "Giọng của tôi": the owner's voice for English. Its worker starts only when that switch is on; its models load with the first sentence.
const CLONE_FIRST_TIMEOUT_MS: u64 = 40000;
const CLONE_TIMEOUT_MS: u64 = 20000;
fn clone_start(s: &Shared) -> std::io::Result<std::process::Child> {
    let py = s.root.join("data/clone-env/Scripts/python.exe");
    if !py.is_file() { return Err(std::io::Error::new(std::io::ErrorKind::NotFound, "no clone-env")); }
    let err = std::fs::File::create(s.root.join("data/cloning_worker.log"))?;
    let mut c = std::process::Command::new(py);
    c.args(["-X", "utf8"]).arg(s.root.join("workers/cloning_worker.py")).stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::piped()).stderr(err);
    sys::spawn(&mut c)
}

/// Starts a worker process into `piper` unless one is already running. Its models load in the background; its ready frame is read later.
fn start_worker(s: &Arc<Shared>, piper: &mut Option<Piper>, start: fn(&Shared) -> std::io::Result<std::process::Child>) -> Result<(), String> {
    if piper.is_some() { return Ok(()); }
    let mut child = start(s).map_err(|e| e.to_string())?;
    let stdin = child.stdin.take().unwrap(); let mut out = BufReader::new(child.stdout.take().unwrap());
    let (tx, frames) = channel();
    std::thread::spawn(move || while let Ok(f) = read_frame(&mut out) { if tx.send(f).is_err() { break; } });
    *piper = Some(Piper { child, stdin, frames, ready: false, used: Default::default() });
    Ok(())
}

/// One sentence from a worker process. The worker may have been started early; until its ready frame arrives the longer wait applies.
fn worker_sentence(s: &Arc<Shared>, piper: &mut Option<Piper>, start: fn(&Shared) -> std::io::Result<std::process::Child>, (first, steady): (u64, u64), id: u32, text: &str, voice: &str) -> Result<Vec<f32>, String> {
    let r = (|| -> Result<Vec<f32>, String> {
        start_worker(s, piper, start)?;
        let p = piper.as_mut().unwrap();
        // The first sentence of each voice loads its model, so it gets the long wait too.
        let wait = Duration::from_millis(if p.ready && p.used.contains(voice) { steady } else { first });
        p.used.insert(voice.to_string());
        writeln!(p.stdin, "{}", serde_json::json!({"id": id, "text": text, "voice": voice})).map_err(|e| e.to_string())?;
        p.stdin.flush().map_err(|e| e.to_string())?;
        let mut out = Vec::new();
        loop { match p.frames.recv_timeout(wait) {
            Ok((i, n, a)) if i == id => match n { 0 => return Ok(out), n if n > 0 => out.extend(a), _ => return Err("worker failed".into()) },
            Ok((_, -1, _)) => p.ready = true,
            Ok(_) => {}
            Err(RecvTimeoutError::Timeout) => return Err("timeout".into()),
            Err(RecvTimeoutError::Disconnected) => return Err("worker stopped".into()),
        } }
    })();
    if r.is_err() { if let Some(mut p) = piper.take() { sys::kill(&mut p.child); } }
    r
}

/// Starts the Piper worker once, asks it to try every enabled voice, and keeps the ones that work. The grid and the speaking path read the result; until then no Piper voice is used.
pub fn probe_piper(s: Arc<Shared>) {
    std::thread::spawn(move || {
        let reg = crate::voices::load(&s.root); let names = crate::voices::enabled_ids(&reg);
        let Ok(mut child) = worker(&s, "piper_worker.py") else { *s.piper_ok.lock().unwrap() = Some(Default::default()); return };
        let mut stdin = child.stdin.take().unwrap();
        let _ = writeln!(stdin, "{}", serde_json::json!({"probe": names})); drop(stdin);
        let _ = child.wait();
        let res: std::collections::HashMap<String, String> = std::fs::read(s.root.join("data/piper_probe.json")).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        let ok: std::collections::HashSet<String> = res.iter().filter(|(_, v)| *v == "ok").map(|(k, _)| k.clone()).collect();
        let mut bad: Vec<String> = res.iter().filter(|(_, v)| *v != "ok").map(|(k, v)| format!("{k} ({v})")).collect(); bad.sort();
        let mut good: Vec<&String> = ok.iter().collect(); good.sort();
        s.log(format!("piper_probe ok: {good:?}; not ready: {bad:?}"));
        *s.piper_ok.lock().unwrap() = Some(ok);
        s.edit(|_| {});
    });
}

/// Logs why a foreign sentence uses the system voice, once per language and gender.
fn fallback(s: &Arc<Shared>, logged: &mut std::collections::HashSet<(String, Option<bool>)>, lang: &str, male: Option<bool>, reason: &str) {
    if logged.insert((lang.to_string(), male)) { s.log(crate::voices::line(lang, male, sys::os_voice(lang, male), reason)); }
}

/// Speaks another language with a voice installed in the system. 48 kHz mono.
fn foreign(text: &str, lang: &str, male: Option<bool>) -> Result<Vec<f32>, String> {
    let name = match lang { "en" => "tiếng Anh", "ja" => "tiếng Nhật", "zh" => "tiếng Trung", "ko" => "tiếng Hàn", x => x };
    wav_to_48k(&sys::say(text, lang, male)?.ok_or_else(|| sys::no_voice(name))?).ok_or_else(|| "bad sound data".into())
}

/// 16-bit PCM WAV of any rate to 48 kHz mono floats.
fn wav_to_48k(b: &[u8]) -> Option<Vec<f32>> {
    let u32at = |i: usize| b.get(i..i + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap()) as usize);
    let (mut i, mut ch, mut sr) = (12, 1, 0);
    loop {
        let n = u32at(i + 4)?;
        match b.get(i..i + 4)? {
            b"fmt " => { ch = u16::from_le_bytes(b.get(i + 10..i + 12)?.try_into().ok()?) as usize; sr = u32at(i + 12)?; if b.get(i + 22..i + 24)? != [16, 0] { return None; } }
            b"data" => {
                let x: Vec<f32> = b[i + 8..(i + 8 + n).min(b.len())].chunks_exact(2 * ch.max(1)).map(|c| i16::from_le_bytes([c[0], c[1]]) as f32 / 32768.0).collect();
                if sr == 0 || x.is_empty() { return None; }
                return Some((0..x.len() * 48000 / sr).map(|k| { let p = k as f64 * sr as f64 / 48000.0; let j = p as usize; let f = (p - j as f64) as f32;
                    x[j.min(x.len() - 1)] * (1.0 - f) + x[(j + 1).min(x.len() - 1)] * f }).collect());
            }
            _ => {}
        }
        i += 8 + n + (n & 1);
    }
}

/// Plays the voice on the default device and follows it when it changes or fails.
fn output(s: Arc<Shared>, play: Play) {
    let stop = Arc::new(AtomicBool::new(false));
    { let (s, stop) = (s.clone(), stop.clone()); std::thread::spawn(move || { while !s.quit.load(Relaxed) { std::thread::sleep(Duration::from_millis(50)); } stop.store(true, Relaxed); }); }
    while !s.quit.load(Relaxed) {
        let (s2, p2, stop2) = (s.clone(), play.clone(), stop.clone());
        let r = std::thread::spawn(move || render(&std::env::var("KD_OUT").unwrap_or("default".into()), 30.0, false, &stop2, move |b| {
            // Loudness is heard as a curve, so half way on the knob is about half as loud.
            let g = (s2.loud.load(Relaxed) as f32 / 100.0).powi(2); let mut q = p2.lock().unwrap(); let busy = !q.is_empty();
            for f in b.chunks_exact_mut(2) { let v = q.pop_front().unwrap_or(0.0) * g; f[0] = v; f[1] = v; }
            if s2.speaking.swap(busy, Relaxed) && !busy { *s2.spoke_at.lock().unwrap() = Some(Instant::now()); }
        })).join();
        s.speaking.store(false, Relaxed);
        if r.is_err() { s.log("output device lost, reopening"); std::thread::sleep(Duration::from_millis(500)); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn english_reply_becomes_sound_and_missing_voice_is_explained() {
        let a = foreign("Thank you, we will send the report tomorrow.", "en", None).expect("the system ships an English voice");
        let sec = a.len() as f32 / 48000.0; let rms = (a.iter().map(|v| v * v).sum::<f32>() / a.len() as f32).sqrt();
        assert!((1.5..6.0).contains(&sec) && rms > 0.01, "{sec}s {rms}");
        assert!(foreign("x", "xx", None).unwrap_err().contains("Cài đặt"));
    }
}
