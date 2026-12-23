//! GlossLens: live Vietnamese subtitles and voice for anything the PC plays, or for a microphone.
#![windows_subsystem = "windows"]
mod listen;
mod speak;
mod state;
mod ui;
use state::*;
use std::sync::{atomic::Ordering::*, mpsc::channel, Arc};
use winit::event_loop::EventLoop;

fn root() -> std::path::PathBuf {
    let exe = std::env::current_exe().unwrap();
    exe.ancestors().find(|p| p.join("runtime.toml").is_file()).map(|p| p.to_path_buf()).unwrap_or_else(|| std::env::current_dir().unwrap())
}

fn hotkeys(p: winit::event_loop::EventLoopProxy<Wake>) {
    use windows::Win32::UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*};
    let keys = [('1', Wake::Mode(SUB)), ('2', Wake::Mode(VOICE)), ('3', Wake::Mode(SILENT)), ('D', Wake::Toggle), ('M', Wake::Duck), ('S', Wake::Source)];
    std::thread::spawn(move || unsafe {
        for (i, k) in keys.iter().enumerate() { let _ = RegisterHotKey(None, i as i32, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, k.0 as u32); }
        let mut m = MSG::default();
        while GetMessageW(&mut m, None, 0, 0).as_bool() { if m.message == WM_HOTKEY { let _ = p.send_event(keys[m.wParam.0].1); } }
    });
}

/// Only one copy may run: two would duck each other's voice. A copy that is still closing gets a few seconds to finish.
fn already_running() -> bool {
    use windows::{core::w, Win32::{Foundation::*, System::Threading::CreateMutexW, UI::WindowsAndMessaging::{FindWindowW, IsWindowVisible, SetForegroundWindow}}};
    for _ in 0..100 { unsafe {
        let Ok(h) = CreateMutexW(None, true, w!("Local\\KinhDichRealTime")) else { return false };
        if GetLastError() != ERROR_ALREADY_EXISTS { return false; }   // the handle is kept until the process ends
        let _ = CloseHandle(h);
        if let Some(w) = FindWindowW(None, w!("GlossLens")).ok().filter(|w| IsWindowVisible(*w).as_bool()) { let _ = SetForegroundWindow(w); return true; }
        std::thread::sleep(std::time::Duration::from_millis(100));
    } }
    true
}

/// A second tiny process that waits for the app to end, however it ends, and gives every app its volume back.
fn guard(root: &std::path::Path, pid: u32) {
    use windows::Win32::System::Threading::*;
    unsafe { if let Ok(h) = OpenProcess(PROCESS_SYNCHRONIZE, false, pid) { WaitForSingleObject(h, INFINITE); } }
    let j = root.join("data/duck.journal"); if !j.exists() { return; }
    audio_capture::com(); drop(audio_capture::Ducker::new(j, Some(0)));
}

fn main() {
    let root = root(); let args: Vec<String> = std::env::args().collect();
    if let Some(p) = args.iter().position(|a| a == "--guard").and_then(|i| args.get(i + 1)?.parse().ok()) { return guard(&root, p); }
    let ui_only = std::env::var_os("KD_UI_ONLY").is_some();     // tests of the window alone, beside a copy that is in use: no models, no sound
    if !ui_only && already_running() { return; }
    if let Ok(e) = std::env::current_exe() { let _ = std::process::Command::new(e).args(["--guard", &std::process::id().to_string()]).spawn(); }
    let cfg = config::Runtime::parse(&std::fs::read_to_string(root.join("runtime.toml")).expect("runtime.toml")).expect("runtime.toml");
    let tokens = glass_tokens::Tokens::parse(&std::fs::read_to_string(root.join("glass.tokens.toml")).expect("glass.tokens.toml")).expect("glass.tokens.toml");
    let el = EventLoop::<Wake>::with_user_event().build().unwrap();
    let s = Arc::new(Shared::new(root, cfg, el.create_proxy()));
    let old = std::panic::take_hook(); let s2 = s.clone();
    std::panic::set_hook(Box::new(move |i| { s2.log(format!("panic: {i}")); old(i); }));
    if !ui_only { hotkeys(el.create_proxy()); } overlay::text::load_fonts(&s.root.join("assets/fonts")); s.write_live();
    let (tx, rx) = channel(); let tx2 = tx.clone();
    { let s = s.clone(); std::thread::spawn(move || s.pager()); }
    let a = { let s = s.clone(); std::thread::spawn(move || if !ui_only { listen::run(s, tx) }) };
    let b = { let s = s.clone(); std::thread::spawn(move || if !ui_only { speak::run(s, rx) }) };
    // For tests: KD_PANEL=1 opens the gallery, KD_AUTO=on starts translating at once, KD_EXIT=<seconds> quits by itself and ignores the mouse.
    if std::env::var("KD_AUTO").is_ok() { let _ = el.create_proxy().send_event(Wake::Toggle); }
    if std::env::var("KD_SOURCE").is_ok_and(|v| v == "mic") { s.mic.store(true, Relaxed); s.write_live(); }
    if std::env::var_os("KD_PANEL").is_some() { let _ = el.create_proxy().send_event(Wake::Panel); }
    if let Some(t) = std::env::var("KD_EXIT").ok().and_then(|v| v.parse().ok()) {
        let p = el.create_proxy(); std::thread::spawn(move || { std::thread::sleep(std::time::Duration::from_secs(t)); let _ = p.send_event(Wake::Quit); });
    }
    el.run_app(&mut ui::Ui::new(s.clone(), tokens, tx2)).unwrap();
    s.quit.store(true, Relaxed); s.on.store(false, Relaxed);
    let _ = (a.join(), b.join());
    std::thread::sleep(std::time::Duration::from_millis(400)); // lets the ducker give volumes back
    s.log("bye");
}
