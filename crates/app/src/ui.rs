//! The floating window. The subtitle card can be dragged and resized; a row of buttons sits above it and a
//! gallery opens from there. The window is larger than what it shows: empty parts are transparent and let clicks through.
use crate::{speak::Say, state::*};
use glass_tokens::{Back, Rgba, Tokens};
use overlay::{button::*, live::*, render::*, text::Font};
use std::collections::HashMap;
use std::sync::{atomic::Ordering::*, mpsc::Sender, Arc};
use std::time::{Duration, Instant};
use wgpu::util::DeviceExt;
use windows::Win32::{Foundation::POINT, UI::{Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON}, WindowsAndMessaging::GetCursorPos}};
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event::{ElementState, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::keyboard::{Key, NamedKey};
use winit::platform::windows::WindowAttributesExtWindows;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::{Window, WindowId, WindowLevel};

// Logical pixels. The card's top-left corner is the fixed point of the whole layout.
const CX: f32 = 40.0; const CY: f32 = 526.0;
const W: f32 = 1466.0; const H: f32 = 1330.0; const PW: f32 = 640.0; const PH: f32 = 424.0;
const CYAN: Rgba = [56.0, 225.0, 255.0, 0.9];
const REPLY: [(&str, &str); 5] = [("auto", "Tự động"), ("en", "Anh"), ("ja", "Nhật"), ("zh", "Trung"), ("ko", "Hàn")];

#[derive(Clone, PartialEq)]
enum Act { Wake(Wake), Look(String), Font(Font), Voice(String), Reply(&'static str), /** the slider; true is the number, which is dragged up and down */ Slide(bool), Unveil, /** hide or bring back the buttons */ Tuck, /** edges being pulled: left 1, top 2, right 4, bottom 8 */ Grip(u8), Drag }
/// Holding the card itself, not one of its edges.
const MOVE: u8 = 16;
/// Track of the slider: distance from the panel's corner, and length. The knob's centre runs along it.
const SX: f32 = 36.0; const SW: f32 = 290.0; const SY: f32 = 388.0;
fn slide_to(vertical: bool, v0: i8, start_y: f32, x: f32, y: f32) -> i8 {
    (if vertical { v0 as f32 + (start_y - y) } else { x / SW * 200.0 - 100.0 }).round().clamp(-100.0, 100.0) as i8
}
fn key_step(k: &Key, shift: bool, v: i8) -> Option<i8> {
    let n = if shift { 5 } else { 1 }; let v = v as i32;
    Some(match k { Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowDown) => v - n, Key::Named(NamedKey::ArrowRight | NamedKey::ArrowUp) => v + n,
        Key::Named(NamedKey::PageDown) => v - 5, Key::Named(NamedKey::PageUp) => v + 5, Key::Named(NamedKey::Home) => -100, Key::Named(NamedKey::End) => 100, _ => return None }.clamp(-100, 100) as i8)
}
/// Where the pointer is and whether its button is down. A test can put "x y down" in the file KD_MOUSE, so it need not take the user's mouse.
fn mouse() -> (POINT, bool) {
    if let Some(t) = std::env::var_os("KD_MOUSE").map(|f| (0..50).find_map(|_| std::fs::read_to_string(&f).ok()).unwrap_or_default()) { let v: Vec<i32> = t.split_whitespace().filter_map(|x| x.parse().ok()).collect(); if let [x, y, d] = v[..] { return (POINT { x, y }, d != 0); } }
    let mut p = POINT::default(); let _ = unsafe { GetCursorPos(&mut p) }; (p, unsafe { GetAsyncKeyState(VK_LBUTTON.0 as i32) } < 0)
}
fn tone_name(v: i8, light: bool) -> String {
    let n = match v { -100 => "Tối đặc", 100 => "Sáng đặc", 0 => "Kính trong", -99..=-56 => "Tối", 56..=99 => "Sáng", _ if light => "Sáng trong", _ => "Tối trong" };
    if v > 0 { format!("+{v} · {n}") } else { format!("{v} · {n}") }
}
#[derive(Clone)]
enum Skin { /** body colour, text opacity */ Flat(Rgba, f32), Button(Kind, usize) }
#[derive(Clone)]
struct Node { key: u16, rect: [f32; 4], skin: Skin, label: String, px: f32, radius: f32, opacity: f32, wrap: bool, font: Font, act: Option<Act>, mark: bool }

struct Gfx { win: Arc<Window>, surf: wgpu::Surface<'static>, conf: wgpu::SurfaceConfiguration, r: Renderer, soft: Soft, back: wgpu::Texture }
struct Anim { from: Style, to: Style, t0: Instant }

pub struct Ui {
    s: Arc<Shared>, t: Tokens, say: Sender<Say>, g: Option<Gfx>, anim: HashMap<u16, Anim>,
    hover: Option<u16>, down: Option<u16>, near: bool, near_at: Instant, through: bool, panel: bool, tucked: bool, pressed: bool,
    /// Edge being pulled: which, where the pointer was, and the card and window at that moment.
    grip: Option<(u8, POINT, (f32, f32), PhysicalPosition<i32>)>, dirty: Option<Instant>, robot: bool,
    /// Slider being dragged: by the number or by the knob, start height, value at the start.
    slide: Option<(bool, f32, i8)>, /** finger on the screen: its id and what it touched first */ finger: Option<(u64, u16)>, shift: bool, focus: bool,
    /// Test runs only: pictures still to take, as (value or reset, file), and when to take the next.
    steps: Vec<String>, step_at: Instant, page: Option<String>, shoot: Option<String>,
    live: Option<Live>, live_at: Instant, access: Access, access_at: Instant,
}

impl Ui {
    pub fn new(s: Arc<Shared>, t: Tokens, say: Sender<Say>) -> Self {
        Self { s, t, say, g: None, anim: HashMap::new(), hover: None, down: None, near: true, near_at: Instant::now(), through: false, panel: false, tucked: false, pressed: false,
            shoot: None, slide: None, finger: None, shift: false, focus: false, page: std::env::var("KD_PAGE").ok(), step_at: Instant::now() + Duration::from_millis(2500),
            // Either names split by commas, or @file with one JSON object per line (see tools/make_demo.py).
            steps: std::env::var("KD_STEPS").map(|s| match s.strip_prefix('@') { Some(f) => std::fs::read_to_string(f).unwrap().lines().rev().map(String::from).collect(), None => s.split(',').rev().map(String::from).collect() }).unwrap_or_default(),
            grip: None, dirty: None, robot: std::env::var_os("KD_EXIT").is_some() && std::env::var_os("KD_MOUSE").is_none(),
            live: None, live_at: Instant::now() - Duration::from_secs(60), access: accessibility(), access_at: Instant::now() }
    }
    fn tone(&self) -> i8 { if self.access.contrast { -100 } else { self.s.prefs.lock().unwrap().tone } }
    fn light(&self) -> bool { !self.access.contrast && self.s.prefs.lock().unwrap().light }
    fn solid(&self) -> bool { self.tone().abs() == 100 }
    fn set_tone(&mut self, v: i8) {
        let mut p = self.s.prefs.lock().unwrap(); if p.tone == v { return; } p.tone = v; p.light = self.t.veil.light_at(v, p.light); drop(p);
        self.dirty = Some(Instant::now()); if let Some(g) = &self.g { g.win.request_redraw(); }
    }
    fn slide(&mut self, x: f32, y: f32) {
        let Some((vertical, y0, v0)) = self.slide else { return }; let left = self.nodes().iter().find(|n| n.key == 71).map_or(x, |n| n.rect[0]);
        self.set_tone(self.t.veil.snapped(slide_to(vertical, v0, y0, x - left, y)));
    }
    fn controls(&self) -> bool { self.panel || self.grip.is_some() || !self.s.on.load(Relaxed) || self.near || self.near_at.elapsed() < Duration::from_secs(3) }

    /// Everything on screen, back to front. Drawing and hit testing both use this list.
    fn nodes(&self) -> Vec<Node> {
        let p = self.s.prefs.lock().unwrap().clone(); let font = Font::from_key(&p.font); let (cw, ch) = p.size;
        let (on, mic) = (self.s.on.load(Relaxed), self.s.mic.load(Relaxed)); let look = self.t.look.iter().position(|l| l.key == p.look).unwrap_or(0);
        let text = self.s.text.lock().unwrap().clone(); let show = self.controls();
        let base = Node { key: 0, rect: [0.0; 4], skin: Skin::Flat([28.0, 28.0, 32.0, 1.0], 1.0), label: String::new(), px: 16.0, radius: 999.0, opacity: 0.94, wrap: false, font, act: None, mark: false };
        let mut v = vec![];
        if on || self.panel || self.tucked || !text.status.is_empty() {
            let idle = if !on { "Phụ đề sẽ hiện ở đây" } else { "Đang nghe" };
            let main = if !text.vi.is_empty() { text.vi.as_str() } else if text.status.is_empty() { idle } else { &text.status };
            let label = if text.skipped { format!("{main}  •") } else { main.to_string() }; // the dot marks a sentence that was not read aloud
            v.push(Node { key: 1, rect: [CX, CY, cw, ch], skin: Skin::Flat([28.0, 28.0, 32.0, 1.0], 1.0), label, px: overlay::text::type_size(cw, ch), radius: 26.0f32.min(ch * 0.3), opacity: 0.92, wrap: true, act: Some(Act::Drag), ..base.clone() });
            if show {
                v.push(Node { key: 3, rect: [CX + cw - 28.0, CY + ch - 28.0, 24.0, 24.0], skin: Skin::Flat([255.0, 255.0, 255.0, 0.0], 0.72), label: "◢".into(), px: 13.0, opacity: 0.0, font: Font::Segoe, ..base.clone() });
                // Every edge and corner of the card can be pulled. The targets are as wide as Windows' own.
                let (e, c) = (7.0, 22.0); let (l, t, rr, b) = (CX, CY, CX + cw, CY + ch);
                for (i, (m, rect)) in [(1, [l - e, t, 2.0 * e, ch]), (4, [rr - e, t, 2.0 * e, ch]), (2, [l, t - e, cw, 2.0 * e]), (8, [l, b - e, cw, 2.0 * e]),
                    (3, [l - e, t - e, c, c]), (6, [rr + e - c, t - e, c, c]), (9, [l - e, b + e - c, c, c]), (12, [rr + e - c, b + e - c, c, c])].into_iter().enumerate() {
                    v.push(Node { key: 90 + i as u16, rect, skin: Skin::Flat([0.0; 4], 0.0), opacity: 0.0, act: Some(Act::Grip(m)), ..base.clone() });
                }
            }
        }
        if !show { return v; }
        if self.tucked {
            v.push(Node { key: 15, rect: [CX + cw - 54.0, CY + 9.0, 36.0, 20.0], skin: Skin::Flat([255.0, 255.0, 255.0, 0.0], 1.0), label: "•••".into(), px: 14.0, opacity: 0.0, font: Font::Segoe, act: Some(Act::Tuck), ..base.clone() });
            return v;
        }
        let mut x = self.on_screen(CX + (cw - 588.0) / 2.0, 588.0);
        for (key, w, label, kind, act) in [(10, 160.0, if on { "Tắt dịch" } else { "Bật dịch" }, Kind::Primary, Wake::Toggle), (11, 120.0, if mic { "Micro" } else { "Máy tính" }, Kind::Neutral, Wake::Source),
            (12, 120.0, if self.panel { "Đóng bảng" } else { "Tùy chọn" }, Kind::Neutral, Wake::Panel), (14, 94.0, "Ẩn nút", Kind::Neutral, Wake::Redraw), (13, 46.0, "×", Kind::Neutral, Wake::Quit)] {
            v.push(Node { key, rect: [x, CY - 72.0, w, 46.0], skin: Skin::Button(kind, look), label: label.into(), px: if key == 13 { 22.0 } else { 16.0 }, font: if key == 13 { Font::Segoe } else { font },
                act: Some(if key == 14 { Act::Tuck } else if key == 13 && self.panel { Act::Wake(Wake::Panel) } else { Act::Wake(act) }), mark: key == 12 && self.panel, ..base.clone() });
            x += w + 12.0;
        }
        if self.panel {
            let (x, y) = (self.on_screen(CX + (cw - PW) / 2.0, PW), if self.below() { CY + ch + 14.0 } else { CY - 86.0 - PH });
            v.push(Node { key: 20, rect: [x, y, PW, PH], skin: Skin::Flat([22.0, 23.0, 28.0, 1.0], 1.0), radius: 26.0, opacity: 0.97, act: Some(Act::Drag), ..base.clone() });
            let plain = |key, x, y, w, h, t: &str, px, font, a| Node { key, rect: [x, y, w, h], skin: Skin::Flat([255.0, 255.0, 255.0, 0.0], a), label: t.into(), px, opacity: 0.0, font, ..base.clone() };
            v.push(plain(21, x, y + 6.0, PW, 38.0, "GlossLens", 25.0, Font::Playfair, 1.0));
            let mut row = |key: u16, dy: f32, title: &str, h: f32, w: f32, cells: Vec<(String, Font, Act, bool, usize, Kind, f32)>| {
                v.push(plain(key, x + 12.0, y + dy, PW - 24.0, 18.0, title, 13.0, Font::Segoe, 0.72));
                let n = cells.len() as f32; let gap = 10.0; let mut cx = x + (PW - n * w - (n - 1.0) * gap) / 2.0;
                for (i, (label, font, act, mark, look, kind, px)) in cells.into_iter().enumerate() {
                    v.push(Node { key: key + 1 + i as u16, rect: [cx, y + dy + 22.0, w, h], skin: Skin::Button(kind, look), label, px, font, act: Some(act), mark, ..base.clone() }); cx += w + gap;
                }
            };
            row(30, 46.0, "Kiểu nút", 38.0, 92.0, self.t.look.iter().enumerate().map(|(i, l)| (l.name.clone(), font, Act::Look(l.key.clone()), i == look, i, Kind::Primary, 13.0)).collect());
            row(40, 120.0, "Phông chữ", 48.0, 196.0, Font::ALL.iter().map(|f| ("Phụ đề Việt".into(), *f, Act::Font(*f), *f == font, look, Kind::Neutral, 22.0)).collect());
            let busy = self.s.sampling.load(Relaxed);
            row(50, 204.0, "Giọng đọc: bấm ▶ để nghe thử và chọn", 36.0, 112.0, self.s.cfg.tts_voice.voices.iter().map(|o| (if busy && o.name == p.voice { "♪ Đang đọc".into() } else { format!("▶ {}", o.name) }, font, Act::Voice(o.name.clone()), o.name == p.voice, look, Kind::Neutral, 14.0)).collect());
            row(60, 276.0, "Khi nói tiếng Việt vào micro, dịch sang", 36.0, 112.0, REPLY.iter().map(|r| (r.1.into(), font, Act::Reply(r.0), r.0 == p.reply, look, Kind::Neutral, 14.0)).collect());
            let set = self.tone(); let f = (set as f32 + 100.0) / 200.0; let bar = |key, dx: f32, dy: f32, w: f32, h: f32, c| Node { key, rect: [x + SX + dx, y + SY + dy, w, h], skin: Skin::Flat(c, 0.0), px: 13.0, radius: 3.0, opacity: 1.0, ..base.clone() };
            let hint = if self.access.contrast { "Windows đang bật tương phản cao nên nền luôn tối đặc" } else { "Nền phụ đề: tối đặc, kính trong, sáng đặc" };
            v.push(plain(70, x + 12.0, y + 348.0, PW - 24.0, 18.0, hint, 13.0, Font::Segoe, 0.72));
            v.push(bar(71, 0.0, -3.0, SW, 6.0, [120.0, 124.0, 134.0, 1.0]));
            for (i, at) in [0.0, 0.5, 1.0].into_iter().enumerate() { v.push(bar(78 + i as u16, (SW - 3.0) * at, -8.0, 3.0, 16.0, [120.0, 124.0, 134.0, 1.0])); }
            if set != 0 { let w = (SW * (f - 0.5).abs()).max(3.0); v.push(bar(72, if set > 0 { SW / 2.0 } else { SW / 2.0 - w }, -3.0, w, 6.0, if self.light() { [0.0, 120.0, 170.0, 1.0] } else { [56.0, 225.0, 255.0, 1.0] })); }
            v.push(Node { key: 73, rect: [x + SX + SW * f - 13.0, y + SY - 13.0, 26.0, 26.0], skin: Skin::Button(Kind::Primary, look), mark: self.focus, ..base.clone() });
            v.push(plain(74, x + SX + SW + 16.0, y + SY - 13.0, 142.0, 26.0, &tone_name(set, self.light()), 14.0, Font::Segoe, 1.0));
            v.push(Node { key: 75, rect: [x + PW - 146.0, y + SY - 18.0, 122.0, 36.0], skin: Skin::Button(Kind::Neutral, look), label: "Đặt lại (0)".into(), px: 14.0, act: Some(Act::Unveil), ..base.clone() });
            // Larger, invisible targets for the mouse.
            v.push(Node { act: Some(Act::Slide(false)), ..plain(76, x + SX - 16.0, y + SY - 18.0, SW + 32.0, 36.0, "", 13.0, Font::Segoe, 0.0) });
            v.push(Node { act: Some(Act::Slide(true)), ..plain(77, x + SX + SW + 18.0, y + SY - 18.0, 138.0, 36.0, "", 13.0, Font::Segoe, 0.0) });
        }
        v
    }

    /// Moves something wider than the card sideways until it is inside the window and on the monitor.
    fn on_screen(&self, x: f32, w: f32) -> f32 {
        let (mut lo, mut hi) = (8.0f32, W - 8.0 - w);
        if let Some((o, m, d)) = self.g.as_ref().and_then(|g| Some((g.win.outer_position().ok()?, g.win.current_monitor()?, g.win.scale_factor() as f32))) {
            lo = lo.max((m.position().x - o.x) as f32 / d + 8.0); hi = hi.min((m.position().x + m.size().width as i32 - o.x) as f32 / d - 8.0 - w);
        }
        x.min(hi).max(lo.min(W - 8.0 - w)).round()
    }

    /// The gallery opens under the card when there is no room above it.
    fn below(&self) -> bool {
        let Some(g) = &self.g else { return false }; let k = g.win.scale_factor() as f32; let Ok(o) = g.win.outer_position() else { return false };
        let top = g.win.current_monitor().map_or(0, |m| m.position().y); (o.y as f32 + (CY - 90.0 - PH) * k) < top as f32
    }

    /// Desktop rectangle behind everything that is showing, with room for the blur.
    fn area(&self, nodes: &[Node]) -> Option<Area> {
        let win = &self.g.as_ref()?.win; let (o, d) = (win.outer_position().ok()?, win.scale_factor() as f32); let f = |v: f32| (v * d) as i32;
        let b = nodes.iter().fold(None, |b: Option<[f32; 4]>, n| { let r = n.rect; let e = [r[0], r[1], r[0] + r[2], r[1] + r[3]];
            Some(b.map_or(e, |b| [b[0].min(e[0]), b[1].min(e[1]), b[2].max(e[2]), b[3].max(e[3])])) })?;
        Some([o.x + f(b[0] - 40.0), o.y + f(b[1] - 40.0), f(b[2] - b[0] + 80.0), f(b[3] - b[1] + 80.0)])
    }

    /// Real glass needs a picture of the desktop, and is off when Windows asks for less transparency or the picture is black (protected video).
    fn glassy(&self) -> bool { if self.page.is_some() { return !self.solid(); } self.live.as_ref().is_some_and(|l| { let s = l.shot.lock().unwrap(); !s.px.is_empty() && s.dark_frames < 30 }) }

    /// Starts, moves or stops the capture so that it runs only while there is glass to show.
    fn watch_desktop(&mut self) {
        if self.access_at.elapsed() > Duration::from_secs(5) { self.access_at = Instant::now(); let a = accessibility(); if a != self.access { self.access = a; if let Some(g) = &self.g { g.win.request_redraw(); } } }
        let want = (!self.solid() || self.slide.is_some()) && !self.access.contrast && self.page.is_none() && std::env::var_os("KD_NOGLASS").is_none();
        let area = if want { self.area(&self.nodes()) } else { None };
        let Some(a) = area else { if self.live.take().is_some() { self.s.log("glass off"); self.live_at = Instant::now() - Duration::from_secs(60); self.resize(); } return };
        if self.live.as_ref().is_some_and(|l| l.follow(a)) { return; }
        self.live = None; if self.live_at.elapsed() < Duration::from_secs(5) { return; } self.live_at = Instant::now();
        let p = self.s.proxy.clone();
        match Live::start(a, move || { let _ = p.send_event(Wake::Glass); }) { Ok(l) => { self.s.log("glass on"); self.live = Some(l); } Err(e) => self.s.log(format!("glass: {e}")) }
    }

    /// Puts the newest picture of the desktop behind the glass.
    fn refresh_glass(&mut self) {
        let mut t = self.t.button.clone(); t.backdrop_blur = self.t.veil.blur_at(self.tone());
        if let (Some(k), Some(g)) = (&self.page, &mut self.g) {      // a made-up desktop for the pictures and contrast tests
            let (w, h) = (g.back.width(), g.back.height()); let px: Vec<u8> = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).flat_map(|(x, y)| {
                if k == "black" { [0, 0, 0, 255] } else if k == "white" || x < w * 2 / 7 || y / 14 % 2 == 0 && x / 5 % 3 == 0 { [255u8; 4] } else { let n = (x / 40 * 7 + y / 40 * 13) % 5; [[40, 180, 250, 255], [230, 120, 40, 255], [250, 250, 250, 255], [60, 60, 220, 255], [20, 20, 24, 255]][n as usize] } }).collect();
            g.r.q.write_texture(g.back.as_image_copy(), &px, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: None }, g.back.size());
            g.soft = g.r.soften(&t, g.win.scale_factor() as f32, &g.back, None); return;
        }
        let (Some(l), Some(g)) = (&self.live, &mut self.g) else { return }; let s = l.shot.lock().unwrap(); if s.px.is_empty() { return; }
        let Ok(o) = g.win.outer_position() else { return }; let (bw, bh) = (g.back.width() as i32, g.back.height() as i32);
        let (x, y) = (s.area[0] - o.x, s.area[1] - o.y); let (sx, sy) = ((-x).max(0), (-y).max(0)); let (dx, dy) = (x.max(0), y.max(0));
        let (w, h) = ((s.area[2] - sx).min(bw - dx), (s.area[3] - sy).min(bh - dy)); if w <= 0 || h <= 0 { return; }
        g.r.q.write_texture(wgpu::TexelCopyTextureInfo { texture: &g.back, mip_level: 0, origin: wgpu::Origin3d { x: dx as u32, y: dy as u32, z: 0 }, aspect: wgpu::TextureAspect::All }, &s.px,
            wgpu::TexelCopyBufferLayout { offset: ((sy * s.area[2] + sx) * 4) as u64, bytes_per_row: Some(s.area[2] as u32 * 4), rows_per_image: None },
            wgpu::Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 });
        g.soft = g.r.soften(&t, g.win.scale_factor() as f32, &g.back, Some([dx as u32, dy as u32, w as u32, h as u32]));
    }

    fn style_of(&self, n: &Node) -> (glass_tokens::Button, Style) {
        let mut b = self.t.button.clone(); let (glass, calm) = (self.glassy(), !self.access.motion);
        match &n.skin {
            Skin::Flat(fill, a) => { let empty = fill[3] == 0.0;
                // From `clear_until` outwards the card itself gives the text 4.5:1 over any page; closer to 0 an outline takes over.
                let (v, set, light) = (self.t.veil, self.tone(), self.light()); let card = n.key == 1; let halo = if (card || matches!(n.key, 3 | 15)) && glass { v.halo_at(set) } else { 0.0 };
                b.text_shadow.y = 0.0; b.text_shadow.blur = if halo > 0.0 { 5.0 } else { 2.0 };
                let mut fill = *fill; if card || n.key == 20 { fill[..3].copy_from_slice(if light { &v.light } else { &v.dark }); if glass { fill[3] = v.at(if card { v.card } else { v.panel }, set); } }
                let edge = if matches!(n.key, 71 | 72 | 78..=80) { 0.0 } else if glass && card { v.at(v.border, set) } else { 0.14 };
                let ink = if light { v.text_dark } else { [255.0; 3] }; let rim = if light { [30.0, 40.0, 46.0] } else { [214.0, 226.0, 226.0] };
                (b, Style { fill, border: if empty { [0.0; 4] } else { [rim[0], rim[1], rim[2], edge] }, top: [0.0; 4], bottom: [0.0; 4], shadow: [0.0, 0.0, 0.0, if empty || edge == 0.0 { 0.0 } else { 0.30 }],
                    label: [ink[0], ink[1], ink[2], if light { 1.0 - (1.0 - a) * 0.4 } else { *a }], shadow_y: 4.0, shadow_blur: 20.0, scale: 1.0, text_shadow: if light { -halo } else { halo }, depth: 0.0, sink: 0.0 }) }
            Skin::Button(kind, look) => {
                let l = &self.t.look[*look]; for f in [&mut b.primary.rest, &mut b.primary.hover, &mut b.primary.disabled] { f[..3].copy_from_slice(&l.tint); }
                let back = if self.access.contrast { Backdrop::Solid } else { match l.back { Back::Dark => Backdrop::Dark, Back::Light => Backdrop::Light, Back::Solid => Backdrop::Solid } };
                let st = if self.down == Some(n.key) { State::Pressed } else if self.hover == Some(n.key) { State::Hover } else { State::Rest };
                let mut s = style(&b, *kind, st, back, calm);
                if back == Backdrop::Dark && (glass || self.solid()) { s.fill = over_scrim(s.fill); }
                // Pearl keeps its light body whatever is behind it, so its dark label always reads.
                if back == Backdrop::Light { let f = s.fill; for (i, w) in [236.0, 238.0, 242.0].iter().enumerate() { s.fill[i] = w + (f[i] - w) * f[3]; } s.fill[3] = 0.94; }
                (b, s)
            }
        }
    }

    fn act(&mut self, el: &ActiveEventLoop, a: Act) {
        let s = self.s.clone();
        match a {
            Act::Wake(Wake::Quit) => { s.log("quit"); s.save_prefs(); if let Some(g) = &self.g { g.win.set_visible(false); } return el.exit(); }
            Act::Wake(Wake::Toggle) => {
                let on = !s.on.fetch_xor(true, Relaxed); s.told.store(false, Relaxed); s.cues.lock().unwrap().clear(); s.log(format!("on={on}")); self.near_at = Instant::now();
                s.edit(|t| *t = Text { status: if on && !s.asr_ready.load(Relaxed) { "Đang mở model, chờ khoảng 30 giây.\nLần đầu trên máy mới có thể mất vài phút.".into() } else { String::new() }, ..Default::default() });
            }
            Act::Wake(Wake::Source) => { let m = !s.mic.fetch_xor(true, Relaxed); s.log(format!("mic={m}")); s.write_live();
                // The voice would talk over the people in the room and be heard by the microphone, so it starts silent there.
                s.mode.store(if m { SUB } else { VOICE }, Relaxed); s.edit(|t| { t.vi.clear() }); s.cues.lock().unwrap().clear(); }
            Act::Wake(Wake::Mode(m)) => { s.mode.store(m, Relaxed); s.edit(|t| { t.vi.clear(); t.status = ["Chỉ phụ đề", "Phụ đề và giọng", "Tắt tiếng gốc"][m as usize].into() }); }
            Act::Wake(Wake::Duck) => { let d = !s.deep.fetch_xor(true, Relaxed); s.edit(|t| { t.vi.clear(); t.status = if d { "Tắt hẳn tiếng gốc khi đọc" } else { "Hạ nhỏ tiếng gốc khi đọc" }.into() }); }
            Act::Wake(Wake::Panel) => { self.tucked = false; self.panel = !self.panel; self.near_at = Instant::now(); s.log(format!("panel={}", self.panel)); }
            Act::Wake(Wake::Redraw | Wake::Glass) | Act::Grip(_) | Act::Drag | Act::Slide(_) => {}
            Act::Look(k) => { s.prefs.lock().unwrap().look = k; self.dirty = Some(Instant::now()); }
            Act::Font(f) => { s.prefs.lock().unwrap().font = f.key().into(); self.dirty = Some(Instant::now()); }
            Act::Tuck => { self.tucked = !self.tucked; self.panel = false; s.log(format!("hidden={}", self.tucked)); }
            Act::Unveil => { { let mut p = self.s.prefs.lock().unwrap(); (p.tone, p.light) = (0, false); } self.dirty = Some(Instant::now()); }
            Act::Reply(r) => { s.prefs.lock().unwrap().reply = r.into(); s.write_live(); self.dirty = Some(Instant::now()); }
            Act::Voice(v) => {
                s.prefs.lock().unwrap().voice = v.clone(); self.dirty = Some(Instant::now()); s.sampling.store(true, Relaxed);
                let _ = self.say.send(Say { id: u32::MAX as u64, text: format!("Xin chào, tôi là {v}."), end: Instant::now(), lang: "vi".into() });
            }
        }
        if let Some(g) = &self.g { g.win.request_redraw(); }
    }

    fn resize(&mut self) {
        let Some(g) = &mut self.g else { return }; let sz = g.win.inner_size(); if sz.width == 0 { return; }
        (g.conf.width, g.conf.height) = (sz.width, sz.height); g.surf.configure(&g.r.dev, &g.conf);
        g.back = backdrop(&g.r, sz.width, sz.height); g.soft = g.r.soften(&self.t.button, g.win.scale_factor() as f32, &g.back, None); g.win.request_redraw();
    }

    fn draw(&mut self) {
        let mark = if self.light() { [0.0, 120.0, 170.0, 1.0] } else { CYAN };
        self.refresh_glass(); let calm = !self.access.motion; let op = if self.glassy() || self.solid() { 1.0 } else { 0.0 }; let nodes = self.nodes(); let now = Instant::now(); let mut moving = false;
        let ready: Vec<_> = nodes.into_iter().map(|n| {
            let (b, to) = self.style_of(&n);
            let st = if matches!(n.skin, Skin::Button(..)) {
                let a = self.anim.entry(n.key).or_insert(Anim { from: to, to, t0: now }); let ms = |a: &Anim| (now - a.t0).as_secs_f32() * 1000.0;
                if a.to != to { a.from = transition(&b, a.from, a.to, ms(a), calm); a.to = to; a.t0 = now; }
                moving |= ms(a) < b.transition_ms as f32 && !calm; transition(&b, a.from, a.to, ms(a), calm)
            } else { to };
            (n, b, st)
        }).collect();
        let Some(g) = &self.g else { return };
        let tex = match g.surf.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(t) | wgpu::CurrentSurfaceTexture::Suboptimal(t) => t,
            _ => { g.surf.configure(&g.r.dev, &g.conf); g.win.request_redraw(); return; }
        };
        let dpr = g.win.scale_factor() as f32;
        g.r.draw(&self.t.button, dpr, &g.soft, &tex.texture, &[], Paint::Clear);
        for (n, b, style) in &ready {
            g.r.draw(b, dpr, &g.soft, &tex.texture, &[Item { rect: n.rect.map(|v| (v * dpr).round()), style: *style, label: &n.label, focused: false, mark: n.mark.then_some(mark),
                px: n.px, radius: n.radius, opacity: if n.opacity > 0.0 { n.opacity.max(op) } else { 0.0 }, wrap: n.wrap, font: n.font }], Paint::Keep);
        }
        if let Some(f) = std::env::var_os("KD_SNAP") { if self.live.as_ref().is_some_and(|l| l.frames() == 20) || self.shoot.is_some() {
            let f = self.shoot.take().map_or(f.clone(), |n| { let mut p = f; p.push(format!("{n}.png")); p });
            // KD_PAGE=<file>.bgra is a drawn desktop, in KD_SNAP_SCALE times the window's size, for sharper pictures.
            let (mut dpr, mut soft, mut size) = (dpr, &g.soft, (g.back.width(), g.back.height())); let own;
            if let Some(px) = self.page.as_ref().filter(|p| p.ends_with(".bgra")).and_then(|p| std::fs::read(p).ok()) {
                dpr = std::env::var("KD_SNAP_SCALE").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0); size = ((W * dpr) as u32, (H * dpr) as u32);
                let mut b = self.t.button.clone(); b.backdrop_blur = self.t.veil.blur_at(self.tone()); let back = backdrop(&g.r, size.0, size.1);
                g.r.q.write_texture(back.as_image_copy(), &px, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(size.0 * 4), rows_per_image: None }, back.size()); own = g.r.soften(&b, dpr, &back, None); soft = &own;
            }
            let t = g.r.canvas(size.0, size.1); let mut p = Paint::Backdrop;
            for (n, b, style) in &ready { g.r.draw(b, dpr, soft, &t, &[Item { rect: n.rect.map(|v| (v * dpr).round()), style: *style, label: &n.label, focused: false, mark: n.mark.then_some(mark),
                px: n.px, radius: n.radius, opacity: if n.opacity > 0.0 { n.opacity.max(op) } else { 0.0 }, wrap: n.wrap, font: n.font }], p); p = Paint::Keep; }
            g.r.save(&t, std::path::Path::new(&f));
        } }
        g.r.q.present(tex); if moving { g.win.request_redraw(); }
    }

    /// Puts the window into the state a demo picture needs.
    fn stage(&mut self, line: &str) {
        let v: serde_json::Value = serde_json::from_str(line).unwrap(); let (f, b) = (|k: &str| v[k].as_f64().map(|x| x as f32), |k: &str| v[k].as_bool());
        if let (Some(w), Some(h)) = (f("w"), f("h")) { self.set_size(w, h); }
        { let mut p = self.s.prefs.lock().unwrap(); if let Some(x) = v["look"].as_str() { p.look = x.into(); } if let Some(x) = v["font"].as_str() { p.font = x.into(); } if let Some(x) = v["voice"].as_str() { p.voice = x.into(); } }
        if let Some(t) = f("tone") { self.set_tone(t as i8); } if let Some(x) = b("panel") { self.panel = x; } if let Some(x) = b("bare") { self.tucked = x; }
        for (k, a) in [("on", &self.s.on), ("mic", &self.s.mic), ("busy", &self.s.sampling)] { if let Some(x) = b(k) { a.store(x, Relaxed); } }
        self.near_at = Instant::now(); if let Some(x) = v["text"].as_str() { let x = x.to_string(); self.s.edit(|t| *t = Text { vi: x, ..Default::default() }); }
        self.shoot = v["name"].as_str().map(String::from); if let Some(g) = &self.g { g.win.request_redraw(); }
    }
    fn set_size(&mut self, w: f32, h: f32) {
        let z = config::card_size(w.round(), h.round()); let mut p = self.s.prefs.lock().unwrap();
        if p.size != z { p.size = z; self.dirty = Some(Instant::now()); if let Some(g) = &self.g { g.win.request_redraw(); } }
    }
    /// Pulls the held edges to the pointer. The opposite edges stay where they are, so for left and top the window moves along.
    fn pull(&mut self, p: POINT) {
        let (Some((m, a, (w, h), o)), Some(g)) = (self.grip, &self.g) else { return }; let win = g.win.clone(); let d = win.scale_factor() as f32;
        let (dx, dy) = ((p.x - a.x) as f32 / d, (p.y - a.y) as f32 / d);
        if m == MOVE { win.set_outer_position(PhysicalPosition::new(o.x + p.x - a.x, o.y + p.y - a.y)); return; }
        self.set_size(w + if m & 4 != 0 { dx } else if m & 1 != 0 { -dx } else { 0.0 }, h + if m & 8 != 0 { dy } else if m & 2 != 0 { -dy } else { 0.0 });
        let z = self.s.prefs.lock().unwrap().size;
        let to = PhysicalPosition::new(o.x + if m & 1 != 0 { ((w - z.0) * d).round() as i32 } else { 0 }, o.y + if m & 2 != 0 { ((h - z.1) * d).round() as i32 } else { 0 });
        if m & 3 != 0 && win.outer_position().is_ok_and(|q| q != to) { win.set_outer_position(to); }
    }
}

