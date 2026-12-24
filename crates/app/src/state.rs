//! What the threads share. The UI only reads it; every change wakes the window.
use std::collections::VecDeque;
use std::path::PathBuf;
use std::sync::{atomic::{AtomicBool, AtomicU8, Ordering::*}, Mutex};
use std::time::{Duration, Instant};
use winit::event_loop::EventLoopProxy;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wake { Redraw, /** a new picture of the desktop */ Glass, Panel, Toggle, Source, Mode(u8), Duck, /** between listening and reading */ Reading, Quit }

/// 0 subtitles only, 1 subtitles and voice, 2 voice with the original silenced.
pub const SUB: u8 = 0; pub const VOICE: u8 = 1; pub const SILENT: u8 = 2;

#[derive(Default, Clone, PartialEq)]
pub struct Text { pub vi: String, /** phrases the translator thinks matter */ pub ideas: Vec<String>, pub status: String, pub skipped: bool, pub id: u64 }

pub struct Shared {
    pub root: PathBuf, pub cfg: config::Runtime, pub proxy: EventLoopProxy<Wake>,
    pub on: AtomicBool, pub mic: AtomicBool, pub mode: AtomicU8, pub deep: AtomicBool, pub quit: AtomicBool,
    pub asr_ready: AtomicBool, pub speaking: AtomicBool,
    /// A voice sample from the gallery is playing, even if translating is off.
    pub sampling: AtomicBool, /** said once per run that Vietnamese sound is not read out again */ pub told: AtomicBool,
    pub prefs: Mutex<config::Prefs>,
    pub text: Mutex<Text>,
    pub modes: crate::mode::ModeController, /** what lies under the glass, translated */ pub patches: Mutex<Vec<crate::read::Patch>>,
    /// Subtitle screens still to be shown, oldest first.
    pub cues: Mutex<VecDeque<(u64, String, Vec<String>)>>,
    /// The speaker of the last speech heard: whether a man, when settled; None when unknown.
    pub speaker: Mutex<Option<(bool, bool)>>,
    /// The Piper voices the probe found working; None until the probe has run.
    pub piper_ok: Mutex<Option<std::collections::HashSet<String>>>,
    /// Session gain commands with their times, so that captured sound is undone with the gain it was heard at.
    pub gains: Mutex<VecDeque<(Instant, f32)>>,
    pub spoke_at: Mutex<Option<Instant>>, /** when a voice was last asked for by hand */ pub asked_at: Mutex<Option<Instant>>,
    /// Last time someone was heard talking.
    pub heard_at: Mutex<Option<Instant>>,
    /// Last turn of the volume knob: the new level is heard at once, for a moment.
    pub tried_at: Mutex<Option<Instant>>, /** loudness of the voice, 0 to 100, for the sound thread */ pub loud: AtomicU8,
    log: Mutex<std::fs::File>, start: Instant,
}

/// Session volume changes reach the capture about this much later (measured in M0).
const GAIN_LAG: Duration = Duration::from_millis(32);

/// About 18 letters a second, never under a second; faster while more screens wait.
fn reading_time(c: &str, waiting: usize) -> Duration {
    let s = (c.chars().count() as f32 / 18.0).clamp(1.0, 4.5);
    Duration::from_secs_f32(match waiting { 0 | 1 => s, 2 => s * 0.75, _ => (s * 0.55).max(0.7) })
}

#[cfg(test)]
mod tests {
    #[test]
    fn long_cues_stay_longer_and_a_backlog_speeds_up() {
        let (a, b) = ("Đi thôi.", "bạn có thể thay đổi ngôn ngữ\nmà không cần khởi động lại trò chơi.");
        assert!(super::reading_time(a, 0) < super::reading_time(b, 0)); assert!(super::reading_time(b, 4) < super::reading_time(b, 0));
    }
}

