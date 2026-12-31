//! Linear resampler whose ratio is nudged by the ring-buffer fill, so two devices
//! with independent clocks don't slowly drift into under- or overruns.
pub struct DriftResampler {
    base: f64,
    pos: f64,
    prev: [f32; 8],
    next: [f32; 8],
}

impl DriftResampler {
    pub fn new(in_rate: u32, out_rate: u32) -> Self {
        Self {
            base: in_rate as f64 / out_rate as f64,
            pos: 1.0,
            prev: [0.0; 8],
            next: [0.0; 8],
        }
    }

    /// Fill `out` with one frame, calling `pull` for input frames. `fill_error` is
    /// (buffered - target) / target; the correction is limited to 0.5 %.
    pub fn frame(&mut self, out: &mut [f32], fill_error: f64, mut pull: impl FnMut(&mut [f32]) -> bool) -> bool {
        let n = out.len().min(8);
        while self.pos >= 1.0 {
            let mut f = [0.0f32; 8];
            if !pull(&mut f[..n]) {
                return false;
            }
            self.prev = self.next;
            self.next = f;
            self.pos -= 1.0;
        }
        let t = self.pos as f32;
        #[allow(clippy::needless_range_loop)] // `i` also drives the interpolation position
        for i in 0..n {
            out[i] = self.prev[i] + (self.next[i] - self.prev[i]) * t;
        }
        self.pos += self.base * (1.0 + (fill_error * 0.002).clamp(-0.005, 0.005));
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ratio_is_respected() {
        let mut r = DriftResampler::new(44100, 48000);
        let mut used = 0;
        let mut o = [0.0; 2];
        for _ in 0..48000 {
            assert!(r.frame(&mut o, 0.0, |f| {
                used += 1;
                f.fill(0.5);
                true
            }));
        }
        assert!((used - 44_100_i32).abs() <= 2, "{used}");
        assert_eq!(o, [0.5, 0.5]);
    }
    #[test]
    fn underrun_reports_false() {
        let mut r = DriftResampler::new(48000, 48000);
        assert!(!r.frame(&mut [0.0; 2], 0.0, |_| false));
    }
}
