//! Queue policy for spoken translations. The engine itself is added in M3.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Decision { Speak { tempo: f32 }, DropAudioKeepSub }

/// `age_ms` counts from the end of the source utterance to the moment speech would start.
/// `waiting` is how many other clauses are queued behind this one.
/// Tempo rises from 1.0 at 30 % of the limit to `tempo_max` at 65 % of it, so that a small delay is caught up before it grows.
pub fn decide(age_ms: u32, waiting: usize, max_age_ms: u32, tempo_max: f32) -> Decision {
    if age_ms > max_age_ms { return Decision::DropAudioKeepSub; }
    let (lo, hi) = (max_age_ms as f32 * 0.3, max_age_ms as f32 * 0.65);
    let by_age = ((age_ms as f32 - lo) / (hi - lo)).clamp(0.0, 1.0);
    let by_queue = match waiting { 0..=2 => 0.0, 3 => 0.5, _ => 1.0 };
    Decision::Speak { tempo: 1.0 + (tempo_max - 1.0) * by_age.max(by_queue) }
}

/// Which voice speaks for whom. A person keeps the voice they were given for as long as they are around.
#[derive(Default)]
pub struct Cast { /** person, voice, when last heard */ given: Vec<(u32, usize, u64)>, now: u64, chosen: Option<usize> }
impl Cast {
    /// `male` lists the voices by gender in order of preference, `chosen` is the user's own pick, `man` the speaker's gender if it is known
    /// and `sure` whether that is settled. Persons are numbered `100 * group + n`: a new group means that the people before it are gone.
    pub fn voice(&mut self, male: &[Option<bool>], chosen: usize, who: u32, man: Option<bool>, sure: bool) -> usize {
        self.now += 1; self.given.retain(|g| g.0 / 100 == who / 100);
        // Another pick in the panel goes to the last person heard whom it suits; whoever had that voice takes the old one.
        if self.chosen.replace(chosen).is_some_and(|c| c != chosen) {
            if let Some(i) = (0..self.given.len()).filter(|i| male[self.given[*i].1] == male[chosen]).max_by_key(|i| self.given[*i].2) {
                let old = self.given[i].1; for g in &mut self.given { if g.1 == chosen { g.1 = old; } } self.given[i].1 = chosen;
            }
        }
        if let Some(i) = self.given.iter().position(|g| g.0 == who) {
            // The one reason to change a voice: it turned out to be of the wrong gender.
            if !sure || man.is_none() || male[self.given[i].1] == man { self.given[i].2 = self.now; return self.given[i].1; }
            self.given.remove(i);
        }
        let fits = |v: usize| male[v].is_some() && (man.is_none() || male[v] == man);
        let last = |v: usize| self.given.iter().filter(|g| g.1 == v).map(|g| g.2).max().unwrap_or(0);
        // The user's pick, then a voice nobody has, then the one whose owner has been silent the longest.
        let v = if last(chosen) == 0 && (man.is_none() || male[chosen] == man) { chosen }
            else { (0..male.len()).filter(|v| fits(*v)).min_by_key(|v| last(*v)).unwrap_or(chosen) };
        self.given.push((who, v, self.now)); v
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fresh_sentence_is_normal_speed() { assert_eq!(decide(1500, 0, 5000, 1.25), Decision::Speak { tempo: 1.0 }); }
    #[test]
    fn late_or_backlogged_sentence_speeds_up_within_limit() {
        assert_eq!(decide(4900, 0, 5000, 1.25), Decision::Speak { tempo: 1.25 });
        assert_eq!(decide(100, 5, 5000, 1.25), Decision::Speak { tempo: 1.25 });
        assert_eq!(decide(100, 3, 5000, 1.25), Decision::Speak { tempo: 1.125 });
    }
    #[test]
    fn too_old_drops_audio_only() {
        assert_eq!(decide(5000, 0, 5000, 1.25), Decision::Speak { tempo: 1.25 });
        assert_eq!(decide(5001, 0, 5000, 1.25), Decision::DropAudioKeepSub);
    }
    #[test]
    fn everyone_keeps_a_voice_of_their_own_gender() {
        let (m, f) = (Some(true), Some(false)); let v = [m, f, m, f, None, m]; let mut c = Cast::default();
        assert_eq!([c.voice(&v, 0, 0, m, true), c.voice(&v, 0, 1, f, true), c.voice(&v, 0, 2, m, true), c.voice(&v, 0, 0, m, true), c.voice(&v, 0, 1, None, false)], [0, 1, 2, 0, 1]);
        assert_eq!(c.voice(&v, 0, 3, m, true), 5, "a voice without a gender here is never given out by itself");
        assert_eq!(c.voice(&v, 0, 4, m, true), 2, "more men than voices: the one silent longest shares");
        let mut c = Cast::default(); assert_eq!(c.voice(&v, 0, 0, f, false), 1, "a woman alone gets a woman's voice");
    }
    #[test]
    fn a_voice_changes_only_when_its_gender_is_surely_wrong() {
        let (m, f) = (Some(true), Some(false)); let v = [m, f, m, f]; let mut c = Cast::default();
        assert_eq!([c.voice(&v, 0, 7, None, false), c.voice(&v, 0, 7, f, false), c.voice(&v, 0, 7, f, false), c.voice(&v, 0, 7, f, true), c.voice(&v, 0, 7, m, false)], [0, 0, 0, 1, 1]);
    }
    #[test]
    fn another_pick_goes_to_the_one_speaking_and_nobody_shares() {
        let (m, f) = (Some(true), Some(false)); let v = [m, f, m, f]; let mut c = Cast::default();
        c.voice(&v, 0, 0, m, true); c.voice(&v, 0, 1, m, true); c.voice(&v, 0, 2, f, true);
        assert_eq!([c.voice(&v, 2, 1, m, true), c.voice(&v, 2, 0, m, true), c.voice(&v, 2, 2, f, true)], [2, 0, 1], "already theirs");
        assert_eq!([c.voice(&v, 0, 1, m, true), c.voice(&v, 0, 0, m, true)], [2, 0], "the last man heard was number 0");
        c.voice(&v, 0, 1, m, true); assert_eq!([c.voice(&v, 3, 2, f, true), c.voice(&v, 3, 1, m, true)], [3, 2], "a woman's voice goes to the woman");
        assert_eq!(c.voice(&v, 0, 100, m, true), 0, "new people start afresh");
    }
}
