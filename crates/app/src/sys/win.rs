//! Windows side of `sys`.
use super::Point;
use crate::state::*;
use mixer::ramp_gain;
use std::{path::Path, process::{Child, Command}, sync::{atomic::Ordering::*, Arc}, time::{Duration, Instant}};
use winit::{event_loop::{EventLoop, EventLoopProxy}, window::{Window, WindowAttributes}};

/// Whether the reading mode works here.
pub const CAN_READ: bool = true;
pub const CAN_DUCK: bool = true; pub const NO_DUCK: &str = "";
pub const CONTRAST_ON: &str = "Windows đang bật tương phản cao nên nền luôn tối đặc";
/// Python of an installed copy, and the one used for development.
pub const PYTHON: (&str, &str) = ("python/python.exe", "python");

pub fn event_loop() -> EventLoop<Wake> { EventLoop::with_user_event().build().unwrap() }
pub fn attributes(a: WindowAttributes) -> WindowAttributes { use winit::platform::windows::WindowAttributesExtWindows; a.with_no_redirection_bitmap(true).with_undecorated_shadow(false) }
/// Finishing touches on the new window.
pub fn dress(win: &Window, s: &Shared) {
    use overlay::live::*; use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let h = match win.window_handle().unwrap().as_raw() { RawWindowHandle::Win32(h) => windows::Win32::Foundation::HWND(h.hwnd.get() as *mut _), _ => unreachable!() };
        if std::env::var_os("KD_FRAME").is_none() { let ok = no_frame(h); s.log(format!("outline removed: {ok}")); }
        if std::env::var_os("KD_NOGLASS").is_none() && !hide_from_capture(h, true) { s.log("cannot hide from capture"); }
}
pub fn scaled(_: f64) {}
/// Where the pointer is and whether its main button is down.
pub fn pointer() -> (Point, bool) {
    use windows::Win32::{Foundation::POINT, UI::{Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON}, WindowsAndMessaging::GetCursorPos}};
    let mut p = POINT::default(); let _ = unsafe { GetCursorPos(&mut p) }; (Point { x: p.x, y: p.y }, unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) } < 0)
}

pub fn hotkeys(p: EventLoopProxy<Wake>) {
    use windows::Win32::UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*};
    let keys = [('1', Wake::Mode(SUB)), ('2', Wake::Mode(VOICE)), ('3', Wake::Mode(SILENT)), ('D', Wake::Toggle), ('M', Wake::Duck), ('S', Wake::Source), ('R', Wake::Reading)];
    std::thread::spawn(move || unsafe {
        for (i, k) in keys.iter().enumerate() { let _ = RegisterHotKey(None, i as i32, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, k.0 as u32); }
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() { if m.message == WM_HOTKEY { let _ = p.send_event(keys[m.wParam.0].1); } }
    });
}

/// Only one copy may run: two would duck each other's voice. A copy that is still closing gets a few seconds to finish.
pub fn already_running(_: &Path) -> bool {
    use windows::{core::w, Win32::{Foundation::*, System::Threading::CreateMutexW, UI::WindowsAndMessaging::{FindWindowW, IsWindowVisible, SetForegroundWindow}}};
    for _ in 0..100 { unsafe {
        let Ok(h) = CreateMutexW(None, true, w!("Local\\GlossLens")) else { return false };
        if GetLastError() != ERROR_ALREADY_EXISTS { return false; }   // the handle is kept until the process ends
        let _ = CloseHandle(h);
        if let Some(w) = FindWindowW(None, w!("GlossLens")).ok().filter(|w| IsWindowVisible(*w).as_bool()) { let _ = SetForegroundWindow(w); return true; }
        std::thread::sleep(std::time::Duration::from_millis(100));
    } }
    true
}

pub fn start_guard() {
    if let Ok(e) = std::env::current_exe() { let _ = std::process::Command::new(e).args(["--guard", &std::process::id().to_string()]).spawn(); }
}
/// A second tiny process that waits for the app to end, however it ends, and gives every app its volume back.
pub fn guard(root: &Path, pid: u32) {
    use windows::Win32::System::Threading::*;
    unsafe { if let Ok(h) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) { WaitForSingleObject(h, INFINITE); } }
    let j = root.join("data/duck.journal"); if !j.exists() { return; }
    audio_capture::com(); drop(audio_capture::Ducker::new(j, Some(0)));
}

