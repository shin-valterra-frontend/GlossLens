//! Sound out: voice queue -> voice worker -> speakers, and ducking of every other app meanwhile.
use crate::{listen::{read_frame, worker}, state::*};
use mixer::{ramp_gain, render, Tempo};
use std::collections::VecDeque;
use std::io::{BufReader, Write};
use std::sync::{atomic::{AtomicBool, Ordering::*}, mpsc::*, Arc, Mutex};
use std::time::{Duration, Instant};

pub struct Say { pub id: u64, pub text: String, pub end: Instant, pub lang: String }
type Play = Arc<Mutex<VecDeque<f32>>>;

pub fn run(s: Arc<Shared>, rx: Receiver<Say>) {
    let play: Play = Default::default();
    { let (s, p) = (s.clone(), play.clone()); std::thread::spawn(move || output(s, p)); }
    { let s = s.clone(); std::thread::spawn(move || duck(s)); }
    let mut wait = 500;
    while !s.quit.load(Relaxed) {
        if let Err(e) = session(&s, &rx, &play) { s.log(format!("voice worker: {e}")); }
        if !s.quit.load(Relaxed) { std::thread::sleep(Duration::from_millis(wait)); wait = (wait * 2).min(10_000); }
    }
}

fn session(s: &Arc<Shared>, rx: &Receiver<Say>, play: &Play) -> std::io::Result<()> {
    let mut child = worker(s, "tts.py")?;
    let (mut stdin, mut out) = (child.stdin.take().unwrap(), BufReader::new(child.stdout.take().unwrap()));
    let (ftx, frx) = channel();
    std::thread::spawn(move || while let Ok(f) = read_frame(&mut out) { if ftx.send(f).is_err() { break; } });
    let c = &s.cfg;
    let mut queue: VecDeque<Say> = VecDeque::new();
    let mut now: Option<(Say, Tempo, bool)> = None; let mut ready = false;
    while !s.quit.load(Relaxed) {
        while let Ok(x) = rx.try_recv() { queue.push_back(x); }
        if !s.may_speak() {
            if now.take().is_some() { stdin.write_all(b"{\"cancel\": true}\n")?; stdin.flush()?; }
            queue.clear(); play.lock().unwrap().clear();
        }
        // Synthesis is faster than speech: start the next sentence just before this one ends, so its speed is decided late.
        let left = play.lock().unwrap().len() as u32 / 48;
        // With a microphone the app deafens itself while it speaks, so it waits for a pause instead of cutting people off.
        let polite = !s.mic.load(Relaxed) || s.heard_at.lock().unwrap().is_none_or(|t| t.elapsed() > Duration::from_millis(1100));
        if ready && now.is_none() && left < 350 && polite { if let Some(x) = queue.pop_front() {
            let age = x.end.elapsed().as_millis() as u32 + left;
            let age = if x.lang == "vi" { age } else { 0 }; // an answer is never dropped
            match tts::decide(age, queue.len(), c.tts_queue.max_age_ms, c.tts_queue.tempo_max) {
                tts::Decision::DropAudioKeepSub => { s.log(format!("voice {} dropped, age {age}ms", x.id)); s.edit(|t| if t.id == x.id { t.skipped = true }); }
                tts::Decision::Speak { .. } if x.lang != "vi" => match foreign(&x.text, &x.lang) {
                    Ok(a) => { s.log(format!("reply {} in {}, {} ms of sound", x.id, x.lang, a.len() / 48)); play.lock().unwrap().extend(a); }
                    Err(e) => { s.log(format!("reply voice: {e}")); s.edit(|t| { t.vi.clear(); t.status = e }); }
                },
                tts::Decision::Speak { tempo } => {
                    let name = s.prefs.lock().unwrap().voice.clone(); let v = c.tts_voice.voices.iter().find(|v| v.name == name).unwrap();
                    let prec = match v.precision.unwrap_or(c.tts_voice.precision) { config::Precision::Int8 => "int8", config::Precision::Fp32 => "fp32" };
                    s.log(format!("voice {} start, age {age}ms, tempo {tempo:.2}, waiting {}", x.id, queue.len()));
                    writeln!(stdin, "{}", serde_json::json!({"id": x.id as u32, "text": x.text, "voice": v.name, "precision": prec}))?; stdin.flush()?;
                    now = Some((x, Tempo::new(tempo), false));
                }
            }
        } }
        if now.is_none() && queue.is_empty() && play.lock().unwrap().is_empty() && !s.speaking.load(Relaxed) { if s.sampling.swap(false, Relaxed) { s.edit(|_| {}); } }
        match frx.recv_timeout(Duration::from_millis(15)) {
            Ok((_, -1, _)) => { ready = true; s.log("voice ready"); }
            Ok((id, n, a)) => if let Some((x, t, heard)) = now.as_mut().filter(|x| x.0.id as u32 == id) {
                if n > 0 {
                    if !*heard { *heard = true; s.log(format!("voice {id} first audio, +{}ms from end of speech", x.end.elapsed().as_millis())); }
                    let y = t.push(&a); play.lock().unwrap().extend(y);
                } else { let y = t.finish(); play.lock().unwrap().extend(y); now = None; }
            },
            Err(RecvTimeoutError::Timeout) => {}
            Err(_) => { let _ = child.kill(); return Err(std::io::Error::other("stopped")); }
        }
    }
    drop(stdin); std::thread::sleep(Duration::from_millis(200)); let _ = child.kill(); Ok(())
}

