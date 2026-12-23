//! Reading what is under the glass: letters from a picture, and lines put together into blocks that make sense on their own.
#[cfg_attr(windows, path = "win.rs")] #[cfg_attr(target_os = "macos", path = "mac.rs")]
mod os;
pub use os::read;
pub mod scan;

/// Left, top, width, height in pixels of the picture.
pub type Rect = [f32; 4];
pub struct Word { pub r: Rect, pub text: String }
/// A line as the system's reader reports it. It may run across columns and table cells.
pub type Line = Vec<Word>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Kind { Title, /** the larger paragraph that opens an article */ Lead, Body, Item, Cell, Caption }
#[derive(Debug, Clone, PartialEq)]
pub struct Block { pub r: Rect, pub text: String, pub kind: Kind, /** height of its letters */ pub h: f32, pub lines: usize }

pub fn right(r: &Rect) -> f32 { r[0] + r[2] }
pub fn bottom(r: &Rect) -> f32 { r[1] + r[3] }
fn join(a: &Rect, b: &Rect) -> Rect { let (x, y) = (a[0].min(b[0]), a[1].min(b[1])); [x, y, right(a).max(right(b)) - x, bottom(a).max(bottom(b)) - y] }
/// Part of the narrower one that lies above or below the other.
fn over(a: &Rect, b: &Rect) -> f32 { (right(a).min(right(b)) - a[0].max(b[0])).max(0.0) / a[2].min(b[2]).max(1.0) }
/// Share of `a` that lies inside `b`.
pub fn inside(a: &Rect, b: &Rect) -> f32 { ((right(a).min(right(b)) - a[0].max(b[0])).max(0.0) * (bottom(a).min(bottom(b)) - a[1].max(b[1])).max(0.0)) / (a[2] * a[3]).max(1.0) }

fn cjk(c: char) -> bool { matches!(c as u32, 0x3040..=0x30FF | 0x3400..=0x9FFF | 0xF900..=0xFAFF) }
struct Seg { r: Rect, text: String, words: usize, /** width of the first word */ first: f32 }

/// A new point of a list: a bullet, or a number with a mark.
fn bullet(t: &str) -> bool {
    let w = t.split_whitespace().next().unwrap_or(""); let n = w.trim_end_matches(['.', ')']);
    matches!(w, "•" | "-" | "–" | "*" | "·" | "▪" | "◦" | "o" | "■") || w.starts_with('•') || (n.len() < w.len() && !n.is_empty() && n.len() <= 2 && n.chars().all(|c| c.is_ascii_digit()) && t.len() > w.len())
}
fn append(text: &mut String, more: &str) {
    let last = text.chars().last().unwrap_or(' ');
    if last == '-' && text.chars().rev().nth(1).is_some_and(char::is_alphabetic) && more.starts_with(char::is_lowercase) { text.pop(); }
    else if !(cjk(last) && more.starts_with(cjk)) { text.push(' '); }
    text.push_str(more);
}

