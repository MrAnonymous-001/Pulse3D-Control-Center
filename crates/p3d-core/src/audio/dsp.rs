//! Real-time output chain: EQ -> tone -> clarity -> surround -> volume -> limiter.
//! `process` never allocates.
use serde::{Deserialize, Serialize};
use std::f32::consts::PI;

pub const BANDS: [f32; 10] = [31.0, 62.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16000.0];

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Params {
    /// dB, -12..12, one per entry of `BANDS`.
    pub eq: [f32; 10],
    pub preamp: f32,
    pub bass: f32,
    pub treble: f32,
    pub clarity: f32,
    pub surround: bool,
    pub surround_amount: f32,
    pub limiter: bool,
    pub bypass: bool,
}

impl Default for Params {
    fn default() -> Self {
        Self {
            eq: [0.0; 10],
            preamp: 0.0,
            bass: 0.0,
            treble: 0.0,
            clarity: 0.0,
            surround: false,
            surround_amount: 0.6,
            limiter: true,
            bypass: false,
        }
    }
}

impl Params {
    /// Clamp everything that arrives from the UI or an imported file.
    pub fn sanitised(mut self) -> Self {
        let f = |v: f32, lo: f32, hi: f32| if v.is_finite() { v.clamp(lo, hi) } else { 0.0 };
        for g in &mut self.eq {
            *g = f(*g, -12.0, 12.0);
        }
        self.preamp = f(self.preamp, -12.0, 12.0);
        self.bass = f(self.bass, 0.0, 12.0);
        self.treble = f(self.treble, -12.0, 12.0);
        self.clarity = f(self.clarity, 0.0, 1.0);
        self.surround_amount = f(self.surround_amount, 0.0, 1.0);
        self
    }
}

pub fn db(v: f32) -> f32 {
    10f32.powf(v / 20.0)
}

#[derive(Clone, Copy, Default)]
pub struct Biquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1: f32,
    z2: f32,
}

pub enum Kind {
    Peak,
    LowShelf,
    HighShelf,
    HighPass,
    LowPass,
}

impl Biquad {
    pub fn identity() -> Self {
        Self {
            b0: 1.0,
            ..Default::default()
        }
    }
    /// RBJ cookbook coefficients. Keeps filter state so live edits don't click.
    pub fn set(&mut self, kind: Kind, fs: f32, f0: f32, q: f32, gain_db: f32) {
        let f0 = f0.min(fs * 0.45);
        let a = 10f32.powf(gain_db / 40.0);
        let w = 2.0 * PI * f0 / fs;
        let (s, c) = w.sin_cos();
        let alpha = s / (2.0 * q);
        let k = 2.0 * a.sqrt() * alpha;
        let (b0, b1, b2, a0, a1, a2) = match kind {
            Kind::Peak => (
                1.0 + alpha * a,
                -2.0 * c,
                1.0 - alpha * a,
                1.0 + alpha / a,
                -2.0 * c,
                1.0 - alpha / a,
            ),
            Kind::LowShelf => (
                a * ((a + 1.0) - (a - 1.0) * c + k),
                2.0 * a * ((a - 1.0) - (a + 1.0) * c),
                a * ((a + 1.0) - (a - 1.0) * c - k),
                (a + 1.0) + (a - 1.0) * c + k,
                -2.0 * ((a - 1.0) + (a + 1.0) * c),
                (a + 1.0) + (a - 1.0) * c - k,
            ),
            Kind::HighShelf => (
                a * ((a + 1.0) + (a - 1.0) * c + k),
                -2.0 * a * ((a - 1.0) + (a + 1.0) * c),
                a * ((a + 1.0) + (a - 1.0) * c - k),
                (a + 1.0) - (a - 1.0) * c + k,
                2.0 * ((a - 1.0) - (a + 1.0) * c),
                (a + 1.0) - (a - 1.0) * c - k,
            ),
            Kind::HighPass => (
                (1.0 + c) / 2.0,
                -(1.0 + c),
                (1.0 + c) / 2.0,
                1.0 + alpha,
                -2.0 * c,
                1.0 - alpha,
            ),
            Kind::LowPass => (
                (1.0 - c) / 2.0,
                1.0 - c,
                (1.0 - c) / 2.0,
                1.0 + alpha,
                -2.0 * c,
                1.0 - alpha,
            ),
        };
        self.b0 = b0 / a0;
        self.b1 = b1 / a0;
        self.b2 = b2 / a0;
        self.a1 = a1 / a0;
        self.a2 = a2 / a0;
    }
    #[inline]
    pub fn run(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        // Flush denormals, and recover if a bad sample ever poisons the state.
        if !self.z1.is_finite() || self.z1.abs() < 1e-20 {
            self.z1 = 0.0;
        }
        if !self.z2.is_finite() || self.z2.abs() < 1e-20 {
            self.z2 = 0.0;
        }
        y
    }
}

