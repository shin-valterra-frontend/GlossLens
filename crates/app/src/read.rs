//! The reading pipeline: a picture of the page under the glass -> letters -> blocks -> translation -> patches that lie over the original.
use crate::{listen::worker, state::*, sys};
use lens::{bottom, inside, right, Kind, Rect};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::io::{BufRead, BufReader, Write};
use std::sync::{atomic::Ordering::*, mpsc::*, Arc, Mutex};
use std::time::{Duration, Instant};

/// How far past the edges the glass looks to finish a paragraph, in logical pixels: sideways, up and down.
pub const REACH: (f32, f32) = (260.0, 170.0);
/// BGRA pixels, where they lie on the desktop, and where the glass is.
pub struct Page { pub px: Vec<u8>, pub area: [i32; 4], pub glass: [i32; 4] }
/// One translated block. Places are in physical pixels of the desktop, so they stay right while the glass is moved.
#[derive(Clone, PartialEq)]
pub struct Patch { pub r: Rect, /** height it may grow to */ pub room: f32, pub src: String, pub vi: String, pub kind: Kind, pub h: f32, /** lines of the original */ pub lines: usize, /** where the main ideas are, in bytes */ pub ideas: Vec<(usize, usize)>, /** first row of a table */ pub head: bool, /** a bullet that the reader did not see: how far left of the text it is */ pub dot: Option<f32>, pub cover: Arc<Cover>, /** in a language outside the list: drawn as nothing, the page shows through */ pub skip: bool }
/// The page's own colours over the letters of the original, so that they are gone and the page looks untouched.
#[derive(PartialEq)]
pub struct Cover { pub r: Rect, pub back: [f32; 3], pub w: u32, pub h: u32, pub px: Vec<u8>, pub key: u64 }
/// Translations by original text; nothing for text that needs none.
type Known = Arc<Mutex<HashMap<String, Option<(String, Vec<(usize, usize)>)>>>>;
/// Stored as the translation of a block in a language outside the list (workers/mt.py ALLOWED): it is left as on the page.
const SKIP: &str = "\u{1}skip";

fn name(k: Kind) -> &'static str { match k { Kind::Title => "title", Kind::Lead => "lead", Kind::Body => "body", Kind::Item => "item", Kind::Cell => "cell", Kind::Caption => "caption" } }

/// Reads the colours around a block. A page of one colour gives that colour; over a picture or a run of colours the edge is carried inwards from all four sides.
fn cover(p: &Page, r: &Rect, letters: f32) -> Cover {
    let (w, h) = (p.area[2], p.area[3]); let (dx, dy) = ((letters * 0.22).max(3.0), (letters * 0.20).max(3.0)); let r: Rect = [(r[0] - dx).floor(), (r[1] - dy).floor(), (r[2] + 2.0 * dx).ceil(), (r[3] + 2.0 * dy).ceil()];
    let get = |x: f32, y: f32| { let i = (((y as i32).clamp(0, h - 1) * w + (x as i32).clamp(0, w - 1)) * 4) as usize; [p.px[i + 2] as f32, p.px[i + 1] as f32, p.px[i] as f32] };
    // One value for a short piece of the edge: the middle one, so that a stray letter or line does not count.
    let mid = |f: &dyn Fn(f32) -> [f32; 3]| { let mut v: Vec<[f32; 3]> = (0..7).map(|k| f(k as f32 / 7.0)).collect(); v.sort_by(|a, b| (a[0] + 2.0 * a[1] + a[2]).total_cmp(&(b[0] + 2.0 * b[1] + b[2]))); v[3] };
    let (gw, gh) = (((r[2] / 8.0) as usize).clamp(2, 96), ((r[3] / 8.0) as usize).clamp(2, 64)); let (sx, sy) = (r[2] / gw as f32, r[3] / gh as f32);
    let row = |y: f32| -> Vec<[f32; 3]> { (0..gw).map(|i| mid(&|k| get(r[0] + (i as f32 + k) * sx, y))).collect() }; let col = |x: f32| -> Vec<[f32; 3]> { (0..gh).map(|i| mid(&|k| get(x, r[1] + (i as f32 + k) * sy))).collect() };
    let (t, b, l, e) = (row(r[1] - 1.0), row(bottom(&r)), col(r[0] - 1.0), col(right(&r))); let all: Vec<[f32; 3]> = t.iter().chain(&b).chain(&l).chain(&e).copied().collect();
    let mut n: HashMap<[u8; 3], (u32, [f32; 3])> = HashMap::new(); for c in &all { let q = n.entry(c.map(|v| (v / 10.0) as u8)).or_default(); q.0 += 1; for k in 0..3 { q.1[k] += c[k]; } }
    let usual = n.values().max_by_key(|e| e.0).map_or([255.0; 3], |e| e.1.map(|v| v / e.0 as f32)); let near = |c: &[f32; 3]| (0..3).all(|k| (c[k] - usual[k]).abs() < 6.0);
    let (cw, ch, px, back) = if all.iter().filter(|c| near(c)).count() * 20 >= all.len() * 11 { (1, 1, vec![usual], usual) } else {
        let px: Vec<[f32; 3]> = (0..gw * gh).map(|i| { let (x, y) = (i % gw, i / gw); let (u, v) = ((x as f32 + 0.5) / gw as f32, (y as f32 + 0.5) / gh as f32); let (a, c) = (u.min(1.0 - u) * r[2], v.min(1.0 - v) * r[3]); let k = c / (a + c).max(0.01);
            std::array::from_fn(|q| (l[y][q] * (1.0 - u) + e[y][q] * u) * k + (t[x][q] * (1.0 - v) + b[x][q] * v) * (1.0 - k)) }).collect();
        let sum = px.iter().fold([0.0; 3], |s: [f32; 3], c| std::array::from_fn(|k| s[k] + c[k])); let n = px.len() as f32; (gw as u32, gh as u32, px, sum.map(|v| v / n)) };
    let px: Vec<u8> = px.iter().flat_map(|c| [c[0].round() as u8, c[1].round() as u8, c[2].round() as u8, 255]).collect(); let mut k = std::hash::DefaultHasher::new(); (&px, cw).hash(&mut k);
    Cover { r: [r[0] + p.area[0] as f32, r[1] + p.area[1] as f32, r[2], r[3]], back, w: cw, h: ch, px, key: k.finish() }
}

