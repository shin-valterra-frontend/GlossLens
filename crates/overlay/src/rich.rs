//! Paragraphs with colours of their own: words that stand out by weight, colour, a marker pen, a glow or a run of colours. The result is a picture.
use crate::text::{Canvas, Font};
use std::collections::BTreeMap;
use std::hash::{Hash, Hasher};

pub type Rgb = [f32; 3];
/// What a piece of text is.
pub const PLAIN: u8 = 0; pub const NAME: u8 = 1; pub const NUMBER: u8 = 2; pub const IDEA: u8 = 3;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paint { pub ink: Rgb, /** weight of plain text and of what stands out */ pub weight: i32, pub strong: i32,
    /// Colours of names, and of numbers and ideas: from the first letter to the last.
    pub marks: [[Rgb; 2]; 2],
    /// Marker pen behind them; nothing when its opacity is 0.
    pub pen: [[f32; 4]; 2],
    /// Outline against a restless page, for plain text and for each kind of mark, 0 to about 6, and its colour.
    pub halo: f32, pub mark_halo: [f32; 2], pub rim: Rgb,
    /// Light around the marks, 0 to 1.
    pub glow: f32,
    /// The first letters of every word are bold.
    pub skim: bool }

#[derive(Debug, Clone, PartialEq)]
pub struct Rich { pub spans: Vec<(String, u8)>, pub font: Font, /** size and place in physical pixels */ pub px: f32, pub w: u32, pub h: u32, /** distance between lines, in sizes */ pub line: f32,
    /// In the middle, with the breaks of the text; otherwise from the left edge and the top.
    pub centre: bool, pub paint: Paint, /** a phrase that is lifted for a moment, and by how much */ pub lift: Option<(String, f32)> }

/// Letters are drawn this many times larger and brought down again, so that they and the spaces between them keep their true widths at any size.
const FINE: u32 = 3;

struct Piece { text: String, kind: u8, run: usize, bold: bool, w: f32 }
struct Word { pieces: Vec<Piece>, w: f32, /** a line may have been ended here on purpose */ ends: bool }

/// Words that go on each line. With `keep` the breaks in the text count.
fn wrap(w: &[(f32, bool)], space: f32, room: f32, keep: bool) -> Vec<std::ops::Range<usize>> {
    let mut out: Vec<std::ops::Range<usize>> = vec![]; let mut x = 0.0;
    for (i, (n, _)) in w.iter().enumerate() {
        match out.last_mut() { Some(l) if x + space + n <= room && !(keep && w[i - 1].1) => { l.end = i + 1; x += space + n; } _ => { out.push(i..i + 1); x = *n; } }
    }
    out
}
/// As `text::label` does for subtitles: the breaks chosen for their meaning stay when each part fits, otherwise lines of about the same length.
fn even(w: &[(f32, bool)], space: f32, room: f32, max: usize) -> Vec<std::ops::Range<usize>> {
    let parts = wrap(w, space, f32::MAX, true); let long = |r: &std::ops::Range<usize>| w[r.clone()].iter().map(|v| v.0 + space).sum::<f32>() - space;
    if parts.len() <= max && parts.iter().all(|r| long(r) <= room) { return parts; }
    let best = wrap(w, space, room, false).len(); let (mut lo, mut hi) = (room * 0.4, room);
    for _ in 0..8 { let mid = (lo + hi) / 2.0; if wrap(w, space, mid, false).len() > best { lo = mid } else { hi = mid } }
    wrap(w, space, hi, false)
}

/// Three passes of a running mean, close to a Gaussian of this deviation and equally fast for any size.
fn blur(m: &mut [f32], w: usize, h: usize, sigma: f32) {
    let r = ((sigma * sigma * 4.0 + 1.0).sqrt() / 2.0 - 0.5).round().max(1.0) as usize; let n = (2 * r + 1) as f32; let mut line = vec![0.0f32; w.max(h)];
    for _ in 0..3 { for (many, len, step, next) in [(h, w, 1, w), (w, h, w, 1)] { for k in 0..many {
        let o = k * next; for i in 0..len { line[i] = m[o + i * step]; } let mut sum: f32 = line[..(r + 1).min(len)].iter().sum();
        for i in 0..len { m[o + i * step] = sum / n; if i + r + 1 < len { sum += line[i + r + 1]; } if i >= r { sum -= line[i - r]; } }
    } } }
}

