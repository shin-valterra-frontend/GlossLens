//! The floating window. The subtitle card can be dragged and resized; a row of buttons sits above it and a
//! gallery opens from there. The window is larger than what it shows: empty parts are transparent and let clicks through.
use crate::{emph, i18n, read::{Page, Patch, REACH}, speak::Say, state::*, sys::{self, Point}, voices};
use glass_tokens::{Back, Rgba, Tokens};
use lens::scan::{fingerprint, News, Watcher};
use overlay::{button::*, live::*, render::*, rich::{self, Paint as Look, Rich}, text::Font};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::sync::{atomic::Ordering::*, mpsc::Sender, Arc};
use std::time::{Duration, Instant};
use wgpu::util::DeviceExt;
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event::{ElementState, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowId, WindowLevel};

// Logical pixels. The card's top-left corner is the fixed point of the whole layout.
const CX: f32 = 40.0; const CY: f32 = 552.0;
const W: f32 = 1466.0; const H: f32 = 1330.0; const PW: f32 = 860.0; const PH: f32 = 440.0;
/// Behind the glass of the panel and of the button bar. Always dark, whatever the subtitle card is.
const DOCK: Rgba = [13.0, 15.0, 20.0, 1.0];
/// Arcs of the three knobs, from start to end: the Vietnamese voice, the original sound, the card's background.
const ARC: [[Rgba; 2]; 3] = [[[10.0, 132.0, 255.0, 1.0], [111.0, 211.0, 255.0, 1.0]], [[16.0, 178.0, 96.0, 1.0], [94.0, 234.0, 144.0, 1.0]], [[255.0, 122.0, 26.0, 1.0], [255.0, 205.0, 70.0, 1.0]]];
const REPLY: [(&str, &str); 5] = [("auto", "Tự động"), ("en", "Anh"), ("ja", "Nhật"), ("zh", "Trung (tiếng)"), ("ko", "Hàn")];
/// Height of the strip on top of the reading glass; the page is seen and clicked through everything under it.
const HEAD: f32 = 40.0;
/// Corner of the reading glass, the same as that of a large subtitle card; the strip of main points at its foot; the buttons for what stands out.
const ROUND: f32 = 26.0; const FOOT: f32 = 46.0; const STRIP: (f32, f32) = (736.0, 104.0);
const LOUD: u8 = 0; const KEEP: u8 = 1; const TONE: u8 = 2;

#[derive(Clone, PartialEq)]
enum Act { Style(u8), Pair, Wake(Wake), Look(String), Font(Font), Voice(String), /** a voice slot of a foreign language: male or female, previewed */ Slot(bool), /** "Giọng của tôi": the owner's voice for English */ Own, Reply(&'static str), /** one of the three knobs */ Knob(u8), /** puts a knob back to its usual place */ Usual(u8), /** page of the panel */ Tab(u8), /** hide or bring back the buttons */ Tuck, /** reading: next way to show it, hold still, read aloud, whole paragraphs, no menus */ View, Pause, Aloud, Menus, /** a voice for every speaker */ Match, /** reading: open the buttons for what stands out, choose how, choose what, show a phrase in the text */ Strip, Emph(u8), Stress(u8), Show(String), /** language of the buttons */ Lang(&'static str), /** edges being pulled: left 1, top 2, right 4, bottom 8 */ Grip(u8), /** the slider beside the reading glass: its tone, -100 at the foot to +100 at the top */ Tone, Drag }
/// Holding the card itself, not one of its edges.
const MOVE: u8 = 16;
/// Value, 0 to 100, for a pointer at this distance from a knob's middle. In the gap at the bottom it stays at the end it is at, so it cannot jump to the other.
fn turn_to(x: f32, y: f32, now: f32) -> Option<f32> {
    if x.hypot(y) < 14.0 { return None; }
    let a = x.atan2(-y).to_degrees(); let v = (a.clamp(-135.0, 135.0) + 135.0) / 2.7;
    Some(if a.abs() > 135.0 && (v - now).abs() > 50.0 { 100.0 - v } else { v })
}
fn key_step(k: &Key, shift: bool, v: i8) -> Option<i8> {
    let n = if shift { 5 } else { 1 }; let v = v as i32;
    Some(match k { Key::Named(NamedKey::ArrowLeft | NamedKey::ArrowDown) => v - n, Key::Named(NamedKey::ArrowRight | NamedKey::ArrowUp) => v + n,
        Key::Named(NamedKey::PageDown) => v - 5, Key::Named(NamedKey::PageUp) => v + 5, Key::Named(NamedKey::Home) => -100, Key::Named(NamedKey::End) => 100, _ => return None }.clamp(-100, 100) as i8)
}
/// Where the pointer is and whether its button is down. A test can put "x y down" in the file KD_MOUSE, so it need not take the user's mouse.
fn mouse() -> (Point, bool) {
    if let Some(t) = std::env::var_os("KD_MOUSE").map(|f| (0..50).find_map(|_| std::fs::read_to_string(&f).ok()).unwrap_or_default()) { let v: Vec<i32> = t.split_whitespace().filter_map(|x| x.parse().ok()).collect(); if let [x, y, d] = v[..] { return (Point { x, y }, d != 0); } }
    sys::pointer()
}
/// The glass colours of the three styles: 0 the tokens' own (dark green, clear), 1 light blue, 2 warm amber. Text on each stays readable: dark on light, light on dark.
/// The line of the speaker under the subtitle: the gender when it is settled, otherwise "Tự động". A gender that is not settled is never guessed.
fn speaker_line(ui: &str, s: Option<(bool, bool)>) -> String {
    let who = match s { Some((male, true)) => i18n::tr(ui, if male { "Nam" } else { "Nữ" }), _ => i18n::tr(ui, "Tự động") };
    format!("{}: {who}", i18n::tr(ui, "Người nói"))
}
/// The languages other than Vietnamese, which have their own two voices in the grid.
const FOREIGN: [&str; 6] = ["en", "zh", "de", "ja", "fr", "ko"];
/// What a slot of the voice grid says about its voice: from where it comes, and when only one voice stands for it.
fn badge(s: &voices::Slot) -> String {
    match s.availability { "piper_ready" => "Piper".into(), "single_voice_fallback" => "1 giọng".into(), "os_fallback" => format!("OS · {}", s.voice), _ => "Chưa có giọng".into() }
}
fn palette(style: u8, base: ([f32; 3], [f32; 3])) -> ([f32; 3], [f32; 3]) { match style { 1 => ([20.0, 36.0, 62.0], [222.0, 236.0, 252.0]), 2 => ([44.0, 28.0, 14.0], [255.0, 238.0, 210.0]), _ => base } }
fn tone_name(v: i8, light: bool) -> &'static str { match v { -100 => "Tối đặc", 100 => "Sáng đặc", 0 => "Kính trong", -99..=-56 => "Tối", 56..=99 => "Sáng", _ if light => "Sáng trong", _ => "Tối trong" } }
#[derive(Clone)]
enum Skin { /** body colour, text opacity */ Flat(Rgba, f32), Glass(Pane), /** exactly this */ Raw(Style) }
/// A picture instead of a body: a paragraph, or the page's colour over letters. With its opacity.
#[derive(Clone)]
enum Pic { Text(Rich, f32) }
fn flat(top: Rgba, border: Rgba, label: Rgba) -> Skin { Skin::Raw(Style { fill: [0.0; 4], border, top, bottom: [0.0; 4], shadow: [0.0; 4], label, shadow_y: 0.0, shadow_blur: 0.0, scale: 1.0, text_shadow: 0.0, depth: 0.0, sink: 0.0 }) }
fn with(c: rich::Rgb, a: f32) -> Rgba { [c[0], c[1], c[2], a] }
/// Sheets of glass, from the back to the front.
#[derive(Clone, Copy, PartialEq)]
enum Pane { Plate, /** sunk in, holds a knob */ Well, Tile, Chosen, /** a switch that is off: dark, with a violet-red ground */ Off, /** in the colour of a look; true is the chosen one */ Look(usize, bool), Glow(Rgba) }
#[derive(Clone)]
struct Node { key: u16, rect: [f32; 4], skin: Skin, label: String, px: f32, radius: f32, opacity: f32, wrap: bool, font: Font, act: Option<Act>, left: bool, art: Art, pic: Option<Pic>, /** only this part shows */ clip: Option<[f32; 4]> }

/// How blurred the frosted pieces of the reading glass are, as before.
const FROST: f32 = 14.0;
/// `soft` is the desktop behind the glass, sharp in reading mode; `frost` is the same desktop blurred, for the frosted plates behind the text.
struct Gfx { win: Arc<Window>, surf: wgpu::Surface<'static>, conf: wgpu::SurfaceConfiguration, r: Renderer, soft: Soft, frost: Soft, back: wgpu::Texture }
struct Anim { from: Style, to: Style, t0: Instant }

pub struct Ui {
    s: Arc<Shared>, t: Tokens, base: ([f32; 3], [f32; 3]), say: Sender<Say>, g: Option<Gfx>, anim: HashMap<u16, Anim>,
    hover: Option<u16>, down: Option<u16>, near: bool, near_at: Instant, through: bool, panel: bool, tucked: bool, pressed: bool,
    /// Edge being pulled: which, where the pointer was, and the card and window at that moment.
    grip: Option<(u8, Point, (f32, f32), PhysicalPosition<i32>)>, dirty: Option<Instant>, robot: bool, /** the tone slider is being dragged */ slider: bool,
    /// Slider being dragged: by the number or by the knob, start height, value at the start.
    /// Knob being turned, and the page of the panel that is open.
    knob: Option<u8>, tab: u8, /** finger on the screen: its id and what it touched first */ finger: Option<(u64, u16)>, shift: bool, focus: bool,
    /** the tone slider: when it was last touched, how visible it is now, and when that was last worked out */ slider_at: Cell<Instant>, slider_a: Cell<f32>, slider_seen: Cell<Instant>,
    /// Test runs only: pictures still to take, as (value or reset, file), and when to take the next.
    steps: Vec<String>, step_at: Instant, page: Option<String>, shoot: Option<String>,
    page_out: Sender<Page>, watcher: Watcher, frame: u32, live: Option<Live>, live_at: Instant, access: Access, access_at: Instant,
    /// Paragraphs that were fitted to their places, when each block first showed, the phrases at the foot of the glass, the block under the pointer, and the phrase just asked for.
    fits: RefCell<HashMap<u64, Rich>>, born: RefCell<HashMap<String, Instant>>, /** when the page under the glass had been read */ frost: Cell<Option<Instant>>, chips: RefCell<Vec<Node>>, cur: Option<String>, lift: Option<(String, Instant)>,
    /// The page is being read out: what has been handed to the voice so far.
    aloud: Option<Vec<String>>,
    /// The registry, and the system's voices, read once; the slots of a language are worked out from them and the probe each time they show.
    reg: serde_json::Value, os: Vec<voices::OsVoice>,
    /// Test runs only: the window stays off the screen (KD_AWAY) and reads the drawn desktop instead of the real one.
    away: bool, sent: bool,
}

impl Ui {
    /// The two voice slots of a foreign language, as they stand now: the Piper voices the probe found working, and the system voices.
    fn slot_grid(&self, lang: &str) -> [voices::Slot; 2] {
        let ready = self.s.piper_ok.lock().unwrap().clone();
        voices::slots(&self.reg, lang, &|m| voices::pick_os(&self.os, lang, Some(m)), &|id| ready.as_ref().is_some_and(|set| set.contains(id)))
    }
    pub fn new(s: Arc<Shared>, mut t: Tokens, say: Sender<Say>, page_out: Sender<Page>) -> Self {
        let base = (t.veil.dark, t.veil.light); let style = s.prefs.lock().unwrap().style; (t.veil.dark, t.veil.light) = palette(style, base);
        let reg = voices::load(&s.root);
        let os = sys::os_list();
        Self { s, t, base, reg, os, say, g: None, anim: HashMap::new(), hover: None, down: None, near: true, near_at: Instant::now(), through: false, panel: false, tucked: false, pressed: false,
            shoot: None, knob: None, tab: 0, finger: None, shift: false, focus: false, slider_at: Cell::new(Instant::now()), slider_a: Cell::new(1.0), slider_seen: Cell::new(Instant::now()), page: std::env::var("KD_PAGE").ok(), step_at: Instant::now() + Duration::from_millis(2500),
            // Either names split by commas, or @file with one JSON object per line (see tools/make_demo.py).
            steps: std::env::var("KD_STEPS").map(|s| match s.strip_prefix('@') { Some(f) => std::fs::read_to_string(f).unwrap().lines().rev().map(String::from).collect(), None => s.split(',').rev().map(String::from).collect() }).unwrap_or_default(),
            grip: None, dirty: None, slider: false, robot: std::env::var_os("KD_EXIT").is_some() && std::env::var_os("KD_MOUSE").is_none(),
            page_out, watcher: Watcher::default(), frame: 0, live: None, live_at: Instant::now() - Duration::from_secs(60), access: accessibility(), access_at: Instant::now(),
            fits: Default::default(), born: Default::default(), frost: Default::default(), chips: Default::default(), cur: None, lift: None, aloud: None, away: std::env::var_os("KD_AWAY").is_some(), sent: false }
    }
    fn tone(&self) -> i8 { if self.access.contrast { -100 } else { self.s.prefs.lock().unwrap().tone } }
    fn light(&self) -> bool { !self.access.contrast && self.s.prefs.lock().unwrap().light }
    /// The panel lies on many layers, so what is behind it has to be calmer.
    fn blur(&self) -> f32 { let b = self.t.veil.blur_at(self.tone()); if self.reading() { 0.0 } else if self.panel { b.max(12.0) } else { b } }
    fn solid(&self) -> bool { self.tone().abs() == 100 }
    fn set_tone(&mut self, v: i8) {
        let mut p = self.s.prefs.lock().unwrap(); if p.tone == v { return; } p.tone = v; p.light = self.t.veil.light_at(v, p.light); drop(p);
        self.dirty = Some(Instant::now()); if let Some(g) = &self.g { g.win.request_redraw(); }
    }
    /// Where a knob stands, 0 to 100.
    fn knob_at(&self, k: u8) -> f32 { match k { LOUD => self.s.prefs.lock().unwrap().loud as f32, KEEP => self.s.keep().0 as f32, _ => (self.tone() as f32 + 100.0) / 2.0 } }
    fn set_knob(&mut self, k: u8, v: f32) {
        let v = v.clamp(0.0, 100.0); let n = v.round() as u8;
        if k == TONE { return self.set_tone(self.t.veil.snapped((v * 2.0 - 100.0).round() as i8)); }
        let mut p = self.s.prefs.lock().unwrap();
        if k == LOUD { p.loud = n; self.s.loud.store(n, Relaxed); } else { p.keep = Some(n); *self.s.tried_at.lock().unwrap() = Some(Instant::now()); }
        drop(p); self.dirty = Some(Instant::now()); if let Some(g) = &self.g { g.win.request_redraw(); }
    }
    fn turn(&mut self, x: f32, y: f32) {
        let Some(k) = self.knob else { return }; let Some(n) = self.nodes().into_iter().find(|n| n.act == Some(Act::Knob(k))) else { return };
        if n.rect[2] > n.rect[3] * 3.0 { self.set_knob(k, (x - n.rect[0]) / n.rect[2] * 100.0); return; }
        if let Some(v) = turn_to(x - n.rect[0] - n.rect[2] / 2.0, y - n.rect[1] - n.rect[3] / 2.0, self.knob_at(k)) { self.set_knob(k, v); }
    }
    /// Colour of a look, and of the letters on it.
    fn tint(&self, i: usize) -> (Rgba, f32) { let l = &self.t.look[i]; match l.back { Back::Light => ([222.0, 234.0, 250.0, 1.0], 16.0), Back::Solid => ([78.0, 81.0, 92.0, 1.0], 255.0), Back::Dark => ([l.tint[0] * 0.8, l.tint[1] * 0.8, l.tint[2] * 0.8, 1.0], 255.0) } }
    fn reading(&self) -> bool { self.s.modes.reading() }
    /// Size of what the user pulls at: the subtitle card, or the reading glass.
    fn size(&self) -> (f32, f32) { let p = self.s.prefs.lock().unwrap(); if self.s.modes.reading() { p.lens } else { p.size } }
    fn controls(&self) -> bool { self.panel || self.grip.is_some() || (!self.s.on.load(Relaxed) && !self.reading()) || self.near || self.near_at.elapsed() < Duration::from_secs(3) }