/// Looks for a small round spot in front of the first line.
fn dot(p: &Page, r: &Rect, h: f32, back: [f32; 3]) -> Option<f32> {
    let (x0, x1, y0, y1) = ((r[0] - 1.9 * h) as i32, (r[0] - 0.25 * h) as i32, r[1] as i32, (r[1] + h) as i32); if x0 < 0 || y0 < 0 || y1 >= p.area[3] || x1 >= p.area[2] { return None; }
    let ink: Vec<(i32, i32)> = (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))).filter(|(x, y)| { let i = ((y * p.area[2] + x) * 4) as usize; (0..3).map(|k| (p.px[i + 2 - k] as f32 - back[k]).abs()).fold(0.0, f32::max) > 70.0 }).collect();
    let span = |v: Vec<i32>| (v.iter().copied().min().unwrap_or(0), v.iter().copied().max().unwrap_or(-1)); let ((a, b), (c, d)) = (span(ink.iter().map(|q| q.0).collect()), span(ink.iter().map(|q| q.1).collect())); let (w, t) = ((b - a + 1) as f32, (d - c + 1) as f32);
    (ink.len() >= 4 && w < 0.55 * h && t < 0.55 * h && (w - t).abs() <= 2.0 && ink.len() as f32 > 0.5 * w * t).then(|| r[0] - (a + b) as f32 / 2.0)
}

/// The system's reader knows no Vietnamese and turns its letters into others, as in "Chüng töi vå d6i tåc". Such text cannot be translated.
fn garbled(t: &str) -> bool {
    let w: Vec<&str> = t.split_whitespace().filter(|w| w.chars().any(char::is_alphabetic)).collect();
    let odd = w.iter().filter(|w| w.chars().any(|c| "üåäöïëÿáàãéèêíìóòôõúùýâ".contains(c.to_ascii_lowercase()) || "ÜÅÄÖ".contains(c)) || (w.chars().any(|c| c.is_ascii_digit()) && w.chars().next().is_some_and(char::is_alphabetic) && w.chars().last().is_some_and(char::is_alphabetic))).count();
    w.len() >= 2 && odd * 3 > w.len()
}

