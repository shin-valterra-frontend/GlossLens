//! What the glass is doing: listening to sound or reading what lies under it. Only one of the two works at a time.
use crate::state::Shared;
use std::sync::{atomic::{AtomicBool, Ordering::*}, Mutex};
use std::time::{Duration, Instant};

/// Listening keeps its models ready for this long after the switch, so that a short look at a page costs nothing. Then it gives the memory back.
const REST: Duration = Duration::from_secs(60);

#[derive(Default)]
pub struct ModeController { reading: AtomicBool, /** translating sound was on before the switch */ resume: AtomicBool, since: Mutex<Option<Instant>>, /** reading holds still */ pub paused: AtomicBool }
impl ModeController {
    pub fn reading(&self) -> bool { self.reading.load(Relaxed) }
    /// The listening workers may leave the memory.
    pub fn resting(&self) -> bool { self.reading() && self.since.lock().unwrap().is_some_and(|t| t.elapsed() > REST) }
    /// Goes to the other mode. Sound stops at once: with `on` false nothing is recognised and the voice falls silent.
    pub fn switch(&self, s: &Shared) -> bool {
        let r = !self.reading.fetch_xor(true, Relaxed);
        if r { self.resume.store(s.on.swap(false, Relaxed), Relaxed); self.paused.store(false, Relaxed); *self.since.lock().unwrap() = Some(Instant::now()); }
        else { *self.since.lock().unwrap() = None; s.sampling.store(false, Relaxed); s.on.store(self.resume.load(Relaxed), Relaxed); }
        s.cues.lock().unwrap().clear(); s.patches.lock().unwrap().clear(); s.edit(|t| *t = Default::default()); s.write_live(); s.log(format!("mode={}", if r { "reading" } else { "listening" })); r
    }
}
