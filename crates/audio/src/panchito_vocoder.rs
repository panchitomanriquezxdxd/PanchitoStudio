//! Panchito Vocoder: a channel vocoder of 8 to 40 bands. The voice is the input; the carrier is an internal saw
//! synth that follows the voice's pitch, plus noise.

use std::f32::consts::TAU;

use crate::biquad::flush;
use crate::pitcher::{self, PitcherState};
use crate::pitcher_synth::Band;

pub const PANCHITO_VOCODER: u16 = 1010;

pub const WET: usize = 1;
pub const VOICE: usize = 2;
pub const CARRIER: usize = 3;
pub const NOISE: usize = 4;
pub const ATTACK: usize = 5;
pub const RELEASE: usize = 6;
pub const HOLD: usize = 7;
pub const FREEZE: usize = 8;
pub const BANDS: usize = 9;
pub const WIDTH: usize = 10;
pub const FORMANT: usize = 11;
pub const UNISON: usize = 12;
pub const LOW: usize = 13;
pub const MID: usize = 14;
pub const HIGH: usize = 15;
pub const PARAMS: usize = 16;

/// The band counts Bands picks from.
pub const COUNTS: [usize; 5] = [8, 16, 24, 32, 40];
const MAX: usize = 40;

pub const DEFAULTS: [f32; PARAMS] = [
    1.0, 1.0, 0.0, 1.0, 0.25, 0.1, 0.2, 0.0, 0.0, 0.5, 0.5, 0.5, 0.25, 0.5, 0.5, 0.5,
];

pub struct PanchitoVocoderState {
    params: [f32; PARAMS],
    sample_rate: f32,
    /// Only its pitch tracker is heard: the carrier follows the note it finds.
    tracker: PitcherState,
    analysis: [Band; MAX],
    synthesis: [Band; MAX],
    envelopes: [f32; MAX],
    held: [u32; MAX],
    gains: [f32; MAX],
    count: usize,
    attack: f32,
    release: f32,
    hold: u32,
    phases: [f32; 3],
    hz: f32,
    noise: u32,
}

impl PanchitoVocoderState {
    pub fn new(params: &[f32], sample_rate: f32) -> Self {
        let tracker = PitcherState::new(&pitcher::DEFAULT_PARAMS, sample_rate)
            .expect("the Pitcher's defaults at a valid rate");
        let mut state = Self {
            params: DEFAULTS,
            sample_rate,
            tracker,
            analysis: [Band::default(); MAX],
            synthesis: [Band::default(); MAX],
            envelopes: [0.0; MAX],
            held: [0; MAX],
            gains: [1.0; MAX],
            count: 24,
            attack: 1.0,
            release: 1.0,
            hold: 0,
            phases: [0.0; 3],
            hz: 110.0,
            noise: 0x9e37_79b9,
        };
        state.refresh(params, sample_rate);
        state
    }

    pub fn refresh(&mut self, params: &[f32], sample_rate: f32) {
        for (mine, &new) in self.params.iter_mut().zip(params) {
            if new.is_finite() {
                *mine = new.clamp(0.0, 1.0);
            }
        }
        if self
            .tracker
            .refresh(&pitcher::DEFAULT_PARAMS, sample_rate)
            .is_err()
        {
            return;
        }
        self.sample_rate = sample_rate;
        let p = self.params;
        self.count = COUNTS[(p[BANDS] * 4.0).round() as usize];
        // Width 0..1: narrow to wide, around a Q that keeps neighbours apart.
        let q = self.count as f32 / 5.0 * (2.0 - 3.0 * p[WIDTH]).exp2().clamp(0.5, 2.0);
        let q = q.max(1.0);
        // Formant: the carrier's bands -12..12 semitones from the voice's.
        let shift = (p[FORMANT] * 2.0 - 1.0).exp2();
        for i in 0..self.count {
            let t = i as f32 / (self.count - 1) as f32;
            let hz = 100.0 * 90.0_f32.powf(t);
            retune(&mut self.analysis[i], hz, q, sample_rate);
            retune(&mut self.synthesis[i], hz * shift, q, sample_rate);
            // Low, Mid, High: -12..12 dB at the bottom, middle and top, crossfaded.
            let db = |v: f32| (v - 0.5) * 24.0;
            let gain = if t < 0.5 {
                db(p[LOW]) + (db(p[MID]) - db(p[LOW])) * t * 2.0
            } else {
                db(p[MID]) + (db(p[HIGH]) - db(p[MID])) * (t - 0.5) * 2.0
            };
            self.gains[i] = 10.0_f32.powf(gain / 20.0);
        }
        let smooth = |ms: f32| 1.0 - (-1000.0 / (ms * sample_rate)).exp();
        self.attack = smooth(1.0 + 99.0 * p[ATTACK] * p[ATTACK]);
        self.release = smooth(5.0 + 495.0 * p[RELEASE] * p[RELEASE]);
        self.hold = (0.2 * p[HOLD] * sample_rate) as u32;
    }