    /// What can be pointed at, back to front.
    fn nodes(&self) -> Vec<Node> { self.scene(false) }
    fn scene(&self, all: bool) -> Vec<Node> { let mut v = self.build(all); self.localise(&mut v); v }
    /// The same; with `all` also the text of the page and of the subtitle, which are only drawn.
    fn build(&self, all: bool) -> Vec<Node> {
        let p = self.s.prefs.lock().unwrap().clone(); let font = Font::from_key(&p.font); let reading = self.reading(); let (cw, ch) = if reading { p.lens } else { p.size };
        let (on, mic) = (self.s.on.load(Relaxed), self.s.mic.load(Relaxed)); let look = self.t.look.iter().position(|l| l.key == p.look).unwrap_or(0);
        let text = self.s.text.lock().unwrap().clone(); let show = self.controls();
        let base = Node { key: 0, rect: [0.0; 4], skin: Skin::Flat([28.0, 28.0, 32.0, 1.0], 1.0), label: String::new(), px: 16.0, radius: 999.0, opacity: 0.94, wrap: false, font, act: None, left: false, art: Art::None, pic: None, clip: None };
        let mut v = vec![];
        if reading {
            let light = self.light(); let veil = if light { self.t.veil.light } else { self.t.veil.dark }; let a = self.cover_of(&p); let ink = if light { emph::ON_LIGHT.text } else { [255.0; 3] };
            let card = [CX, CY, cw, ch]; let pane = Node { radius: ROUND, opacity: 1.0, art: Art::Pane, ..base.clone() };
            v.push(Node { rect: [CX, CY, 1.0, 1.0], skin: flat([0.0; 4], [0.0; 4], [0.0; 4]), ..pane.clone() });       // a picture cannot come first
            let texts = if all && p.view < 2 { self.page_text(&p, &base, with(veil, a)) } else { vec![] };
            // While the page moves the glass is clear, so that one sees where one is; it frosts over as soon as the page has been read.
            let frost = if p.view == 2 || self.s.patches.lock().unwrap().is_empty() { 0.0 } else if !self.access.motion { 1.0 } else { (self.frost.get().map_or(0.0, |t| t.elapsed().as_secs_f32()) / 0.16).min(1.0) };
            let mut body = Style { fill: [0.0; 4], border: [214.0, 226.0, 226.0, if light { 0.55 } else { 0.62 }], top: [0.0; 4], bottom: [0.0; 4], shadow: [0.0, 0.0, 0.0, 0.32], label: [0.0; 4], shadow_y: 8.0, shadow_blur: 26.0, scale: 1.0, text_shadow: 0.0, depth: 0.0, sink: 0.0 };
            if light { body.border = [120.0, 130.0, 134.0, 0.6]; }
            { let (rim, ink) = (12.0, if light { self.t.veil.light } else { self.t.veil.dark }); let alpha = self.t.veil.at(self.t.veil.card, self.tone()); v.push(Node { key: 1000, rect: [CX - rim, CY - rim, cw + 2.0 * rim, ch + 2.0 * rim], skin: Skin::Raw(Style { fill: with(ink, alpha), border: [0.0; 4], top: [0.0; 4], bottom: [0.0; 4], shadow: [0.0; 4], label: [0.0; 4], shadow_y: 0.0, shadow_blur: 0.0, scale: 1.0, text_shadow: 0.0, depth: 0.0, sink: 0.0 }), radius: ROUND + rim, opacity: 1.0, ..base.clone() }); }
            if frost < 1.0 { v.push(Node { key: 1, rect: card, skin: Skin::Raw(body), ..pane.clone() }); }
            if frost > 0.0 { v.push(Node { key: 1, rect: card, skin: Skin::Flat([28.0, 28.0, 32.0, 1.0], 1.0), radius: ROUND, opacity: frost, ..base.clone() }); }
            v.extend(texts); if all { self.points(&p, &pane, with(veil, a), &v); } if p.emphasis == emph::LIST && p.view < 2 { v.extend(self.chips.borrow().iter().cloned()); }
            if !self.tucked {
                let n = self.s.patches.lock().unwrap().iter().filter(|p| !p.vi.is_empty()).count();
                // The words of the header follow the language of the buttons; the figure is the same in every language.
                let tr = |t: &str| i18n::tr(&p.lang, t);
                let label = if !text.status.is_empty() { tr(&text.status) } else if self.s.modes.paused.load(Relaxed) { format!("{} · {}", tr("Đang đọc"), tr("tạm dừng")) } else if n == 0 { tr("Đang đọc") } else { format!("{} · {n} {}", tr("Đang đọc"), tr("đoạn")) };
                // The upper end of the card itself, with the page blurred behind it.
                let mut head = body; head.fill = with(veil, 0.62); head.shadow = [0.0; 4];
                if frost < 1.0 { v.push(Node { key: 5, rect: card, skin: Skin::Raw(head), radius: ROUND, opacity: 0.94, clip: Some([CX, CY, cw, HEAD]), ..base.clone() }); }
                v.push(Node { key: 7, rect: [CX, CY, cw, HEAD], skin: Skin::Flat([0.0; 4], 0.0), opacity: 0.0, act: Some(Act::Drag), ..base.clone() });
                let tiles = [(17, if self.aloud.is_some() { "Dừng đọc" } else { "Đọc" }, 76.0, Act::Aloud, self.aloud.is_some()), (19, "Bỏ menu", 84.0, Act::Menus, p.skip_menus), (4, "Nhấn từ", 78.0, Act::Strip, p.strip)]; let mut x = CX + cw - 10.0;
                for (key, t, w, act, on) in tiles { x -= w;
                    v.push(Node { key, rect: [x, CY + 10.0, w, HEAD - 20.0], skin: Skin::Glass(if on { Pane::Chosen } else { Pane::Off }), label: t.into(), px: 12.5, radius: 12.0, act: Some(act), opacity: 1.0, art: Art::Sheet, ..base.clone() }); x -= 10.0; }
                if x - CX > 110.0 { v.push(Node { key: 6, rect: [CX + 20.0, CY, x - CX - 24.0, HEAD], skin: flat([0.0; 4], [0.0; 4], with(ink, 1.0)), label, px: 14.0, left: true, ..pane.clone() }); }
            }
        } else if on || self.panel || self.tucked || !text.status.is_empty() {
            let idle = if !on { "Phụ đề sẽ hiện ở đây" } else { "Đang nghe" };
            // Only the words of the window are translated; a sentence of the subtitle is left as it was said.
            let main = if !text.vi.is_empty() { text.vi.clone() } else if text.status.is_empty() { i18n::tr(&p.lang, idle) } else { i18n::tr(&p.lang, &text.status) };
            let label = if text.skipped { format!("{main}  •") } else { main.to_string() }; // the dot marks a sentence that was not read aloud
            v.push(Node { key: 1, rect: [CX, CY, cw, ch], skin: Skin::Flat([28.0, 28.0, 32.0, 1.0], 1.0), label: if text.vi.is_empty() { label } else { String::new() }, px: overlay::text::type_size(cw, ch), radius: 26.0f32.min(ch * 0.3), opacity: 0.92, wrap: true, act: Some(Act::Drag), ..base.clone() });
            // The speaker's line, in the corner of the subtitle: listening only, in the language of the buttons.
            if on { let sp = *self.s.speaker.lock().unwrap(); let line = speaker_line(&p.lang, sp); let w = 10.0 + 6.8 * line.chars().count() as f32; let rect = [CX + 18.0, CY + 6.0, w, 16.0];
                // Two copies of the words, no box: a dark one a pixel down and to the right, so the light words read on a light or a red ground.
                v.push(Node { key: 67, rect: [rect[0] + 1.0, rect[1] + 1.0, rect[2], rect[3]], skin: Skin::Flat([0.0, 0.0, 0.0, 0.0], 0.6), label: line.clone(), px: 11.0, left: true, font: Font::BeVietnam, opacity: 0.0, ..base.clone() });
                v.push(Node { key: 66, rect, skin: Skin::Flat([255.0, 255.0, 255.0, 0.0], 0.92), label: line, px: 11.0, left: true, font: Font::BeVietnam, opacity: 0.0, ..base.clone() }); }
            if all && !text.vi.is_empty() { let mut spans = emph::clause(&text.vi, &text.ideas, if p.sub_emphasis == emph::NONE { [false; 3] } else { p.sub_stress }); if text.skipped { spans.push((" •".into(), rich::PLAIN)); } v.push(self.subtitle(p.sub_emphasis, spans, font, [CX, CY, cw, ch], &base)); }
        }
        if show && !v.is_empty() {
            let mut sign = Node { key: 3, rect: [CX + cw - 28.0, CY + ch - 28.0, 24.0, 24.0], skin: Skin::Flat([255.0, 255.0, 255.0, 0.0], 0.72), label: "◢".into(), px: 13.0, opacity: 0.0, font: Font::Segoe, ..base.clone() };
            if reading { sign.skin = flat([0.0; 4], [0.0; 4], with(self.page_ink(&p).text, 0.6)); sign.opacity = 1.0; sign.art = Art::Pane; } v.push(sign);
            // A slider beside the reading glass for its tone: -100 black at the foot, +100 bright at the top. Dragging it changes the tone at once.
            if reading {
                let tx = CX + cw + 16.0; let k = ((self.tone() as f32 + 100.0) / 200.0).clamp(0.0, 1.0);
                // Shown for five seconds after it was last touched, then it fades out; hovering brings it back, fading in.
                let now = Instant::now(); let gap = (now - self.slider_seen.get()).as_secs_f32(); let dt = gap.min(0.1); self.slider_seen.set(now);
                // Coming back to the reading glass after a pause counts as a touch: the slider shows for five seconds again.
                if gap > 1.0 { self.slider_at.set(now); }
                let target = if self.slider || self.slider_at.get().elapsed() < Duration::from_secs(5) { 1.0 } else { 0.0 };
                let a = self.slider_a.get(); let a = if (a - target).abs() < 0.02 { target } else { a + (target - a) * (dt / 0.25).min(1.0) }; self.slider_a.set(a);
                if a != target { if let Some(g) = &self.g { g.win.request_redraw(); } }                let sa = a;
                // Reference style: a dark rail, a bright gradient filled up to a glossy round thumb.
                let ky = CY + ch * (1.0 - k);
                let raw = |key: u16, r: [f32; 4], fill: Rgba, border: Rgba, top: Rgba, bottom: Rgba, shadow: Rgba, blur: f32, radius: f32, act: Option<Act>| Node { key, rect: r, skin: Skin::Raw(Style { fill, border, top, bottom, shadow, label: [0.0; 4], shadow_y: 2.0, shadow_blur: blur, scale: 1.0, text_shadow: 0.0, depth: 0.0, sink: 0.0 }), radius, opacity: sa, act, ..base.clone() };
                // The same liquid glass as the buttons: a sunk well for the rail, a bright sheet for the part already run, a glass tile for the thumb.
                let gl = |key: u16, r: [f32; 4], p: Pane, radius: f32, act: Option<Act>| Node { key, rect: r, skin: Skin::Glass(p), label: String::new(), px: 12.0, radius, opacity: sa, art: Art::Sheet, act, ..base.clone() };
                v.push(gl(70, [tx, CY, 22.0, ch], Pane::Well, 11.0, Some(Act::Tone)));
                v.push(gl(75, [tx + 4.0, ky, 14.0, CY + ch - ky], Pane::Chosen, 7.0, None));
                // Everything is centred on the rail's axis (tx + 11): the halo, the thumb and its gloss. No numbers, no ticks.
                let axis = tx + 11.0;
                // While it is dragged, a green halo lights up around the thumb.
                if self.slider { v.push(raw(86, [axis - 26.0, ky - 26.0, 52.0, 52.0], [70.0, 220.0, 130.0, 0.32], [0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4], 0.0, 26.0, None)); }
                v.push(gl(71, [axis - 14.0, ky - 14.0, 28.0, 28.0], Pane::Tile, 14.0, Some(Act::Tone)));
                v.push(raw(85, [axis - 6.0, ky - 9.0, 12.0, 5.0], [255.0, 255.0, 255.0, 0.9], [0.0; 4], [0.0; 4], [0.0; 4], [0.0; 4], 0.0, 2.5, None));
            }
            // Every edge and corner of the card can be pulled. The targets are as wide as Windows' own.
            let (e, c) = (10.0, 26.0); let (l, t, rr, b) = (CX, CY, CX + cw, CY + ch);
            for (i, (m, rect)) in [(1, [l - e, t, 2.0 * e, ch]), (4, [rr - e, t, 2.0 * e, ch]), (2, [l, t - e, cw, 2.0 * e]), (8, [l, b - e, cw, 2.0 * e]),
                (3, [l - e, t - e, c, c]), (6, [rr + e - c, t - e, c, c]), (9, [l - e, b + e - c, c, c]), (12, [rr + e - c, b + e - c, c, c])].into_iter().enumerate() {
                v.push(Node { key: 90 + i as u16, rect, skin: Skin::Flat([0.0; 4], 0.0), opacity: 0.0, act: Some(Act::Grip(m)), ..base.clone() });
            }
        }
        if !show { return v; }
        if self.tucked {
            // Only the sign itself, with a light around it and no ground: white on dark, blue on a light page.
            let dark = if reading { std::ptr::eq(self.page_ink(&p), &emph::ON_DARK) } else { !self.light() };
            let hot = if self.hover == Some(15) { 1.0 } else { 0.0 };
            v.push(Node { key: 15, rect: [CX + cw - 54.0, CY + 6.0, 40.0, 30.0], skin: if dark { flat([64.0, 156.0, 255.0, 0.75 + 0.25 * hot], [0.0; 4], [255.0, 255.0, 255.0, 1.0]) } else { flat([59.0, 130.0, 246.0, 0.42 + 0.35 * hot], [0.0; 4], [29.0, 78.0, 216.0, 1.0]) },
                opacity: 1.0, art: Art::Bars, act: Some(Act::Tuck), ..base.clone() });
            return v;
        }
        // The bar: a sheet of dark glass with the buttons on it.
        let glass = |key, rect, p, radius| Node { key, rect, skin: Skin::Glass(p), radius, opacity: 1.0, art: if matches!(p, Pane::Glow(_)) { Art::Glow } else { Art::Sheet }, ..base.clone() };
        let bw = if sys::CAN_READ { 760.0 } else { 604.0 } + if reading { 0.0 } else { 106.0 }; let mut x = self.on_screen(CX + (cw - bw) / 2.0, bw);
        v.push(Node { key: 9, rect: [x, CY - 82.0, bw, 62.0], skin: Skin::Flat(DOCK, 1.0), radius: 20.0, opacity: 0.96, act: Some(Act::Drag), ..base.clone() });
        v.push(glass(8, [x, CY - 82.0, bw, 62.0], Pane::Plate, 20.0)); x += 10.0;
        if sys::CAN_READ { for (key, w, label, on) in [(40, 70.0, "Nghe", !reading), (41, 70.0, "Đọc", reading)] { v.push(Node { label: i18n::tr(&p.lang, label), px: 15.5, act: Some(Act::Wake(Wake::Reading)).filter(|_| !on), ..glass(key, [x, CY - 72.0, w, 42.0], if on { Pane::Chosen } else { Pane::Off }, 12.0) }); x += w + 8.0; } }
        for (key, w, label, act) in [(10, 164.0, if reading { ["Đè dịch", "Song ngữ", "Gốc"][p.view as usize] } else if on { "Tắt dịch" } else { "Bật dịch" }, Wake::Toggle), (11, 122.0, if reading { if self.s.modes.paused.load(Relaxed) { "Quét tiếp" } else { "Tạm dừng" } } else if mic { "Micro" } else { "Máy tính" }, Wake::Source),
            (12, 122.0, if self.panel { "Đóng bảng" } else { "Tùy chọn" }, Wake::Panel), (4, 98.0, "Nhấn từ", Wake::Redraw), (14, 98.0, "Ẩn nút", Wake::Redraw), (13, 46.0, "×", Wake::Quit)] {
            if key == 4 && reading { continue; }      // there it is on the glass itself
            v.push(Node { label: label.into(), px: if key == 13 { 22.0 } else { 15.5 }, font: if key == 13 { Font::Segoe } else { font }, act: Some(if key == 4 { Act::Strip } else if key == 14 { Act::Tuck } else if reading && key == 10 { Act::View } else if reading && key == 11 { Act::Pause } else if key == 13 && self.panel { Act::Wake(Wake::Panel) } else { Act::Wake(act) }),
                ..glass(key, [x, CY - 72.0, w, 42.0], if key == 10 || (key == 4 && p.sub_strip) { Pane::Chosen } else if key == 4 { Pane::Off } else { Pane::Tile }, 12.0) });
            x += w + 8.0;
        }
        if p.marks(reading).2 && !self.panel { self.strip(&p, all, &base, &mut v); }
        if self.panel {
            let (x, y) = (self.on_screen(CX + (cw - PW) / 2.0, PW), if self.below() { if reading { CY + HEAD + 8.0 } else { CY + ch + 14.0 } } else { CY - 92.0 - PH }); let at = |dx: f32, dy: f32, w: f32, h: f32| [x + dx, y + dy, w, h];
            v.push(Node { key: 20, rect: at(0.0, 0.0, PW, PH), skin: Skin::Flat(DOCK, 1.0), radius: 26.0, opacity: 0.97, act: Some(Act::Drag), ..base.clone() });
            let text = |key, r: [f32; 4], t: &str, px, a| Node { key, rect: r, skin: Skin::Flat([255.0, 255.0, 255.0, 0.0], a), label: t.into(), px, opacity: 0.0, font: Font::BeVietnam, ..base.clone() };
            // Light behind the glass, in the colours of the knobs and of the chosen look.
            for (i, (c, r)) in [(ARC[0][0], at(4.0, 4.0, 330.0, 330.0)), (ARC[1][0], at(235.0, 2.0, 390.0, 390.0)), (ARC[2][0], at(526.0, 4.0, 330.0, 330.0)), (self.tint(look).0, at(20.0, 150.0, 820.0, 286.0))].into_iter().enumerate() {
                v.push(glass(140 + i as u16, r, Pane::Glow([c[0], c[1], c[2], [0.34, 0.40, 0.34, 0.30][i]]), 0.0)); }
            v.push(glass(21, at(0.0, 0.0, PW, PH), Pane::Plate, 26.0));
            v.push(Node { left: true, font: Font::Montserrat, ..text(22, at(26.0, 10.0, 240.0, 30.0), "GlossLens", 19.0, 1.0) });
            for (i, (k, name)) in [(0u8, "Tối"), (1, "Sáng"), (2, "Ấm")].into_iter().enumerate() { v.push(Node { label: i18n::tr(&p.lang, name), px: 12.0, font, act: Some(Act::Style(k)), ..glass(292 + i as u16, at(560.0 + 92.0 * i as f32, 9.0, 84.0, 26.0), if p.style == k { Pane::Chosen } else { Pane::Tile }, 12.0) }); }
            v.push(Node { left: true, ..text(23, at(150.0, 13.0, 400.0, 26.0), if self.access.contrast { sys::CONTRAST_ON } else { "Xoay núm để chỉnh, lăn chuột để chỉnh từng chút" }, 12.0, 0.92) });
            // Three bars, one for each setting: the voice's volume, the original sound, the glass's background. A bar is dragged or scrolled like a knob.
            let keep = p.keep.is_none(); let tone = self.tone();
            for (k, title, val, act, usual) in [
                (LOUD, "Âm lượng giọng",if p.loud == 0 { "Tắt".into() } else { format!("{}%", p.loud) }, "Đặt lại", p.loud == 100),
                (KEEP, "Tiếng gốc khi đọc", match self.s.keep().0 { 0 => "Tắt".into(), n => format!("{n}%") }, "Tự động", keep),
                (TONE, if reading { "Nền kính" } else { "Nền phụ đề" }, if tone > 0 { format!("+{tone}") } else { tone.to_string() }, "Đặt lại", tone == 0)] {
                let i = k as u16; let (bx, by, bw) = (26.0, 52.0 + 74.0 * i as f32, 700.0); let raw_v = self.knob_at(k); let frac = (raw_v / 100.0).clamp(0.0, 1.0);
                let r = at(bx, by + 30.0, bw * frac, 14.0);
                v.push(text(113 + i, at(bx, by, 420.0, 22.0), title, 14.0, 1.0));
                v.push(text(116 + i, at(bx + bw - 120.0, by, 120.0, 22.0), &val, 14.0, 1.0));
                if k == KEEP && !sys::CAN_DUCK { v.push(Node { wrap: true, ..text(119 + i, at(bx, by + 30.0, 800.0, 40.0), sys::NO_DUCK, 13.0, 0.9) }); continue; }
                let solid = |key: u16, r: [f32; 4], fill: Rgba, radius: f32| Node { key, rect: r, skin: Skin::Raw(Style { fill, border: [1.0, 1.0, 1.0, 0.18], top: [0.0; 4], bottom: [0.0; 4], shadow: [0.0, 0.0, 0.0, 0.25], label: [0.0; 4], shadow_y: 2.0, shadow_blur: 6.0, scale: 1.0, text_shadow: 0.0, depth: 0.0, sink: 0.0 }), radius, opacity: 1.0, ..base.clone() };
                v.push(glass(110 + i, at(bx, by + 30.0, bw, 14.0), Pane::Well, 7.0));
                // The filled part: emerald #00E676 at 90 %, drawn flat so the button colours do not change it.
                v.push(solid(286 + i, r, [0.0, 230.0, 118.0, 0.9], 7.0));
                v.push(glass(289 + i, at(bx + bw * frac - 11.0, by + 25.0, 22.0, 22.0), Pane::Tile, 11.0));
                // Invisible grab area. It is a knob action, so its style would take the knob's light arc colours: opacity 0 keeps it off the screen.
                v.push(Node { key: 81 + i, rect: at(bx, by + 22.0, bw, 30.0), skin: Skin::Flat([0.0; 4], 0.0), act: Some(Act::Knob(k)), opacity: 0.0, ..base.clone() });
                v.push(Node { label: act.into(), px: 12.5, act: Some(Act::Usual(k)), ..glass(84 + i, at(bx + bw + 6.0, by + 26.0, 92.0, 28.0), if usual && k == KEEP { Pane::Chosen } else { Pane::Tile }, 9.0) });
            }
            // Pages on the left, what they hold on the right.
            v.push(glass(123, at(16.0, 292.0, 828.0, 132.0), Pane::Well, 18.0));
            for (i, t) in ["Giọng đọc", "Phông chữ", "Màu sắc", "Ngôn ngữ"].into_iter().enumerate() { v.push(Node { label: t.into(), px: 13.0, act: Some(Act::Tab(i as u8)), ..glass(24 + i as u16, at(26.0, 299.0 + 30.0 * i as f32, 150.0, 27.0), if self.tab == i as u8 { Pane::Chosen } else { Pane::Tile }, 10.0) }); }
            let pane = |on| if on { Pane::Chosen } else { Pane::Tile };
            match self.tab {
                0 => { let place = |i: usize| at(190.0 + 93.4 * (i % 7) as f32, 301.0 + 59.5 * (i / 7) as f32, 87.4, 53.5); use config::{Gender::*, Region::*};
                    let mut tile = |i: usize, on: bool, act, name: &str, sub: &str| { let (r, k) = (place(i), i as u16); v.push(Node { act: Some(act), ..glass(200 + k, r, pane(on), 11.0) });
                        v.push(Node { font, ..text(220 + k, [r[0], r[1] + 6.0, r[2], 24.0], name, 13.0, 1.0) }); v.push(text(240 + k, [r[0], r[1] + 30.0, r[2], 16.0], sub, 10.0, 0.95)); };
                    tile(0, p.match_voices, Act::Match, "Tự khớp", "mỗi người 1 giọng");
                    // One of the two rules at a time: while "Tự khớp" is on, a single voice is not chosen; a single voice switches it off.
                    // A language other than Vietnamese shows its own two voices, with where each comes from; choosing one plays a sample in it.
                    if FOREIGN.contains(&p.reply.as_str()) { let sl = self.slot_grid(&p.reply);
                        for (i, sl) in sl.iter().enumerate() { tile(i + 1, false, Act::Slot(sl.male), &i18n::tr(&p.lang, if sl.male { "Nam" } else { "Nữ" }), &i18n::tr(&p.lang, &badge(sl))); }
                        if p.reply == "en" { tile(3, p.clone, Act::Own, &i18n::tr(&p.lang, "Giọng của tôi"), "giọng bạn"); }
                    } else {
                        for (i, o) in self.s.cfg.tts_voice.voices.iter().enumerate().take(13) { let on = !p.match_voices && o.name == p.voice; let busy = on && self.s.sampling.load(Relaxed);
                            tile(i + 1, on, Act::Voice(o.name.clone()), &if busy { format!("♪ {}", o.name) } else { o.name.clone() }, &format!("{} · {}", i18n::tr(&p.lang, if o.gender == Male { "Nam" } else { "Nữ" }), i18n::tr(&p.lang, match o.region { North => "Bắc", Central => "Trung", South => "Nam bộ" }))); }
                    } }
                1 => for (i, f) in Font::ALL.iter().enumerate() { let (dx, dy) = (190.0 + 216.0 * (i % 3) as f32, 301.0 + 59.5 * (i / 3) as f32); let k = i as u16;
                    v.push(Node { act: Some(Act::Font(*f)), ..glass(41 + k, at(dx, dy, 208.0, 53.5), pane(*f == font), 12.0) });
                    v.push(Node { font: *f, ..text(130 + k, at(dx, dy + 4.0, 208.0, 28.0), "Phụ đề Việt", 18.0, 1.0) }); v.push(text(136 + k, at(dx, dy + 32.0, 208.0, 16.0), f.name(), 11.0, 0.95)); },
                2 => for (i, l) in self.t.look.iter().enumerate() { v.push(Node { label: l.name.clone(), px: 13.0, font, act: Some(Act::Look(l.key.clone())), ..glass(31 + i as u16, at(190.0 + 216.0 * (i % 3) as f32, 301.0 + 59.5 * (i / 3) as f32, 208.0, 53.5), Pane::Look(i, i == look), 12.0) }); },
                _ => {
                    // One row: the language the subtitles and the voice go to. The source is recognised by itself.
                    const OUT: [&str; 7] = ["vi", "en", "zh", "de", "ja", "fr", "ko"];
                    v.push(Node { left: true, ..text(130, at(176.0, 300.0, 680.0, 16.0), &i18n::tr(&p.lang, "Đọc và dịch sang"), 11.5, 0.95) });
                    v.push(Node { label: i18n::tr(&p.lang, "Hai người nói hai thứ tiếng"), px: 13.0, font, act: Some(Act::Pair), ..glass(270, at(176.0, 376.0, 652.0, 44.0), pane(p.pair), 12.0) });
                    for (i, k) in OUT.into_iter().enumerate() { let name = if k == "de" { i18n::tr(&p.lang, "Tiếng Đức") } else { i18n::lang_name(&p.lang, k).to_string() }; v.push(Node { label: name, px: 13.0, font, act: Some(Act::Reply(k)), ..glass(260 + i as u16, at(176.0 + 94.0 * i as f32, 326.0, 88.0, 44.0), pane(k == p.reply || (k == "vi" && p.reply == "auto")), 12.0) }); } }
            }
        }
        v
    }