impl Rich {
    pub fn key(&self) -> u64 {
        let mut h = std::hash::DefaultHasher::new(); self.spans.hash(&mut h); (self.font as u8, self.w, self.h, self.centre, self.paint.weight, self.paint.strong, self.paint.skim).hash(&mut h);
        let p = &self.paint; for v in p.ink.iter().chain(p.marks.iter().flatten().flatten()).chain(p.pen.iter().flatten()).chain(&p.mark_halo).chain(&p.rim).chain(&[p.halo, p.glow, self.px, self.line]) { v.to_bits().hash(&mut h); }
        if let Some((t, d)) = &self.lift { t.hash(&mut h); d.to_bits().hash(&mut h); } h.finish()
    }
    /// Empty edge around the text, for outlines and light. The picture is this much larger on every side.
    pub fn margin(&self) -> u32 { (self.px * 0.7).ceil() as u32 }

    fn words(&self) -> Vec<Word> {
        let mut out = vec![Word { pieces: vec![], w: 0.0, ends: false }];
        for (run, (t, kind)) in self.spans.iter().enumerate() { let mut cur = String::new();
            let flush = |cur: &mut String, out: &mut Vec<Word>| if !cur.is_empty() {
                let t = std::mem::take(cur); let v = &mut out.last_mut().unwrap().pieces; let mut put = |text: String, bold| if !text.is_empty() { v.push(Piece { text, kind: *kind, run, bold, w: 0.0 }); };
                if *kind != PLAIN { put(t, true); } else if self.paint.skim { let n = t.chars().filter(|c| c.is_alphanumeric()).count(); let lead = t.chars().take_while(|c| !c.is_alphanumeric()).count(); let k = if n > 1 { lead + (n as f32 * 0.45).ceil() as usize } else { 0 };
                    put(t.chars().take(k).collect(), true); put(t.chars().skip(k).collect(), false); } else { put(t, false); } };
            for c in t.chars() { if c.is_whitespace() { flush(&mut cur, &mut out); let l = out.last_mut().unwrap(); l.ends |= c == '\n'; if !l.pieces.is_empty() { out.push(Word { pieces: vec![], w: 0.0, ends: false }); } } else { cur.push(c); } }
            flush(&mut cur, &mut out);
        }
        out.retain(|w| !w.pieces.is_empty()); out
    }
    /// The words with their widths at this size, and the width of a space.
    fn measured(&self, px: f32) -> (Vec<Word>, f32) {
        let c = [self.paint.weight, self.paint.strong].map(|w| Canvas::new(self.font, px * self.font.grow() * FINE as f32, w, 1, 1)); let mut v = self.words();
        for w in &mut v { w.w = 0.0; for p in &mut w.pieces { p.w = c[p.bold as usize].wide(&p.text) / FINE as f32; w.w += p.w; } } (v, (c[0].wide("a a") - c[0].wide("aa")) / FINE as f32)
    }
    /// The largest size, from `px` down to `least` of it, at which the text is no higher than `room`. Sets size and height.
    pub fn fit(&mut self, room: f32, least: f32) {
        let first = self.px;
        loop { let (w, s) = self.measured(self.px); let n = wrap(&w.iter().map(|w| (w.w, w.ends)).collect::<Vec<_>>(), s, self.w as f32, false).len(); self.h = (n as f32 * self.px * self.line).ceil() as u32;
            if self.h as f32 <= room + 1.0 || self.px <= first * least { return; } self.px = (self.px * 0.965).max(first * least); }
    }
    /// Width of the text on one line.
    pub fn wide(&self) -> f32 { let (w, s) = self.measured(self.px); w.iter().map(|w| w.w + s).sum::<f32>() - s }