pub fn spawn(c: &mut Command) -> std::io::Result<Child> {
    use std::os::windows::process::CommandExt; let c = c.creation_flags(0x0800_0000 /* no console window */).spawn()?; die_with_us(&c); Ok(c)
}
/// Ends the process and the processes it started (a venv's python.exe is a launcher for another): taskkill /T first, then the plain kill.
pub fn kill(c: &mut Child) {
    use std::os::windows::process::CommandExt;
    let _ = std::process::Command::new("taskkill").args(["/PID", &c.id().to_string(), "/T", "/F"]).creation_flags(0x0800_0000).status();
    let _ = c.kill();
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

pub fn no_voice(language: &str) -> String { format!("Windows chưa có giọng {language}. Thêm trong Cài đặt, mục Ngôn ngữ") }
/// Reads a sentence with a voice installed in Windows. Gives a WAV file, or nothing when there is no voice for the language.
pub fn say(text: &str, lang: &str, male: Option<bool>) -> Result<Option<Vec<u8>>, String> {
    use windows::{core::HSTRING, Media::SpeechSynthesis::*, Storage::Streams::DataReader};
    let go = || -> windows::core::Result<Option<Vec<u8>>> {
        let s = SpeechSynthesizer::new()?;
        // The voice of the language and, when the speaker's gender is settled, of that gender; a language with one voice uses it whatever the gender.
        let all: Vec<_> = SpeechSynthesizer::AllVoices()?.into_iter().filter(|v| v.Language().is_ok_and(|l| l.to_string().split('-').next() == Some(lang))).collect();
        let want = male.map(|m| if m { VoiceGender::Male } else { VoiceGender::Female });
        let Some(v) = all.iter().find(|v| want.is_some_and(|w| v.Gender().is_ok_and(|g| g == w))).or(all.first()).cloned() else { return Ok(None) };
        s.SetVoice(&v)?; let st = s.SynthesizeTextToStreamAsync(&HSTRING::from(text))?.join()?; let n = st.Size()? as u32;
        let r = DataReader::CreateDataReader(&st.GetInputStreamAt(0)?)?; r.LoadAsync(n)?.join()?; let mut b = vec![0; n as usize]; r.ReadBytes(&mut b)?; Ok(Some(b))
    };
    go().map_err(|e| e.to_string())
}

/// The system's voices as the picker reads them: name, language tag, whether male.
pub fn os_list() -> Vec<crate::voices::OsVoice> {
    use windows::Media::SpeechSynthesis::*;
    let Ok(all) = SpeechSynthesizer::AllVoices() else { return Vec::new() };
    all.into_iter().filter_map(|v| Some((v.DisplayName().ok()?.to_string(), v.Language().ok()?.to_string(), v.Gender().ok().map(|g| g == VoiceGender::Male)))).collect()
}
/// The system voice for this language and gender, by the rule of `voices::pick_os`: a voice of the language only.
pub fn os_voice(lang: &str, male: Option<bool>) -> Option<(String, Option<bool>)> { crate::voices::pick_os(&os_list(), lang, male) }

/// The system's speech voices as text, for the log: name, language, gender.
pub fn voices() -> Vec<String> {
    let go = || -> windows::core::Result<Vec<String>> { Ok(windows::Media::SpeechSynthesis::SpeechSynthesizer::AllVoices()?.into_iter().map(|v| format!("{} · {} · {:?}", v.DisplayName().map(|s| s.to_string()).unwrap_or_default(), v.Language().map(|s| s.to_string()).unwrap_or_default(), v.Gender().ok())).collect()) };
    go().unwrap_or_default()
}

/// Lowers every other app together while the voice speaks. PC audio only: a microphone hears nothing from them.
pub fn duck(s: Arc<Shared>) {
    audio_capture::com();
    let only = std::env::var("KD_DUCK_PID").ok().and_then(|p| p.parse().ok());
    let mut d = match audio_capture::Ducker::new(s.root.join("data/duck.journal"), only) { Ok(d) => d, Err(e) => { s.log(format!("ducking off: {e}")); return; } };
    let a = &s.cfg.audio; let (mut from, mut to, mut cur, mut t0, mut last) = (0.0f32, 0.0f32, 0.0f32, Instant::now(), Instant::now());
    loop {
        let quit = s.quit.load(Relaxed);
        // A short hold bridges the gap between two sentences.
        let talk = s.speaking.load(Relaxed) || s.spoke_at.lock().unwrap().is_some_and(|t| t.elapsed() < Duration::from_millis(250));
        let trying = s.tried_at.lock().unwrap().is_some_and(|t| t.elapsed() < Duration::from_millis(1500)); let level = s.keep().1;
        let want = if quit || s.mic.load(Relaxed) { 0.0 } else if trying { level } else if !s.on.load(Relaxed) { 0.0 }
            else if s.mode.load(Relaxed) == SILENT { a.mute_db } else if s.voice_on() && talk { if s.deep.load(Relaxed) { a.mute_db } else { level } } else { 0.0 };
        if want != to { from = cur; to = want; t0 = Instant::now(); if !trying { s.log(format!("duck to {to:.0} dB")); } }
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