    /// Letters that can be read on the page as the glass shows it.
    fn page_ink(&self, p: &config::Prefs) -> &'static emph::Ink {
        let veil = if self.light() { self.t.veil.light } else { self.t.veil.dark }; let back = self.s.patches.lock().unwrap().first().map_or([255.0; 3], |q| q.cover.back); emph::ink_on(emph::mix(back, veil, self.cover_of(p)))
    }
    /// How much of the page's colour the reading glass takes: the same sheet as the subtitle card, from clear glass at 0 to solid at both ends. None over the bare original.
    fn cover_of(&self, p: &config::Prefs) -> f32 { if p.view < 2 { self.t.veil.at(self.t.veil.card, self.tone()) } else { 0.0 } }
    /// Puts the words of the app into the language chosen for them. Names, translations and what stands on the page are left alone.
    /// Plays one sample on the preview: each click numbers its sample, so the newest one replaces the older ones.
    fn preview(&self, text: String, lang: String, who: Option<(u32, Option<bool>, bool)>) {
        static SEQ: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let seq = SEQ.fetch_add(1, Relaxed) + 1; let _ = self.say.send(Say::preview(text, lang, who, seq));
    }
    fn localise(&self, v: &mut [Node]) {
        let lang = self.s.prefs.lock().unwrap().lang.clone(); let one = |t: &str| match t.split_once(' ') { Some((n, w)) if n.bytes().all(|b| b.is_ascii_digit()) => format!("{n} {}", i18n::tr(&lang, w)), _ => i18n::tr(&lang, t) };
        for n in v.iter_mut().filter(|n| !n.label.is_empty() && !matches!(n.key, 180..=189 | 221..=239 | 260..=275)) {
            let t = if n.label.contains(" · ") { n.label.split(" · ").map(one).collect::<Vec<_>>().join(" · ") } else { one(&n.label) };
            if t != n.label { if !i18n::latin(&lang) { n.font = Font::Segoe; } n.label = t; }
        }
    }
    fn dpr(&self) -> f32 { self.g.as_ref().map_or(1.0, |g| g.win.scale_factor() as f32) }
    /// The subtitle, with one or two phrases that stand out.
    fn subtitle(&self, style: u8, spans: Vec<(String, u8)>, font: Font, rect: [f32; 4], base: &Node) -> Node {
        let (v, set, d, glass) = (self.t.veil, self.tone(), self.dpr(), self.glassy()); let ink = if self.light() { &emph::ON_LIGHT } else { &emph::ON_DARK }; let ground = if self.light() { v.light } else { v.dark };
        // The worst page behind the card: white behind a dark one, black behind a light one.
        let worst = if glass { emph::mix(if self.light() { [0.0; 3] } else { [255.0; 3] }, ground, v.at(v.card, set)) } else { ground }; let halo = if glass { v.halo_at(set) } else { 0.0 };
        // With a full outline the letters stand on that, not on the page. Where the plain words step back, they are lighter too.
        let worst = if halo > 2.0 { ground } else { worst };
        let mut paint = emph::paint(style, ink, worst, if matches!(style, emph::SPOT | emph::SKIM) { 500 } else { 600 }, false); paint.halo = halo; for h in &mut paint.mark_halo { *h = h.max(halo); }
        let r = Rich { spans, font, px: overlay::text::type_size(rect[2], rect[3]) * d, w: (rect[2] * d) as u32, h: (rect[3] * d) as u32, line: 1.35, centre: true, paint, lift: None };
        Node { key: 2, rect, pic: Some(Pic::Text(r, 1.0)), ..base.clone() }
    }

