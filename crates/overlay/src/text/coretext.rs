//! macOS: San Francisco and the shipped fonts through Core Text, greyscale antialiasing.
use super::Font;
use objc2_app_kit::{NSFont, NSFontWeightSemibold};
use objc2_core_foundation::*;
use objc2_core_graphics::*;
use objc2_core_text::*;
use std::{path::PathBuf, sync::OnceLock};

static DIR: OnceLock<PathBuf> = OnceLock::new();
fn file(f: Font) -> Option<&'static str> { match f { Font::Segoe => None, Font::Playfair => Some("PlayfairDisplay-Italic.ttf"), Font::Cormorant => Some("CormorantGaramond-Italic.ttf") } }
fn from_file(name: &str, px: f32, weight: i32) -> Option<CFRetained<CTFont>> { unsafe {
    let url = CFURL::from_file_path(DIR.get()?.join(name))?; let all = CTFontManagerCreateFontDescriptorsFromURL(&url)?;
    let d = all.cast_unchecked::<CTFontDescriptor>().get(0)?;
    let wght = CFNumber::new_i32(0x7767_6874);     // the four letters "wght": both files hold every weight
    Some(CTFont::with_font_descriptor(&d.copy_with_variation(&wght, weight as f64), px as f64, std::ptr::null()))
}}
/// Remembers where the shipped fonts are. Returns how many can be opened.
pub fn load_fonts(dir: &std::path::Path) -> i32 {
    let _ = DIR.set(dir.to_path_buf()); [Font::Playfair, Font::Cormorant].iter().filter(|f| from_file(file(**f).unwrap(), 16.0, 600).is_some()).count() as i32
}
fn make(f: Font, px: f32, weight: i32) -> CFRetained<CTFont> {
    file(f).and_then(|n| from_file(n, px, weight)).unwrap_or_else(|| unsafe {
        let n = NSFont::systemFontOfSize_weight(px.round() as f64, NSFontWeightSemibold);
        CFRetained::retain(std::ptr::NonNull::from(&*n).cast::<CTFont>())     // the two types are interchangeable
    })
}

pub struct Canvas { px: Box<[u8]>, cg: CFRetained<CGContext>, cur: CFRetained<CTFont>, w: u32, h: u32, font: Font, weight: i32 }
impl Canvas {
    pub fn grow(font: Font) -> f32 { if font == Font::Cormorant { 1.22 } else { 1.0 } }
    pub fn new(font: Font, px: f32, weight: i32, w: u32, h: u32) -> Self {
        let mut buf = vec![0u8; (w * h) as usize].into_boxed_slice(); let gray = CGColorSpace::new_device_gray().unwrap();
        let cg = unsafe { CGBitmapContextCreate(buf.as_mut_ptr().cast(), w as usize, h as usize, 8, w as usize, Some(&gray), CGImageAlphaInfo::None.0) }.expect("text canvas");
        CGContext::set_gray_fill_color(Some(&cg), 1.0, 1.0); CGContext::set_should_smooth_fonts(Some(&cg), false);
        Self { px: buf, cg, cur: make(font, px, weight), w, h, font, weight }
    }
    pub fn set_size(&mut self, px: f32) { self.cur = make(self.font, px, self.weight); }
    fn line(&self, t: &str) -> CFRetained<CTLine> { unsafe {
        let (font, on): (&CFType, &CFType) = (self.cur.as_ref(), CFBoolean::new(true).as_ref());
        let a = CFDictionary::from_slices(&[kCTFontAttributeName, kCTForegroundColorFromContextAttributeName], &[font, on]);
        CTLine::with_attributed_string(&CFAttributedString::new(None, Some(&CFString::from_str(t)), Some(a.as_opaque())).unwrap())
    }}
    pub fn wide(&self, t: &str) -> f32 { unsafe { let n = std::ptr::null_mut(); self.line(t).typographic_bounds(n, n, n) as f32 } }
    /// One line, centred between `top` and `bottom`. `cut` ends it with dots when it is too wide.
    pub fn draw(&mut self, t: &str, top: i32, bottom: i32, cut: bool) {
        let mut t = t.to_string();
        if cut && self.wide(&t) > self.w as f32 { while !t.is_empty() && self.wide(&format!("{t}…")) > self.w as f32 { t.pop(); } t.push('…'); }
        // Core Graphics counts up from the bottom; the letters stand on the baseline.
        let (up, down) = unsafe { (self.cur.ascent(), self.cur.descent()) }; let mid = self.h as f64 - (top + bottom) as f64 / 2.0;
        CGContext::set_text_position(Some(&self.cg), ((self.w as f64 - self.wide(&t) as f64) / 2.0).round(), (mid - (up - down) / 2.0).round());
        unsafe { self.line(&t).draw(&self.cg); }
    }
    /// Coverage of every pixel, 0 to 255.
    pub fn finish(self) -> Vec<f32> { CGContext::flush(Some(&self.cg)); let p = self.px.as_ptr(); (0..self.px.len()).map(|i| unsafe { p.add(i).read_volatile() } as f32).collect() }
}