impl Shared {
    pub fn new(root: PathBuf, cfg: config::Runtime, proxy: EventLoopProxy<Wake>) -> Self {
        let _ = std::fs::create_dir_all(root.join("data"));
        let log = Mutex::new(std::fs::File::create(root.join("data/app.log")).expect("log file"));
        let mut prefs = config::Prefs::load(&root.join("data/user_prefs.toml"));
        if !cfg.tts_voice.voices.iter().any(|v| v.name == prefs.voice) { prefs.voice = cfg.tts_voice.default.clone(); }
        Self { loud: prefs.loud.into(), prefs: Mutex::new(prefs), sampling: false.into(), told: false.into(), root, cfg, proxy, on: false.into(), mic: false.into(), mode: VOICE.into(), deep: false.into(), quit: false.into(), asr_ready: false.into(),
            speaking: false.into(), text: Default::default(), modes: Default::default(), patches: Default::default(), cues: Default::default(), speaker: Default::default(), piper_ok: Default::default(), gains: Mutex::new([(Instant::now(), 1.0)].into()), spoke_at: Mutex::new(None), asked_at: Mutex::new(None), heard_at: Mutex::new(None), tried_at: Mutex::new(None), log, start: Instant::now() }
    }
    pub fn log(&self, s: impl AsRef<str>) {
        use std::io::Write;
        let _ = writeln!(self.log.lock().unwrap(), "{:9.3} {}", self.start.elapsed().as_secs_f32(), s.as_ref());
    }
    /// What was said never goes into the log file, except in test runs.
    pub fn quote(&self, t: &str) -> String { if std::env::var_os("KD_EXIT").is_some() { format!(" {t}") } else { String::new() } }
    pub fn edit(&self, f: impl FnOnce(&mut Text)) {
        let mut t = self.text.lock().unwrap(); let old = t.clone(); f(&mut t);
        if *t != old { let _ = self.proxy.send_event(Wake::Redraw); }
    }
    /// Shows the queued screens one after another, each for as long as it takes to read. Never drops one.
    pub fn pager(&self) {
        let (mut since, mut need) = (Instant::now(), Duration::ZERO);
        while !self.quit.load(Relaxed) {
            std::thread::sleep(Duration::from_millis(30));
            let (next, left) = { let mut q = self.cues.lock().unwrap(); if since.elapsed() < need { (None, 0) } else { let x = q.pop_front(); (x, q.len()) } };
            if let Some((id, c, ideas)) = next {
                need = reading_time(&c, left); since = Instant::now();
                self.edit(|t| { t.vi = c; t.ideas = ideas; if t.id != id { t.skipped = false; } t.id = id; });
            } else if since.elapsed() > need + Duration::from_secs(6) && need > Duration::ZERO { need = Duration::ZERO; self.edit(|t| { t.vi.clear(); t.status.clear(); }); }
        }
    }
    /// How much of the other sound stays while the voice speaks, in percent, and the same in dB.
    pub fn keep(&self) -> (u8, f32) {
        let a = &self.cfg.audio; match self.prefs.lock().unwrap().keep { None => ((100.0 * 10f32.powf(a.duck_db / 20.0)).round() as u8, a.duck_db),
            Some(k) => (k, if k == 0 { a.mute_db } else { (20.0 * (k as f32 / 100.0).log10()).max(a.mute_db) }) }
    }
    pub fn status(&self, s: &str) { self.edit(|t| t.status = s.into()); }
    pub fn voice_on(&self) -> bool { self.on.load(Relaxed) && self.mode.load(Relaxed) != SUB }
    pub fn may_speak(&self) -> bool { self.sampling.load(Relaxed) || (self.on.load(Relaxed) && (self.mode.load(Relaxed) != SUB || self.mic.load(Relaxed))) }
    pub fn live_file(&self) -> PathBuf { self.root.join("data/live.json") }
    /// Tells the speech worker which way to translate, and whether to mark what matters.
    pub fn write_live(&self) {
        let ideas = { let (style, what, _) = self.prefs.lock().unwrap().marks(false); style != crate::emph::NONE && what[2] };
        let (reply, pair) = { let p = self.prefs.lock().unwrap(); (p.reply.clone(), p.pair) };
        let j = serde_json::json!({ "ideas": ideas, "mic": self.mic.load(Relaxed), "reading": self.modes.reading(), "reply": reply, "pair": pair });
        let _ = std::fs::write(self.live_file(), j.to_string());
    }
    pub fn save_prefs(&self) { self.prefs.lock().unwrap().save(&self.root.join("data/user_prefs.toml")); }
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn command_gain(&self, g: f32) { let mut q = self.gains.lock().unwrap(); q.push_back((Instant::now(), g)); while q.len() > 64 { q.pop_front(); } }
    /// Gain that applied to sound captured now.
    pub fn heard_gain(&self) -> f32 {
        let q = self.gains.lock().unwrap(); let t = Instant::now() - GAIN_LAG;
        q.iter().rev().find(|g| g.0 <= t).or(q.front()).map_or(1.0, |g| g.1)
    }
}