/// Speaks another language with a voice installed in Windows. 48 kHz mono.
fn foreign(text: &str, lang: &str) -> Result<Vec<f32>, String> {
    use windows::{core::HSTRING, Media::SpeechSynthesis::*, Storage::Streams::DataReader};
    let name = match lang { "en" => "tiếng Anh", "ja" => "tiếng Nhật", "zh" => "tiếng Trung", "ko" => "tiếng Hàn", x => x };
    let go = || -> windows::core::Result<Option<Vec<u8>>> {
        let s = SpeechSynthesizer::new()?;
        let Some(v) = SpeechSynthesizer::AllVoices()?.into_iter().find(|v| v.Language().is_ok_and(|l| l.to_string().starts_with(lang))) else { return Ok(None) };
        s.SetVoice(&v)?; let st = s.SynthesizeTextToStreamAsync(&HSTRING::from(text))?.join()?; let n = st.Size()? as u32;
        let r = DataReader::CreateDataReader(&st.GetInputStreamAt(0)?)?; r.LoadAsync(n)?.join()?; let mut b = vec![0; n as usize]; r.ReadBytes(&mut b)?; Ok(Some(b))
    };
    let b = go().map_err(|e| e.to_string())?.ok_or_else(|| format!("Windows chưa có giọng {name}. Thêm trong Cài đặt, mục Ngôn ngữ"))?;
    wav_to_48k(&b).ok_or_else(|| "bad sound data".into())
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
        let r = std::thread::spawn(move || render(&std::env::var("KD_OUT").unwrap_or("default".into()), 30.0, false, &stop2, |b| {
            let mut q = p2.lock().unwrap(); let busy = !q.is_empty();
            for f in b.chunks_exact_mut(2) { let v = q.pop_front().unwrap_or(0.0); f[0] = v; f[1] = v; }
            if s2.speaking.swap(busy, Relaxed) && !busy { *s2.spoke_at.lock().unwrap() = Some(Instant::now()); }
        })).join();
        s.speaking.store(false, Relaxed);
        if r.is_err() { s.log("output device lost, reopening"); std::thread::sleep(Duration::from_millis(500)); }
    }
}

/// Lowers every other app together while the voice speaks. PC audio only: a microphone hears nothing from them.
fn duck(s: Arc<Shared>) {
    audio_capture::com();
    let only = std::env::var("KD_DUCK_PID").ok().and_then(|p| p.parse().ok());
    let mut d = match audio_capture::Ducker::new(s.root.join("data/duck.journal"), only) { Ok(d) => d, Err(e) => { s.log(format!("ducking off: {e}")); return; } };
    let a = &s.cfg.audio; let (mut from, mut to, mut cur, mut t0, mut last) = (0.0f32, 0.0f32, 0.0f32, Instant::now(), Instant::now());
    loop {
        let quit = s.quit.load(Relaxed);
        // A short hold bridges the gap between two sentences.
        let talk = s.speaking.load(Relaxed) || s.spoke_at.lock().unwrap().is_some_and(|t| t.elapsed() < Duration::from_millis(250));
        let want = if quit || !s.on.load(Relaxed) || s.mic.load(Relaxed) { 0.0 }
            else if s.mode.load(Relaxed) == SILENT { a.mute_db } else if s.voice_on() && talk { if s.deep.load(Relaxed) { a.mute_db } else { a.duck_db } } else { 0.0 };
        if want != to { from = cur; to = want; t0 = Instant::now(); s.log(format!("duck to {to} dB")); }
        let dur = if to < from { a.duck_attack_ms } else { a.duck_release_ms };
        let g = ramp_gain(from, to, dur, t0.elapsed().as_millis() as u32); let db = 20.0 * g.log10();
        if (db - cur).abs() > 0.01 || (cur < 0.0 && last.elapsed() > Duration::from_millis(100)) {
            s.command_gain(g); if let Err(e) = d.set_gain(g) { s.log(format!("duck: {e}")); }
            cur = db; last = Instant::now();
        }
        if quit && cur > -0.01 { return; }
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn english_reply_becomes_sound_and_missing_voice_is_explained() {
        let a = foreign("Thank you, we will send the report tomorrow.", "en").expect("Windows ships an English voice");
        let sec = a.len() as f32 / 48000.0; let rms = (a.iter().map(|v| v * v).sum::<f32>() / a.len() as f32).sqrt();
        assert!((1.5..6.0).contains(&sec) && rms > 0.01, "{sec}s {rms}");
        assert!(foreign("x", "xx").unwrap_err().contains("Cài đặt"));
    }
}
