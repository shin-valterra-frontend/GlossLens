//! The reading pipeline: a picture of the page under the glass -> letters -> blocks -> translation -> patches that lie over the original.
use crate::{listen::worker, state::*, sys};
use lens::{bottom, inside, right, Kind, Rect};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::sync::{atomic::Ordering::*, mpsc::*, Arc, Mutex};
use std::time::{Duration, Instant};

/// How far past the edges the glass looks to finish a paragraph, in logical pixels: sideways, up and down.
pub const REACH: (f32, f32) = (260.0, 170.0);
/// BGRA pixels, where they lie on the desktop, and where the glass is.
pub struct Page { pub px: Vec<u8>, pub area: [i32; 4], pub glass: [i32; 4] }
/// One translated block. Places are in physical pixels of the desktop, so they stay right while the glass is moved.
#[derive(Clone, PartialEq)]
pub struct Patch { pub r: Rect, /** height it may grow to */ pub room: f32, pub src: String, pub vi: String, pub kind: Kind, pub h: f32, /** colour of the page around it */ pub back: [f32; 3] }
/// Translations by original text; nothing for text that needs none.
type Known = Arc<Mutex<HashMap<String, Option<String>>>>;

fn name(k: Kind) -> &'static str { match k { Kind::Title => "title", Kind::Body => "body", Kind::Item => "item", Kind::Cell => "cell", Kind::Caption => "caption" } }

/// The commonest colour just around a block.
fn around(p: &Page, r: &Rect) -> [f32; 3] {
    let (w, h) = (p.area[2], p.area[3]); let (x0, y0, x1, y1) = (r[0] as i32 - 4, r[1] as i32 - 3, right(r) as i32 + 4, bottom(r) as i32 + 3); let mut n: HashMap<[u8; 3], (u32, [u32; 3])> = HashMap::new();
    let mut add = |x: i32, y: i32| if x >= 0 && y >= 0 && x < w && y < h { let i = ((y * w + x) * 4) as usize; let c = [p.px[i + 2], p.px[i + 1], p.px[i]]; let e = n.entry(c.map(|v| v / 12)).or_default(); e.0 += 1; for k in 0..3 { e.1[k] += c[k] as u32; } };
    for x in (x0..x1).step_by(3) { add(x, y0); add(x, y1); } for y in (y0..y1).step_by(3) { add(x0, y); add(x1, y); }
    n.values().max_by_key(|e| e.0).map_or([255.0; 3], |e| e.1.map(|v| v as f32 / e.0 as f32))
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
    Ok(b.iter().enumerate().filter(|(_, x)| !garbled(&x.text) && inside(&x.r, &g) >= if snap { 0.34 } else { 0.97 }).map(|(i, x)| Patch { r: [x.r[0] + p.area[0] as f32, x.r[1] + p.area[1] as f32, x.r[2], x.r[3]],
        room: lens::room(&b, i, if x.kind == Kind::Cell { 0.4 } else { 3.0 }), src: x.text.clone(), vi: String::new(), kind: x.kind, h: x.h, back: around(p, &x.r) }).collect())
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
            "vi" => { let key = v["k"].as_str().unwrap_or("").to_string(); let text = v["text"].as_str().map(String::from);
                s2.log(format!("read +{}ms{}", a2.lock().unwrap().elapsed().as_millis(), s2.quote(text.as_deref().unwrap_or("(same)"))));
                { let mut k = k2.lock().unwrap(); if k.len() > 3000 { k.clear(); } k.insert(key, text); }
                fill(&s2, &k2); }
            "error" => { let t = v["text"].as_str().unwrap_or(""); s2.log(format!("reading error: {t}")); s2.status(t) }
            _ => {}
        }
    });
    while !s.quit.load(Relaxed) && s.modes.reading() {
        if let Some(c) = child.try_wait()? { return Err(std::io::Error::other(format!("stopped, {c}"))); }
        let Ok(mut page) = rx.recv_timeout(Duration::from_millis(50)) else { continue };
        while let Ok(p) = rx.try_recv() { page = p; }
        let t = Instant::now(); let (snap, menus) = { let p = s.prefs.lock().unwrap(); (p.snap, p.skip_menus) };
        let found = match find(&page, snap, menus) { Ok(f) => f, Err(e) => { s.log(format!("letters: {e}")); s.status(&e); continue; } };
        s.log(format!("letters: {} blocks in {}ms", found.len(), t.elapsed().as_millis())); for f in &found { s.log(format!("  {:?}{}", f.kind, s.quote(&f.src))); }
        s.status(if found.is_empty() { "Chưa thấy chữ nào trong kính" } else { "" });
        let new: Vec<_> = { let k = known.lock().unwrap(); found.iter().filter(|f| !k.contains_key(&f.src)).map(|f| serde_json::json!({ "k": f.src, "text": f.src, "kind": name(f.kind) })).collect() };
        *asked.lock().unwrap() = Instant::now(); *s.patches.lock().unwrap() = found; fill(s, known);
        writeln!(stdin, "{}", serde_json::json!({ "blocks": new }))?; stdin.flush()?;
    }
    drop(stdin); std::thread::sleep(Duration::from_millis(200)); sys::kill(&mut child); Ok(())
}

/// Puts what is known into the patches and redraws.
fn fill(s: &Shared, known: &Known) {
    { let k = known.lock().unwrap(); for p in s.patches.lock().unwrap().iter_mut() { if let Some(Some(t)) = k.get(&p.src) { p.vi = t.clone(); } } }
    let _ = s.proxy.send_event(Wake::Redraw);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn misread_vietnamese_is_left_alone() {
        assert!(garbled("Chüng töi vå d6i tåc cia minh xü lý") && !garbled("The café on Königstraße opens at nine, said Mr Müller of the A6 group") && !garbled("Die Käufer müssen heute über die Straße gehen und dann warten"));
    }
    #[test]
    fn colour_of_the_page_is_found_beside_the_letters() {
        let mut px = vec![0u8; 60 * 40 * 4]; for p in px.chunks_exact_mut(4) { p.copy_from_slice(&[230, 240, 250, 255]); }
        for x in 20..40 { let i = (18 * 60 + x) * 4; px[i..i + 3].copy_from_slice(&[0, 0, 0]); }
        assert_eq!(around(&Page { px, area: [0, 0, 60, 40], glass: [0, 0, 60, 40] }, &[15.0, 12.0, 30.0, 12.0]), [250.0, 240.0, 230.0]);
    }
}