/// Blocks worth showing on this page, in desktop places. `snap`: whole paragraphs, also where they run past the edge; otherwise only what lies fully inside.
fn find(p: &Page, snap: bool, skip_menus: bool) -> Result<Vec<Patch>, String> {
    let b = lens::blocks(&lens::read(&p.px, p.area[2] as u32, p.area[3] as u32)?, skip_menus);
    let g: Rect = [(p.glass[0] - p.area[0]) as f32, (p.glass[1] - p.area[1]) as f32, p.glass[2] as f32, p.glass[3] as f32];
    Ok(b.iter().enumerate().filter(|(_, x)| !garbled(&x.text) && inside(&x.r, &g) >= if snap { 0.34 } else { 0.97 }).map(|(i, x)| { let under = cover(p, &x.r, x.h); Patch { r: [x.r[0] + p.area[0] as f32, x.r[1] + p.area[1] as f32, x.r[2], x.r[3]],
        room: lens::room(&b, i, if x.kind == Kind::Cell { 0.4 } else { 3.0 }), src: x.text.clone(), vi: String::new(), kind: x.kind, h: x.h, lines: x.lines, ideas: vec![], dot: if x.kind == Kind::Body { dot(p, &x.r, x.h, under.back) } else { None }, cover: Arc::new(under), skip: false,
        head: x.kind == Kind::Cell && !x.text.chars().any(|c| c.is_ascii_digit()) && !b.iter().any(|o| o.kind == Kind::Cell && bottom(&o.r) <= x.r[1] + 2.0 && x.r[1] - bottom(&o.r) < 5.0 * x.h && o.r[0] < right(&x.r) && right(&o.r) > x.r[0]) } }).collect())
}

pub fn run(s: Arc<Shared>, rx: Receiver<Page>) {
    let known: Known = Default::default(); let mut wait = 500;
    while !s.quit.load(Relaxed) {
        // The helper runs only while reading.
        if !s.modes.reading() { std::thread::sleep(Duration::from_millis(40)); continue; }
        if let Err(e) = session(&s, &rx, &known) { s.log(format!("reading worker: {e}")); std::thread::sleep(Duration::from_millis(wait)); wait = (wait * 2).min(10_000); }
    }
}

fn session(s: &Arc<Shared>, rx: &Receiver<Page>, known: &Known) -> std::io::Result<()> {
    let mut child = worker(s, "lens.py")?; let (mut stdin, out) = (child.stdin.take().unwrap(), child.stdout.take().unwrap()); let asked = Arc::new(Mutex::new(Instant::now()));
    let (s2, k2, a2) = (s.clone(), known.clone(), asked.clone());
    std::thread::spawn(move || for l in BufReader::new(out).lines().map_while(Result::ok) {
        let Ok(v) = serde_json::from_str::<serde_json::Value>(&l) else { continue };
        match v["t"].as_str().unwrap_or("") {
            "ready" => s2.log("reading ready"),
            "vi" => { let key = v["k"].as_str().unwrap_or("").to_string(); let text = v["text"].as_str().map(|t| { let byte = |n: usize| t.char_indices().nth(n).map_or(t.len(), |c| c.0);
                    (t.to_string(), v["ideas"].as_array().map_or(vec![], |a| a.iter().filter_map(|p| Some((byte(p[0].as_u64()? as usize), byte(p[1].as_u64()? as usize)))).collect())) });
                s2.log(format!("read +{}ms{}", a2.lock().unwrap().elapsed().as_millis(), s2.quote(text.as_ref().map_or("(same)", |t| &t.0))));
                { let mut k = k2.lock().unwrap(); if k.len() > 3000 { k.clear(); } k.insert(key, text); }
                fill(&s2, &k2); }
            "skip" => { let key = v["k"].as_str().unwrap_or("").to_string(); s2.log(format!("skip [{}]: ngôn ngữ ngoài danh sách, giữ nguyên trên trang", v["lang"].as_str().unwrap_or("?")));
                { let mut k = k2.lock().unwrap(); if k.len() > 3000 { k.clear(); } k.insert(key, Some((SKIP.to_string(), vec![]))); }
                fill(&s2, &k2); }
            "error" => { let t = v["text"].as_str().unwrap_or(""); s2.log(format!("reading error: {t}")); s2.status(t) }
            _ => {}
        }
    });
    while !s.quit.load(Relaxed) && s.modes.reading() {
        if let Some(c) = child.try_wait()? { return Err(std::io::Error::other(format!("stopped, {c}"))); }
        let Ok(mut page) = rx.recv_timeout(Duration::from_millis(50)) else { continue };
        while let Ok(p) = rx.try_recv() { page = p; }
        let t = Instant::now(); let (snap, menus) = (true, s.prefs.lock().unwrap().skip_menus);
        let found = match find(&page, snap, menus) { Ok(f) => f, Err(e) => { s.log(format!("letters: {e}")); s.status(&e); continue; } };
        s.log(format!("letters: {} blocks in {}ms", found.len(), t.elapsed().as_millis())); for f in &found { s.log(format!("  {:?}{}", f.kind, s.quote(&f.src))); }
        s.status(if found.is_empty() { "Chưa thấy chữ nào trong kính" } else { "" });
        let new: Vec<_> = { let mut k = known.lock().unwrap(); for f in found.iter().filter(|f| !f.src.chars().any(char::is_alphabetic)) { k.entry(f.src.clone()).or_insert_with(|| Some((f.src.clone(), vec![]))); } found.iter().filter(|f| !k.contains_key(&f.src)).map(|f| serde_json::json!({ "k": f.src, "text": f.src, "kind": name(f.kind) })).collect() };
        *asked.lock().unwrap() = Instant::now(); *s.patches.lock().unwrap() = found; fill(s, known);
        writeln!(stdin, "{}", serde_json::json!({ "blocks": new }))?; stdin.flush()?;
    }
    drop(stdin); std::thread::sleep(Duration::from_millis(200)); sys::kill(&mut child); Ok(())
}