struct Delay {
    buf: [f32; 256],
    pos: usize,
    len: usize,
}
impl Delay {
    fn new(len: usize) -> Self {
        Self {
            buf: [0.0; 256],
            pos: 0,
            len: len.min(255),
        }
    }
    fn run(&mut self, x: f32) -> f32 {
        self.buf[self.pos] = x;
        let out = self.buf[(self.pos + 256 - self.len) % 256];
        self.pos = (self.pos + 1) % 256;
        out
    }
}

/// One virtual loudspeaker: interaural time delay plus head shadow on the far ear.
struct Speaker {
    gain_l: f32,
    gain_r: f32,
    delay: Delay,
    shadow: Biquad,
    far_is_left: bool,
}
impl Speaker {
    fn new(fs: f32, azimuth_deg: f32) -> Self {
        let az = azimuth_deg.to_radians();
        let lateral = az.sin().abs();
        // Woodworth ITD for an 8.75 cm head radius.
        let itd = 0.0875 / 343.0 * (lateral.asin() + lateral);
        let mut shadow = Biquad::identity();
        let cutoff = 8000.0 - 6000.0 * lateral;
        // Rear sources are duller, which is the main front/back cue here.
        let cutoff = if azimuth_deg.abs() > 90.0 { cutoff * 0.6 } else { cutoff };
        shadow.set(Kind::LowPass, fs, cutoff, 0.707, 0.0);
        let near = 1.0;
        let far = db(-7.0 * lateral);
        let far_is_left = azimuth_deg > 0.0;
        let (gain_l, gain_r) = if far_is_left { (far, near) } else { (near, far) };
        Self {
            gain_l,
            gain_r,
            delay: Delay::new((itd * fs).round() as usize),
            shadow,
            far_is_left,
        }
    }
    #[inline]
    fn run(&mut self, x: f32) -> (f32, f32) {
        let far = self.shadow.run(self.delay.run(x));
        if self.far_is_left {
            (far * self.gain_l, x * self.gain_r)
        } else {
            (x * self.gain_l, far * self.gain_r)
        }
    }
}

pub struct Chain {
    fs: f32,
    params: Params,
    filters: [[Biquad; 13]; 2],
    speakers: Vec<Speaker>,
    pre: f32,
    limiter_gain: f32,
    release: f32,
}

const CEILING: f32 = 0.97;

impl Chain {
    pub fn new(fs: f32, params: Params) -> Self {
        // Order FL, FR, SL, SR, BL, BR.
        let speakers = [-30.0, 30.0, -100.0, 100.0, -145.0, 145.0]
            .iter()
            .map(|a| Speaker::new(fs, *a))
            .collect();
        let mut c = Self {
            fs,
            params: Params::default(),
            filters: [[Biquad::identity(); 13]; 2],
            speakers,
            pre: 1.0,
            limiter_gain: 1.0,
            release: (-1.0 / (0.08 * fs)).exp(),
        };
        c.set_params(params);
        c
    }

    pub fn set_params(&mut self, p: Params) {
        let p = p.sanitised();
        for ch in &mut self.filters {
            for (i, f) in BANDS.iter().enumerate() {
                ch[i].set(Kind::Peak, self.fs, *f, 1.41, p.eq[i]);
            }
            ch[10].set(Kind::LowShelf, self.fs, 105.0, 0.707, p.bass);
            ch[11].set(Kind::HighShelf, self.fs, 7500.0, 0.707, p.treble);
            // Clarity: a presence lift with a small mud cut folded into the same control.
            ch[12].set(Kind::Peak, self.fs, 3200.0, 0.8, p.clarity * 5.0);
        }
        self.pre = db(p.preamp);
        self.params = p;
    }

    /// `input` is one frame of `channels` samples (1, 2, 6 or 8 in Windows order).
    #[inline]
    fn downmix(&mut self, f: &[f32]) -> (f32, f32) {
        let n = f.len();
        let surround = self.params.surround && !self.params.bypass;
        if n == 1 {
            return (f[0], f[0]);
        }
        if !surround {
            if n < 6 {
                return (f[0], f[1]);
            }
            // ITU-style fold-down.
            let c = 0.707 * f[2];
            let lfe = 0.5 * f[3];
            let (mut l, mut r) = (f[0] + c + lfe + 0.707 * f[4], f[1] + c + lfe + 0.707 * f[5]);
            if n >= 8 {
                l += 0.707 * f[6];
                r += 0.707 * f[7];
            }
            return (l * 0.7, r * 0.7);
        }
        // Channel -> virtual speaker. Windows 7.1 is FL FR FC LFE BL BR SL SR; 5.1 has no side pair.
        let mut feed = [0.0f32; 6];
        let (mut l, mut r) = (0.0, 0.0);
        feed[0] = f[0];
        feed[1] = f[1];
        if n >= 6 {
            let mid = 0.707 * f[2] + 0.5 * f[3];
            l += mid;
            r += mid;
            if n >= 8 {
                feed[4] = f[4];
                feed[5] = f[5];
                feed[2] = f[6];
                feed[3] = f[7];
            } else {
                feed[2] = f[4];
                feed[3] = f[5];
            }
        }
        for (s, x) in self.speakers.iter_mut().zip(feed) {
            let (a, b) = s.run(x);
            l += a;
            r += b;
        }
        let dry = if n >= 6 {
            let c = 0.707 * f[2];
            (0.7 * (f[0] + c + 0.707 * f[4]), 0.7 * (f[1] + c + 0.707 * f[5]))
        } else {
            (f[0], f[1])
        };
        let w = self.params.surround_amount;
        (dry.0 * (1.0 - w) + 0.6 * l * w, dry.1 * (1.0 - w) + 0.6 * r * w)
    }

