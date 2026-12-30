use rustfft::{num_complex::Complex, Fft, FftPlanner};
use std::sync::{Arc, OnceLock};

pub const SIZE: usize = 2048;
pub const BARS: usize = 48;

/// Log-spaced magnitude bars, each 0..1 over a 70 dB range.
pub fn bars(samples: &[f32], fs: f32) -> Vec<f32> {
    if samples.len() < SIZE {
        return vec![0.0; BARS];
    }
    // Planned once: the meters ask for this twenty times a second.
    static PLAN: OnceLock<(Arc<dyn Fft<f32>>, Vec<f32>)> = OnceLock::new();
    let (fft, window) = PLAN.get_or_init(|| {
        let window = (0..SIZE)
            .map(|i| 0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32 / SIZE as f32).cos())
            .collect();
        (FftPlanner::new().plan_fft_forward(SIZE), window)
    });
    let mut buf: Vec<Complex<f32>> = samples[samples.len() - SIZE..]
        .iter()
        .zip(window)
        .map(|(x, w)| Complex::new(x * w, 0.0))
        .collect();
    fft.process(&mut buf);
    let (lo, hi) = (35.0f32, 18000.0f32.min(fs * 0.49));
    (0..BARS)
        .map(|i| {
            let f0 = lo * (hi / lo).powf(i as f32 / BARS as f32);
            let f1 = lo * (hi / lo).powf((i + 1) as f32 / BARS as f32);
            let a = ((f0 * SIZE as f32 / fs) as usize).clamp(1, SIZE / 2 - 1);
            let b = ((f1 * SIZE as f32 / fs) as usize).clamp(a + 1, SIZE / 2);
            let m = buf[a..b].iter().map(|c| c.norm()).fold(0.0, f32::max) / (SIZE as f32 / 4.0);
            ((20.0 * m.max(1e-9).log10() + 70.0) / 70.0).clamp(0.0, 1.0)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn tone_peaks_in_the_right_bar() {
        let s: Vec<f32> = (0..SIZE)
            .map(|i| (2.0 * std::f32::consts::PI * 1000.0 * i as f32 / 48000.0).sin())
            .collect();
        let b = bars(&s, 48000.0);
        let top = (0..BARS).max_by(|a, c| b[*a].total_cmp(&b[*c])).unwrap();
        let f = 35.0 * (18000.0f32 / 35.0).powf(top as f32 / BARS as f32);
        assert!(f > 850.0 && f < 1150.0, "{f}");
    }

    #[test]
    fn silence_and_short_input_are_flat() {
        assert_eq!(bars(&[0.0; SIZE], 48000.0), vec![0.0; BARS]);
        assert_eq!(bars(&[1.0; 8], 48000.0), vec![0.0; BARS]);
    }
}
