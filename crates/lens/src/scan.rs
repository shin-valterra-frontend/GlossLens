//! When to read: only after the glass and the page under it have come to rest.
use std::time::{Duration, Instant};

pub const REST: Duration = Duration::from_millis(250);
/// Something in the glass that never rests, such as an advert, does not hold reading up for longer than this.
const PATIENCE: Duration = Duration::from_millis(1500);
/// Left, top, width, height on the desktop.
pub type Place = [i32; 4];

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub enum News { /** nothing to do */ None, /** the page under the glass is another one now */ Turned, /** time to read */ Read }
#[derive(Default)]
pub struct Watcher { place: Place, print: Vec<u8>, since: Option<Instant>, first: Option<Instant> }

/// A coarse picture of the brightness under the glass: one point in every 6 by 6.
pub fn fingerprint(px: &[u8], area: Place, at: Place) -> Option<Vec<u8>> {
    let (x, y) = (at[0] - area[0], at[1] - area[1]); if x < 0 || y < 0 || x + at[2] > area[2] || y + at[3] > area[3] || px.len() < (area[2] * area[3] * 4) as usize { return None; }
    Some((y..y + at[3]).step_by(6).flat_map(|v| (x..x + at[2]).step_by(6).map(move |u| (u, v))).map(|(u, v)| { let i = ((v * area[2] + u) * 4) as usize; ((px[i] as u32 + 2 * px[i+1] as u32 + px[i+2] as u32) / 4) as u8 }).collect())
}

impl Watcher {
    /// `print` is the newest picture under the glass, if there is a new one.
    pub fn look(&mut self, place: Place, print: Option<Vec<u8>>, now: Instant) -> News {
        let mut news = News::None;
        let stir = |w: &mut Self| { w.since = Some(now); w.first.get_or_insert(now); };
        if place != self.place { self.place = place; self.print.clear(); stir(self); }
        if let Some(p) = print {
            if self.print.len() != p.len() { if !self.print.is_empty() || self.since.is_none() { stir(self); } }
            else { let n = self.print.iter().zip(&p).filter(|(a, b)| a.abs_diff(**b) > 20).count();
                if n * 250 > p.len() { stir(self); if n * 25 > p.len() { news = News::Turned; } } }
            self.print = p;
        }
        if news == News::None && !self.print.is_empty() && self.since.is_some_and(|t| now - t >= REST || self.first.is_some_and(|f| now - f >= PATIENCE)) { self.since = None; self.first = None; return News::Read; }
        news
    }
    /// Read again even though nothing has changed.
    pub fn again(&mut self) { self.print.clear(); self.place = [0; 4]; }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_once_after_rest_and_again_after_scrolling() {
        let t = Instant::now(); let ms = |m| t + Duration::from_millis(m); let mut w = Watcher::default(); let (a, b) = (vec![10u8; 1000], vec![200u8; 1000]); let p = [0, 0, 60, 60];
        assert_eq!([w.look(p, Some(a.clone()), ms(0)), w.look(p, None, ms(100)), w.look([5, 0, 60, 60], Some(a.clone()), ms(200)), w.look([5, 0, 60, 60], None, ms(400))], [News::None; 4], "still being moved");
        let p = [5, 0, 60, 60]; assert_eq!([w.look(p, None, ms(460)), w.look(p, None, ms(900)), w.look(p, Some(a.clone()), ms(950))], [News::Read, News::None, News::None]);
        assert_eq!([w.look(p, Some(b.clone()), ms(1000)), w.look(p, Some(b.clone()), ms(1100)), w.look(p, None, ms(1260))], [News::Turned, News::None, News::Read]);
        let mut c = b.clone(); c[0] = 0; assert_eq!([w.look(p, Some(c), ms(1300)), w.look(p, None, ms(1700))], [News::None; 2], "a blinking cursor is not a new page");
    }
    #[test]
    fn an_advert_does_not_hold_it_up() {
        let t = Instant::now(); let mut w = Watcher::default(); let n = (0..60).filter(|i| { let mut a = vec![0u8; 1000]; a[..20].fill((i % 2 * 200) as u8); w.look([0, 0, 9, 9], Some(a), t + Duration::from_millis(i * 100)) == News::Read }).count(); assert!((3..=5).contains(&n), "{n}");
    }
    #[test]
    fn fingerprint_needs_the_whole_place() { let px = vec![9u8; 20 * 10 * 4]; assert_eq!(fingerprint(&px, [100, 50, 20, 10], [102, 51, 12, 6]).map(|v| v.len()), Some(2)); assert!(fingerprint(&px, [100, 50, 20, 10], [110, 51, 12, 6]).is_none()); }
}