    /// Process one input frame into a stereo pair. `volume` is applied before the limiter.
    #[inline]
    pub fn process(&mut self, frame: &[f32], volume: f32) -> (f32, f32) {
        let (mut l, mut r) = self.downmix(frame);
        if !self.params.bypass {
            l *= self.pre;
            r *= self.pre;
            for f in &mut self.filters[0] {
                l = f.run(l);
            }
            for f in &mut self.filters[1] {
                r = f.run(r);
            }
        }
        l *= volume;
        r *= volume;
        if self.params.limiter {
            // Instant attack, stereo linked: output can never exceed the ceiling.
            let peak = l.abs().max(r.abs());
            let want = if peak > CEILING { CEILING / peak } else { 1.0 };
            self.limiter_gain = if want < self.limiter_gain {
                want
            } else {
                want - (want - self.limiter_gain) * self.release
            };
            l *= self.limiter_gain;
            r *= self.limiter_gain;
        }
        (l.clamp(-1.0, 1.0), r.clamp(-1.0, 1.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const FS: f32 = 48000.0;

    fn gain_at(p: Params, freq: f32) -> f32 {
        let mut c = Chain::new(FS, p);
        let mut energy = 0.0f64;
        for i in 0..48000 {
            let x = 0.1 * (2.0 * PI * freq * i as f32 / FS).sin();
            let (l, _) = c.process(&[x, x], 1.0);
            if i >= 24000 {
                energy += (l * l) as f64;
            }
        }
        20.0 * ((energy / 24000.0).sqrt() / (0.1 / 2f64.sqrt())).log10() as f32
    }

    #[test]
    fn flat_is_unity() {
        for f in [50.0, 1000.0, 10000.0] {
            assert!(gain_at(Params::default(), f).abs() < 0.05, "{f}");
        }
    }
    #[test]
    fn each_eq_band_hits_its_gain() {
        for (i, f) in BANDS.iter().enumerate() {
            let mut p = Params::default();
            p.eq[i] = 6.0;
            let g = gain_at(p, *f);
            assert!((g - 6.0).abs() < 0.6, "band {f}: {g}");
        }
    }
    #[test]
    fn bass_and_treble_shelves() {
        let p = Params {
            bass: 8.0,
            ..Default::default()
        };
        assert!(gain_at(p.clone(), 40.0) > 6.5);
        assert!(gain_at(p, 4000.0).abs() < 0.5);
        let p = Params {
            treble: -8.0,
            ..Default::default()
        };
        assert!(gain_at(p, 14000.0) < -6.5);
    }
    #[test]
    fn limiter_holds_ceiling() {
        let mut c = Chain::new(
            FS,
            Params {
                preamp: 12.0,
                bass: 12.0,
                ..Default::default()
            },
        );
        for i in 0..48000 {
            let x = (2.0 * PI * 60.0 * i as f32 / FS).sin();
            let (l, r) = c.process(&[x, x], 1.0);
            assert!(l.abs() <= CEILING + 1e-4 && r.abs() <= CEILING + 1e-4);
        }
    }
    #[test]
    fn surround_places_left_rear_on_the_left() {
        let mut c = Chain::new(
            FS,
            Params {
                surround: true,
                surround_amount: 1.0,
                ..Default::default()
            },
        );
        let (mut el, mut er) = (0.0, 0.0);
        for i in 0..4800 {
            let x = 0.3 * (2.0 * PI * 2000.0 * i as f32 / FS).sin();
            let (l, r) = c.process(&[0.0, 0.0, 0.0, 0.0, x, 0.0, 0.0, 0.0], 1.0);
            el += l * l;
            er += r * r;
        }
        assert!(el > er * 3.0, "{el} {er}");
    }
    #[test]
    fn bypass_is_transparent_and_nan_recovers() {
        let mut c = Chain::new(
            FS,
            Params {
                bass: 12.0,
                bypass: true,
                ..Default::default()
            },
        );
        assert_eq!(c.process(&[0.25, -0.25], 1.0), (0.25, -0.25));
        let mut c = Chain::new(FS, Params::default());
        c.process(&[f32::NAN, f32::NAN], 1.0);
        for _ in 0..10 {
            c.process(&[0.0, 0.0], 1.0);
        }
        let (l, _) = c.process(&[0.5, 0.5], 1.0);
        assert!(l.is_finite());
    }
}
