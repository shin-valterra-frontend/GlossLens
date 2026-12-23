//! Windows: Segoe UI and the shipped fonts through GDI, greyscale antialiasing.
use super::Font;
use windows::core::{w, PCWSTR};
use windows::Win32::{Foundation::*, Graphics::Gdi::*};

/// Name, italic, and how much larger it is set. Cormorant is drawn small on its body.
fn face(f: Font) -> (PCWSTR, u32, f32) { match f {
    Font::Segoe => (w!("Segoe UI Semibold"), 0, 1.0), Font::Playfair => (w!("Playfair Display"), 1, 1.0), Font::Cormorant => (w!("Cormorant Garamond"), 1, 1.22) } }

/// Makes the shipped fonts available to this process only. Returns how many faces were loaded.
pub fn load_fonts(dir: &std::path::Path) -> i32 {
    ["PlayfairDisplay-Italic.ttf", "CormorantGaramond-Italic.ttf"].iter().map(|f| unsafe {
        AddFontResourceExW(&windows::core::HSTRING::from(dir.join(f).as_os_str()), FR_PRIVATE, None) }).sum()
}

pub struct Canvas { dc: HDC, bmp: HBITMAP, old: HGDIOBJ, of: HGDIOBJ, cur: HFONT, bits: *mut std::ffi::c_void, w: u32, h: u32, font: Font, weight: i32 }
fn make(font: Font, px: f32, weight: i32) -> HFONT { let (face, italic, _) = face(font);
    unsafe { CreateFontW(-(px.round() as i32), 0, 0, 0, weight, italic, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, ANTIALIASED_QUALITY, 0, face) } }

impl Canvas {
    pub fn grow(font: Font) -> f32 { face(font).2 }
    pub fn new(font: Font, px: f32, weight: i32, w: u32, h: u32) -> Self { unsafe {
        let dc = CreateCompatibleDC(None); let mut bits = std::ptr::null_mut();
        let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: 40, biWidth: w as i32, biHeight: -(h as i32), biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let bmp = CreateDIBSection(Some(dc), &bi, DIB_RGB_COLORS, &mut bits, None, 0).unwrap();
        let old = SelectObject(dc, bmp.into()); let cur = make(font, px, weight); let of = SelectObject(dc, cur.into());
        SetTextColor(dc, COLORREF(0xFFFFFF)); SetBkMode(dc, TRANSPARENT);
        Self { dc, bmp, old, of, cur, bits, w, h, font, weight }
    }}
    pub fn set_size(&mut self, px: f32) { unsafe { let f = make(self.font, px, self.weight); SelectObject(self.dc, f.into()); let _ = DeleteObject(self.cur.into()); self.cur = f; } }
    pub fn wide(&self, t: &str) -> f32 { let u: Vec<u16> = t.encode_utf16().collect(); let mut z = SIZE::default(); let _ = unsafe { GetTextExtentPoint32W(self.dc, &u, &mut z) }; z.cx as f32 }
    /// One line, centred between `top` and `bottom`. `cut` ends it with dots when it is too wide.
    pub fn draw(&mut self, t: &str, top: i32, bottom: i32, cut: bool) {
        let mut s: Vec<u16> = t.encode_utf16().collect(); let mut r = RECT { left: 0, top, right: self.w as i32, bottom };
        unsafe { DrawTextW(self.dc, &mut s, &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | if cut { DT_END_ELLIPSIS } else { Default::default() }); }
    }
    /// Coverage of every pixel, 0 to 255.
    pub fn finish(self) -> Vec<f32> { unsafe { let _ = GdiFlush(); std::slice::from_raw_parts(self.bits as *const u8, (self.w * self.h * 4) as usize).chunks(4).map(|p| p[1] as f32).collect() } }
}
impl Drop for Canvas { fn drop(&mut self) { unsafe {
    SelectObject(self.dc, self.of); SelectObject(self.dc, self.old); let _ = (DeleteObject(self.cur.into()), DeleteObject(self.bmp.into()), DeleteDC(self.dc));
} } }
