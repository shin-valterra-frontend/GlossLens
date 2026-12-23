//! What stands out in a translation, and how. Numbers and names are found by rule, so they cost no time and work with every translator;
//! the main idea of a paragraph is marked by the big translator.
use overlay::rich::*;

/// Ways to present a page, in the order of the buttons. Saved by their place, so new ones go to the end.
pub const STYLES: [&str; 9] = ["Đậm và đổi màu", "Tô bút dạ", "Không nhấn", "Đèn rọi", "Chuyển sắc", "Phát sáng", "Đọc lướt", "Theo chuột", "Dải ý chính"];
pub const PEN: u8 = 1; pub const NONE: u8 = 2; pub const SPOT: u8 = 3; pub const SHIFT: u8 = 4; pub const GLOW: u8 = 5; pub const SKIM: u8 = 6; pub const FOLLOW: u8 = 7; pub const LIST: u8 = 8;

fn lum(c: Rgb) -> f32 { let f = |v: f32| { let v = v / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } }; 0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2]) }
pub fn contrast(a: Rgb, b: Rgb) -> f32 { let (a, b) = (lum(a), lum(b)); (a.max(b) + 0.05) / (a.min(b) + 0.05) }
pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb { std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t) }

/// Letters for a dark or a light ground. The second colour of a pair ends a run of colours.
pub struct Ink { pub text: Rgb, marks: [[Rgb; 2]; 2], rim: Rgb, pen: [[f32; 4]; 2], light: bool }
pub static ON_DARK: Ink = Ink { text: [243.0, 245.0, 248.0], marks: [[[96.0, 165.0, 250.0], [196.0, 181.0, 253.0]], [[251.0, 191.0, 36.0], [251.0, 113.0, 133.0]]], rim: [12.0, 24.0, 29.0], pen: [[59.0, 130.0, 246.0, 0.5], [217.0, 140.0, 10.0, 0.5]], light: false };
pub static ON_LIGHT: Ink = Ink { text: [21.0, 24.0, 30.0], marks: [[[29.0, 78.0, 216.0], [124.0, 58.0, 237.0]], [[180.0, 83.0, 9.0], [190.0, 18.0, 60.0]]], rim: [246.0, 247.0, 244.0], pen: [[96.0, 165.0, 250.0, 0.5], [255.0, 205.0, 40.0, 0.68]], light: true };
pub fn ink_on(ground: Rgb) -> &'static Ink { if contrast(ON_DARK.text, ground) > contrast(ON_LIGHT.text, ground) { &ON_DARK } else { &ON_LIGHT } }
/// Quieter text that still has 4.5:1.
pub fn dim(text: Rgb, ground: Rgb) -> Rgb { (12..20).map(|k| mix(ground, text, k as f32 * 0.05)).find(|c| contrast(*c, ground) >= 4.5).unwrap_or(text) }

/// `weight` is that of the plain text. Text is `quiet` when attention is meant to be elsewhere.
pub fn paint(style: u8, ink: &Ink, ground: Rgb, weight: i32, quiet: bool) -> Paint {
    let ok = |c: Rgb| contrast(c, ground) >= 4.5; let plain = [[ink.text; 2]; 2]; let flat = ink.marks.map(|m| [m[0]; 2]);
    let mut p = Paint { ink: ink.text, weight, strong: if weight >= 600 { 800 } else { 700 }, marks: flat, pen: [[0.0; 4]; 2], halo: if ok(ink.text) { 0.0 } else { 1.2 }, mark_halo: [0.0; 2], rim: ink.rim, glow: 0.0, skim: style == SKIM && weight < 600 };
    match style { PEN => { p.marks = plain; p.pen = ink.pen; } SPOT => p.marks = plain, GLOW if ink.marks.iter().all(|m| ok(m[0])) => p.glow = if ink.light { 0.45 } else { 0.9 }, _ => {} }
    if style == SHIFT { for k in 0..2 { if ink.marks[k].iter().all(|c| ok(*c)) { p.marks[k] = ink.marks[k]; } } }
    if quiet || (style == SPOT && weight < 600) { p.ink = dim(ink.text, ground); if quiet { p.marks = [[p.ink; 2]; 2]; p.strong = weight; } }
    for k in 0..2 { if !p.marks[k].iter().all(|c| ok(*c)) { p.mark_halo[k] = 3.0; } } p
}

