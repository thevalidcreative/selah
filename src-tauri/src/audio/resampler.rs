//! Sample-rate converter.
//!
//! Microphones usually run at 48 or 44.1 kHz; the voice model wants 16 kHz
//! mono. Sound above what 16 kHz can carry has to be filtered out on the way,
//! or it folds back over the voice as noise, so each output sample is a
//! windowed-sinc average of the input around it. Input kept from the previous
//! call makes the result independent of how the stream was cut into chunks.

use crate::errors::AppError;

/// Zero crossings of the sinc kept on each side.
const LOBES: f64 = 8.0;

pub struct Resampler {
    /// Input samples per output sample.
    ratio: f64,
    /// Highest frequency kept, as a fraction of the input's Nyquist limit.
    cutoff: f64,
    /// Input samples used on each side of an output sample.
    reach: f64,
    /// Input still needed by samples to come.
    pending: Vec<f32>,
    /// Where the next output sample falls within `pending`.
    position: f64,
}

impl Resampler {
    pub fn new(input_rate: u32, output_rate: u32) -> Result<Self, AppError> {
        if input_rate == 0 || output_rate == 0 {
            return Err(AppError::InvalidConfiguration(format!(
                "resampler rates must be non-zero ({input_rate} -> {output_rate})"
            )));
        }
        let ratio = f64::from(input_rate) / f64::from(output_rate);
        let cutoff = (0.92 / ratio).min(1.0);
        Ok(Self {
            ratio,
            cutoff,
            reach: LOBES / cutoff,
            pending: Vec::new(),
            position: 0.0,
        })
    }

    /// Converts a chunk of mono samples, carrying on from the previous one.
    pub fn process(&mut self, input: &[f32]) -> Vec<f32> {
        if self.ratio == 1.0 {
            return input.to_vec();
        }
        self.pending.extend_from_slice(input);

        let mut output = Vec::with_capacity((input.len() as f64 / self.ratio) as usize + 1);
        while self.position + self.reach < self.pending.len() as f64 {
            let first = (self.position - self.reach).ceil().max(0.0) as usize;
            let last = (self.position + self.reach).floor() as usize;
            let (mut sum, mut total) = (0.0, 0.0);
            for (offset, &sample) in self.pending[first..=last].iter().enumerate() {
                let weight = self.weight((first + offset) as f64 - self.position);
                sum += weight * f64::from(sample);
                total += weight;
            }
            output.push((sum / total) as f32);
            self.position += self.ratio;
        }

        let used = ((self.position - self.reach).floor().max(0.0) as usize).min(self.pending.len());
        self.pending.drain(..used);
        self.position -= used as f64;
        output
    }

    /// Hann-windowed sinc.
    fn weight(&self, distance: f64) -> f64 {
        use std::f64::consts::PI;
        let window = 0.5 + 0.5 * (PI * distance / self.reach).cos();
        let x = PI * distance * self.cutoff;
        if x.abs() < 1e-9 {
            window
        } else {
            window * x.sin() / x
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(rate: u32, hz: f32) -> Vec<f32> {
        (0..rate)
            .map(|i| (i as f32 * hz * std::f32::consts::TAU / rate as f32).sin())
            .collect()
    }

    fn loudness(samples: &[f32]) -> f32 {
        (samples.iter().map(|s| s * s).sum::<f32>() / samples.len() as f32).sqrt()
    }

    #[test]
    fn identity_when_rates_match() {
        let mut r = Resampler::new(16_000, 16_000).unwrap();
        assert_eq!(r.process(&[1.0, 2.0, 3.0]), vec![1.0, 2.0, 3.0]);
    }

    #[test]
    fn a_second_in_is_a_second_out() {
        for rate in [8_000, 44_100, 48_000, 96_000] {
            let mut r = Resampler::new(rate, 16_000).unwrap();
            let out = r.process(&vec![0.5; rate as usize]);
            assert!((out.len() as i64 - 16_000).abs() < 40, "{rate}");
            assert!(out.iter().all(|s| (s - 0.5).abs() < 1e-5), "{rate}");
        }
    }

    #[test]
    fn keeps_the_voice_and_drops_what_would_fold_back() {
        let convert = |hz| {
            let mut r = Resampler::new(48_000, 16_000).unwrap();
            loudness(&r.process(&tone(48_000, hz))[100..])
        };
        assert!((convert(1_000.0) - 0.707).abs() < 0.02);
        assert!(convert(12_000.0) < 0.02);
    }

    #[test]
    fn chunk_size_does_not_change_the_sound() {
        let input = tone(44_100, 440.0);
        let whole = Resampler::new(44_100, 16_000).unwrap().process(&input);
        let mut r = Resampler::new(44_100, 16_000).unwrap();
        let pieces: Vec<f32> = input.chunks(441).flat_map(|c| r.process(c)).collect();
        assert_eq!(whole.len(), pieces.len());
        assert!(whole.iter().zip(&pieces).all(|(a, b)| (a - b).abs() < 1e-5));
    }
}
