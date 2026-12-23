//! Windows: Segoe UI and the shipped fonts through GDI, greyscale antialiasing.
use super::Font;
use windows::core::{w, PCWSTR};
use windows::Win32::{Foundation::*, Graphics::Gdi::*};

/// Name and italic. The half-bold and extra bold ones are families of their own to Windows; regular and bold share a name.
fn face(f: Font, weight: i32) -> (PCWSTR, u32) { let semi = (500..700).contains(&weight); match f {
    Font::Segoe => (if semi { w!("Segoe UI Semibold") } else { w!("Segoe UI") }, 0), Font::Playfair => (w!("Playfair Display"), 1), Font::Cormorant => (w!("Cormorant Garamond"), 1),
    Font::BeVietnam => (if semi { w!("Be Vietnam Pro SemiBold") } else if weight >= 800 { w!("Be Vietnam Pro ExtraBold") } else { w!("Be Vietnam Pro") }, 0),
    Font::Montserrat => (if semi { w!("Montserrat SemiBold") } else { w!("Montserrat") }, 0), Font::Barlow => (if semi { w!("Barlow SemiBold") } else { w!("Barlow") }, 0) } }

/// Makes the shipped fonts available to this process only. Returns how many files were loaded.
pub fn load_fonts(dir: &std::path::Path) -> i32 {
    Font::ALL.iter().flat_map(|f| f.files()).map(|(_, f)| unsafe { (AddFontResourceExW(&windows::core::HSTRING::from(dir.join(f).as_os_str()), FR_PRIVATE, None) > 0) as i32 }).sum()
}

pub struct Canvas { dc: HDC, bmp: HBITMAP, old: HGDIOBJ, of: HGDIOBJ, cur: HFONT, bits: *mut std::ffi::c_void, w: u32, h: u32, font: Font, weight: i32 }
fn make(font: Font, px: f32, weight: i32) -> HFONT { let (face, italic) = face(font, weight);
    unsafe { CreateFontW(-(px.round() as i32), 0, 0, 0, weight, italic, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, ANTIALIASED_QUALITY, 0, face) } }

impl Canvas {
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
    /// One line, in the middle or from `left` on, centred between `top` and `bottom`. `cut` ends it with dots when it is too wide.
    pub fn draw(&mut self, t: &str, top: i32, bottom: i32, cut: bool, left: Option<i32>) {
        let mut s: Vec<u16> = t.encode_utf16().collect(); let mut r = RECT { left: left.unwrap_or(0), top, right: self.w as i32, bottom };
        unsafe { DrawTextW(self.dc, &mut s, &mut r, if left.is_some() { DT_LEFT } else { DT_CENTER } | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_NOCLIP | if cut { DT_END_ELLIPSIS } else { Default::default() }); }
    }
    /// Coverage of every pixel, 0 to 255.
    pub fn finish(self) -> Vec<f32> { unsafe { let _ = GdiFlush(); std::slice::from_raw_parts(self.bits as *const u8, (self.w * self.h * 4) as usize).chunks(4).map(|p| p[1] as f32).collect() } }
}
impl Drop for Canvas { fn drop(&mut self) { unsafe {
    SelectObject(self.dc, self.of); SelectObject(self.dc, self.old); let _ = (DeleteObject(self.cur.into()), DeleteObject(self.bmp.into()), DeleteDC(self.dc));
} } }

#[cfg(test)]
mod tests {
    use super::*;
    /// GDI quietly takes another font when it does not find the one asked for.
    #[test]
    fn every_font_is_really_used() {
        super::super::load_fonts(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/fonts")));
        for (f, weight) in Font::ALL.into_iter().flat_map(|f| [400, 600, 700, 800].map(|w| (f, w))) { let c = Canvas::new(f, 26.0, weight, 40, 40); let mut b = [0u16; 64]; let n = unsafe { GetTextFaceW(c.dc, Some(&mut b)) } as usize;
            assert_eq!(String::from_utf16_lossy(&b[..n - 1]), unsafe { face(f, weight).0.to_string().unwrap() }); }
    }
}