/// Lines to blocks. `skip_menus` leaves out rows of short links such as a site's navigation.
pub fn blocks(lines: &[Line], skip_menus: bool) -> Vec<Block> {
    // Wide gaps separate columns and cells that the reader ran together.
    let mut segs: Vec<Seg> = vec![];
    for l in lines {
        let mut cur: Option<Seg> = None; let h = l.iter().map(|w| w.r[3]).fold(0.0, f32::max);
        for w in l {
            match &mut cur {
                Some(s) if w.r[0] - right(&s.r) < 1.5 * h => { s.r = join(&s.r, &w.r); append(&mut s.text, &w.text); s.words += 1; }
                _ => { segs.extend(cur.take()); cur = Some(Seg { r: w.r, text: w.text.clone(), words: 1, first: w.r[2] }); }
            }
        }
        segs.extend(cur);
    }
    segs.retain(|s| s.text.chars().any(char::is_alphanumeric));
    segs.sort_by(|a, b| a.r[1].total_cmp(&b.r[1]).then(a.r[0].total_cmp(&b.r[0])));
    // Rows: segments at the same height.
    let mut rows: Vec<Vec<usize>> = vec![];
    for i in 0..segs.len() {
        let m = segs[i].r[1] + segs[i].r[3] / 2.0;
        match rows.iter_mut().rev().take(4).find(|r| { let f = &segs[r[0]].r; (f[1] + f[3] / 2.0 - m).abs() < 0.5 * f[3].min(segs[i].r[3]) }) { Some(r) => r.push(i), None => rows.push(vec![i]) }
    }
    let short = |r: &Vec<usize>, n: usize| r.iter().filter(|i| segs[**i].words <= n).count() * 5 >= r.len() * 4;
    // A table: neighbouring rows whose short pieces begin at the same places.
    let lined = |a: &Vec<usize>, b: &Vec<usize>| a.len() >= 2 && b.len() >= 2 && short(a, 5) && short(b, 5) && { let h = segs[a[0]].r[3];
        a.iter().filter(|i| b.iter().any(|j| { let (p, q) = (&segs[**i].r, &segs[*j].r); (p[0] - q[0]).abs() < h || (right(p) - right(q)).abs() < h || (p[0] + p[2] / 2.0 - q[0] - q[2] / 2.0).abs() < h })).count() >= 2 };
    let table: Vec<bool> = (0..rows.len()).map(|k| (k > 0 && lined(&rows[k], &rows[k-1])) || (k + 1 < rows.len() && lined(&rows[k], &rows[k+1]))).collect();
    let mut out: Vec<(Block, Rect, f32)> = vec![];      // with the last line and the distance between lines
    // How far to the right the text of a column runs, for each piece of it.
    let edge: Vec<f32> = segs.iter().map(|s| segs.iter().filter(|o| (o.r[0] - s.r[0]).abs() < 3.0 * s.r[3] && (o.r[1] - s.r[1]).abs() < 14.0 * s.r[3]).map(|o| right(&o.r)).fold(0.0, f32::max)).collect();
    for (k, row) in rows.iter().enumerate() {
        if !table[k] && skip_menus && row.len() >= 4 && short(row, 3) { continue; }
        for &i in row {
            let s = &segs[i]; let new = |kind| (Block { r: s.r, text: s.text.clone(), kind, h: s.r[3], lines: 1 }, s.r, 0.0);
            if table[k] { let mut c = new(Kind::Cell); c.0.h = row.iter().map(|i| segs[*i].r[3]).fold(0.0, f32::max); out.push(c); continue; }
            if bullet(&s.text) { out.push(new(Kind::Item)); continue; }
            let to = out.iter_mut().rev().find(|(b, last, pitch)| {
                let (h, step) = (b.h.min(s.r[3]), s.r[1] + s.r[3] / 2.0 - last[1] - last[3] / 2.0);
                let ended = b.text.ends_with(['.', '!', '?', '"', '”', ':']); let indent = s.r[0] - last[0];
                // The next word would still have fitted on the line above: a new paragraph or a point of a list whose bullet was not seen.
                let early = ended && right(last) + s.first + 0.6 * h < edge[i];
                b.kind != Kind::Cell && !early && b.h.max(s.r[3]) < 1.45 * h && step > 0.6 * h && s.r[1] - bottom(last) < 1.05 * h && (*pitch == 0.0 || step < 1.3 * *pitch) && over(last, &s.r) > 0.5
                    && !(ended && b.kind != Kind::Item && indent > 0.9 * h && indent < 5.0 * h && last[2] > 6.0 * h)
            });
            match to {
                Some((b, last, pitch)) => { *pitch = s.r[1] + s.r[3] / 2.0 - last[1] - last[3] / 2.0; *last = s.r; b.r = join(&b.r, &s.r); b.h = b.h.max(s.r[3]); b.lines += 1; append(&mut b.text, &s.text); }
                None => out.push(new(Kind::Body)),
            }
        }
    }
    let mut out: Vec<Block> = out.into_iter().map(|b| b.0).collect();
    // The usual size of letters is that of most of the text.
    let mut hs: Vec<(f32, usize)> = out.iter().map(|b| (b.h, b.text.len())).collect(); hs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let half = hs.iter().map(|h| h.1).sum::<usize>() / 2; let mut n = 0; let usual = hs.iter().find(|h| { n += h.1; n >= half }).map_or(0.0, |h| h.0);
    for b in out.iter_mut().filter(|b| b.kind == Kind::Body) {
        if b.h > 1.28 * usual && b.lines <= 5 { b.kind = Kind::Title; } else if b.h < 0.82 * usual { b.kind = Kind::Caption; }
    }
    if let Some(i) = (1..out.len()).find(|i| out[i - 1].kind == Kind::Title && out[*i].kind == Kind::Body && out[*i].h > 1.1 * usual && out[*i].lines <= 5) { out[i].kind = Kind::Lead; }
    // Numbers in a table are kept: they need no translation, but they have to stay when the page is covered.
    out.retain(|b| (b.kind == Kind::Cell && b.text.chars().any(|c| c.is_ascii_digit())) || b.text.chars().filter(|c| c.is_alphabetic()).count() >= if b.text.chars().any(cjk) { 1 } else { 2 });
    out
}

