//! Label coverage mask through GDI: Segoe UI, greyscale antialiasing, full Vietnamese support.
use windows::core::w;
use windows::Win32::{Foundation::*, Graphics::Gdi::*};

/// Typefaces the user can pick. The two italics ship with the app and cover all Vietnamese letters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Font { #[default] Segoe, Playfair, Cormorant }
impl Font {
    pub const ALL: [Font; 3] = [Font::Segoe, Font::Playfair, Font::Cormorant];
    pub fn key(self) -> &'static str { ["segoe", "playfair", "cormorant"][self as usize] }
    pub fn from_key(k: &str) -> Self { Self::ALL.into_iter().find(|f| f.key() == k).unwrap_or_default() }
    /// Cormorant is drawn small on its body, so it is set larger to look the same size.
    fn face(self) -> (windows::core::PCWSTR, u32, f32) { match self {
        Font::Segoe => (w!("Segoe UI Semibold"), 0, 1.0), Font::Playfair => (w!("Playfair Display"), 1, 1.0), Font::Cormorant => (w!("Cormorant Garamond"), 1, 1.22) } }
}
/// Makes the shipped fonts available to this process only. Returns how many faces were loaded.
pub fn load_fonts(dir: &std::path::Path) -> i32 {
    ["PlayfairDisplay-Italic.ttf", "CormorantGaramond-Italic.ttf"].iter().map(|f| unsafe {
        AddFontResourceExW(&windows::core::HSTRING::from(dir.join(f).as_os_str()), FR_PRIVATE, None) }).sum()
}

/// Breaks at spaces only. A single word wider than the room stays whole.
fn wrap_words(text: &str, room: f32, wide: &impl Fn(&str) -> f32) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for word in text.split_whitespace() {
        match out.last_mut() {
            Some(l) if wide(&format!("{l} {word}")) <= room => { l.push(' '); l.push_str(word); }
            _ => out.push(word.into()),
        }
    }
    out
}

/// Keeps the breaks chosen for their meaning when each part fits on a line. In a narrower card they would leave
/// stray words, so the text is broken anew into lines of about the same length.
fn lay_out(text: &str, room: f32, max: usize, wide: &impl Fn(&str) -> f32) -> Vec<String> {
    let parts: Vec<String> = text.split('\n').map(String::from).collect();
    if parts.len() <= max && parts.iter().all(|p| wide(p) <= room) { return parts; }
    let all = text.replace('\n', " "); let best = wrap_words(&all, room, wide); let (mut lo, mut hi) = (room * 0.4, room);
    for _ in 0..8 { let mid = (lo + hi) / 2.0; if wrap_words(&all, mid, wide).len() > best.len() { lo = mid } else { hi = mid } }
    wrap_words(&all, hi, wide)
}

/// Type size for a card of this size: as large as possible while a full subtitle, about 96 letters, still fits. Depends on
/// the card only, so the size does not jump from one sentence to the next.
pub fn type_size(w: f32, h: f32) -> f32 {
    let ok = |px: f32| { let (per, lines) = ((w - px * 1.84) / (px * 0.52), (h * 0.92 / (px * 1.35)).floor()); lines >= 1.0 && per >= 12.0 && per * lines * 0.85 >= if lines < 2.0 { 48.0 } else { 96.0 } };
    (15..=48).rev().map(|p| p as f32).find(|p| ok(*p)).unwrap_or(15.0)
}