/// Puts what is known into the patches and redraws.
fn fill(s: &Shared, known: &Known) {
    { let k = known.lock().unwrap(); for p in s.patches.lock().unwrap().iter_mut() { match k.get(&p.src) {
        Some(Some(t)) if t.0 == SKIP => { p.skip = true; p.vi.clear(); }
        Some(Some(t)) => { p.skip = false; p.vi = t.0.clone(); p.ideas = t.1.clone(); }
        _ => {} } } }
    let _ = s.proxy.send_event(Wake::Redraw);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn misread_vietnamese_is_left_alone() {
        assert!(garbled("Chüng töi vå d6i tåc cia minh xü lý") && !garbled("The café on Königstraße opens at nine, said Mr Müller of the A6 group") && !garbled("Die Käufer müssen heute über die Straße gehen und dann warten"));
    }
    fn page(f: impl Fn(i32, i32) -> [u8; 3]) -> Page { Page { px: (0..80 * 200).flat_map(|i| { let c = f(i % 200, i / 200); [c[2], c[1], c[0], 255] }).collect(), area: [0, 0, 200, 80], glass: [0, 0, 200, 80] } }
    #[test]
    fn letters_vanish_under_the_colour_of_the_page() {
        let c = cover(&page(|x, y| if (40..150).contains(&x) && (30..44).contains(&y) && x % 5 < 2 { [0; 3] } else { [250, 240, 230] }), &[40.0, 30.0, 110.0, 14.0], 14.0);
        assert_eq!((c.w, c.back, &c.px[..]), (1, [250.0, 240.0, 230.0], &[250u8, 240, 230, 255][..])); assert!(c.r[0] < 38.0 && right(&c.r) > 152.0);
    }
    #[test]
    fn a_bullet_in_front_is_seen_and_a_line_is_not() {
        let r = [40.0, 30.0, 110.0, 14.0]; let f = |x0, x1, y0, y1| dot(&page(move |x, y| if (x0..x1).contains(&x) && (y0..y1).contains(&y) { [0; 3] } else { [255; 3] }), &r, 14.0, [255.0; 3]);
        assert!(f(22, 27, 35, 40).is_some_and(|d| (d - 16.0).abs() < 1.0)); assert!(f(24, 27, 20, 60).is_none() && f(14, 40, 35, 38).is_none() && f(0, 1, 0, 1).is_none());
    }
    #[test]
    fn a_run_of_colours_goes_on_under_the_letters() {
        let c = cover(&page(|x, y| if (40..150).contains(&x) && (30..44).contains(&y) && x % 5 < 2 { [0; 3] } else { [x as u8, 100, 50] }), &[40.0, 30.0, 110.0, 14.0], 14.0); assert!(c.w > 5);
        for i in 0..c.w as usize { let want = c.r[0] + (i as f32 + 0.5) * c.r[2] / c.w as f32; assert!((c.px[i * 4] as f32 - want).abs() < 9.0, "{i}: {} {want}", c.px[i * 4]); }
    }
}