    /// The translations, set in the places of the originals as if the page had been written that way: the glass blurs the originals away. `veil` is the glass over the page.
    fn page_text(&self, p: &config::Prefs, base: &Node, veil: Rgba) -> Vec<Node> {
        let mut texts = vec![]; let Some((o, d)) = self.g.as_ref().and_then(|g| Some((g.win.outer_position().ok()?, g.win.scale_factor() as f32))) else { return texts };
        let foot = if p.emphasis == emph::LIST { FOOT } else { 0.0 }; let glass: lens::Rect = [CX, CY + HEAD, p.lens.0, p.lens.1 - HEAD]; let clip = Some([glass[0], glass[1], glass[2], glass[3] - foot]); let all = self.s.patches.lock().unwrap(); let now = Instant::now();
        let place = |r: &lens::Rect| [(r[0] - o.x as f32) / d, (r[1] - o.y as f32) / d, r[2] / d, r[3] / d]; let seen = |q: &Patch| lens::inside(&place(&q.r), &glass) >= 0.05;
        let mut born = self.born.borrow_mut(); if born.len() > 300 { born.retain(|k, _| all.iter().any(|q| q.src == *k)); } if all.is_empty() { born.clear(); self.frost.set(None); } else if self.frost.get().is_none() { self.frost.set(Some(now)); }
        let follow = self.cur.as_ref().filter(|c| all.iter().any(|q| q.src == **c)).cloned().or_else(|| all.iter().find(|q| q.kind == lens::Kind::Body && !q.vi.is_empty() && seen(q)).map(|q| q.src.clone()));
        for q in all.iter().filter(|q| seen(q)).take(80) {
            use lens::Kind::*; let r = place(&q.r);
            // A frosted plate behind each block: the page is blurred only where there is text to read; the pictures around it stay sharp.
            if !q.skip { texts.push(Node { key: 400, rect: [r[0] - 6.0, r[1] - 4.0, r[2] + 12.0, r[3] + 8.0], skin: Skin::Raw(Style { fill: veil, border: [0.0; 4], top: [0.0; 4], bottom: [0.0; 4], shadow: [0.0; 4], label: [0.0; 4], shadow_y: 0.0, shadow_blur: 0.0, scale: 1.0, text_shadow: 0.0, depth: 0.0, sink: 0.0 }), radius: 8.0, opacity: 1.0, clip, ..base.clone() }); }
            let done = !q.vi.is_empty(); let ground = emph::mix(q.cover.back, [veil[0], veil[1], veil[2]], veil[3]);
            let age = if done && self.access.motion { (now - *born.entry(q.src.clone()).or_insert(now)).as_secs_f32() / 0.16 } else { 1.0 }; let shown = age.clamp(0.0, 1.0);
            let ink = emph::ink_on(ground); let weight = match q.kind { Title => 800, Lead => 600, Cell if q.head => 600, _ => 400 }; let h = q.h / d; let px = (h * 0.94).clamp(11.0, 44.0); let single = q.lines <= 1;
            let style = if q.kind == Cell && p.emphasis == emph::SKIM { 0 } else { p.emphasis }; let quiet = !done || (style == emph::FOLLOW && follow.as_ref() != Some(&q.src));
            // A block outside the languages list keeps its own text and colours, drawn plainly on the page's colour, not under the veil.
            let paint = if q.skip { emph::paint(emph::NONE, emph::ink_on(q.cover.back), q.cover.back, weight, true) } else { emph::paint(style, ink, ground, weight, quiet) }; let line = if q.kind == Title { 1.22 } else if single { 1.42 } else { ((r[3] - h) / (q.lines - 1) as f32 / px).clamp(1.30, 1.60) };
            // A single line may run on to the right, up to the next text or the edge of the glass: Vietnamese is often longer.
            let next = all.iter().filter(|z| z.src != q.src || z.r != q.r).map(|z| place(&z.r)).filter(|z| z[0] >= r[0] + r[2] - 2.0 && z[1] < r[1] + r[3] && z[1] + z[3] > r[1]).map(|z| z[0] - 10.0).fold(glass[0] + glass[2] - 16.0, f32::min);
            let wide = if single { r[2].max((r[2] * 1.7).min(next - r[0])) } else { r[2] * 1.01 }; let room = (q.room / d).max(r[3]);
            let what = if style == emph::NONE || quiet || matches!(q.kind, Title | Cell) { [false; 3] } else { p.stress }; let spans = if done { emph::page(&q.vi, &q.ideas, what) } else { vec![(q.src.clone(), rich::PLAIN)] };
            let make = |spans, px: f32, paint: Look, line| Rich { spans, font: base.font, px: px * d, w: (wide * d).max(8.0) as u32, h: 0, line, centre: false, paint, lift: None };
            let fit = |r: Rich, room: f32, least: f32| { let k = r.key() ^ ((room * 8.0) as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15); let mut m = self.fits.borrow_mut(); if m.len() > 600 { m.clear(); } m.entry(k).or_insert_with(|| { let mut r = r; r.fit(room * d, least); r }).clone() };
            // A bullet goes under with the page; it comes back in the same measure.
            if let (Some(x), true) = (q.dot, veil[3] > 0.02) { let s = h * 0.3; texts.push(Node { key: 301, rect: [r[0] - x / d - s / 2.0, r[1] + h * 0.5 - s / 2.0, s, s], skin: flat(with(paint.ink, veil[3]), [0.0; 4], [0.0; 4]), radius: s, opacity: 1.0, art: Art::Pane, clip, ..base.clone() }); }
            let mut put = |mut t: Rich, y: f32| { if let Some((s, at)) = &self.lift { if t.spans.iter().any(|x| x.1 > 0 && x.0 == *s) { let k = at.elapsed().as_secs_f32(); if k < 1.0 { t.lift = Some((s.clone(), (k * std::f32::consts::TAU).sin().abs() * t.px * 0.22)); } } }
                texts.push(Node { key: 300, rect: [r[0], y, wide, t.h as f32 / d], pic: Some(Pic::Text(t, shown)), clip, ..base.clone() }); };
            if p.view == 1 && done && !matches!(q.kind, Cell) && q.src != q.vi {
                // Both texts share the free height and get smaller together; when that is not enough, the original gives way.
                let small = Look { ink: emph::dim(paint.ink, ground), weight: 400, skim: false, ..paint };
                let both = (0..=10).find_map(|k| { let v = px * (1.0 - 0.035 * k as f32); let (a, b) = (fit(make(vec![(q.src.clone(), rich::PLAIN)], (v * 0.76).max(9.0), small, 1.3), 9999.0, 1.0), fit(make(spans.clone(), v, paint, line.min(1.4)), 9999.0, 1.0)); ((a.h + b.h) as f32 / d <= room + 2.0).then_some((a, b)) });
                if let Some((a, b)) = both { let y = r[1] - 1.0; let h = a.h as f32 / d; put(a, y); put(b, y + h); continue; }
            }
            let one = px * line * 1.05; let t = fit(make(spans.clone(), px, paint, line), if single { one } else { room }, if single { 0.8 } else { 0.56 });
            let t = if single && t.h as f32 / d > one + 1.0 { fit(make(spans, px, paint, line.min(1.3)), room, 0.56) } else { t };
            // The first line stands where the first line of the original stood.
            let (real, high) = (t.px / d * t.line, t.h as f32 / d); let y = if high <= r[3] && (single || q.kind == Title) { r[1] + (r[3] - high) / 2.0 } else { r[1] + h / 2.0 - real / 2.0 }; put(t, y);
        }
        texts
    }

