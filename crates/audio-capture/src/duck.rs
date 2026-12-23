//! Ducks every other app by the same ratio, so one inverse gain is valid for the whole capture.
//! Windows remembers per-app volume, so a crash while ducked would leave the user's browser
//! quiet for good. Original volumes are therefore written to a journal BEFORE they are lowered.
use std::{collections::HashMap, fs, io::Write, path::PathBuf};
use windows::core::{Interface, Result, PWSTR};
use windows::Win32::Media::Audio::*;
use windows::Win32::System::Com::*;

struct Entry { vol: ISimpleAudioVolume, id: String, original: f32, last_set: f32 }

/// Not `Send`: keep it on one COM thread. Dropping it restores every volume.
pub struct Ducker {
    journal: PathBuf,
    only_pid: Option<u32>,
    gain: f32,
    live: HashMap<String, Entry>,
    /// Session id -> [original, value being set, value before it] left by a crashed run,
    /// for apps not seen again yet. Two values, because the crash can land between
    /// writing the journal and changing the volume.
    pending: HashMap<String, [f32; 3]>,
    written: String,
}

fn take(p: PWSTR) -> String { unsafe {
    let s = p.to_string().unwrap_or_default();
    CoTaskMemFree(Some(p.0 as *const _));
    s
}}

impl Ducker {
    /// Restores anything a crashed run left behind. `only_pid` limits ducking to one app.
    pub fn new(journal: PathBuf, only_pid: Option<u32>) -> Result<Self> {
        let pending = fs::read_to_string(&journal).unwrap_or_default().lines().filter_map(|l| {
            let mut f = l.splitn(4, '\t');
            let v = [f.next()?.parse().ok()?, f.next()?.parse().ok()?, f.next()?.parse().ok()?];
            Some((f.next()?.to_string(), v))
        }).collect();
        let mut d = Self { journal, only_pid, gain: 1.0, live: HashMap::new(), pending, written: "?".into() };
        d.refresh()?;
        Ok(d)
    }

    pub fn pending(&self) -> usize { self.pending.len() }

    /// Common gain for all other apps, 0 < g <= 1. ASR input must be multiplied by 1/g.
    pub fn set_gain(&mut self, g: f32) -> Result<()> {
        self.gain = g.clamp(1e-4, 1.0);
        self.refresh()
    }

    /// Picks up new sessions and slider moves made by the user. Call about every 100 ms.
    pub fn refresh(&mut self) -> Result<()> { unsafe {
        let en: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let devs = en.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        let mut seen = HashMap::new();
        for i in 0..devs.GetCount()? {
            let m: IAudioSessionManager2 = devs.Item(i)?.Activate(CLSCTX_ALL, None)?;
            let list = m.GetSessionEnumerator()?;
            for k in 0..list.GetCount()? {
                let s: IAudioSessionControl2 = list.GetSession(k)?.cast()?;
                let pid = s.GetProcessId().unwrap_or(0);
                if pid == std::process::id() || s.GetState()? == AudioSessionStateExpired { continue; }
                let (id, inst) = (take(s.GetSessionIdentifier()?), take(s.GetSessionInstanceIdentifier()?));
                let vol: ISimpleAudioVolume = s.cast()?;
                if let Some([orig, a, b]) = self.pending.remove(&id) {
                    // Only undo our own value; if the user already changed it, keep theirs.
                    let cur = vol.GetMasterVolume()?;
                    if (cur - a).abs() < 0.005 || (cur - b).abs() < 0.005 { vol.SetMasterVolume(orig, std::ptr::null())?; }
                }
                if self.only_pid.is_some_and(|p| p != pid) { continue; } // system sounds are ducked too
                let cur = vol.GetMasterVolume()?;
                let mut e = self.live.remove(&inst).unwrap_or(Entry { vol, id, original: cur, last_set: cur });
                // The user moved the slider while ducked: that is the level they want to hear now.
                if (cur - e.last_set).abs() > 0.005 { e.original = (cur / self.gain).min(1.0); }
                seen.insert(inst, e);
            }
        }
        self.live = seen; // sessions that ended are forgotten
        self.write_journal();
        for e in self.live.values_mut() {
            let v = e.original * self.gain;
            if (v - e.last_set).abs() > 1e-6 { e.vol.SetMasterVolume(v, std::ptr::null())?; e.last_set = v; }
        }
        Ok(())
    }}

    fn write_journal(&mut self) {
        let mut out = String::new();
        for (id, [o, a, b]) in &self.pending { out += &format!("{o}\t{a}\t{b}\t{id}\n"); }
        if self.gain < 1.0 { for e in self.live.values() { out += &format!("{}\t{}\t{}\t{}\n", e.original, e.original * self.gain, e.last_set, e.id); } }
        if out == self.written { return; }
        self.written = out.clone();
        if out.is_empty() { let _ = fs::remove_file(&self.journal); return; }
        let tmp = self.journal.with_extension("tmp");
        let save = || { let mut f = fs::File::create(&tmp)?; f.write_all(out.as_bytes())?; f.sync_all() };
        if save().is_ok() { let _ = fs::rename(&tmp, &self.journal); }
    }
}

impl Drop for Ducker {
    fn drop(&mut self) { let _ = self.set_gain(1.0); }
}
