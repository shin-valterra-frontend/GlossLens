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

/// Which voice speaks for whom. A speaker keeps the voice they were given.
#[derive(Default)]
pub struct Cast { given: std::collections::HashMap<u32, (usize, u8)> }
impl Cast {
    /// `male` lists the voices by gender in order of preference, `chosen` is the user's own pick, `man` the speaker's gender if it is known.
    pub fn voice(&mut self, male: &[Option<bool>], chosen: usize, who: u32, man: Option<bool>) -> usize {
        if let Some((v, doubt)) = self.given.get_mut(&who) {
            // The first words may be too short to tell the gender. Two clauses in a row that disagree with the voice change it.
            if man.is_none() || male[*v] == man { *doubt = 0; return *v; }
            *doubt += 1; if *doubt < 2 { return *v; }
            self.given.remove(&who);
        }
        let used = |v: usize| self.given.values().any(|g| g.0 == v);
        let fits = |v: usize| male[v].is_some() && (man.is_none() || male[v] == man);
        let v = if !used(chosen) && (man.is_none() || male[chosen] == man) { chosen }
            else { (0..male.len()).find(|v| fits(*v) && !used(*v)).or_else(|| (0..male.len()).find(|v| fits(*v))).unwrap_or(chosen) };
        self.given.insert(who, (v, 0)); v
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
        assert_eq!([c.voice(&v, 0, 0, m), c.voice(&v, 0, 1, f), c.voice(&v, 0, 2, m), c.voice(&v, 0, 0, m), c.voice(&v, 0, 1, None)], [0, 1, 2, 0, 1]);
        assert_eq!(c.voice(&v, 0, 3, m), 5, "a voice without a gender here is never given out by itself");
        assert_eq!(c.voice(&v, 0, 4, m), 0, "more men than voices: one is shared");
        let mut c = Cast::default(); assert_eq!(c.voice(&v, 0, 0, f), 1, "a woman alone gets a woman's voice");
        let mut c = Cast::default(); assert_eq!([c.voice(&v, 0, 7, None), c.voice(&v, 0, 7, f), c.voice(&v, 0, 7, f), c.voice(&v, 0, 7, f)], [0, 0, 1, 1], "changed once it is sure");
    }
}