/// Free height under each block, for a translation that is longer than the original: down to the next block below it, at most as much again as `most` lines.
pub fn room(b: &[Block], i: usize, most: f32) -> f32 {
    let a = &b[i]; let end = b.iter().enumerate().filter(|(j, o)| *j != i && over(&a.r, &o.r) > 0.05 && o.r[1] > bottom(&a.r) - 0.3 * a.h).map(|(_, o)| o.r[1] - 0.25 * a.h).fold(f32::MAX, f32::min);
    (end - a.r[1]).clamp(a.r[3], a.r[3] + most * a.h * 1.5)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Text at a place, each letter half as wide as it is high.
    fn line(x: f32, y: f32, h: f32, t: &str) -> Line {
        let mut x = x; t.split(' ').map(|w| { let n = w.chars().count() as f32 * h * 0.5; let r = [x, y, n, h]; x += n + h * 0.3; Word { r, text: w.into() } }).collect()
    }
    fn many(p: &[(f32, f32, f32, &str)]) -> Vec<Block> { blocks(&p.iter().map(|q| line(q.0, q.1, q.2, q.3)).collect::<Vec<_>>(), true) }
    #[test]
    fn article_becomes_title_and_paragraphs() {
        let b = many(&[(100.0, 50.0, 32.0, "AI Revolutionizes Real-Time"), (100.0, 92.0, 32.0, "Translation Across Media"), (100.0, 160.0, 14.0, "Researchers have announced a break-"), (100.0, 184.0, 14.0, "through in machine translation."),
            (100.0, 226.0, 14.0, "The new system helps readers to understand"), (100.0, 250.0, 14.0, "any page at once.")]);
        assert_eq!(b.iter().map(|b| (b.kind, b.text.as_str())).collect::<Vec<_>>(), [(Kind::Title, "AI Revolutionizes Real-Time Translation Across Media"),
            (Kind::Body, "Researchers have announced a breakthrough in machine translation."), (Kind::Body, "The new system helps readers to understand any page at once.")]);
        assert!(room(&b, 1, 3.0) > b[1].r[3] && b[1].r[1] + room(&b, 1, 3.0) < b[2].r[1]);
    }
    #[test]
    fn opening_paragraph_is_told_from_the_rest() {
        let b = many(&[(50.0, 40.0, 32.0, "Electric cars get cheaper"), (50.0, 100.0, 17.0, "New plants have cut the price."), (50.0, 150.0, 14.0, "The average price fell last year, a report by one university says, and it will fall again.")]);
        assert_eq!(b.iter().map(|b| b.kind).collect::<Vec<_>>(), [Kind::Title, Kind::Lead, Kind::Body]);
    }
    #[test]
    fn columns_do_not_mix_and_menus_are_left_out() {
        let two = |a: &str, b: &str, y: f32| { let mut l = line(50.0, y, 14.0, a); l.extend(line(500.0, y, 14.0, b)); l };
        let p = [two("The first column talks about the weather in", "The second column is about sports and who", 100.0), two("the north and the snow that fell there", "won the race on Sunday in the city", 124.0)];
        let b = blocks(&p, true); assert_eq!(b.len(), 2, "{b:?}"); assert!(b.iter().any(|b| b.text.ends_with("snow that fell there")) && b.iter().any(|b| b.text.ends_with("Sunday in the city")));
        let mut menu = line(50.0, 20.0, 14.0, "Home"); for (i, t) in ["News", "Videos", "Live", "Sign in"].iter().enumerate() { menu.extend(line(150.0 + 100.0 * i as f32, 20.0, 14.0, t)); }
        let all = [menu, line(50.0, 100.0, 14.0, "This is the text of the page")]; assert_eq!((blocks(&all, true).len(), blocks(&all, false).len()), (1, 6));
    }
    #[test]
    fn tables_keep_cells_and_lists_keep_points() {
        let row = |y: f32, c: [&str; 3]| -> Line { c.iter().enumerate().flat_map(|(i, t)| line(50.0 + 200.0 * i as f32, y, 14.0, t)).collect() };
        let b = blocks(&[row(100.0, ["Model", "Price", "Range"]), row(130.0, ["Small car", "20,000", "300 miles"]), row(160.0, ["Large car", "45,000", "500 miles"])], true);
        assert_eq!((b.len(), b.iter().all(|b| b.kind == Kind::Cell)), (9, true), "{b:?}");
        let b = many(&[(50.0, 100.0, 14.0, "• Open the settings and choose"), (64.0, 124.0, 14.0, "your language"), (50.0, 148.0, 14.0, "• Restart the game"), (50.0, 172.0, 14.0, "3. Enjoy it")]);
        assert_eq!(b.iter().map(|b| b.text.as_str()).collect::<Vec<_>>(), ["• Open the settings and choose your language", "• Restart the game", "3. Enjoy it"]); assert!(b.iter().all(|b| b.kind == Kind::Item));
    }
    #[test]
    fn points_without_visible_bullets_stay_apart() {
        let b = many(&[(50.0, 40.0, 14.0, "Before you decide on one of them, read what other buyers have written about it"), (62.0, 100.0, 14.0, "Compare the range in cold weather."), (62.0, 122.0, 14.0, "Ask how long the battery is covered.")]);
        assert_eq!(b.len(), 3, "{b:?}");
    }
    #[test]
    fn book_paragraphs_marked_only_by_an_indent() {
        let b = many(&[(50.0, 100.0, 14.0, "She closed the door and went down to the river."), (74.0, 122.0, 14.0, "The boat was gone when she got there and"), (50.0, 144.0, 14.0, "nobody could say who had taken it.")]);
        assert_eq!(b.len(), 2, "{b:?}"); assert!(b[1].text.starts_with("The boat") && b[1].text.ends_with("taken it."));
    }
}