    pub fn process_frame(&mut self, left: f32, right: f32) -> (f32, f32) {
        let voice = 0.5 * (left + right);
        self.tracker.process_frame(voice, voice);
        if self.params[0] < 0.5 {
            return (left, right);
        }
        let voiced = self.tracker.voiced_frequency();
        if voiced > 0.0 {
            self.hz = voiced;
        }
        // Unison: two more saws, detuned by up to 30 cents either way.
        let spread = 0.0175 * self.params[UNISON];
        let mut saw = 0.0;
        for (phase, ratio) in self
            .phases
            .iter_mut()
            .zip([1.0, 1.0 + spread, 1.0 - spread])
        {
            *phase = (*phase + self.hz * ratio / self.sample_rate).fract();
            saw += *phase - 0.5;
        }
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 17;
        self.noise ^= self.noise << 5;
        let noise = self.noise as f32 / u32::MAX as f32 - 0.5;
        // Unvoiced sounds (consonants) always get some noise to be heard by.
        let hiss = if voiced > 0.0 { 0.0 } else { 0.5 };
        let carrier = self.params[CARRIER] * saw * 0.6 + (self.params[NOISE] * 0.4 + hiss) * noise;
        let frozen = self.params[FREEZE] >= 0.5;
        let mut out = 0.0;
        for i in 0..self.count {
            let level = self.analysis[i].run(voice).abs();
            if !frozen {
                if level > self.envelopes[i] {
                    self.envelopes[i] += self.attack * (level - self.envelopes[i]);
                    self.held[i] = self.hold;
                } else if self.held[i] > 0 {
                    self.held[i] -= 1;
                } else {
                    self.envelopes[i] += self.release * (level - self.envelopes[i]);
                }
            }
            self.envelopes[i] = flush(self.envelopes[i]);
            out += self.synthesis[i].run(carrier) * self.envelopes[i] * self.gains[i];
        }
        let robot = out * 6.0;
        let (wet, dry) = (self.params[WET], self.params[VOICE]);
        (
            flush(wet * robot + dry * left),
            flush(wet * robot + dry * right),
        )
    }

    pub fn reset(&mut self) {
        self.tracker.reset();
        for band in self.analysis.iter_mut().chain(&mut self.synthesis) {
            (band.z1, band.z2) = (0.0, 0.0);
        }
        self.envelopes = [0.0; MAX];
        self.held = [0; MAX];
        self.phases = [0.0; 3];
    }
}

/// `band` at `hz` and `q`, 0 dB at its centre, keeping what it holds.
fn retune(band: &mut Band, hz: f32, q: f32, sample_rate: f32) {
    let w = TAU * (hz / sample_rate).min(0.45);
    let alpha = w.sin() / (2.0 * q);
    let a0 = 1.0 + alpha;
    band.b0 = alpha / a0;
    band.a1 = -2.0 * w.cos() / a0;
    band.a2 = (1.0 - alpha) / a0;
}
