//! GlossLens: live Vietnamese subtitles and voice for anything the PC plays, or for a microphone.
#![windows_subsystem = "windows"]
mod emph;
mod i18n;
mod listen;
mod mode;
mod read;
mod speak;
mod state;
mod sys;
mod ui;
mod voices;
use state::*;
use std::sync::{atomic::Ordering::*, mpsc::channel, Arc};

fn root() -> std::path::PathBuf {
    let exe = std::env::current_exe().unwrap();
    exe.ancestors().find(|p| p.join("runtime.toml").is_file()).map(|p| p.to_path_buf()).unwrap_or_else(|| std::env::current_dir().unwrap())
}

fn main() {
    let root = root(); let args: Vec<String> = std::env::args().collect();
    if let Some(p) = args.iter().position(|a| a == "--guard").and_then(|i| args.get(i + 1)?.parse().ok()) { return sys::guard(&root, p); }
    let ui_only = std::env::var_os("KD_UI_ONLY").is_some();     // tests of the window alone, beside a copy that is in use: no models, no sound
    if !ui_only && sys::already_running(&root) { return; }
    sys::start_guard();
    let cfg = config::Runtime::parse(&std::fs::read_to_string(root.join("runtime.toml")).expect("runtime.toml")).expect("runtime.toml");
    let tokens = glass_tokens::Tokens::parse(&std::fs::read_to_string(root.join("glass.tokens.toml")).expect("glass.tokens.toml")).expect("glass.tokens.toml");
    let el = sys::event_loop();
    let s = Arc::new(Shared::new(root, cfg, el.create_proxy()));
    let old = std::panic::take_hook(); let s2 = s.clone();
    std::panic::set_hook(Box::new(move |i| { s2.log(format!("panic: {i}")); old(i); }));
    if !ui_only { sys::hotkeys(el.create_proxy()); } overlay::text::load_fonts(&s.root.join("assets/fonts")); s.write_live();
    let (tx, rx) = channel(); let tx2 = tx.clone(); let (page, pages) = channel();
    { let s = s.clone(); std::thread::spawn(move || read::run(s, pages)); }
    { let s = s.clone(); std::thread::spawn(move || s.pager()); }
    let a = { let s = s.clone(); std::thread::spawn(move || if !ui_only { listen::run(s, tx) }) };
    let b = { let s = s.clone(); std::thread::spawn(move || if !ui_only { speak::run(s, rx) }) };
    if !ui_only { speak::probe_piper(s.clone()); }
    // For tests: KD_PANEL=1 opens the gallery, KD_AUTO=on starts translating at once, KD_EXIT=<seconds> quits by itself and ignores the mouse.
    if std::env::var("KD_AUTO").is_ok() { let _ = el.create_proxy().send_event(Wake::Toggle); }
    if std::env::var("KD_SOURCE").is_ok_and(|v| v == "mic") { s.mic.store(true, Relaxed); s.write_live(); }
    if std::env::var_os("KD_READ").is_some() { let _ = el.create_proxy().send_event(Wake::Reading); }
    if std::env::var_os("KD_PANEL").is_some() { let _ = el.create_proxy().send_event(Wake::Panel); }
    if let Some(t) = std::env::var("KD_EXIT").ok().and_then(|v| v.parse().ok()) {
        let p = el.create_proxy(); std::thread::spawn(move || { std::thread::sleep(std::time::Duration::from_secs(t)); let _ = p.send_event(Wake::Quit); });
    }
    el.run_app(&mut ui::Ui::new(s.clone(), tokens, tx2, page)).unwrap();
    s.quit.store(true, Relaxed); s.on.store(false, Relaxed);
    let _ = (a.join(), b.join());
    std::thread::sleep(std::time::Duration::from_millis(400)); // lets the ducker give volumes back
    s.log("bye");
}
