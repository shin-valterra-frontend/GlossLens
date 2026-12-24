//! macOS side of `sys`.
use super::Point;
use crate::state::*;
use objc2::MainThreadMarker;
use objc2_app_kit::{NSEvent, NSView, NSWindowCollectionBehavior};
use objc2_core_graphics::{CGDisplayBounds, CGMainDisplayID};
use std::{path::Path, process::{Child, Command}, sync::atomic::{AtomicU64, Ordering::*}, time::Duration};
use winit::{event_loop::{EventLoop, EventLoopProxy}, window::{Window, WindowAttributes}};

/// macOS has no volume for each app, so the original sound keeps its level.
/// Whether the reading mode works here.
pub const CAN_READ: bool = false;
pub const CAN_DUCK: bool = false; pub const NO_DUCK: &str = "Bản cho Mac chưa hạ được tiếng gốc";
pub const CONTRAST_ON: &str = "macOS đang bật tăng tương phản nên nền luôn tối đặc";
/// Python of an installed copy, and the one used for development.
pub const PYTHON: (&str, &str) = ("python/bin/python3", "python3");

/// Without a Dock icon, and without taking the keyboard from the app in front.
pub fn event_loop() -> EventLoop<Wake> {
    use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
    let mut b = EventLoop::with_user_event(); b.with_activation_policy(ActivationPolicy::Accessory).with_activate_ignoring_other_apps(false).with_default_menu(false); b.build().unwrap()
}
pub fn attributes(a: WindowAttributes) -> WindowAttributes { use winit::platform::macos::WindowAttributesExtMacOS; a.with_has_shadow(false).with_accepts_first_mouse(true) }
/// Shows the window on every desktop, over full-screen videos too, and asks once for permission to see the screen.
pub fn dress(win: &Window, s: &Shared) {
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    scaled(win.scale_factor());
    if let RawWindowHandle::AppKit(h) = win.window_handle().unwrap().as_raw() { let v: &NSView = unsafe { h.ns_view.cast().as_ref() };
        if let Some(w) = v.window() { w.setCollectionBehavior(NSWindowCollectionBehavior::CanJoinAllSpaces | NSWindowCollectionBehavior::FullScreenAuxiliary | NSWindowCollectionBehavior::Stationary | NSWindowCollectionBehavior::IgnoresCycle); } }
    let ask = std::env::var_os("KD_EXIT").is_none(); s.log(format!("may see the screen: {}, main thread: {}", audio_capture::may_capture(ask), MainThreadMarker::new().is_some()));
}
static SCALE: AtomicU64 = AtomicU64::new(0);
/// The window's pixels for each point; pointer positions are given in these pixels.
pub fn scaled(d: f64) { SCALE.store(d.to_bits(), Relaxed); }
/// Where the pointer is and whether its main button is down.
pub fn pointer() -> (Point, bool) {
    let (p, d) = (NSEvent::mouseLocation(), f64::from_bits(SCALE.load(Relaxed))); let top = CGDisplayBounds(CGMainDisplayID()).size.height;      // macOS counts from the bottom
    (Point { x: (p.x * d).round() as i32, y: ((top - p.y) * d).round() as i32 }, NSEvent::pressedMouseButtons() & 1 != 0)
}