    /// The main points of the page in a strip at the foot of the glass, for the way of reading that has one. Kept, because hit testing needs them too.
    fn points(&self, p: &config::Prefs, pane: &Node, veil: Rgba, v: &[Node]) {
        let mut out = vec![]; let mut got: Vec<(u8, &str)> = vec![];
        if p.emphasis == emph::LIST && p.view < 2 {
            for want in [rich::IDEA, rich::NUMBER, rich::NAME] { for n in v { if let Some(Pic::Text(t, _)) = &n.pic { for (s, k) in &t.spans { if *k == want && got.len() < 6 && !got.iter().any(|g| g.1 == s) { got.push((*k, s)); } } } } }
            let back = self.s.patches.lock().unwrap().first().map_or([255.0; 3], |q| q.cover.back); let ground = emph::mix(back, [veil[0], veil[1], veil[2]], veil[3]); let ink = emph::ink_on(ground).text; let fill = emph::mix(ground, ink, 0.09);
            let (cw, ch) = p.lens; let y = CY + ch - FOOT; let d = self.dpr();
            out.push(Node { key: 179, rect: [CX, CY, cw, ch], skin: flat(with(fill, 1.0), [0.0; 4], [0.0; 4]), clip: Some([CX, y, cw, FOOT]), ..pane.clone() });
            out.push(Node { key: 178, rect: [CX + 20.0, y, 66.0, FOOT], skin: flat([0.0; 4], [0.0; 4], with(ink, 1.0)), label: if got.is_empty() { String::new() } else { "Ý chính".into() }, px: 14.0, left: true, ..pane.clone() });
            let mut x = CX + 90.0;
            for (i, (_, s)) in got.into_iter().enumerate() {
                let probe = Rich { spans: vec![(s.into(), rich::PLAIN)], font: pane.font, px: 14.0 * d, w: 9999, h: 0, line: 1.0, centre: false, paint: Look { ink, weight: 600, strong: 700, marks: [[ink; 2]; 2], pen: [[0.0; 4]; 2], halo: 0.0, mark_halo: [0.0; 2], rim: ink, glow: 0.0, skim: false }, lift: None };
                let w = probe.wide() / d + 24.0; if x + w > CX + cw - 36.0 { continue; } let key = 180 + i as u16; let hot = if self.hover == Some(key) { 0.14 } else { 0.0 };
                out.push(Node { key, rect: [x, y + 8.0, w, 30.0], skin: flat(with(ink, hot), with(ink, 0.8), with(ink, 1.0)), label: s.into(), px: 14.0, radius: 9.0, act: Some(Act::Show(s.into())), ..pane.clone() }); x += w + 8.0;
            }
        }
        *self.chips.borrow_mut() = out;
    }

    /// Where the buttons for what stands out are, and how wide: under the glass, or inside at its foot when there is no room; for the subtitles above the bar, or under the card.
    fn strip_at(&self, p: &config::Prefs) -> (f32, f32, f32) {
        if !self.reading() { let (cw, ch) = p.size; let w = STRIP.0 - (STRIP.0 - 11.0) / 5.0; return (self.on_screen(CX + (cw - w) / 2.0, w), if self.no_room(92.0 + STRIP.1) { CY + ch + 14.0 } else { CY - 92.0 - STRIP.1 }, w); }
        let (cw, ch) = p.lens; let x = self.on_screen(CX + (cw - STRIP.0) / 2.0, STRIP.0); let y = CY + ch + 12.0;
        let end = self.g.as_ref().and_then(|g| Some(((g.win.current_monitor()?, g.win.outer_position().ok()?), g.win.scale_factor() as f32))).filter(|_| !self.away).map_or(H, |((m, o), d)| ((m.position().y + m.size().height as i32 - o.y) as f32 / d).min(H));
        (x, if y + STRIP.1 + 6.0 <= end { y } else { CY + ch - STRIP.1 - 12.0 - if p.emphasis == emph::LIST { FOOT } else { 0.0 } }, STRIP.0)
    }
    /// The ways to present the page, each written the way it looks, and what may stand out. Two of the nine are of no use in a subtitle.
    fn strip(&self, p: &config::Prefs, all: bool, base: &Node, v: &mut Vec<Node>) {
        let (x, y, wide) = self.strip_at(p); let (style, stress, _) = p.marks(self.reading()); let (cols, count) = if self.reading() { (5, 9) } else { (4, 7) }; let d = self.dpr(); let glass = |key, rect, p, radius| Node { key, rect, skin: Skin::Glass(p), radius, opacity: 1.0, art: Art::Sheet, ..base.clone() };
        v.push(Node { key: 160, rect: [x, y, wide, STRIP.1], skin: Skin::Flat(DOCK, 1.0), radius: 20.0, opacity: 0.96, act: Some(Act::Drag), ..base.clone() }); v.push(glass(161, [x, y, wide, STRIP.1], Pane::Plate, 20.0));
        let (w, h) = ((STRIP.0 - 18.0 - 4.0 * 7.0) / 5.0, 40.0); let ground = [40.0, 42.0, 48.0]; let white = [255.0; 3];
        let font = if i18n::latin(&p.lang) { base.font } else { Font::Segoe }; let plain = i18n::whole(&p.lang);
        for (i, name) in emph::STYLES.iter().enumerate().take(count) {
            let (k, on) = (i as u8, style == i as u8); let r = [x + 9.0 + (w + 7.0) * (i % cols) as f32, y + 9.0 + (h + 6.0) * (i / cols) as f32, w, h];
            v.push(Node { act: Some(Act::Emph(k)), label: if on || plain || k == emph::NONE { name.to_string() } else { String::new() }, px: 13.0, ..glass(162 + i as u16, r, if on { Pane::Chosen } else { Pane::Off }, 12.0) });
            if !all || on || plain || k == emph::NONE { continue; } let name = i18n::tr(&p.lang, name);
            let mut paint = emph::paint(k, &emph::ON_DARK, ground, 400, false); paint.strong = 700; paint.mark_halo = [0.0; 2]; let kind = if matches!(k, emph::PEN | emph::SHIFT) { rich::NAME } else { rich::NUMBER };
            let spans = match k { emph::SPOT | emph::FOLLOW => { let (a, b) = name.split_once(' ').unwrap_or((&name, "")); paint.marks = [[white; 2]; 2]; paint.ink = [176.0, 178.0, 184.0]; paint.weight = 600; vec![(a.into(), kind), (format!(" {b}"), rich::PLAIN)] } emph::SKIM => vec![(name.to_string(), rich::PLAIN)], _ => vec![(name.to_string(), kind)] };
            let mut t = Rich { spans, font, px: 13.0 * d, w: 9999, h: 0, line: 1.35, centre: true, paint, lift: None }; let long = t.wide(); t.px *= (w * 0.9 * d / long.max(1.0)).min(1.0);
            let t = Rich { w: (w * d * 1.4) as u32, h: (h * d) as u32, ..t }; v.push(Node { key: 174, rect: [r[0] - w * 0.2, r[1] - if font == Font::BeVietnam { 1.0 } else { 0.0 }, w * 1.4, r[3]], pic: Some(Pic::Text(t, 1.0)), ..base.clone() });
        }
        let (x0, z) = (x + 9.0 + (w + 7.0) * (cols - 1) as f32, (w - 10.0) / 3.0);
        for (i, t) in ["Số", "Tên", "Ý"].into_iter().enumerate() { v.push(Node { label: t.into(), px: 12.5, act: Some(Act::Stress(i as u8)), ..glass(171 + i as u16, [x0 + (z + 5.0) * i as f32, y + 55.0, z, h], if stress[i] { Pane::Chosen } else { Pane::Off }, 12.0) }); }
    }

    /// Hands the paragraphs in the glass to the voice, from the top, each as soon as it is translated. When the page is scrolled it goes on with what is new.
    fn read_out(&mut self) {
        let Some(done) = &mut self.aloud else { return }; let s = &self.s; if !s.modes.reading() { self.aloud = None; s.sampling.store(false, Relaxed); return; }
        let Some((o, d)) = self.g.as_ref().and_then(|g| Some((g.win.outer_position().ok()?, g.win.scale_factor() as f32))) else { return }; let (w, h) = s.prefs.lock().unwrap().lens; let glass: lens::Rect = [CX, CY + HEAD, w, h - HEAD];
        let all = s.patches.lock().unwrap(); let mut waits = all.is_empty();
        for q in all.iter().filter(|q| q.kind != lens::Kind::Cell && lens::inside(&[(q.r[0] - o.x as f32) / d, (q.r[1] - o.y as f32) / d, q.r[2] / d, q.r[3] / d], &glass) > 0.5) {
            if done.contains(&q.src) || q.skip { continue; } if q.vi.is_empty() { waits = true; break; }
            done.push(q.src.clone()); *s.asked_at.lock().unwrap() = Some(Instant::now()); s.sampling.store(true, Relaxed); let _ = self.say.send(Say::asked(q.vi.clone()));
        }
        drop(all); if !waits && !done.is_empty() && !s.sampling.load(Relaxed) { self.aloud = None; s.log("aloud=false, page finished"); if let Some(g) = &self.g { g.win.request_redraw(); } }
    }

    /// Looks whether the page under the glass has come to rest, and sends a picture of it to be read.
    fn scan(&mut self) {
        if let (true, false, true, Some(k), Some(g)) = (self.away, self.sent, self.reading(), &self.page, &self.g) { if let (Ok(px), Ok(o)) = (std::fs::read(k), g.win.outer_position()) {
            let (d, z) = (g.win.scale_factor() as f32, g.win.inner_size()); let f = |v: f32| (v * d).round() as i32; let (w, h) = self.s.prefs.lock().unwrap().lens;
            let _ = self.page_out.send(Page { px, area: [o.x, o.y, z.width as i32, z.height as i32], glass: [o.x + f(CX), o.y + f(CY + HEAD), f(w), f(h - HEAD)] }); self.sent = true; } return; }
        if !self.reading() || self.s.modes.paused.load(Relaxed) || self.grip.is_some() { return; }
        let (Some(l), Some(g)) = (&self.live, &self.g) else { return }; let Ok(o) = g.win.outer_position() else { return }; let d = g.win.scale_factor() as f32;
        let p = self.s.prefs.lock().unwrap().clone(); let f = |v: f32| (v * d).round() as i32; let glass = [o.x + f(CX), o.y + f(CY + HEAD), f(p.lens.0), f(p.lens.1 - HEAD)];
        let shot = l.shot.lock().unwrap(); let n = l.frames(); let clip = |a: Area, b: Area| { let (x, y) = (a[0].max(b[0]), a[1].max(b[1])); [x, y, (a[0] + a[2]).min(b[0] + b[2]) - x, (a[1] + a[3]).min(b[1] + b[3]) - y] };
        let seen = clip(glass, shot.area); if seen[2] < 40 || seen[3] < 20 { return; }
        let print = if n != self.frame { self.frame = n; fingerprint(&shot.px, shot.area, seen) } else { None };
        match self.watcher.look(seen, print, Instant::now()) {
            News::None => {}
            News::Turned => { self.s.patches.lock().unwrap().clear(); g.win.request_redraw(); }
            News::Read => {
                let (rx, ry) = (f(REACH.0), f(REACH.1)); let a = clip([glass[0] - rx, glass[1] - ry, glass[2] + 2 * rx, glass[3] + 2 * ry], shot.area);
                let (x, y) = ((a[0] - shot.area[0]) as usize, (a[1] - shot.area[1]) as usize); let mut px = Vec::with_capacity((a[2] * a[3] * 4) as usize);
                for r in y..y + a[3] as usize { let i = (r * shot.area[2] as usize + x) * 4; px.extend_from_slice(&shot.px[i..i + a[2] as usize * 4]); }
                let _ = self.page_out.send(Page { px, area: a, glass });
            }
        }
    }

    /// Goes between listening and reading. Each has its own size and place.
    fn change_mode(&mut self) {
        if !sys::CAN_READ { return; }
        let reading = self.s.modes.switch(&self.s); self.watcher.again(); self.tucked = false; self.near_at = Instant::now(); self.dirty = Some(Instant::now());
        let Some(g) = &self.g else { return }; let win = g.win.clone(); let d = win.scale_factor() as f32; let p = self.s.prefs.lock().unwrap().clone(); let Ok(o) = win.outer_position() else { return };
        let now = (o.x + (CX * d) as i32, o.y + (CY * d) as i32); let mut c = if reading { p.lens_at.unwrap_or(now) } else { p.card.unwrap_or(now) };
        if let (true, Some(m)) = (reading, win.current_monitor()) { let (q, z) = (m.position(), m.size());      // all of it on the screen, with the buttons above it
            c.0 = c.0.min(q.x + z.width as i32 - (p.lens.0 * d) as i32 - 8).max(q.x + 8); c.1 = c.1.min(q.y + z.height as i32 - (p.lens.1 * d) as i32 - 56).max(q.y + (90.0 * d) as i32); }
        if !self.away { win.set_outer_position(PhysicalPosition::new(c.0 - (CX * d) as i32, c.1 - (CY * d) as i32)); }
    }

    /// Moves something wider than the card sideways until it is inside the window and on the monitor.
    fn on_screen(&self, x: f32, w: f32) -> f32 {
        let (mut lo, mut hi) = (8.0f32, W - 8.0 - w); if self.away { return x.min(hi).max(lo).round(); }
        if let Some((o, m, d)) = self.g.as_ref().and_then(|g| Some((g.win.outer_position().ok()?, g.win.current_monitor()?, g.win.scale_factor() as f32))) {
            lo = lo.max((m.position().x - o.x) as f32 / d + 8.0); hi = hi.min((m.position().x + m.size().width as i32 - o.x) as f32 / d - 8.0 - w);
        }
        x.min(hi).max(lo.min(W - 8.0 - w)).round()
    }

    /// The gallery opens under the card when there is no room above it.
    fn below(&self) -> bool { self.no_room(96.0 + PH) }
    fn no_room(&self, above: f32) -> bool {
        let Some(g) = &self.g else { return false }; let k = g.win.scale_factor() as f32; let Ok(o) = g.win.outer_position() else { return false };
        let top = g.win.current_monitor().map_or(0, |m| m.position().y); (o.y as f32 + (CY - above) * k) < top as f32
    }

