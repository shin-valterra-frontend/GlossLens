//! Windows: the reader that comes with the system. It knows the languages installed under Settings, Language.
use super::{Line, Word};
use windows::core::Result;
use windows::{Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap}, Media::Ocr::OcrEngine, Storage::Streams::DataWriter};

/// Twice as large, in between smoothly: small screen letters are read far better that way.
fn double(px: &[u8], w: usize, h: usize) -> Vec<u8> {
    let mut o = vec![0u8; w * h * 16];
    for y in 0..2 * h { let (a, b) = (y / 2, (y.div_ceil(2)).min(h - 1));
        for x in 0..2 * w { let (c, d) = (x / 2, (x.div_ceil(2)).min(w - 1)); let k = (y * 2 * w + x) * 4;
            for i in 0..3 { let v = |y: usize, x: usize| px[(y * w + x) * 4 + i] as u32; o[k + i] = ((v(a, c) + v(a, d) + v(b, c) + v(b, d) + 2) / 4) as u8; } o[k + 3] = 255; } }
    o
}

/// `px` is BGRA, tightly packed. Every installed language reads it; the one that finds the most letters wins.
pub fn read(px: &[u8], w: u32, h: u32) -> std::result::Result<Vec<Line>, String> {
    let k = if w.max(h) * 2 <= OcrEngine::MaxImageDimension().unwrap_or(2600).min(5200) { 2 } else { 1 };
    let big; let px = if k == 2 { big = double(px, w as usize, h as usize); &big[..] } else { px };
    let go = || -> Result<Vec<Line>> {
        let d = DataWriter::new()?; d.WriteBytes(px)?; let bmp = SoftwareBitmap::CreateCopyFromBuffer(&d.DetachBuffer()?, BitmapPixelFormat::Bgra8, (w * k) as i32, (h * k) as i32)?;
        let mut best: (usize, Vec<Line>) = (0, vec![]);
        for l in OcrEngine::AvailableRecognizerLanguages()?.into_iter().take(4) {
            let Ok(e) = OcrEngine::TryCreateFromLanguage(&l) else { continue }; let mut out = vec![]; let mut n = 0;
            for l in e.RecognizeAsync(&bmp)?.join()?.Lines()? { let mut words = vec![];
                for q in l.Words()? { let (r, text) = (q.BoundingRect()?, q.Text()?.to_string()); n += text.chars().filter(|c| c.is_alphanumeric()).count(); let f = k as f32; words.push(Word { r: [r.X / f, r.Y / f, r.Width / f, r.Height / f], text }); }
                if !words.is_empty() { out.push(words); } }
            if n > best.0 { best = (n, out); }
        }
        Ok(best.1)
    };
    go().map_err(|e| e.message())
}