/// Returns `w * h` pairs of (glyph coverage, blurred copy for the text shadow).
pub fn label(font: Font, text: &str, w: u32, h: u32, px: f32, weight: i32, shadow_y: f32, shadow_blur: f32, wrap: bool) -> Vec<u8> { unsafe {
    if text.is_empty() { return vec![0; (w * h * 2) as usize]; } // DrawTextW reads out of bounds on an empty string
    let dc = CreateCompatibleDC(None);
    let bi = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: 40, biWidth: w as i32, biHeight: -(h as i32), biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
    let mut bits = std::ptr::null_mut();
    let bmp = CreateDIBSection(Some(dc), &bi, DIB_RGB_COLORS, &mut bits, None, 0).unwrap();
    let old = SelectObject(dc, bmp.into());
    let (face, italic, grow) = font.face(); let px = px * grow;
    let make = |px: f32| CreateFontW(-(px.round() as i32), 0, 0, 0, weight, italic, 0, 0, DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS,
        ANTIALIASED_QUALITY, 0, face);
    let mut font = make(px);
    let of = SelectObject(dc, font.into());
    SetTextColor(dc, COLORREF(0xFFFFFF)); SetBkMode(dc, TRANSPARENT);
    let mut s: Vec<u16> = text.encode_utf16().collect();
    let mut r = RECT { left: 0, top: 0, right: w as i32, bottom: h as i32 };
    if wrap {
        // Centred, in as many lines as fit the height. Long sentences shrink the type, to 70 % at most, before they are cut with dots.
        // Lines are broken here because GDI may split a word before a Vietnamese letter such as "ố".
        let mut size = px; let fits = |size: f32| ((h as f32 * 0.92 / (size * 1.35)) as usize).max(1);
        let wide = |t: &str| { let u: Vec<u16> = t.encode_utf16().collect(); let mut z = SIZE::default(); let _ = GetTextExtentPoint32W(dc, &u, &mut z); z.cx as f32 };
        let lines = loop {
            let l = lay_out(text, w as f32 - size * 1.84, fits(size), &wide);
            if l.len() <= fits(size) || size < px * 0.72 { break l; }
            size -= px * 0.04; let f = make(size); SelectObject(dc, f.into()); let _ = DeleteObject(font.into()); font = f;
        };
        let max = fits(size); let step = (size * 1.35).round() as i32; let n = lines.len().min(max); let top = (h as i32 - step * n as i32) / 2;
        for (k, l) in lines.iter().take(max).enumerate() {
            let t = if k + 1 == max && lines.len() > max { format!("{l}…") } else { l.clone() }; s = t.encode_utf16().collect();
            r = RECT { left: 0, top: top + step * k as i32, right: w as i32, bottom: top + step * (k as i32 + 1) };
            DrawTextW(dc, &mut s, &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX);
        }
    } else { DrawTextW(dc, &mut s, &mut r, DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS); }
    let _ = GdiFlush();
    let m: Vec<f32> = std::slice::from_raw_parts(bits as *const u8, (w * h * 4) as usize).chunks(4).map(|p| p[1] as f32).collect();
    SelectObject(dc, of); SelectObject(dc, old);
    let _ = (DeleteObject(font.into()), DeleteObject(bmp.into()), DeleteDC(dc));
    let (sg, oy) = ((shadow_blur / 2.0).max(0.01), shadow_y.round() as i32);
    let g: Vec<f32> = (-4..=4).map(|i| (-(i * i) as f32 / (2.0 * sg * sg)).exp()).collect();
    let n: f32 = g.iter().sum();
    let at = |v: &[f32], x: i32, y: i32| if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 { 0.0 } else { v[(y * w as i32 + x) as usize] };
    let each = |f: &dyn Fn(i32, i32) -> f32| (0..(w * h) as i32).map(|i| f(i % w as i32, i / w as i32)).collect::<Vec<f32>>();
    let a = each(&|x, y| (-4..=4).map(|k| at(&m, x + k, y) * g[(k + 4) as usize]).sum::<f32>() / n);
    let b = each(&|x, y| (-4..=4).map(|k| at(&a, x, y + k - oy) * g[(k + 4) as usize]).sum::<f32>() / n);
    m.iter().zip(&b).flat_map(|(a, b)| [*a as u8, b.round() as u8]).collect()
}}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn never_splits_a_word() {
        let t = "Tôi không muốn ngắm Đà Lạt qua cửa sổ taxi"; let l = wrap_words(t, 20.0, &|s: &str| s.chars().count() as f32);
        assert_eq!(l.join(" "), t); assert!(l.iter().all(|x| x.chars().count() <= 20) && l.len() > 1);
    }
    #[test]
    fn layout_follows_the_card() {
        let n = |s: &str| s.chars().count() as f32; let t = "Trước đây, họ có 159 tàu,\nnhiều tàu tốt được đóng với chi phí rất lớn.";
        assert_eq!(lay_out(t, 60.0, 2, &n).len(), 2); assert!(lay_out(t, 60.0, 2, &n)[0].ends_with("tàu,"));
        let l = lay_out(t, 30.0, 4, &n); assert_eq!(l.join(" "), t.replace('\n', " ")); let z: Vec<f32> = l.iter().map(|x| n(x)).collect();
        assert!(z.iter().all(|x| *x <= 30.0) && z.iter().cloned().fold(99.0, f32::min) > 12.0, "{l:?}");
        assert!((26.0..=30.0).contains(&type_size(900.0, 102.0)) && type_size(1300.0, 200.0) > 36.0 && type_size(400.0, 200.0) >= 20.0 && type_size(280.0, 56.0) >= 15.0);
        for w in (280..1380).step_by(50) { assert!(type_size(w as f32 + 50.0, 120.0) >= type_size(w as f32, 120.0)); }
    }
    #[test]
    fn empty_label_is_blank() { assert!(label(Font::Segoe, "", 40, 20, 16.0, 600, 1.0, 2.0, false).iter().all(|v| *v == 0)); }
    #[test]
    fn long_vietnamese_text_renders_inside_the_card() {
        let m = label(Font::Segoe, &"Tôi muốn tự mình lái xe khám phá nơi này. ".repeat(5), 900, 102, 26.0, 600, 1.0, 2.0, true);
        assert_eq!(m.len(), 900 * 102 * 2);
        let lit = |y: usize| m[y * 1800..(y + 1) * 1800].iter().step_by(2).any(|v| *v > 60);
        assert!((30..75).any(lit) && !lit(0) && !lit(101));
    }
}