/// A dark film between the desktop and a see-through button, so that its white label reads over anything.
fn over_scrim(f: Rgba) -> Rgba {
    const S: Rgba = [22.0, 24.0, 32.0, 0.74]; let a = 1.0 - (1.0 - f[3]) * (1.0 - S[3]);
    [0, 1, 2, 3].map(|i| if i == 3 { a } else { (f[i] * f[3] + S[i] * S[3] * (1.0 - f[3])) / a })
}

/// Stands in for the desktop until the first picture of it arrives, or when there is none.
fn backdrop(r: &Renderer, w: u32, h: u32) -> wgpu::Texture {
    let px: Vec<u8> = (0..w * h).flat_map(|_| [64u8, 48, 44, 255]).collect();
    r.dev.create_texture_with_data(&r.q, &wgpu::TextureDescriptor { label: None, size: wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1,
        dimension: wgpu::TextureDimension::D2, format: wgpu::TextureFormat::Bgra8Unorm, usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST, view_formats: &[], texture_binding_view_dimension: None }, Default::default(), &px)
}

impl ApplicationHandler<Wake> for Ui {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.g.is_some() { return; }
        let win = Arc::new(el.create_window(Window::default_attributes().with_title("GlossLens").with_decorations(false).with_transparent(true)
            .with_window_level(WindowLevel::AlwaysOnTop).with_active(false).with_resizable(false).with_no_redirection_bitmap(true).with_undecorated_shadow(false)
            .with_inner_size(LogicalSize::new(W, H))).unwrap());
        let (saved, (cw, ch)) = { let p = self.s.prefs.lock().unwrap(); (p.card, p.size) }; let d = win.scale_factor() as f32;
        // The remembered place counts only if it is still on a screen.
        let ok = saved.filter(|c| win.available_monitors().any(|m| { let (o, z) = (m.position(), m.size()); c.0 > o.x - 200 && c.1 > o.y && c.0 < o.x + z.width as i32 - 120 && c.1 < o.y + z.height as i32 - 60 }));
        let card = ok.or_else(|| win.primary_monitor().map(|m| { let (o, z) = (m.position(), m.size());
            (o.x + (z.width as f32 - cw * d) as i32 / 2, o.y + (z.height as f32 * 0.90 - ch * d) as i32) }));
        if let Some(c) = card { win.set_outer_position(PhysicalPosition::new(c.0 - (CX * d) as i32, c.1 - (CY * d) as i32)); }
        let mut i = wgpu::InstanceDescriptor::new_without_display_handle(); i.backends = wgpu::Backends::DX12;
        i.backend_options.dx12.presentation_system = wgpu::Dx12SwapchainKind::DxgiFromVisual;
        let inst = wgpu::Instance::new(i); let surf = inst.create_surface(win.clone()).unwrap();
        let ad = pollster::block_on(inst.request_adapter(&wgpu::RequestAdapterOptions { compatible_surface: Some(&surf), ..Default::default() })).unwrap();
        let (dev, q) = pollster::block_on(ad.request_device(&Default::default())).unwrap();
        let z = win.inner_size(); let mut conf = surf.get_default_config(&ad, z.width, z.height).unwrap();
        conf.format = wgpu::TextureFormat::Rgba8Unorm; conf.alpha_mode = wgpu::CompositeAlphaMode::PreMultiplied; conf.present_mode = wgpu::PresentMode::Fifo;
        surf.configure(&dev, &conf); let r = Renderer::new(dev, q); let back = backdrop(&r, z.width, z.height); let soft = r.soften(&self.t.button, d, &back, None);
        let h = match win.window_handle().unwrap().as_raw() { RawWindowHandle::Win32(h) => windows::Win32::Foundation::HWND(h.hwnd.get() as *mut _), _ => unreachable!() };
        if std::env::var_os("KD_FRAME").is_none() { let ok = no_frame(h); self.s.log(format!("outline removed: {ok}")); }
        if std::env::var_os("KD_NOGLASS").is_none() && !hide_from_capture(h, true) { self.s.log("cannot hide from capture"); }
        win.request_redraw(); self.g = Some(Gfx { win, surf, conf, r, soft, back }); self.s.log("window ready");
    }
    fn user_event(&mut self, el: &ActiveEventLoop, w: Wake) { self.act(el, Act::Wake(w)); }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        el.set_control_flow(ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(16)));
        if self.dirty.is_some_and(|t| t.elapsed() > Duration::from_millis(400)) { self.dirty = None; self.s.save_prefs(); }
        self.watch_desktop();
        if !self.steps.is_empty() && self.step_at < Instant::now() {
            let n = self.steps.pop().unwrap(); self.step_at = Instant::now() + Duration::from_millis(700);
            match n.parse() { Ok(v) => self.set_tone(v), Err(_) if n.starts_with("keep") => {}
                Err(_) if n.starts_with('{') => { self.stage(&n); self.step_at = Instant::now() + Duration::from_millis(250); return; }
                Err(_) if n.starts_with("size_") => { let z: Vec<f32> = n.split('_').skip(1).filter_map(|v| v.parse().ok()).collect(); self.set_size(z[0], z[1]);
                    self.s.on.store(true, Relaxed); self.s.edit(|t| t.vi = "Trước đây, họ có 159 tàu,\nnhiều tàu tốt được đóng với chi phí rất lớn.".into()); } Err(_) => self.act(el, Act::Unveil) }
            let c = if self.light() { "light" } else { "dark" }; self.s.log(format!("step {n}, tone {} {c}", self.tone())); self.shoot = Some(format!("{n}-{c}")); if let Some(g) = &self.g { g.win.request_redraw(); }
        }
        let p = mouse().0;
        let Some(g) = &self.g else { return }; let win = g.win.clone(); let d = win.scale_factor() as f32;
        if self.grip.is_some() {
            if self.finger.is_some() { return; }
            if mouse().1 { self.pull(p); return; }
            self.grip = None; let z = self.s.prefs.lock().unwrap().size; self.s.log(format!("card {} x {}", z.0, z.1));
        }
        let o = win.outer_position().unwrap_or_default(); let (x, y) = ((p.x - o.x) as f32 / d, (p.y - o.y) as f32 / d);
        if self.slide.is_some() {
            if self.finger.is_some() { return; }
            if !mouse().1 { self.slide = None; self.down = None; self.s.log(format!("tone {}", self.tone())); } else { self.slide(x, y); }
            return;
        }
        let inside = |r: [f32; 4], m: f32| x >= r[0] - m && x < r[0] + r[2] + m && y >= r[1] - m && y < r[1] + r[3] + m;
        let was = self.controls(); let (cw, ch) = self.s.prefs.lock().unwrap().size;
        let near = !self.robot && inside([CX, CY - 80.0, cw, ch + 84.0], 16.0);
        if self.near && !near { self.near_at = Instant::now(); } self.near = near;
        let hit = if self.robot { None } else { self.nodes().iter().rev().find(|n| n.act.is_some() && inside(n.rect, 0.0)).map(|n| (n.key, n.act.clone())) };
        // A press anywhere else puts the gallery away.
        let press = mouse().1; let fresh = press && !self.pressed; self.pressed = press;
        if fresh && self.panel && hit.is_none() && !self.robot { self.panel = false; self.near_at = Instant::now(); self.s.log("panel=false, clicked elsewhere"); win.request_redraw(); }
        let show = self.controls();
        // Winit can only let clicks through for the whole window, so it is switched as the mouse moves.
        let take = self.down.is_some() || (show && hit.is_some());
        if take == self.through || (!take && !self.through) { self.through = !take; let _ = win.set_cursor_hittest(take); }
        let hover = hit.filter(|h| h.1 != Some(Act::Drag)).map(|h| h.0);
        if hover != self.hover { use winit::window::CursorIcon::*;
            win.set_cursor(match hover { Some(90 | 91) => EwResize, Some(92 | 93) => NsResize, Some(94 | 97) => NwseResize, Some(95 | 96) => NeswResize, _ => Default }); }
        if hover != self.hover || was != show { self.hover = hover; win.request_redraw(); }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        match e {
            WindowEvent::RedrawRequested => self.draw(),
            WindowEvent::CloseRequested => self.act(el, Act::Wake(Wake::Quit)),
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => self.resize(),
            WindowEvent::Moved(o) => if let Some(g) = &self.g { let d = g.win.scale_factor() as f32;
                self.s.prefs.lock().unwrap().card = Some((o.x + (CX * d) as i32, o.y + (CY * d) as i32)); self.dirty = Some(Instant::now()); }
            WindowEvent::MouseWheel { delta, .. } if std::env::var_os("KD_MOUSE").is_none() => { let n = match delta { MouseScrollDelta::LineDelta(_, y) => y, MouseScrollDelta::PixelDelta(p) => p.y as f32 / 120.0 };
                if matches!(self.hover, Some(76 | 77)) { let v = self.tone() as f32 + n; return self.set_tone(v.round().clamp(-100.0, 100.0) as i8); }
                let (w, h) = self.s.prefs.lock().unwrap().size; let k = 1.0 + n * 0.05;
                // The wheel keeps the shape; it stops when either side reaches its limit.
                let z = config::card_size(w * k, h * k); if (z.0 - w * k).abs() < 0.5 && (z.1 - h * k).abs() < 0.5 { self.set_size(w * k, h * k); } }
            WindowEvent::ModifiersChanged(m) => self.shift = m.state().shift_key(),
            WindowEvent::Focused(f) => { self.focus = f; if let Some(g) = &self.g { g.win.request_redraw(); } }
            WindowEvent::KeyboardInput { event, .. } if self.panel && event.state == ElementState::Pressed && event.logical_key == Key::Named(NamedKey::Escape) => self.act(el, Act::Wake(Wake::Panel)),
            WindowEvent::KeyboardInput { event, .. } if self.panel && event.state == ElementState::Pressed => if let Some(v) = key_step(&event.logical_key, self.shift, self.tone()) { self.set_tone(v); }
            // Windows sends fingers separately from the mouse. A finger presses buttons and moves the slider.
            WindowEvent::Touch(t) => {
                let d = self.g.as_ref().map_or(1.0, |g| g.win.scale_factor()); let (x, y) = ((t.location.x / d) as f32, (t.location.y / d) as f32);
                let hit = self.nodes().into_iter().rev().find(|n| n.act.is_some() && x >= n.rect[0] && x < n.rect[0] + n.rect[2] && y >= n.rect[1] && y < n.rect[1] + n.rect[3]);
                match t.phase {
                    TouchPhase::Started if self.finger.is_none() => if let Some(n) = hit { self.finger = Some((t.id, n.key)); self.down = Some(n.key);
                        if let Some(Act::Slide(vertical)) = n.act { self.down = Some(73); self.slide = Some((vertical, y, self.tone())); self.slide(x, y); } }
                    TouchPhase::Moved if self.finger.is_some_and(|f| f.0 == t.id) => self.slide(x, y),
                    TouchPhase::Ended | TouchPhase::Cancelled if self.finger.is_some_and(|f| f.0 == t.id) => { let (_, key) = self.finger.take().unwrap(); self.down = None; self.near_at = Instant::now();
                        if self.slide.take().is_none() && t.phase == TouchPhase::Ended { if let Some(a) = hit.filter(|n| n.key == key).and_then(|n| n.act) { self.act(el, a); } } }
                    _ => {}
                }
                if let Some(g) = &self.g { g.win.request_redraw(); }
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } => {
                let act = self.hover.and_then(|h| self.nodes().into_iter().find(|n| n.key == h)).and_then(|n| n.act);
                match act {
                    Some(Act::Grip(m)) => { let o = self.g.as_ref().unwrap().win.outer_position().unwrap_or_default(); self.grip = Some((m, mouse().0, self.s.prefs.lock().unwrap().size, o)); }
                    Some(Act::Slide(vertical)) => { let p = mouse().0; let w = &self.g.as_ref().unwrap().win;
                        let y = (p.y - w.outer_position().unwrap_or_default().y) as f32 / w.scale_factor() as f32; self.slide = Some((vertical, y, self.tone())); self.down = Some(73); }
                    Some(_) => self.down = self.hover,
                    // Moved here and not by Windows: with "show window contents while dragging" off, Windows would draw an outline
                    // around the whole transparent window, far larger than the card, and leave the card behind until release.
                    None => { let o = self.g.as_ref().unwrap().win.outer_position().unwrap_or_default(); self.grip = Some((MOVE, mouse().0, self.s.prefs.lock().unwrap().size, o)); }
                }
                self.g.as_ref().unwrap().win.request_redraw();
            }
            WindowEvent::MouseInput { state: ElementState::Released, button: MouseButton::Left, .. } => {
                if let Some(k) = self.down.take().filter(|k| Some(*k) == self.hover) { if let Some(a) = self.nodes().into_iter().find(|n| n.key == k).and_then(|n| n.act) { self.act(el, a); } }
                if let Some(g) = &self.g { g.win.request_redraw(); }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Contrast of white text on `fill` laid over a white page, the worst case.
    fn worst(fill: Rgba) -> f32 {
        let l = |v: f32| { let v = v / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } };
        let c: Vec<f32> = (0..3).map(|i| l(255.0 + (fill[i] - 255.0) * fill[3])).collect(); 1.05 / (0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2] + 0.05)
    }
    #[test]
    fn slider_moves() {
        assert_eq!([slide_to(false, 0, 0.0, -40.0, 0.0), slide_to(false, 0, 0.0, SW / 2.0, 90.0), slide_to(false, 0, 0.0, SW * 0.75, 0.0), slide_to(false, 0, 0.0, SW + 40.0, 0.0)], [-100, 0, 50, 100]);
        assert_eq!([slide_to(true, -10, 300.0, 0.0, 280.0), slide_to(true, 10, 300.0, 0.0, 340.0), slide_to(true, 0, 300.0, 0.0, -900.0)], [10, -30, 100]);
        let k = |n, s, v| key_step(&Key::Named(n), s, v);
        assert_eq!([k(NamedKey::ArrowLeft, false, 0), k(NamedKey::ArrowUp, true, 0), k(NamedKey::PageDown, false, -98), k(NamedKey::ArrowRight, true, 98), k(NamedKey::Home, false, 60), k(NamedKey::End, false, 60), k(NamedKey::Tab, false, 60)],
            [Some(-1), Some(5), Some(-100), Some(100), Some(-100), Some(100), None]);
        let v = tokens().veil; assert_eq!([-98, -96, -3, 4, 3, 97, 96].map(|x| v.snapped(x)), [-100, -96, 0, 4, 0, 100, 96]);
        // Going back and forth around 0 never changes the colours; only passing 15 on the other side does.
        let mut l = false; let seen: Vec<bool> = [0, 14, -14, 14, 15, 14, -14, 0, -15, -14, 14].iter().map(|x| { l = v.light_at(*x, l); l }).collect();
        assert_eq!(seen, [false, false, false, false, true, true, true, true, false, false, false]);
        assert_eq!([tone_name(-100, false), tone_name(0, false), tone_name(100, true)], ["-100 · Tối đặc", "0 · Kính trong", "+100 · Sáng đặc"]);
        assert_eq!([v.halo_at(55), v.halo_at(-55), v.at(v.card, -100), v.at(v.card, 100)], [0.0, 0.0, 1.0, 1.0]);
    }
    fn tokens() -> Tokens { Tokens::parse(include_str!("../../../glass.tokens.toml")).unwrap() }
    #[test]
    fn white_text_reads_over_a_white_page() {
        let t = Tokens::parse(include_str!("../../../glass.tokens.toml")).unwrap();
        let v = t.veil; let a = v.at(v.card, 55); assert!(worst([v.dark[0], v.dark[1], v.dark[2], a]) >= 4.5, "dark card");
        assert!(worst(over_scrim(t.button.neutral.rest)) >= 4.5, "neutral {}", worst(over_scrim(t.button.neutral.rest)));
        for l in t.look.iter().filter(|l| l.back == Back::Dark) { let f = [l.tint[0], l.tint[1], l.tint[2], t.button.primary.rest[3]]; assert!(worst(over_scrim(f)) >= 4.5, "{} {}", l.name, worst(over_scrim(f))); }
    }
}