    /// Desktop rectangle behind everything that is showing, with room for the blur.
    fn area(&self, nodes: &[Node]) -> Option<Area> {
        let win = &self.g.as_ref()?.win; let (o, d) = (win.outer_position().ok()?, win.scale_factor() as f32); let f = |v: f32| (v * d) as i32;
        let b = nodes.iter().fold(None, |b: Option<[f32; 4]>, n| { let r = n.rect; let e = [r[0], r[1], r[0] + r[2], r[1] + r[3]];
            Some(b.map_or(e, |b| [b[0].min(e[0]), b[1].min(e[1]), b[2].max(e[2]), b[3].max(e[3])])) })?;
        let b = if self.reading() { let (w, h) = self.size(); [b[0].min(CX - REACH.0), b[1].min(CY + HEAD - REACH.1), b[2].max(CX + w + REACH.0), b[3].max(CY + h + REACH.1)] } else { b };
        Some([o.x + f(b[0] - 40.0), o.y + f(b[1] - 40.0), f(b[2] - b[0] + 80.0), f(b[3] - b[1] + 80.0)])
    }

    /// Real glass needs a picture of the desktop, and is off when Windows asks for less transparency or the picture is black (protected video).
    fn glassy(&self) -> bool { if self.page.is_some() { return !self.solid(); } self.live.as_ref().is_some_and(|l| { let s = l.shot.lock().unwrap(); !s.px.is_empty() && s.dark_frames < 30 }) }

    /// Starts, moves or stops the capture so that it runs only while there is glass to show.
    fn watch_desktop(&mut self) {
        if self.access_at.elapsed() > Duration::from_secs(5) { self.access_at = Instant::now(); let a = accessibility(); if a != self.access { self.access = a; if let Some(g) = &self.g { g.win.request_redraw(); } } }
        let want = (!self.solid() || self.panel || self.reading()) && (!self.access.contrast || self.reading()) && self.page.is_none() && std::env::var_os("KD_NOGLASS").is_none();
        let area = if want { self.area(&self.nodes()) } else { None };
        let Some(a) = area else { if self.live.take().is_some() { self.s.log("glass off"); self.live_at = Instant::now() - Duration::from_secs(60); self.resize(); } return };
        if self.live.as_ref().is_some_and(|l| l.follow(a)) { return; }
        self.live = None; if self.live_at.elapsed() < Duration::from_secs(5) { return; } self.live_at = Instant::now();
        let p = self.s.proxy.clone();
        match Live::start(a, move || { let _ = p.send_event(Wake::Glass); }) { Ok(l) => { self.s.log("glass on"); self.live = Some(l); } Err(e) => self.s.log(format!("glass: {e}")) }
    }

