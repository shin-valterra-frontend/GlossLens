//! Label coverage masks: how much ink falls on each pixel, plus a blurred copy for the shadow. The letters come from the system.
#[cfg_attr(windows, path = "text/gdi.rs")] #[cfg_attr(target_os = "macos", path = "text/coretext.rs")]
mod canvas;
pub(crate) use canvas::Canvas;
pub use canvas::load_fonts;

/// Typefaces the user can pick: the system's own, three upright ones and two italics. The five ship with the app and cover all Vietnamese letters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Font { #[default] Segoe, Playfair, Cormorant, BeVietnam, Montserrat, Barlow }
impl Font {
    /// In the order they are offered.
    pub const ALL: [Font; 6] = [Font::BeVietnam, Font::Montserrat, Font::Barlow, Font::Segoe, Font::Playfair, Font::Cormorant];
    pub fn key(self) -> &'static str { ["segoe", "playfair", "cormorant", "bevietnam", "montserrat", "barlow"][self as usize] }
    pub fn name(self) -> &'static str { [if cfg!(windows) { "Segoe UI" } else { "San Francisco" }, "Playfair Display", "Cormorant Garamond", "Be Vietnam Pro", "Montserrat", "Barlow"][self as usize] }
    /// Files in assets/fonts with their weights, lightest first; the system's own font has none, and the italics hold every weight in one.
    pub(crate) fn files(self) -> &'static [(i32, &'static str)] { match self { Font::Segoe => &[], Font::Playfair => &[(400, "PlayfairDisplay-Italic.ttf")], Font::Cormorant => &[(400, "CormorantGaramond-Italic.ttf")],
        Font::BeVietnam => &[(400, "BeVietnamPro-Regular.ttf"), (600, "BeVietnamPro-SemiBold.ttf"), (700, "BeVietnamPro-Bold.ttf"), (800, "BeVietnamPro-ExtraBold.ttf")],
        Font::Montserrat => &[(400, "Montserrat-Regular.ttf"), (600, "Montserrat-SemiBold.ttf"), (700, "Montserrat-Bold.ttf")], Font::Barlow => &[(400, "Barlow-Regular.ttf"), (600, "Barlow-SemiBold.ttf"), (700, "Barlow-Bold.ttf")] } }
    /// The weight that is really there for the one asked for: the next lighter one.
    #[cfg_attr(windows, allow(dead_code))]
    pub(crate) fn file(self, weight: i32) -> Option<&'static str> { let f = self.files(); f.iter().rev().find(|f| f.0 <= weight).or(f.first()).map(|f| f.1) }
    /// Some are drawn small or wide on their body; this makes them look the same size.
    pub(crate) fn grow(self) -> f32 { [1.0, 1.0, 1.22, 0.98, 0.94, 1.08][self as usize] }
    pub fn from_key(k: &str) -> Self { Self::ALL.into_iter().find(|f| f.key() == k).unwrap_or_default() }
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
pub fn label(font: Font, text: &str, w: u32, h: u32, px: f32, weight: i32, shadow_y: f32, shadow_blur: f32, wrap: bool, left: bool) -> Vec<u8> {
    if text.is_empty() { return vec![0; (w * h * 2) as usize]; }
    let px = px * font.grow(); let mut c = Canvas::new(font, px, weight, w, h);
    if wrap {
        // Centred, in as many lines as fit the height. Long sentences shrink the type, to 70 % at most, before they are cut with dots.
        // Lines are broken here because GDI may split a word before a Vietnamese letter such as "ố".
        // At the left edge (a translated paragraph) there is less room to spare, and it may shrink further.
        let mut size = px; let fits = |size: f32| ((h as f32 * if left { 0.99 } else { 0.92 } / (size * 1.35)) as usize).max(1); let (side, least) = if left { (0.7, 0.55) } else { (1.84, 0.72) };
        let lines = loop {
            let l = if left { wrap_words(text, w as f32 - size * side, &|t: &str| c.wide(t)) } else { lay_out(text, w as f32 - size * side, fits(size), &|t: &str| c.wide(t)) };
            if l.len() <= fits(size) || size < px * least { break l; }
            size -= px * 0.04; c.set_size(size);
        };
        let max = fits(size); let step = (size * 1.35).round() as i32; let n = lines.len().min(max); let top = (h as i32 - step * n as i32) / 2;
        for (k, l) in lines.iter().take(max).enumerate() {
            let t = if k + 1 == max && lines.len() > max { format!("{l}…") } else { l.clone() };
            c.draw(&t, top + step * k as i32, top + step * (k as i32 + 1), false, left.then_some((size * side / 2.0) as i32));
        }
    } else {
        // A word that is longer in another language gets smaller before it is cut.
        let mut size = px; while c.wide(text) > w as f32 * 0.94 && size > px * 0.62 { size -= px * 0.04; c.set_size(size); }
        // This typeface leaves more room above for stacked accents, so plain centring puts its letters too low on a button.
        let up = if font == Font::BeVietnam { (size * 0.09).round() as i32 } else { 0 }; c.draw(text, -up, h as i32 - up, true, left.then_some(0));
    }
    let m = c.finish();
    let (sg, oy) = ((shadow_blur / 2.0).max(0.01), shadow_y.round() as i32);
    let g: Vec<f32> = (-4..=4).map(|i| (-(i * i) as f32 / (2.0 * sg * sg)).exp()).collect();
    let n: f32 = g.iter().sum();
    let at = |v: &[f32], x: i32, y: i32| if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 { 0.0 } else { v[(y * w as i32 + x) as usize] };
    let each = |f: &dyn Fn(i32, i32) -> f32| (0..(w * h) as i32).map(|i| f(i % w as i32, i / w as i32)).collect::<Vec<f32>>();
    let a = each(&|x, y| (-4..=4).map(|k| at(&m, x + k, y) * g[(k + 4) as usize]).sum::<f32>() / n);
    let b = each(&|x, y| (-4..=4).map(|k| at(&a, x, y + k - oy) * g[(k + 4) as usize]).sum::<f32>() / n);
    m.iter().zip(&b).flat_map(|(a, b)| [*a as u8, b.round() as u8]).collect()
}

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
    /// GDI quietly uses another font when it does not find the one asked for, so every font must give its own picture.
    #[test]
    fn every_font_loads_and_draws_vietnamese() {
        assert_eq!(load_fonts(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/fonts"))), 12);
        let all: Vec<_> = Font::ALL.iter().map(|f| label(*f, "Ẩm thực Huế: thưởng thức những món ngon", 700, 60, 26.0, 600, 1.0, 2.0, true, false)).collect();
        for (i, a) in all.iter().enumerate() { assert!(a.iter().any(|v| *v > 200)); for b in &all[..i] { assert!(a.iter().zip(b).filter(|(x, y)| x.abs_diff(**y) > 90).count() > 800, "{:?}", Font::ALL[i]); } }
        for f in Font::ALL { assert_eq!(Font::from_key(f.key()), f); }
    }
    #[test]
    fn empty_label_is_blank() { assert!(label(Font::Segoe, "", 40, 20, 16.0, 600, 1.0, 2.0, false, false).iter().all(|v| *v == 0)); }
    #[test]
    fn long_vietnamese_text_renders_inside_the_card() {
        let m = label(Font::Segoe, &"Tôi muốn tự mình lái xe khám phá nơi này. ".repeat(5), 900, 102, 26.0, 600, 1.0, 2.0, true, false);
        assert_eq!(m.len(), 900 * 102 * 2);
        let lit = |y: usize| m[y * 1800..(y + 1) * 1800].iter().step_by(2).any(|v| *v > 60);
        assert!((30..75).any(lit) && !lit(0) && !lit(101));
    }
}