pub fn hotkeys(p: EventLoopProxy<Wake>) {
    use global_hotkey::{hotkey::{Code::*, HotKey, Modifiers}, GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
    let Ok(m) = GlobalHotKeyManager::new() else { return };
    let keys: Vec<(u32, Wake)> = [(Digit1, Wake::Mode(SUB)), (Digit2, Wake::Mode(VOICE)), (Digit3, Wake::Mode(SILENT)), (KeyD, Wake::Toggle), (KeyM, Wake::Duck), (KeyS, Wake::Source)].into_iter()
        .map(|(c, w)| { let k = HotKey::new(Some(Modifiers::CONTROL | Modifiers::ALT), c); let _ = m.register(k); (k.id(), w) }).collect();
    std::mem::forget(m);        // lives as long as the app
    std::thread::spawn(move || while let Ok(e) = GlobalHotKeyEvent::receiver().recv() { if e.state == HotKeyState::Pressed { if let Some(k) = keys.iter().find(|k| k.0 == e.id) { let _ = p.send_event(k.1); } } });
}

/// Only one copy may run. A copy that is still closing gets a few seconds to finish.
pub fn already_running(root: &Path) -> bool {
    let _ = std::fs::create_dir_all(root.join("data")); let Ok(f) = std::fs::File::create(root.join("data/app.lock")) else { return false };
    for _ in 0..30 { if f.try_lock().is_ok() { std::mem::forget(f); return false; } std::thread::sleep(Duration::from_millis(100)); }
    true
}
// Nothing outside the app is changed, so there is nothing to put back after a crash.
pub fn start_guard() {}
pub fn guard(_: &Path, _: u32) {}
pub fn duck(_: std::sync::Arc<Shared>) {}

/// Each worker leads its own group, so that what it starts ends with it. A worker ends by itself when the app is gone, because its input closes.
pub fn spawn(c: &mut Command) -> std::io::Result<Child> { use std::os::unix::process::CommandExt; c.process_group(0).spawn() }
pub fn kill(c: &mut Child) { unsafe { libc::killpg(c.id() as i32, libc::SIGKILL); } let _ = c.wait(); }

pub fn no_voice(language: &str) -> String { format!("macOS chưa có giọng {language}. Thêm trong Cài đặt hệ thống, mục Trợ năng, Nội dung được đọc") }
/// Reads a sentence with a voice installed in macOS. Gives a WAV file, or nothing when there is no voice for the language.
/// The system's speech voices as text, for the log. Not read on the Mac yet.
pub fn voices() -> Vec<String> { Vec::new() }
/// The system voice for the fallback log. Not read on the Mac yet.
pub fn os_voice(_lang: &str, _male: Option<bool>) -> Option<(String, Option<bool>)> { None }
/// The system voices for the picker. Not read on the Mac yet.
pub fn os_list() -> Vec<crate::voices::OsVoice> { Vec::new() }

pub fn say(text: &str, lang: &str, _male: Option<bool>) -> Result<Option<Vec<u8>>, String> {
    let e = |e: std::io::Error| e.to_string(); let list = Command::new("/usr/bin/say").args(["-v", "?"]).output().map_err(e)?;
    let Some(v) = pick(&String::from_utf8_lossy(&list.stdout), lang) else { return Ok(None) };
    let f = std::env::temp_dir().join(format!("glosslens-{}.wav", std::process::id()));
    let ok = Command::new("/usr/bin/say").args(["-v", &v, "--file-format=WAVE", "--data-format=LEI16@48000", "-o"]).arg(&f).arg("--").arg(text).status().map_err(e)?.success();
    let b = std::fs::read(&f); let _ = std::fs::remove_file(&f); if ok { b.map(Some).map_err(e) } else { Err("say failed".into()) }
}
/// The list has a name, a language and a sample on each line. Several English voices are jokes, so the usual ones come first.
fn pick(list: &str, lang: &str) -> Option<String> {
    let all: Vec<(&str, &str)> = list.lines().filter_map(|l| l.split('#').next()?.trim().rsplit_once(char::is_whitespace)).map(|(n, l)| (n.trim(), l)).filter(|v| v.1.starts_with(lang)).collect();
    all.iter().find(|v| ["Samantha", "Kyoko", "Tingting", "Yuna"].iter().any(|g| v.0.starts_with(g))).or(all.first()).map(|v| v.0.to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_plain_voice_is_chosen() {
        let l = "Albert              en_US    # Hello!\nEddy (English (US)) en_US    # Hello!\nSamantha            en_US    # Hello!\nKyoko               ja_JP    # x\n";
        assert_eq!([super::pick(l, "en"), super::pick(l, "ja"), super::pick(l, "ko")], [Some("Samantha".into()), Some("Kyoko".into()), None]);
    }
}
