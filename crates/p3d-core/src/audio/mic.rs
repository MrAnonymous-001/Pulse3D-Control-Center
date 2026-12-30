//! Microphone chain: high-pass -> RNNoise -> gate -> voice EQ -> gain -> compressor -> limit.
use crate::dsp::{db, Biquad, Kind};
use nnnoiseless::DenoiseState;
use serde::{Deserialize, Serialize};

pub const RATE: f32 = 48000.0;
const FRAME: usize = DenoiseState::FRAME_SIZE;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct MicParams {
    pub gain: f32,
    pub suppression: bool,
    pub gate: bool,
    pub gate_threshold: f32,
    pub voice: f32,
    pub monitor: bool,
    pub monitor_level: f32,
}

impl Default for MicParams {
    fn default() -> Self {
        Self {
            gain: 0.0,
            suppression: true,
            gate: false,
            gate_threshold: -45.0,
            voice: 0.3,
            monitor: false,
            monitor_level: 0.5,
        }
    }
}

pub struct MicChain {
    params: MicParams,
    hp: Biquad,
    body: Biquad,
    presence: Biquad,
    denoise: Box<DenoiseState<'static>>,
    input: [f32; FRAME],
    output: [f32; FRAME],
    fill: usize,
    gate_gain: f32,
    hold: u32,
    env: f32,
}

impl MicChain {
    pub fn new(params: MicParams) -> Self {
        let mut c = Self {
            params: MicParams::default(),
            hp: Biquad::identity(),
            body: Biquad::identity(),
            presence: Biquad::identity(),
            denoise: DenoiseState::new(),
            input: [0.0; FRAME],
            output: [0.0; FRAME],
            fill: 0,
            gate_gain: 1.0,
            hold: 0,
            env: 0.0,
        };
        c.hp.set(Kind::HighPass, RATE, 80.0, 0.707, 0.0);
        c.set_params(params);
        c
    }

    pub fn set_params(&mut self, mut p: MicParams) {
        p.gain = p.gain.clamp(-12.0, 24.0);
        p.voice = p.voice.clamp(0.0, 1.0);
        p.gate_threshold = p.gate_threshold.clamp(-80.0, -10.0);
        p.monitor_level = p.monitor_level.clamp(0.0, 1.0);
        self.body.set(Kind::Peak, RATE, 300.0, 1.0, -3.0 * p.voice);
        self.presence.set(Kind::Peak, RATE, 3500.0, 0.9, 6.0 * p.voice);
        self.params = p;
    }

    pub fn params(&self) -> &MicParams {
        &self.params
    }

    /// One mono 48 kHz sample in, one out. Adds 10 ms delay (the RNNoise frame).
    #[inline]
    pub fn process(&mut self, x: f32) -> f32 {
        let x = if x.is_finite() { x } else { 0.0 };
        let out = self.output[self.fill];
        self.input[self.fill] = self.hp.run(x);
        self.fill += 1;
        if self.fill == FRAME {
            self.fill = 0;
            self.block();
        }
        out
    }

    fn block(&mut self) {
        if self.params.suppression {
            // nnnoiseless expects i16-scaled floats.
            let mut scaled = [0.0f32; FRAME];
            for (s, x) in scaled.iter_mut().zip(self.input) {
                *s = x * 32767.0;
            }
            self.denoise.process_frame(&mut self.output, &scaled);
            for s in &mut self.output {
                *s /= 32767.0;
            }
        } else {
            self.output = self.input;
        }
        if self.params.gate {
            let rms = (self.output.iter().map(|x| x * x).sum::<f32>() / FRAME as f32).sqrt();
            if rms > db(self.params.gate_threshold) {
                self.hold = 15; // 150 ms
            } else {
                self.hold = self.hold.saturating_sub(1);
            }
        }
        let target = if !self.params.gate || self.hold > 0 { 1.0 } else { 0.0 };
        let gain = db(self.params.gain);
        for s in &mut self.output {
            let coef = if target > self.gate_gain { 0.02 } else { 0.001 };
            self.gate_gain += (target - self.gate_gain) * coef;
            let mut y = self.presence.run(self.body.run(*s * self.gate_gain)) * gain;
            // Gentle 3:1 compression above -18 dBFS, scaled by voice enhancement.
            let a = y.abs();
            self.env += (a - self.env) * if a > self.env { 0.02 } else { 0.0005 };
            let knee = db(-18.0);
            if self.params.voice > 0.0 && self.env > knee {
                y *= (self.env / knee).powf(-0.66 * self.params.voice);
            }
            *s = y.clamp(-0.98, 0.98);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn rms_out(p: MicParams, amp: f32, noise: bool) -> f32 {
        let mut c = MicChain::new(p);
        let mut seed = 1u32;
        let mut e = 0.0;
        let mut low = 0.0f32;
        for i in 0..96000 {
            let x = if noise {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                low += 0.1 * (((seed >> 8) as f32 / 8_388_608.0 - 1.0) - low);
                amp * 4.0 * low
            } else {
                amp * (i as f32 * 2.0 * std::f32::consts::PI * 1000.0 / RATE).sin()
            };
            let y = c.process(x);
            if i >= 48000 {
                e += y * y;
            }
        }
        (e / 48000.0).sqrt()
    }
    fn plain() -> MicParams {
        MicParams {
            suppression: false,
            voice: 0.0,
            ..Default::default()
        }
    }
    #[test]
    fn gain_applies() {
        let a = rms_out(plain(), 0.05, false);
        let b = rms_out(MicParams { gain: 6.0, ..plain() }, 0.05, false);
        assert!((b / a - 2.0).abs() < 0.05, "{}", b / a);
    }
    #[test]
    fn gate_silences_quiet_input_and_passes_loud() {
        let p = MicParams {
            gate: true,
            gate_threshold: -30.0,
            ..plain()
        };
        assert!(rms_out(p.clone(), 0.005, false) < 0.0002);
        assert!(rms_out(p, 0.3, false) > 0.19);
    }
    #[test]
    fn suppression_reduces_steady_noise() {
        let off = rms_out(plain(), 0.05, true);
        let on = rms_out(
            MicParams {
                suppression: true,
                ..plain()
            },
            0.05,
            true,
        );
        println!("noise reduction {:.1} dB", 20.0 * (off / on).log10());
        assert!(on < off * 0.4, "on {on} off {off}");
    }
}