const UNITS: &[&str] = &["%", "usd", "eur", "vnd", "đô", "đồng", "euro", "bảng", "yên", "phần", "triệu", "tỷ", "tỉ", "nghìn", "ngàn", "trăm", "chục", "km", "km/h", "m", "cm", "mm", "kg", "g", "tấn", "lít", "dặm", "độ", "người", "giờ", "phút", "giây", "ngày", "tuần", "tháng", "năm", "tuổi", "lần", "gb", "mb", "tb", "mw", "kwh", "trạm", "xe", "chiếc", "nhà", "nước", "công", "mét", "hecta", "mẫu", "điểm", "vé", "tàu", "quốc"];
/// Words that need the next one, as in "đô la" or "phần trăm".
const PAIRS: &[(&str, &str)] = &[("đô", "la"), ("phần", "trăm"), ("bảng", "anh"), ("trạm", "sạc"), ("công", "ty"), ("nhà", "máy"), ("quốc", "gia"), ("mét", "vuông"), ("yên", "nhật")];
/// A number after one of these is a date, a page or the like.
const DATES: &[&str] = &["ngày", "tháng", "năm", "quý", "trang", "chương", "hình", "bảng", "mục", "mùng", "kỷ", "số", "phần", "tập", "thứ"];
const SHARES: &[&[&str]] = &[&["một", "nửa"], &["một", "phần", "ba"], &["một", "phần", "tư"], &["hai", "phần", "ba"], &["ba", "phần", "tư"], &["gấp", "đôi"], &["gấp", "ba"]];
/// Common words that only have a capital because a sentence begins.
const STARTS: &[&str] = &["Các", "Những", "Một", "Theo", "Ông", "Bà", "Anh", "Chị", "Cô", "Tại", "Ở", "Khi", "Với", "Và", "Nhưng", "Trong", "Từ", "Sau", "Trước", "Hôm", "Ngay", "Cả", "Nếu", "Vì", "Do", "Tuy", "Không", "Người", "Nhà", "Để", "Của", "Đây", "Đó", "Hãy", "Có", "Là", "Dù", "Hiện", "Giờ", "Cựu", "Mặc", "Về", "Như"];
/// Names of offices and places whose second word is written small: "Đại học Stanford".
const HEADS: &[&str] = &["đại", "bộ", "viện", "tập", "công", "trường", "ngân", "hội", "quốc", "thành", "tỉnh", "quận", "trung", "liên", "cơ", "ủy", "hãng", "sở", "bệnh", "tòa", "đảng", "hồ", "sông", "núi", "đảo"];
const NOT: &[&str] = &["không", "chưa", "đừng", "chẳng"];

struct Tok<'a> { at: usize, end: usize, core: &'a str, low: String, /** something closes after it */ stop: bool, /** a sentence, a quotation or a line begins with it */ first: bool }
fn tokens(t: &str) -> Vec<Tok<'_>> {
    let mut out: Vec<Tok> = vec![]; let edge = |c: char| !c.is_alphanumeric() && !"$€£¥%+".contains(c); let mut first = true; let mut at = 0;
    for w in t.split_inclusive(char::is_whitespace) { let start = at; at += w.len(); let raw = w.trim_end(); let core = raw.trim_matches(edge);
        if core.is_empty() { first |= raw.ends_with(['.', '•', '-', '–', '—', ':', '"', '“']); continue; }
        let i = start + raw.find(core).unwrap(); let after = &t[i + core.len()..start + raw.len()];
        out.push(Tok { at: i, end: i + core.len(), core, low: core.to_lowercase(), stop: !after.is_empty(), first: first || i > start }); first = after.contains(['.', '!', '?', ':', '…', '。']); }
    out
}
/// Numbers in words. A run of them counts when it has one of the second list: "hai nghìn việc", but not "một người" or "năm nay".
const DIGITS: &[&str] = &["một", "hai", "ba", "bốn", "năm", "sáu", "bảy", "tám", "chín", "mười", "mươi", "mốt", "tư", "lăm", "linh", "lẻ", "rưỡi"];
const LARGE: &[&str] = &["mươi", "trăm", "nghìn", "ngàn", "triệu", "tỷ", "tỉ"];
fn numeral(c: &str) -> bool { c.chars().any(|c| c.is_ascii_digit()) && c.chars().all(|c| c.is_ascii_digit() || ".,%$€£¥+-–".contains(c)) }
fn upper(c: &str) -> bool { c.chars().next().is_some_and(char::is_uppercase) }