    /// Width, height and premultiplied RGBA.
    pub fn draw(&self) -> (u32, u32, Vec<u8>) {
        let m = self.margin(); let (w, h) = (self.w + 2 * m, self.h + 2 * m); let mut px = self.px; let (mut words, mut space);
        // Subtitles: as many lines as fit the height; long ones shrink, to 72 % at most. The same rule as in `text::label`.
        let lines = loop { (words, space) = self.measured(px); let v: Vec<_> = words.iter().map(|w| (w.w, w.ends)).collect();
            if !self.centre { break wrap(&v, space, self.w as f32, false); }
            let real = px * self.font.grow(); let max = ((self.h as f32 * 0.92 / (real * 1.35)) as usize).max(1); let l = even(&v, space, self.w as f32 - real * 1.84, max);
            if l.len() <= max || px < self.px * 0.72 { break l; } px -= self.px * 0.04; };
        let size = (w * FINE, h * FINE); let fine = |v: f32| (v * FINE as f32).round() as i32; let step = if self.centre { (px * self.font.grow() * 1.35).round() } else { px * self.line }; let top = m as f32 + if self.centre { (self.h as f32 - step * lines.len() as f32) / 2.0 } else { 0.0 };
        let n = (w * h) as usize; let p = &self.paint; let mut out = vec![[0.0f32; 4]; n];
        let lay = |out: &mut Vec<[f32; 4]>, i: usize, c: Rgb, a: f32| if a > 0.003 { let a = a.min(1.0); let q = &mut out[i]; for k in 0..3 { q[k] = c[k] / 255.0 * a + q[k] * (1.0 - a); } q[3] = a + q[3] * (1.0 - a); };
        // One sheet of letters for each weight and colour; the runs of marks keep their places for pens and runs of colour.
        let mut sheets: BTreeMap<(u8, i32), Canvas> = BTreeMap::new(); let mut runs: Vec<(usize, u8, f32, f32, f32)> = vec![];
        for (k, l) in lines.iter().enumerate() {
            let long = words[l.clone()].iter().map(|w| w.w + space).sum::<f32>() - space; let y = top + step * k as f32; let mut x = m as f32 + if self.centre { ((self.w as f32 - long) / 2.0).round() } else { 0.0 }; let first = runs.len();
            for w in &words[l.clone()] { for q in &w.pieces {
                let kind = q.kind.min(2); let weight = if q.bold { p.strong } else { p.weight }; let up = self.lift.as_ref().filter(|t| q.kind > 0 && self.spans[q.run].0 == t.0).map_or(0.0, |t| t.1);
                sheets.entry((kind, weight)).or_insert_with(|| Canvas::new(self.font, px * self.font.grow() * FINE as f32, weight, size.0, size.1)).draw(&q.text, fine(y - up), fine(y - up + step), false, Some(fine(x)));
                if q.kind > 0 { match runs[first..].iter_mut().find(|r| r.0 == q.run) { Some(r) => r.3 = x + q.w, None => runs.push((q.run, kind, x, x + q.w, y)) } }
                x += q.w; } x += space; }
        }
        let mut ink: [Vec<f32>; 3] = std::array::from_fn(|_| vec![]);
        for ((k, _), c) in sheets { let big = c.finish(); let (f, wide) = (FINE as usize, size.0 as usize); let v: Vec<f32> = (0..n).map(|i| { let (x, y) = (i % w as usize * f, i / w as usize * f); (0..f * f).map(|k| big[(y + k / f) * wide + x + k % f]).sum::<f32>() / (f * f) as f32 }).collect(); let t = &mut ink[k as usize]; if t.is_empty() { *t = v; } else { for (a, b) in t.iter_mut().zip(v) { *a = a.max(b); } } }
        for t in &mut ink { for v in t.iter_mut() { *v /= 255.0; } }
        let soft = |v: &Vec<f32>, s: f32| { let mut b = v.clone(); blur(&mut b, w as usize, h as usize, s); b };
        for (k, t) in ink.iter().enumerate() { if t.is_empty() { continue; } let halo = if k == 0 { p.halo } else { p.mark_halo[k - 1] };
            if halo > 0.0 { let b = soft(t, (px * 0.085).max(0.8)); for i in 0..n { lay(&mut out, i, p.rim, b[i] * halo); } }
            if k > 0 && p.glow > 0.0 { let (a, b) = (soft(t, px * 0.13), soft(t, px * 0.30)); let c = p.marks[k - 1][0]; for i in 0..n { lay(&mut out, i, c, (a[i] * 0.55 + b[i] * 0.75) * p.glow); } } }
        // The pen goes over the outlines, which would wash it out.
        for (_, k, a, b, y) in &runs { let c = p.pen[*k as usize - 1]; if c[3] > 0.0 { let mid = y + step / 2.0; let (y0, y1) = ((mid + 0.03 * px).round() as u32, (mid + 0.56 * px).round() as u32);
            for v in y0..y1.min(h) { for u in (*a as u32).saturating_sub(1)..(*b as u32 + 2).min(w) { lay(&mut out, (v * w + u) as usize, [c[0], c[1], c[2]], c[3]); } } } }
        for i in 0..n { if let Some(a) = ink[0].get(i) { lay(&mut out, i, p.ink, *a); } }
        for (k, t) in ink.iter().enumerate().skip(1).filter(|t| !t.1.is_empty()) { let [a, b] = p.marks[k - 1];
            if a == b { for i in 0..n { lay(&mut out, i, a, t[i]); } continue; }
            for (_, _, x0, x1, y) in runs.iter().filter(|r| r.1 as usize == k) { for v in (*y as u32)..((y + step).ceil() as u32).min(h) { for u in (*x0 as u32).saturating_sub(2)..(*x1 as u32 + 3).min(w) {
                let f = ((u as f32 - x0) / (x1 - x0).max(1.0)).clamp(0.0, 1.0); let i = (v * w + u) as usize; lay(&mut out, i, std::array::from_fn(|c| a[c] + (b[c] - a[c]) * f), t[i]); } } } }
        (w, h, out.iter().flat_map(|q| q.map(|v| (v * 255.0).round() as u8)).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn paint() -> Paint { Paint { ink: [20.0; 3], weight: 400, strong: 700, marks: [[[0.0, 0.0, 255.0]; 2], [[255.0, 0.0, 0.0]; 2]], pen: [[0.0; 4]; 2], halo: 0.0, mark_halo: [0.0; 2], rim: [255.0; 3], glow: 0.0, skim: false } }
    fn text() -> Rich { Rich { spans: vec![("Giá giảm xuống ".into(), 0), ("24.500 USD".into(), 2), (", theo báo cáo của ".into(), 0), ("Maria Lopez".into(), 1), (" tại đây, nơi hiện đang sản xuất pin.".into(), 0)], font: Font::Segoe, px: 20.0, w: 300, h: 0, line: 1.4, centre: false, paint: paint(), lift: None } }
    fn count(d: &(u32, u32, Vec<u8>), f: impl Fn(&[u8]) -> bool) -> usize { d.2.chunks(4).filter(|p| f(p)).count() }
    #[test]
    fn marks_take_their_colours_and_punctuation_stays_with_its_word() {
        let mut r = text(); assert!(r.words().iter().any(|w| w.pieces.len() == 2 && w.pieces[0].text == "USD" && w.pieces[1].text == ",")); r.fit(900.0, 0.6); assert_eq!((r.px, r.h), (20.0, 84)); let d = r.draw(); assert_eq!(d.2.len(), (d.0 * d.1 * 4) as usize);
        let (red, blue) = (count(&d, |p| p[0] > 200 && p[2] < 40 && p[3] > 200), count(&d, |p| p[2] > 200 && p[0] < 40 && p[3] > 200)); assert!(red > 60 && blue > 60, "{red} {blue}");
    }
    #[test]
    fn long_text_shrinks_to_its_room_and_no_further_than_allowed() {
        let mut r = text(); r.fit(70.0, 0.55); assert!(r.px < 18.0 && r.h <= 71, "{} {}", r.px, r.h); let mut r = text(); r.fit(5.0, 0.7); assert!((r.px - 14.0).abs() < 0.01);
    }
    #[test]
    fn styles_change_the_picture_and_the_key() {
        let mut r = text(); r.fit(900.0, 0.6); let plain = r.draw(); let ink = |d: &(u32, u32, Vec<u8>)| count(d, |p| p[3] > 8);
        for f in [(|p: &mut Paint| p.pen = [[255.0, 200.0, 0.0, 0.6]; 2]) as fn(&mut Paint), |p| p.glow = 0.9, |p| p.mark_halo = [3.0; 2]] { let mut s = r.clone(); f(&mut s.paint); assert!(ink(&s.draw()) > ink(&plain) + 200); assert_ne!(s.key(), r.key()); }
        let mut s = r.clone(); s.paint.skim = true; assert!(s.words()[0].pieces[0].text == "Gi" && s.words()[0].pieces[1].text == "á"); let mut s = r.clone(); s.lift = Some(("Maria Lopez".into(), 4.0)); assert_ne!(s.draw().2, plain.2);
    }
    #[test]
    fn subtitles_keep_breaks_that_fit() {
        let w = [(30.0, false), (30.0, true), (30.0, false), (20.0, false)]; assert_eq!(even(&w, 5.0, 100.0, 2), [0..2, 2..4]); assert_eq!(even(&w, 5.0, 60.0, 4).len(), 3);
    }
}
