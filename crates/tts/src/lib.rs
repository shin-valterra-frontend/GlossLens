//! Queue policy for spoken translations. The engine itself is added in M3.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Decision { Speak { tempo: f32 }, DropAudioKeepSub }

/// `age_ms` counts from the end of the source utterance to the moment speech would start.
/// `waiting` is how many other sentences are queued behind this one.
/// Tempo rises from 1.0 at half the limit to `tempo_max` at 90 % of it.
pub fn decide(age_ms: u32, waiting: usize, max_age_ms: u32, tempo_max: f32) -> Decision {
    if age_ms > max_age_ms { return Decision::DropAudioKeepSub; }
    let (lo, hi) = (max_age_ms as f32 * 0.5, max_age_ms as f32 * 0.9);
    let by_age = ((age_ms as f32 - lo) / (hi - lo)).clamp(0.0, 1.0);
    let by_queue = match waiting { 0 | 1 => 0.0, 2 => 0.5, _ => 1.0 };
    Decision::Speak { tempo: 1.0 + (tempo_max - 1.0) * by_age.max(by_queue) }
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
        assert_eq!(decide(100, 2, 5000, 1.25), Decision::Speak { tempo: 1.125 });
    }
    #[test]
    fn too_old_drops_audio_only() {
        assert_eq!(decide(5000, 0, 5000, 1.25), Decision::Speak { tempo: 1.25 });
        assert_eq!(decide(5001, 0, 5000, 1.25), Decision::DropAudioKeepSub);
    }
}