/// Byte ranges with their kind, in no order.
fn find(t: &str) -> Vec<(usize, usize, u8)> {
    let k = tokens(t); let mut out = vec![]; let mut i = 0; let low = |i: usize| k.get(i).map_or("", |t| t.low.as_str());
    while i < k.len() {
        if numeral(k[i].core) {
            let date = i > 0 && !k[i - 1].stop && DATES.contains(&low(i - 1)) || low(i + 1) == "tháng" && k.get(i + 2).is_some_and(|t| numeral(t.core)); let point = i == 0 && k[0].stop && k.len() > 1 && k[0].core.len() < 3;
            if date || point { i += 1; continue; }
            let mut j = i; while !k[j].stop && j + 1 < k.len() && j < i + 3 && UNITS.contains(&low(j + 1)) { j += 1; if !k[j].stop && PAIRS.contains(&(low(j), low(j + 1))) { j += 1; } else if PAIRS.iter().any(|p| p.0 == low(j)) && low(j) != "bảng" && low(j) != "trạm" && low(j) != "yên" { j -= 1; break; } if !["triệu", "tỷ", "tỉ", "nghìn", "ngàn", "trăm"].contains(&low(j)) { break; } }
            out.push((k[i].at, k[j].end, NUMBER)); i = j + 1; continue;
        }
        if let Some(s) = SHARES.iter().find(|s| s.iter().enumerate().all(|(n, w)| low(i + n) == *w)) { out.push((k[i].at, k[i + s.len() - 1].end, NUMBER)); i += s.len(); continue; }
        if DIGITS.contains(&low(i)) && !(low(i) == "năm" && i > 0 && LARGE.iter().all(|w| *w != low(i + 1))) {
            let mut j = i; while !k[j].stop && (DIGITS.contains(&low(j + 1)) || LARGE.contains(&low(j + 1))) { j += 1; }
            if j > i && (i..=j).any(|n| LARGE.contains(&low(n))) {
                if !k[j].stop && UNITS.contains(&low(j + 1)) { j += 1; if !k[j].stop && PAIRS.contains(&(low(j), low(j + 1))) { j += 1; } else if PAIRS.iter().any(|p| p.0 == low(j)) && !["đô", "bảng", "yên", "trạm"].contains(&low(j)) { j -= 1; } }
                out.push((k[i].at, k[j].end, NUMBER)); i = j + 1; continue;
            }
        }
        // "I" in a sentence left in English, and the months and days: "tháng Sáu", "thứ Hai".
        if k[i].core == "I" || (DIGITS.contains(&low(i)) && i > 0 && ["tháng", "thứ"].contains(&low(i - 1))) { i += 1; continue; }
        if upper(k[i].core) {
            let two = !k[i].stop && k.get(i + 1).is_some_and(|t| upper(t.core));
            let from = if !k[i].first { i } else if two && !STARTS.contains(&k[i].core) { i } else { i += 1; continue };
            let mut j = from; loop { if k[j].stop || j + 1 >= k.len() { break; }
                if upper(k[j + 1].core) || (j > from && k[j + 1].core.chars().all(|c| c.is_ascii_digit()) && k[j + 1].core.len() < 3) { j += 1; continue; }
                // Up to two small words, if a capital follows them.
                if j == from && HEADS.contains(&low(j)) { if let Some(n) = (2..=3).find(|n| k.get(j + n).is_some_and(|t| upper(t.core)) && (1..*n).all(|m| !k[j + m].stop)) { j += n; continue; } } break; }
            out.push((k[from].at, k[j].end, NAME)); i = j + 1; continue;
        }
        i += 1;
    }
    out
}
/// Puts pieces together. Earlier marks win over later ones that touch them.
fn cut(t: &str, marks: Vec<(usize, usize, u8)>) -> Vec<(String, u8)> {
    let mut m: Vec<(usize, usize, u8)> = vec![]; for x in marks { if m.iter().all(|y| x.1 <= y.0 || x.0 >= y.1) { m.push(x); } } m.sort();
    let mut out = vec![]; let mut at = 0; for (a, b, k) in m { if a > at { out.push((t[at..a].to_string(), PLAIN)); } out.push((t[a..b].to_string(), k)); at = b; }
    if at < t.len() { out.push((t[at..].to_string(), PLAIN)); } out
}
/// A translated paragraph. `ideas` are byte ranges from the translator; `what` says whether numbers, names and ideas are wanted.
pub fn page(t: &str, ideas: &[(usize, usize)], what: [bool; 3]) -> Vec<(String, u8)> {
    let mut m: Vec<_> = if what[2] { ideas.iter().filter(|r| t.get(r.0..r.1).is_some()).map(|r| (r.0, r.1, IDEA)).collect() } else { vec![] }; let (mut names, mut numbers) = (0, 0);
    for x in find(t) { let n = if x.2 == NAME { &mut names } else { &mut numbers }; if what[(x.2 == NAME) as usize] && *n < 5 { *n += 1; m.push(x); } }
    cut(t, m)
}
/// Where a phrase stands in a text whose lines may be broken elsewhere.
fn place(t: &str, phrase: &str) -> Option<(usize, usize)> {
    let flat: String = t.chars().map(|c| if c == '\n' { ' ' } else { c }).collect(); let p = phrase.split_whitespace().collect::<Vec<_>>().join(" ");
    flat.match_indices(&p).map(|(i, _)| (i, i + p.len())).find(|(a, b)| !p.is_empty() && !flat[..*a].ends_with(char::is_alphanumeric) && !flat[*b..].starts_with(char::is_alphanumeric))
}
/// One clause of a subtitle: one or two phrases, numbers first, then the main idea or else a refusal, then names. `ideas` are phrases from the translator.
pub fn clause(t: &str, ideas: &[String], what: [bool; 3]) -> Vec<(String, u8)> {
    let mut all: Vec<_> = find(t).into_iter().filter(|x| what[(x.2 == NAME) as usize]).collect();
    if what[2] {
        let mut idea = ideas.iter().find_map(|p| place(t, p));
        if idea.is_none() { let k = tokens(t); if let Some(i) = (0..k.len()).find(|i| NOT.contains(&k[*i].low.as_str()) && !k[*i].stop && i + 1 < k.len()) {
            let j = if !k[i + 1].stop && i + 2 < k.len() && t[k[i + 1].end..k[i + 2].at].trim().is_empty() && !t[k[i + 1].end..k[i + 2].at].contains('\n') { i + 2 } else { i + 1 }; idea = Some((k[i].at, k[j].end)); } }
        all.extend(idea.map(|(a, b)| (a, b, IDEA)));
    }
    all.sort_by_key(|x| (match x.2 { NUMBER => 0, IDEA => 1, _ => 2 }, x.0));
    let mut m: Vec<(usize, usize, u8)> = vec![]; for x in all { if m.len() < 2 && m.iter().all(|y| x.1 <= y.0 || x.0 >= y.1) { m.push(x); } }
    // Never most of the clause.
    if m.iter().map(|x| x.1 - x.0).sum::<usize>() * 10 > t.len() * 6 { m.truncate(1); if m.first().is_some_and(|x| (x.1 - x.0) * 10 > t.len() * 7) { m.clear(); } }
    cut(t, m)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn show(v: Vec<(String, u8)>) -> String { v.iter().map(|(t, k)| match *k { PLAIN => t.clone(), NAME => format!("[{t}]"), NUMBER => format!("#{t}#"), _ => format!("~{t}~") }).collect() }
    #[test]
    fn numbers_and_names_of_an_article() {
        let p = |t| show(page(t, &[], [true, true, true]));
        assert_eq!(p("Giá trung bình đã giảm xuống 24.500 USD vào ngày 14 tháng 3 năm 2025, theo báo cáo của Maria Lopez tại Đại học Stanford. Bà cho biết mức giảm đến từ Texas và Ba Lan, chỉ bằng một nửa so với năm 2020."),
            "Giá trung bình đã giảm xuống #24.500 USD# vào ngày 14 tháng 3 năm 2025, theo báo cáo của [Maria Lopez] tại [Đại học Stanford]. Bà cho biết mức giảm đến từ [Texas] và [Ba Lan], chỉ bằng #một nửa# so với năm 2020.");
        assert_eq!(p("Chính phủ bổ sung 40.000 trạm sạc công cộng. Theo Reuters, 3,5 triệu người dùng xe."), "Chính phủ bổ sung #40.000 trạm sạc# công cộng. Theo [Reuters], #3,5 triệu người# dùng xe.");
        assert_eq!(p("• Khởi động lại trò chơi. Hãy đọc trang 12."), "• Khởi động lại trò chơi. Hãy đọc trang 12."); assert_eq!(p("2. Chọn ngôn ngữ"), "2. Chọn ngôn ngữ");
        assert_eq!(p("Elon Musk nói \"Chúng tôi đã sẵn sàng\" và tăng 15% lương, giá 1,2 triệu đô la."), "[Elon Musk] nói \"Chúng tôi đã sẵn sàng\" và tăng #15%# lương, giá #1,2 triệu đô la#.");
    }
    #[test]
    fn choices_and_ideas() {
        let t = "Họ chưa có nơi sạc xe tại Texas."; let r = (t.find("chưa").unwrap(), t.find(" tại").unwrap());
        assert_eq!(show(page(t, &[r], [true, true, true])), "Họ ~chưa có nơi sạc xe~ tại [Texas]."); assert_eq!(show(page(t, &[r], [true, false, false])), t); assert_eq!(show(page(t, &[(3, 900)], [true, false, true])), t);
    }
    #[test]
    fn a_clause_has_two_marks_at_most() {
        let c = |t: &str, ideas: &[&str], what| show(clause(t, &ideas.iter().map(|s| s.to_string()).collect::<Vec<_>>(), what)); let all = [true; 3];
        assert_eq!(c("ông Tim Cook đã bán 159 tàu cho Nhật Bản", &[], all), "ông [Tim Cook] đã bán #159 tàu# cho Nhật Bản"); assert_eq!(c("tôi không muốn đi nữa", &[], all), "tôi ~không muốn đi~ nữa");
        assert_eq!(c("đúng vào đầu tháng Sáu, thứ Hai", &[], all), "đúng vào đầu tháng Sáu, thứ Hai"); assert_eq!(c("họ hát I will always", &[], all), "họ hát I will always");
        assert_eq!(c("bạn có đi không?", &[], all), "bạn có đi không?"); assert_eq!(c("Tim Cook", &[], all), "Tim Cook"); assert_eq!(c("họ có tàu tốt,\nđược đóng rất lâu", &[], all), "họ có tàu tốt,\nđược đóng rất lâu");
        let t = "chúng tôi quyết định xây dựng\nnhà máy riêng tại Nevada."; assert_eq!(c(t, &["xây dựng nhà máy"], all), "chúng tôi quyết định ~xây dựng\nnhà máy~ riêng tại [Nevada]."); assert_eq!(c(t, &["xây dựng nhà máy"], [true, true, false]), "chúng tôi quyết định xây dựng\nnhà máy riêng tại [Nevada]."); assert_eq!(c(t, &["dựng nh"], [false; 3]), t);
        assert_eq!(c("và nó sẽ tạo ra khoảng hai nghìn việc làm.", &["tạo ra khoảng"], all), "và nó sẽ ~tạo ra khoảng~ #hai nghìn# việc làm."); assert_eq!(c("có giá hơn một nghìn đô mỗi giờ, năm nay một người mua", &[], all), "có giá hơn #một nghìn đô# mỗi giờ, năm nay một người mua");
    }
    /// The colours the owner chose, on the solid grounds and at every step between: 4.5:1, or an outline.
    #[test]
    fn colours_are_readable_or_outlined() {
        for (veil, ink) in [([12.0, 24.0, 29.0], &ON_DARK), ([246.0, 247.0, 244.0], &ON_LIGHT)] { for m in ink.marks { assert!(contrast(m[0], veil) >= 4.5, "{m:?}"); } }
        for g in 0..=255 { let g = [g as f32; 3]; let i = ink_on(g); assert!(contrast(i.text, g) >= 4.0); for s in 0..9 { let p = paint(s, i, g, 400, false); for k in 0..2 { assert!(p.mark_halo[k] > 0.0 || p.marks[k].iter().all(|c| contrast(*c, g) >= 4.5)); } } assert!(contrast(dim(i.text, g), g) >= 4.0); }
    }
}