    /// Puts the newest picture of the desktop behind the glass.
    fn refresh_glass(&mut self) {
        let mut t = self.t.button.clone(); t.backdrop_blur = self.blur();
        let mut f = self.t.button.clone(); f.backdrop_blur = FROST;
        if let (Some(k), Some(g)) = (&self.page, &mut self.g) {      // a made-up desktop for the pictures and contrast tests
            let (w, h) = (g.back.width(), g.back.height()); let px: Vec<u8> = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).flat_map(|(x, y)| {
                if k == "black" { [0, 0, 0, 255] } else if k == "white" || x < w * 2 / 7 || y / 14 % 2 == 0 && x / 5 % 3 == 0 { [255u8; 4] } else { let n = (x / 40 * 7 + y / 40 * 13) % 5; [[40, 180, 250, 255], [230, 120, 40, 255], [250, 250, 250, 255], [60, 60, 220, 255], [20, 20, 24, 255]][n as usize] } }).collect();
            g.r.q.write_texture(g.back.as_image_copy(), &px, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: None }, g.back.size());
            g.soft = g.r.soften(&t, g.win.scale_factor() as f32, &g.back, None); g.frost = g.r.soften(&f, g.win.scale_factor() as f32, &g.back, None); return;
        }
        let (Some(l), Some(g)) = (&self.live, &mut self.g) else { return }; let s = l.shot.lock().unwrap(); if s.px.is_empty() { return; }
        let Ok(o) = g.win.outer_position() else { return }; let (bw, bh) = (g.back.width() as i32, g.back.height() as i32);
        let (x, y) = (s.area[0] - o.x, s.area[1] - o.y); let (sx, sy) = ((-x).max(0), (-y).max(0)); let (dx, dy) = (x.max(0), y.max(0));
        let (w, h) = ((s.area[2] - sx).min(bw - dx), (s.area[3] - sy).min(bh - dy)); if w <= 0 || h <= 0 { return; }
        g.r.q.write_texture(wgpu::TexelCopyTextureInfo { texture: &g.back, mip_level: 0, origin: wgpu::Origin3d { x: dx as u32, y: dy as u32, z: 0 }, aspect: wgpu::TextureAspect::All }, &s.px,
            wgpu::TexelCopyBufferLayout { offset: ((sy * s.area[2] + sx) * 4) as u64, bytes_per_row: Some(s.area[2] as u32 * 4), rows_per_image: None },
            wgpu::Extent3d { width: w as u32, height: h as u32, depth_or_array_layers: 1 });
        g.soft = g.r.soften(&t, g.win.scale_factor() as f32, &g.back, Some([dx as u32, dy as u32, w as u32, h as u32]));
        g.frost = g.r.soften(&f, g.win.scale_factor() as f32, &g.back, Some([dx as u32, dy as u32, w as u32, h as u32]));
    }

    fn style_of(&self, n: &Node) -> (glass_tokens::Button, Style) {
        let mut b = self.t.button.clone(); let (glass, calm) = (self.glassy(), !self.access.motion);
        match &n.skin {
            Skin::Flat(fill, a) => { let empty = fill[3] == 0.0;
                // From `clear_until` outwards the card itself gives the text 4.5:1 over any page; closer to 0 an outline takes over.
                let (v, set) = (self.t.veil, self.tone()); let card = n.key == 1; let of_card = matches!(n.key, 1 | 3 | 15); let light = of_card && self.light(); let halo = if of_card && glass { v.halo_at(set) } else { 0.0 };
                b.text_shadow.y = 0.0; b.text_shadow.blur = if halo > 0.0 { 5.0 } else { 2.0 };
                let mut fill = *fill; if card { fill[..3].copy_from_slice(if light { &v.light } else { &v.dark }); if glass { fill[3] = if self.reading() { 0.0 } else { v.at(v.card, set) }; } }
                if matches!(n.key, 9 | 20 | 160) && glass { fill[3] = 0.80; }
                let edge = if glass && card { v.at(v.border, set) } else { 0.14 };
                let ink = if light { v.text_dark } else { [255.0; 3] }; let rim = if light { [30.0, 40.0, 46.0] } else { [214.0, 226.0, 226.0] }; let deep = matches!(n.key, 1 | 9 | 20 | 160);
                let two = if let Act::Knob(k) = n.act.clone().unwrap_or(Act::Drag) { ARC[k as usize] } else { [[0.0; 4]; 2] };
                (b, Style { fill, border: if empty { [0.0; 4] } else { [rim[0], rim[1], rim[2], edge] }, top: two[0], bottom: two[1], shadow: [0.0, 0.0, 0.0, if deep { 0.30 } else { 0.0 }],
                    label: [ink[0], ink[1], ink[2], if light { 1.0 - (1.0 - a) * 0.4 } else { *a }], shadow_y: 4.0, shadow_blur: 20.0, scale: 1.0, text_shadow: if light { -halo } else { halo }, depth: 0.0, sink: 0.0 }) }
            Skin::Raw(st) => { b.text_shadow.y = 0.0; (b, *st) }
            Skin::Glass(p) => {
                let (hot, held) = (n.act.is_some() && self.hover == Some(n.key), self.down == Some(n.key)); b.text_shadow.y = 0.0; let w = |a: f32| [255.0, 255.0, 255.0, a]; let k = |a: f32| [0.0, 0.0, 0.0, a];
                let now = self.t.look.iter().position(|l| l.key == self.s.prefs.lock().unwrap().look).unwrap_or(0);
                let (mut top, mut bottom, mut edge, mut shadow, mut ink) = match *p {
                    Pane::Plate => (w(0.11), w(0.03), 0.42, 0.0, 255.0), Pane::Well => (k(0.30), k(0.14), 0.16, 0.0, 255.0), Pane::Tile => (w(0.19), w(0.07), 0.38, 0.30, 255.0),
                    // Off is a dark grey glass; on is the bright colour of the look.
                    // One rule for every switch: off is dark, tinted glass; on is lit green.
                    Pane::Off => ([24.0, 26.0, 32.0, 0.78], [12.0, 14.0, 18.0, 0.82], 0.62, 0.42, 255.0),
                    Pane::Chosen => { let _ = now; ([70.0, 220.0, 130.0, 0.96], [34.0, 168.0, 96.0, 0.92], 0.62, 0.42, 255.0) }
                    Pane::Look(_, on) => { if on { ([70.0, 220.0, 130.0, 0.94], [34.0, 168.0, 96.0, 0.88], 1.0, 0.36, 255.0) } else { ([24.0, 26.0, 32.0, 0.78], [12.0, 14.0, 18.0, 0.82], 0.42, 0.36, 255.0) } }
                    Pane::Glow(c) => (c, c, 0.0, 0.0, 255.0) };
                if self.access.contrast { if matches!(p, Pane::Glow(_)) { top[3] = 0.0; } edge = if matches!(p, Pane::Tile | Pane::Chosen | Pane::Look(..)) { 1.0 } else { 0.5 }; shadow = 0.0; if !matches!(p, Pane::Chosen | Pane::Look(..)) { ink = 255.0; } }
                // Pressed, a switch flashes green; hovered, it brightens to white.
                if hot || held { let q = if held { [70.0, 220.0, 130.0] } else { [255.0; 3] }; let m = if held { 0.34 } else { 0.12 }; for c in [&mut top, &mut bottom] { let a = c[3] + (1.0 - c[3]) * m; for i in 0..3 { c[i] = (c[i] * c[3] * (1.0 - m) + q[i] * m) / a.max(0.001); } c[3] = a; } }
                (b, Style { fill: [0.0; 4], border: w(edge), top, bottom, shadow: k(shadow), label: [ink, ink, ink, 1.0], shadow_y: 3.0, shadow_blur: 9.0, scale: if held && !calm { 0.97 } else { 1.0 }, text_shadow: 0.0, depth: 0.0, sink: 0.0 }) }
        }
    }

    fn act(&mut self, el: &ActiveEventLoop, a: Act) {
        let s = self.s.clone();
        match a {
            Act::Wake(Wake::Quit) => { s.log("quit"); s.save_prefs(); if let Some(g) = &self.g { g.win.set_visible(false); } return el.exit(); }
            Act::Wake(Wake::Reading) => self.change_mode(),
            Act::Pause => { let p = !s.modes.paused.fetch_xor(true, Relaxed); s.log(format!("paused={p}")); if !p { self.watcher.again(); } self.near_at = Instant::now(); }
            Act::View => { let mut p = s.prefs.lock().unwrap(); p.view = (p.view + 1) % 3; s.log(format!("view={}", p.view)); self.dirty = Some(Instant::now()); }
            Act::Strip => { let mut p = s.prefs.lock().unwrap(); let on = p.marks_mut(self.reading()).2; *on = !*on; self.panel = false; self.dirty = Some(Instant::now()); }
            Act::Emph(k) => { *s.prefs.lock().unwrap().marks_mut(self.reading()).0 = k; s.write_live(); s.log(format!("emphasis={k}")); self.dirty = Some(Instant::now()); }
            Act::Stress(k) => { let mut p = s.prefs.lock().unwrap(); let what = p.marks_mut(self.reading()).1; what[k as usize] ^= true; s.log(format!("stress={what:?}")); drop(p); s.write_live(); self.dirty = Some(Instant::now()); }
            Act::Show(t) => self.lift = Some((t, Instant::now())),
            Act::Menus => { let mut p = s.prefs.lock().unwrap(); p.skip_menus = !p.skip_menus; self.dirty = Some(Instant::now()); self.watcher.again(); }
            Act::Style(k) => { s.prefs.lock().unwrap().style = k; (self.t.veil.dark, self.t.veil.light) = palette(k, self.base); self.dirty = Some(Instant::now()); }
            Act::Pair => { { let mut p = s.prefs.lock().unwrap(); p.pair = !p.pair; } s.write_live(); self.dirty = Some(Instant::now()); }
            Act::Own => { let on = { let mut p = s.prefs.lock().unwrap(); p.clone = !p.clone; p.clone }; s.write_live(); s.log(format!("voice_pick provider=clone state={}", if on { "on" } else { "off" })); if on { s.sampling.store(true, Relaxed); self.preview(voices::sample("en").to_string(), "en".into(), None); } self.dirty = Some(Instant::now()); }
            Act::Match => { let mut p = s.prefs.lock().unwrap(); p.match_voices = !p.match_voices; s.log(format!("match={}", p.match_voices)); self.dirty = Some(Instant::now()); }
            Act::Aloud => { if self.aloud.take().is_some() { s.sampling.store(false, Relaxed); } else { self.aloud = Some(vec![]); } s.log(format!("aloud={}", self.aloud.is_some())); }
            Act::Lang(k) => { s.prefs.lock().unwrap().lang = k.into(); s.log(format!("lang={k}")); self.dirty = Some(Instant::now()); }
            Act::Wake(Wake::Toggle) if s.modes.reading() => return self.act(el, Act::Pause),
            Act::Wake(Wake::Source | Wake::Mode(_) | Wake::Duck) if s.modes.reading() => {}
            Act::Wake(Wake::Toggle) => {
                let on = !s.on.fetch_xor(true, Relaxed); s.told.store(false, Relaxed); s.cues.lock().unwrap().clear(); s.log(format!("on={on}")); self.near_at = Instant::now();
                s.edit(|t| *t = Text { status: if on && !s.asr_ready.load(Relaxed) { "Đang mở model, chờ khoảng 30 giây.\nLần đầu trên máy mới có thể mất vài phút.".into() } else { String::new() }, ..Default::default() });
            }
            Act::Wake(Wake::Source) => { let m = !s.mic.fetch_xor(true, Relaxed); s.log(format!("mic={m}")); s.write_live();
                // The voice would talk over the people in the room and be heard by the microphone, so it starts silent there.
                s.mode.store(if m { SUB } else { VOICE }, Relaxed); s.edit(|t| { t.vi.clear() }); s.cues.lock().unwrap().clear(); }
            Act::Wake(Wake::Mode(m)) => { s.mode.store(m, Relaxed); s.edit(|t| { t.vi.clear(); t.status = ["Chỉ phụ đề", "Phụ đề và giọng", if sys::CAN_DUCK { "Tắt tiếng gốc" } else { sys::NO_DUCK }][m as usize].into() }); }
            Act::Wake(Wake::Duck) => { let d = !s.deep.fetch_xor(true, Relaxed); s.edit(|t| { t.vi.clear(); t.status = if !sys::CAN_DUCK { sys::NO_DUCK } else if d { "Tắt hẳn tiếng gốc khi đọc" } else { "Hạ nhỏ tiếng gốc khi đọc" }.into() }); }
            Act::Wake(Wake::Panel) => { self.tucked = false; self.panel = !self.panel; self.near_at = Instant::now(); s.log(format!("panel={}", self.panel)); }
            Act::Wake(Wake::Redraw | Wake::Glass) | Act::Grip(_) | Act::Drag => {}
            Act::Look(k) => { s.prefs.lock().unwrap().look = k; self.dirty = Some(Instant::now()); }
            Act::Font(f) => { s.prefs.lock().unwrap().font = f.key().into(); self.dirty = Some(Instant::now()); }
            Act::Tuck => { self.tucked = !self.tucked; self.panel = false; s.log(format!("hidden={}", self.tucked)); }
            Act::Knob(_) | Act::Tone => {}
            Act::Tab(t) => self.tab = t,
            Act::Usual(k) => { let mut p = s.prefs.lock().unwrap(); match k { LOUD => { p.loud = 100; s.loud.store(100, Relaxed); } KEEP => { p.keep = None; *s.tried_at.lock().unwrap() = Some(Instant::now()); } _ => (p.tone, p.light) = (0, false) } drop(p); s.log(format!("usual {k}")); self.dirty = Some(Instant::now()); }
            Act::Reply(r) => {
                // The chosen language is also the interface's: menus and labels follow it. German has no interface translation yet, so the menus stay as they were.
                let ui = { let mut p = s.prefs.lock().unwrap(); p.reply = r.into(); if i18n::LANGS.iter().any(|l| l.0 == r) { p.lang = r.into(); } p.lang.clone() };
                s.log(format!("language ui_lang={ui} reply={r} slot_id=- resolved_voice=- provider=-"));
                s.write_live(); self.dirty = Some(Instant::now());
            }
            Act::Slot(male) => {
                let (ui, r) = { let p = s.prefs.lock().unwrap(); (p.lang.clone(), p.reply.clone()) };
                if FOREIGN.contains(&r.as_str()) {
                    let sl = self.slot_grid(&r)[if male { 0 } else { 1 }].clone();
                    let provider = match sl.availability { "piper_ready" => "piper", "unavailable" => "none", _ => "os" };
                    s.log(format!("voice_pick ui_lang={ui} slot_id={r}:{} resolved_voice={} provider={provider} model={} availability={}", if male { "male" } else { "female" }, sl.voice, sl.model, sl.availability));
                    s.sampling.store(true, Relaxed); // as the voice samples do: the sample is not cut off when listening is off
                    self.preview(voices::sample(&r).to_string(), r.clone(), Some((0, Some(male), true)));
                }
                self.dirty = Some(Instant::now());
            }
            Act::Voice(v) => {
                { let mut p = s.prefs.lock().unwrap(); p.voice = v.clone(); p.match_voices = false; } self.dirty = Some(Instant::now()); s.sampling.store(true, Relaxed);
                s.log(format!("voice_pick ui_lang={} slot_id=vi:{v} resolved_voice={v} provider=native", s.prefs.lock().unwrap().lang));
                // The introduction is in the chosen reply language when it is one of the seven; otherwise in Vietnamese.
                let r = s.prefs.lock().unwrap().reply.clone(); let lang = if ["en", "zh", "de", "ja", "fr", "ko"].contains(&r.as_str()) { r } else { "vi".to_string() };
                let text = match lang.as_str() { "en" => format!("Hello, I'm {v}."), "zh" => format!("你好，我是{v}。"), "de" => format!("Hallo, ich bin {v}."), "ja" => format!("こんにちは、{v}です。"), "fr" => format!("Bonjour, je suis {v}."), "ko" => format!("안녕하세요, 저는 {v}입니다."), _ => format!("Xin chào, tôi là {v}.") };
                self.preview(text, lang, None);
            }
        }
        if let Some(g) = &self.g { g.win.request_redraw(); }
    }

    fn resize(&mut self) {
        let Some(g) = &mut self.g else { return }; let sz = g.win.inner_size(); if sz.width == 0 { return; } sys::scaled(g.win.scale_factor());
        (g.conf.width, g.conf.height) = (sz.width, sz.height); g.surf.configure(&g.r.dev, &g.conf);
        let mut f = self.t.button.clone(); f.backdrop_blur = FROST;
        g.back = backdrop(&g.r, sz.width, sz.height); g.soft = g.r.soften(&self.t.button, g.win.scale_factor() as f32, &g.back, None); g.frost = g.r.soften(&f, g.win.scale_factor() as f32, &g.back, None); g.win.request_redraw();
    }

    fn draw(&mut self) {
        self.refresh_glass(); let calm = !self.access.motion; let op = if self.glassy() || self.solid() { 1.0 } else { 0.0 }; let nodes = self.scene(true); let now = Instant::now(); let mut moving = false;
        if self.lift.as_ref().is_some_and(|l| l.1.elapsed() > Duration::from_secs(1)) { self.lift = None; } moving |= self.lift.is_some() || nodes.iter().any(|n| n.key == 1 && n.opacity < 1.0 && self.reading() && self.frost.get().is_some()) || nodes.iter().any(|n| matches!(&n.pic, Some(Pic::Text(_, a)) if *a < 1.0));
        let ready: Vec<_> = nodes.into_iter().map(|n| {
            let (b, to) = self.style_of(&n);
            let st = if matches!(n.skin, Skin::Glass(..)) {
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
        g.r.draw(&self.t.button, dpr, &g.soft, &tex.texture, &[], Paint::Clear); let real = dpr;
        // One node on a target with `dpr` pixels to a logical one. Paragraphs were made for the real screen.
        let put = |to: &wgpu::Texture, dpr: f32, soft: &Soft, (n, b, style): &(Node, glass_tokens::Button, Style), p: Paint| { let at = n.rect.map(|v| (v * dpr).round()); let clip = n.clip.map(|c| c.map(|v| (v * dpr).round())); let k = dpr / real;
            match &n.pic {
                Some(Pic::Text(t, a)) => { let m = t.margin() as f32 * k; g.r.picture(to, [at[0] - m, at[1] - m, t.w as f32 * k + 2.0 * m, t.h as f32 * k + 2.0 * m], t.key(), *a, clip, || t.draw()); }
                None => g.r.draw(b, dpr, soft, to, &[Item { rect: at, style: *style, label: &n.label, focused: false, mark: None, px: n.px, radius: n.radius, opacity: if n.opacity > 0.0 { n.opacity.max(op) } else { 0.0 }, wrap: n.wrap, font: n.font, left: n.left, art: n.art, clip }], p) } };
        // Frosted pieces (the glass buttons and the plates behind the text) take the blurred desktop; everything else sees the page sharp.
        for n in &ready { let frosted = n.0.key >= 400 || matches!(n.0.skin, Skin::Glass(..)) && self.reading(); put(&tex.texture, dpr, if frosted { &g.frost } else { &g.soft }, n, Paint::Keep); }
        if let Some(f) = std::env::var_os("KD_SNAP") { if self.live.as_ref().is_some_and(|l| l.frames() == 20) || self.shoot.is_some() {
            let f = self.shoot.take().map_or(f.clone(), |n| { let mut p = f; p.push(format!("{n}.png")); p });
            // KD_PAGE=<file>.bgra is a drawn desktop, in KD_SNAP_SCALE times the window's size, for sharper pictures.
            let (mut dpr, mut soft, mut frost, mut size) = (dpr, &g.soft, &g.frost, (g.back.width(), g.back.height())); let own; let own_f;
            if let Some(px) = self.page.as_ref().filter(|p| p.ends_with(".bgra")).and_then(|p| std::fs::read(p).ok()) {
                dpr = std::env::var("KD_SNAP_SCALE").ok().and_then(|v| v.parse().ok()).unwrap_or(1.0); size = ((W * dpr) as u32, (H * dpr) as u32);
                let mut b = self.t.button.clone(); b.backdrop_blur = self.blur(); let mut fb = self.t.button.clone(); fb.backdrop_blur = FROST; let back = backdrop(&g.r, size.0, size.1);
                g.r.q.write_texture(back.as_image_copy(), &px, wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(size.0 * 4), rows_per_image: None }, back.size());
                own = g.r.soften(&b, dpr, &back, None); own_f = g.r.soften(&fb, dpr, &back, None); soft = &own; frost = &own_f;
            }
            let t = g.r.canvas(size.0, size.1); let mut p = Paint::Backdrop;
            for n in &ready { let frosted = n.0.key >= 400 || matches!(n.0.skin, Skin::Glass(..)) && self.reading(); put(&t, dpr, if frosted { frost } else { soft }, n, p); p = Paint::Keep; }
            g.r.save(&t, std::path::Path::new(&f));
        } }
        g.r.q.present(tex); if moving { g.win.request_redraw(); }
    }

    /// Puts the window into the state a demo picture needs.
    fn stage(&mut self, line: &str) {
        let v: serde_json::Value = serde_json::from_str(line).unwrap(); let (f, b) = (|k: &str| v[k].as_f64().map(|x| x as f32), |k: &str| v[k].as_bool());
        if let (Some(w), Some(h)) = (f("w"), f("h")) { self.set_size(w, h); }
        { let mut p = self.s.prefs.lock().unwrap(); if let Some(x) = v["look"].as_str() { p.look = x.into(); } if let Some(x) = v["style"].as_u64() { p.style = x as u8; } if let Some(x) = v["loud"].as_u64() { p.loud = x as u8; } if let Some(x) = v["keep"].as_u64() { p.keep = Some(x as u8); } if let Some(x) = v["font"].as_str() { p.font = x.into(); } if let Some(x) = v["voice"].as_str() { p.voice = x.into(); } }
        if let Some(t) = f("tone") { self.set_tone(t as i8); } if let Some(k) = f("keep") { self.s.prefs.lock().unwrap().keep = (k >= 0.0).then_some(k as u8); } if let Some(x) = f("tab") { self.tab = x as u8; } if let Some(x) = f("loud") { self.s.prefs.lock().unwrap().loud = x as u8; } if let Some(x) = b("panel") { self.panel = x; } if let Some(x) = f("emphasis") { *self.s.prefs.lock().unwrap().marks_mut(self.reading()).0 = x as u8; } if let Some(x) = v["lang"].as_str() { self.s.prefs.lock().unwrap().lang = x.into(); } if b("aloud") == Some(true) { self.aloud = Some(vec![]); } if let Some(x) = b("ideas") { self.s.prefs.lock().unwrap().marks_mut(self.reading()).1[2] = x; } if let Some(x) = b("strip") { *self.s.prefs.lock().unwrap().marks_mut(self.reading()).2 = x; } if let Some(x) = f("view") { self.s.prefs.lock().unwrap().view = x as u8; } if let Some(x) = b("bare") { self.tucked = x; }
        for (k, a) in [("on", &self.s.on), ("mic", &self.s.mic), ("busy", &self.s.sampling)] { if let Some(x) = b(k) { a.store(x, Relaxed); } }
        self.near_at = Instant::now(); if let Some(x) = v["text"].as_str() { let x = x.to_string(); self.s.edit(|t| *t = Text { vi: x, ideas: v["idea"].as_str().map(String::from).into_iter().collect(), ..Default::default() }); }
        self.shoot = v["name"].as_str().map(String::from); if let Some(g) = &self.g { g.win.request_redraw(); }
    }
    fn set_size(&mut self, w: f32, h: f32) {
        let reading = self.reading(); let z = if reading { config::lens_size(w.round(), h.round()) } else { config::card_size(w.round(), h.round()) }; let mut p = self.s.prefs.lock().unwrap();
        let now = if reading { &mut p.lens } else { &mut p.size };
        if *now != z { *now = z; self.dirty = Some(Instant::now()); if let Some(g) = &self.g { g.win.request_redraw(); } }
        // The window grows with a big lens, so that nothing is cut off; it never gets smaller than the first size.
        if reading { if let Some(g) = &self.g { g.win.request_inner_size(LogicalSize::new(W.max(CX + z.0 + 40.0), H.max(CY + z.1 + 180.0))); } }
    }
    /// Pulls the held edges to the pointer. The opposite edges stay where they are, so for left and top the window moves along.
    fn pull(&mut self, p: Point) {
        let (Some((m, a, (w, h), o)), Some(g)) = (self.grip, &self.g) else { return }; let win = g.win.clone(); let d = win.scale_factor() as f32;
        let (dx, dy) = ((p.x - a.x) as f32 / d, (p.y - a.y) as f32 / d);
        if m == MOVE { win.set_outer_position(PhysicalPosition::new(o.x + p.x - a.x, o.y + p.y - a.y)); return; }
        self.set_size(w + if m & 4 != 0 { dx } else if m & 1 != 0 { -dx } else { 0.0 }, h + if m & 8 != 0 { dy } else if m & 2 != 0 { -dy } else { 0.0 });
        let z = self.size();
        let to = PhysicalPosition::new(o.x + if m & 1 != 0 { ((w - z.0) * d).round() as i32 } else { 0 }, o.y + if m & 2 != 0 { ((h - z.1) * d).round() as i32 } else { 0 });
        if m & 3 != 0 && win.outer_position().is_ok_and(|q| q != to) { win.set_outer_position(to); }
    }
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
        let look = Window::default_attributes().with_title("GlossLens").with_decorations(false).with_transparent(true)
            .with_window_level(WindowLevel::AlwaysOnTop).with_active(false).with_resizable(false).with_inner_size(LogicalSize::new(W, H));
        let win = Arc::new(el.create_window(sys::attributes(look)).unwrap());
        let (saved, (cw, ch)) = { let p = self.s.prefs.lock().unwrap(); (p.card, p.size) }; let d = win.scale_factor() as f32;
        // The remembered place counts only if it is still on a screen.
        let ok = saved.filter(|c| win.available_monitors().any(|m| { let (o, z) = (m.position(), m.size()); c.0 > o.x - 200 && c.1 > o.y && c.0 < o.x + z.width as i32 - 120 && c.1 < o.y + z.height as i32 - 60 }));
        let card = ok.or_else(|| win.primary_monitor().map(|m| { let (o, z) = (m.position(), m.size());
            (o.x + (z.width as f32 - cw * d) as i32 / 2, o.y + (z.height as f32 * 0.90 - ch * d) as i32) }));
        if let Some(c) = card { win.set_outer_position(PhysicalPosition::new(c.0 - (CX * d) as i32, c.1 - (CY * d) as i32)); }
        if self.away { win.set_outer_position(PhysicalPosition::new(-9000, 0)); }
        let mut i = wgpu::InstanceDescriptor::new_without_display_handle(); i.backends = API;
        #[cfg(windows)] { i.backend_options.dx12.presentation_system = wgpu::Dx12SwapchainKind::DxgiFromVisual; }
        let inst = wgpu::Instance::new(i); let surf = inst.create_surface(win.clone()).unwrap();
        let ad = pollster::block_on(inst.request_adapter(&wgpu::RequestAdapterOptions { compatible_surface: Some(&surf), ..Default::default() })).unwrap();
        let (dev, q) = pollster::block_on(ad.request_device(&Default::default())).unwrap();
        let z = win.inner_size(); let mut conf = surf.get_default_config(&ad, z.width, z.height).unwrap();
        conf.format = FMT; conf.alpha_mode = wgpu::CompositeAlphaMode::PreMultiplied; conf.present_mode = wgpu::PresentMode::Fifo;
        surf.configure(&dev, &conf); let r = Renderer::new(dev, q); let back = backdrop(&r, z.width, z.height); let soft = r.soften(&self.t.button, d, &back, None); let frost = { let mut f = self.t.button.clone(); f.backdrop_blur = FROST; r.soften(&f, d, &back, None) };
        sys::dress(&win, &self.s);
        win.request_redraw(); self.g = Some(Gfx { win, surf, conf, r, soft, frost, back }); self.s.log("window ready");
    }
    fn user_event(&mut self, el: &ActiveEventLoop, w: Wake) { self.act(el, Act::Wake(w)); }

    fn about_to_wait(&mut self, el: &ActiveEventLoop) {
        el.set_control_flow(ControlFlow::WaitUntil(Instant::now() + Duration::from_millis(16)));
        if self.dirty.is_some_and(|t| t.elapsed() > Duration::from_millis(400)) { self.dirty = None; self.s.save_prefs(); }
        self.watch_desktop(); self.scan(); self.read_out();
        if !self.steps.is_empty() && self.step_at < Instant::now() {
            let n = self.steps.pop().unwrap(); self.step_at = Instant::now() + Duration::from_millis(700);
            match n.parse() { Ok(v) => self.set_tone(v), Err(_) if n.starts_with("keep") || n.starts_with("shot") => {}
                Err(_) if n.starts_with('{') => { self.stage(&n); self.step_at = Instant::now() + Duration::from_millis(250); return; }
                Err(_) if n.starts_with("size_") => { let z: Vec<f32> = n.split('_').skip(1).filter_map(|v| v.parse().ok()).collect(); self.set_size(z[0], z[1]);
                    self.s.on.store(true, Relaxed); self.s.edit(|t| t.vi = "Trước đây, họ có 159 tàu,\nnhiều tàu tốt được đóng với chi phí rất lớn.".into()); } Err(_) => self.act(el, Act::Usual(TONE)) }
            let c = if self.light() { "light" } else { "dark" }; self.s.log(format!("step {n}, tone {} {c}", self.tone())); self.shoot = Some(format!("{n}-{c}")); if let Some(g) = &self.g { g.win.request_redraw(); }
        }
        let p = mouse().0;
        let Some(g) = &self.g else { return }; let win = g.win.clone(); let d = win.scale_factor() as f32;
        if self.grip.is_some() {
            if self.finger.is_some() { return; }
            if mouse().1 { self.pull(p); return; }
            self.grip = None; let z = self.size(); self.s.log(format!("card {} x {}", z.0, z.1));
        }
        let o = win.outer_position().unwrap_or_default(); let (x, y) = ((p.x - o.x) as f32 / d, (p.y - o.y) as f32 / d);
        if self.slider {
            if self.finger.is_some() { return; }
            if !mouse().1 { self.slider = false; self.down = None; } else {
                let (_, ch) = self.size(); let v = ((CY + ch - y) / ch * 200.0 - 100.0).clamp(-100.0, 100.0); self.slider_at.set(Instant::now()); self.set_tone(self.t.veil.snapped(v.round() as i8)); }
            return;
        }
        if let Some(k) = self.knob {
            if self.finger.is_some() { return; }
            if !mouse().1 { self.knob = None; self.down = None; self.s.log(format!("knob {k} at {:.0}, sound kept {:.1} dB, tone {}", self.knob_at(k), self.s.keep().1, self.tone())); } else { self.turn(x, y); }
            return;
        }
        let inside = |r: [f32; 4], m: f32| x >= r[0] - m && x < r[0] + r[2] + m && y >= r[1] - m && y < r[1] + r[3] + m;
        let was = self.controls(); let (cw, ch) = self.size();
        let open = !self.tucked && self.s.prefs.lock().unwrap().marks(self.reading()).2; let far = if open { STRIP.1 + 14.0 } else { 0.0 }; let up = open && !self.reading() && !self.no_room(92.0 + STRIP.1);
        let near = !self.robot && inside([CX, CY - 80.0 - if up { far } else { 0.0 }, cw, ch + 84.0 + far], 16.0);
        if self.reading() && self.s.prefs.lock().unwrap().emphasis == emph::FOLLOW {
            let under = self.s.patches.lock().unwrap().iter().find(|q| !q.vi.is_empty() && p.x as f32 >= q.r[0] - 24.0 && (p.x as f32) < q.r[0] + q.r[2] + 24.0 && p.y as f32 >= q.r[1] - 5.0 && (p.y as f32) < q.r[1] + q.r[3].max(q.h * 1.4) + 5.0).map(|q| q.src.clone());
            if under.is_some() && under != self.cur && inside([CX, CY + HEAD, cw, ch - HEAD], 0.0) { self.cur = under; win.request_redraw(); }
        }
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
        // Touching the tone slider keeps it on screen for another five seconds.
        if hover.is_some_and(|h| (70..=85).contains(&h)) { self.slider_at.set(Instant::now()); }
        if hover != self.hover || was != show { self.hover = hover; win.request_redraw(); }
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, e: WindowEvent) {
        match e {
            WindowEvent::RedrawRequested => self.draw(),
            WindowEvent::CloseRequested => self.act(el, Act::Wake(Wake::Quit)),
            WindowEvent::Resized(_) | WindowEvent::ScaleFactorChanged { .. } => self.resize(),
            WindowEvent::Moved(o) => if let Some(g) = &self.g { let d = g.win.scale_factor() as f32;
                let c = Some((o.x + (CX * d) as i32, o.y + (CY * d) as i32)); let mut p = self.s.prefs.lock().unwrap(); if self.s.modes.reading() { p.lens_at = c } else { p.card = c } drop(p); self.dirty = Some(Instant::now()); }
            WindowEvent::MouseWheel { delta, .. } if std::env::var_os("KD_MOUSE").is_none() => { let n = match delta { MouseScrollDelta::LineDelta(_, y) => y, MouseScrollDelta::PixelDelta(p) => p.y as f32 / 120.0 };
                if let Some(k) = self.hover.filter(|h| (81..=83).contains(h)) { let k = (k - 81) as u8; let v = if k == TONE { return self.set_tone((self.tone() as f32 + n).round().clamp(-100.0, 100.0) as i8); } else { self.knob_at(k) + n * 2.0 }; return self.set_knob(k, v); }
                if self.panel && self.hover.is_some() { return; }
                let (w, h) = self.size(); let k = 1.0 + n * 0.05;
                // The wheel keeps the shape; it stops when either side reaches its limit.
                let z = if self.reading() { config::lens_size(w * k, h * k) } else { config::card_size(w * k, h * k) }; if (z.0 - w * k).abs() < 0.5 && (z.1 - h * k).abs() < 0.5 { self.set_size(w * k, h * k); } }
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
                        if let Some(Act::Knob(k)) = n.act { self.knob = Some(k); self.turn(x, y); } }
                    TouchPhase::Moved if self.finger.is_some_and(|f| f.0 == t.id) => self.turn(x, y),
                    TouchPhase::Ended | TouchPhase::Cancelled if self.finger.is_some_and(|f| f.0 == t.id) => { let (_, key) = self.finger.take().unwrap(); self.down = None; self.near_at = Instant::now();
                        if self.knob.take().is_none() && t.phase == TouchPhase::Ended { if let Some(a) = hit.filter(|n| n.key == key).and_then(|n| n.act) { self.act(el, a); } } }
                    _ => {}
                }
                if let Some(g) = &self.g { g.win.request_redraw(); }
            }
            WindowEvent::MouseInput { state: ElementState::Pressed, button: MouseButton::Left, .. } => {
                let act = self.hover.and_then(|h| self.nodes().into_iter().find(|n| n.key == h)).and_then(|n| n.act);
                match act {
                    Some(Act::Grip(m)) => { let o = self.g.as_ref().unwrap().win.outer_position().unwrap_or_default(); self.grip = Some((m, mouse().0, self.size(), o)); }
                    Some(Act::Knob(k)) => { self.knob = Some(k); self.down = self.hover; }
                    Some(Act::Tone) => { self.slider = true; self.down = self.hover; }
                    Some(_) => self.down = self.hover,
                    // Moved here and not by Windows: with "show window contents while dragging" off, Windows would draw an outline
                    // around the whole transparent window, far larger than the card, and leave the card behind until release.
                    None => { let o = self.g.as_ref().unwrap().win.outer_position().unwrap_or_default(); self.grip = Some((MOVE, mouse().0, self.size(), o)); }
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
    fn speaker_line_names_only_a_settled_gender() {
        assert_eq!([speaker_line("vi", Some((false, true))), speaker_line("en", Some((true, true))), speaker_line("vi", Some((true, false))), speaker_line("ja", None)],
            ["Người nói: Nữ", "Speaker: Male", "Người nói: Tự động", "話者: 自動"]);
    }

    #[test]
    fn tone_moves() {
        let k = |n, s, v| key_step(&Key::Named(n), s, v);
        assert_eq!([k(NamedKey::ArrowLeft, false, 0), k(NamedKey::ArrowUp, true, 0), k(NamedKey::PageDown, false, -98), k(NamedKey::ArrowRight, true, 98), k(NamedKey::Home, false, 60), k(NamedKey::End, false, 60), k(NamedKey::Tab, false, 60)],
            [Some(-1), Some(5), Some(-100), Some(100), Some(-100), Some(100), None]);
        let v = tokens().veil; assert_eq!([-98, -96, -3, 4, 3, 97, 96].map(|x| v.snapped(x)), [-100, -96, 0, 4, 0, 100, 96]);
        // Going back and forth around 0 never changes the colours; only passing 15 on the other side does.
        let mut l = false; let seen: Vec<bool> = [0, 14, -14, 14, 15, 14, -14, 0, -15, -14, 14].iter().map(|x| { l = v.light_at(*x, l); l }).collect();
        assert_eq!(seen, [false, false, false, false, true, true, true, true, false, false, false]);
        assert_eq!([tone_name(-100, false), tone_name(0, false), tone_name(100, true)], ["Tối đặc", "Kính trong", "Sáng đặc"]);
        assert_eq!([v.halo_at(55), v.halo_at(-55), v.at(v.card, -100), v.at(v.card, 100)], [0.0, 0.0, 1.0, 1.0]);
    }
    #[test]
    fn knob_turns_and_never_jumps_across_the_gap() {
        let t = |x, y, now| turn_to(x, y, now).map(|v| v.round() as i32);
        assert_eq!([t(-40.0, 40.0, 10.0), t(0.0, -50.0, 40.0), t(40.0, 40.0, 90.0)], [Some(0), Some(50), Some(100)]);
        assert_eq!([t(2.0, 50.0, 3.0), t(-2.0, 50.0, 97.0), t(3.0, 4.0, 60.0)], [Some(0), Some(100), None]);
    }
    fn tokens() -> Tokens { Tokens::parse(include_str!("../../../glass.tokens.toml")).unwrap() }
    #[test]
    fn white_text_reads_over_a_white_page() {
        let t = Tokens::parse(include_str!("../../../glass.tokens.toml")).unwrap();
        let v = t.veil; let a = v.at(v.card, 55); assert!(worst([v.dark[0], v.dark[1], v.dark[2], a]) >= 4.5, "dark card");
        for l in t.look.iter().filter(|l| l.back == Back::Dark) { let f = l.tint.map(|c| c * 0.8); assert!(worst([f[0], f[1], f[2], 0.96]) >= 4.5, "{} {}", l.name, worst([f[0], f[1], f[2], 0.96])); }
    }
}
