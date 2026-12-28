//! Finds the stretches of a live stream in which someone is speaking.
//!
//! "Loud enough" is judged against the room rather than a fixed level: a
//! microphone at the back of a hall is far quieter than a headset, and a hall
//! has fans and hum. The background level is learned as the stream runs.

/// Rate the voice model works at; everything here is at this rate.
pub const SAMPLE_RATE: u32 = 16_000;
/// Samples in one 20 ms analysis frame.
const FRAME: usize = SAMPLE_RATE as usize / 50;

/// Frames kept from before speech was noticed, so soft first letters survive.
const LEAD_IN: usize = 12;
/// Silent frames that end an utterance (0.6 s).
const PAUSE: usize = 30;
/// Spoken frames an utterance needs; less is a cough or a click (0.2 s).
const MIN_SPOKEN: usize = 10;
/// A speaker who never pauses is cut here (10 s) …
const LONGEST: usize = 500;
/// … at the quietest moment of the last 3 s, to avoid splitting a word.
const CUT_WITHIN: usize = 150;

/// Speech must be this many times louder than the background.
const ABOVE_BACKGROUND: f32 = 3.0;
/// Quieter than this is never speech.
const FAINTEST: f32 = 0.001;

/// Average loudness of some samples, 0 to 1.
pub fn loudness(samples: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
}

/// Cuts a live 16 kHz stream into utterances.
pub struct Segmenter {
    /// Samples that do not fill a frame yet.
    partial: Vec<f32>,
    /// Frames of the utterance under way, or the lead-in while waiting.
    frames: Vec<Vec<f32>>,
    background: f32,
    speaking: bool,
    spoken: usize,
    silent: usize,
}

impl Default for Segmenter {
    fn default() -> Self {
        Self {
            partial: Vec::new(),
            frames: Vec::new(),
            background: 0.005,
            speaking: false,
            spoken: 0,
            silent: 0,
        }
    }
}

impl Segmenter {
    /// Whether an utterance is under way.
    pub fn speaking(&self) -> bool {
        self.speaking
    }

    /// Takes in sound and returns the utterances it completed.
    pub fn push(&mut self, samples: &[f32]) -> Vec<Vec<f32>> {
        self.partial.extend_from_slice(samples);
        let whole = self.partial.len() / FRAME * FRAME;
        let ready: Vec<f32> = self.partial.drain(..whole).collect();
        ready
            .chunks_exact(FRAME)
            .filter_map(|frame| self.push_frame(frame))
            .collect()
    }

    /// Ends the utterance under way, if there is one.
    pub fn finish(&mut self) -> Option<Vec<f32>> {
        let frames = std::mem::take(&mut self.frames);
        let keep = self.speaking && self.spoken >= MIN_SPOKEN;
        self.speaking = false;
        self.spoken = 0;
        self.silent = 0;
        keep.then(|| frames.concat())
    }

    fn push_frame(&mut self, frame: &[f32]) -> Option<Vec<f32>> {
        let level = loudness(frame);
        let speech = level > (self.background * ABOVE_BACKGROUND).max(FAINTEST);
        // Follows a quieter room at once and a louder one slowly, so speech
        // itself, which dips between words, is not taken for background.
        self.background = if level < self.background {
            self.background * 0.7 + level * 0.3
        } else {
            (self.background * 1.004).max(FAINTEST / 100.0).min(level)
        };

        self.frames.push(frame.to_vec());
        if !self.speaking {
            if !speech {
                if self.frames.len() > LEAD_IN {
                    self.frames.remove(0);
                }
                return None;
            }
            self.speaking = true;
        }

        if speech {
            self.spoken += 1;
            self.silent = 0;
        } else {
            self.silent += 1;
        }

        if self.silent >= PAUSE {
            return self.finish();
        }
        if self.frames.len() >= LONGEST {
            return Some(self.cut());
        }
        None
    }

    /// Cuts a long utterance at a quiet moment and carries on with the rest.
    fn cut(&mut self) -> Vec<f32> {
        let from = self.frames.len() - CUT_WITHIN;
        let quietest = (from..self.frames.len())
            .min_by(|&a, &b| loudness(&self.frames[a]).total_cmp(&loudness(&self.frames[b])))
            .unwrap_or(from);
        let rest = self.frames.split_off(quietest);
        self.spoken = rest.len().saturating_sub(self.silent);
        std::mem::replace(&mut self.frames, rest).concat()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Hiss at a given loudness; deterministic.
    fn noise(ms: usize, level: f32) -> Vec<f32> {
        let mut seed = 7u32;
        (0..ms * 16)
            .map(|_| {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (seed as f32 / u32::MAX as f32 * 2.0 - 1.0) * level * 1.732
            })
            .collect()
    }

    /// Feeds sound in odd-sized pieces, as a microphone does.
    fn run(parts: &[(usize, f32)]) -> Vec<usize> {
        let sound: Vec<f32> = parts.iter().flat_map(|&(ms, l)| noise(ms, l)).collect();
        let mut segmenter = Segmenter::default();
        let mut found: Vec<_> = sound.chunks(477).flat_map(|c| segmenter.push(c)).collect();
        found.extend(segmenter.finish());
        found.iter().map(|u| u.len() / 16).collect()
    }

    #[test]
    fn finds_speech_from_a_normal_microphone() {
        let found = run(&[(1000, 0.0005), (2000, 0.1), (1500, 0.0005)]);
        assert_eq!(found.len(), 1);
        assert!((2000..3000).contains(&found[0]), "{found:?}");
    }

    #[test]
    fn finds_speech_from_a_very_quiet_microphone() {
        assert_eq!(
            run(&[(1000, 0.0002), (2000, 0.004), (1500, 0.0002)]).len(),
            1
        );
    }

    #[test]
    fn steady_noise_is_not_speech_but_speech_over_it_is() {
        let mut segmenter = Segmenter::default();
        segmenter.push(&noise(20_000, 0.02));
        assert!(!segmenter.speaking());
        segmenter.push(&noise(500, 0.2));
        assert!(segmenter.speaking());
    }

    #[test]
    fn silence_and_clicks_are_ignored() {
        assert!(run(&[(5000, 0.0)]).is_empty());
        assert!(run(&[(1000, 0.0005), (60, 0.3), (1500, 0.0005)]).is_empty());
    }

    #[test]
    fn a_pause_separates_and_a_breath_does_not() {
        let quiet = 0.0005;
        let two = run(&[(1000, quiet), (1000, 0.1), (900, quiet), (1000, 0.1)]);
        assert_eq!(two.len(), 2);
        let one = run(&[(1000, quiet), (1000, 0.1), (300, quiet), (1000, 0.1)]);
        assert_eq!(one.len(), 1);
    }

    #[test]
    fn a_speaker_who_never_pauses_is_cut_without_losing_sound() {
        // Short dips keep the background low, as between words.
        let words: Vec<_> = (0..60).flat_map(|_| [(400, 0.1), (100, 0.0005)]).collect();
        let found = run(&words);
        assert!(found.len() >= 3, "{found:?}");
        assert!(found.iter().all(|ms| *ms <= 10_000));
        assert!(found.iter().sum::<usize>() >= 29_500, "{found:?}");
    }
}
