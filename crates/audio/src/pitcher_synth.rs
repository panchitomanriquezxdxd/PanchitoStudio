//! PitcherSynth, PanchitoStudio's vocal effect: pitch correction (the Pitcher's tracker and resynthesis) into a
//! 16-band vocoder whose carrier is an internal synth playing the corrected note (noise on unvoiced sounds).

use std::f32::consts::TAU;

use crate::pitcher::{self, PitcherState};

pub const PITCHER_SYNTH: u16 = 1009;

pub const CORRECTION: usize = 1;
pub const KEY: usize = 2;
pub const SCALE: usize = 3;
pub const SPEED: usize = 4;
pub const STRENGTH: usize = 5;
pub const VOCODER: usize = 6;
pub const SHIFT: usize = 7;
pub const VINTAGE: usize = 8;
pub const LEVEL: usize = 9;
pub const MIX: usize = 10;
pub const PARAMS: usize = 11;

/// Enable, Correction, Key (C), Scale (Chromatic), Speed, Strength, Vocoder, Shift (0), Vintage, Level, Mix.
pub const DEFAULTS: [f32; PARAMS] = [1.0, 1.0, 0.0, 0.0, 0.7, 1.0, 1.0, 0.5, 0.25, 1.0, 1.0];

const BANDS: usize = 16;
const MAKEUP: f32 = 6.0;

/// A band pass with 0 dB at its centre.
#[derive(Clone, Copy, Default)]
pub(crate) struct Band {
    pub(crate) b0: f32,
    pub(crate) a1: f32,
    pub(crate) a2: f32,
    pub(crate) z1: f32,
    pub(crate) z2: f32,
}

impl Band {
    fn new(hz: f32, sample_rate: f32) -> Self {
        let w = TAU * (hz / sample_rate).min(0.45);
        let alpha = w.sin() / (2.0 * 5.0);
        let a0 = 1.0 + alpha;
        Self {
            b0: alpha / a0,
            a1: -2.0 * w.cos() / a0,
            a2: (1.0 - alpha) / a0,
            ..Self::default()
        }
    }

    pub(crate) fn run(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.z2 - self.a1 * y;
        self.z2 = -self.b0 * x - self.a2 * y;
        y
    }
}

pub struct PitcherSynthState {
    params: [f32; PARAMS],
    sample_rate: f32,
    pitcher: PitcherState,
    voice_bands: [Band; BANDS],
    carrier_bands: [Band; BANDS],
    envelopes: [f32; BANDS],
    attack: f32,
    release: f32,
    phases: [f32; 2],
    carrier_hz: f32,
    noise: u32,
    /// The input, delayed as long as the Pitcher delays, for Mix.
    dry: Vec<[f32; 2]>,
    at: usize,
}

impl PitcherSynthState {
    pub fn new(params: &[f32], sample_rate: f32) -> Self {
        let pitcher = PitcherState::new(&pitcher::DEFAULT_PARAMS, sample_rate)
            .expect("the Pitcher's defaults at a valid rate");
        let latency = pitcher.latency_samples();
        let mut state = Self {
            params: DEFAULTS,
            sample_rate,
            pitcher,
            voice_bands: Default::default(),
            carrier_bands: Default::default(),
            envelopes: [0.0; BANDS],
            attack: 0.0,
            release: 0.0,
            phases: [0.0; 2],
            carrier_hz: 110.0,
            noise: 0x1234_5678,
            dry: vec![[0.0; 2]; latency.max(1)],
            at: 0,
        };
        state.tune(sample_rate);
        state.refresh(params, sample_rate);
        state
    }

    fn tune(&mut self, sample_rate: f32) {
        for i in 0..BANDS {
            let hz = 120.0 * (8000.0_f32 / 120.0).powf(i as f32 / (BANDS - 1) as f32);
            self.voice_bands[i] = Band::new(hz, sample_rate);
            self.carrier_bands[i] = self.voice_bands[i];
        }
        self.attack = 1.0 - (-1.0 / (0.004 * sample_rate)).exp();
        self.release = 1.0 - (-1.0 / (0.025 * sample_rate)).exp();
    }

    pub fn latency_samples(&self) -> usize {
        self.pitcher.latency_samples()
    }

    pub fn refresh(&mut self, params: &[f32], sample_rate: f32) {
        for (mine, &new) in self.params.iter_mut().zip(params) {
            *mine = if new.is_finite() {
                new.clamp(0.0, 1.0)
            } else {
                *mine
            };
        }
        let mut pitch = pitcher::DEFAULT_PARAMS;
        pitch[0] = f32::from(self.params[CORRECTION] >= 0.5);
        pitch[1] = self.params[SPEED];
        // Formants stay where the voice has them.
        pitch[4] = 1.0;
        pitch[9] = self.params[STRENGTH];
        if self.pitcher.refresh(&pitch, sample_rate).is_err() {
            return;
        }
        let key = (self.params[KEY] * 11.0).round() as usize;
        let steps: &[usize] = match (self.params[SCALE] * 2.0).round() as usize {
            1 => &[0, 2, 4, 5, 7, 9, 11],
            2 => &[0, 2, 3, 5, 7, 8, 10],
            _ => &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        };
        let mut notes = [false; 12];
        for &step in steps {
            notes[(key + step) % 12] = true;
        }
        self.pitcher.set_notes(notes);
        if sample_rate != self.sample_rate {
            self.sample_rate = sample_rate;
            self.tune(sample_rate);
            self.dry = vec![[0.0; 2]; self.pitcher.latency_samples().max(1)];
            self.reset();
        }
    }

    pub fn process_frame(&mut self, left: f32, right: f32) -> (f32, f32) {
        let dry = std::mem::replace(&mut self.dry[self.at], [left, right]);
        self.at = (self.at + 1) % self.dry.len();
        let (l, r) = self.pitcher.process_frame(left, right);
        if self.params[0] < 0.5 {
            return (dry[0], dry[1]);
        }
        let mut wet = [l, r];
        if self.params[VOCODER] >= 0.5 {
            let robot = self.vocode(0.5 * (l + r));
            let level = self.params[LEVEL];
            wet = wet.map(|v| v + level * (robot - v));
        }
        let mix = self.params[MIX];
        (
            dry[0] + mix * (wet[0] - dry[0]),
            dry[1] + mix * (wet[1] - dry[1]),
        )
    }

    fn vocode(&mut self, voice: f32) -> f32 {
        let voiced = self.pitcher.voiced_frequency();
        if voiced > 0.0 {
            self.carrier_hz = match self.params[CORRECTION] >= 0.5 {
                true => self.pitcher.target_for(voiced),
                false => voiced,
            };
        }
        // Shift: -12..12 semitones.
        let semitones = (self.params[SHIFT] * 24.0).round() - 12.0;
        let hz = self.carrier_hz * (semitones / 12.0).exp2();
        let detune = 1.0 + 0.02 * self.params[VINTAGE];
        let mut saw = 0.0;
        for (phase, ratio) in self.phases.iter_mut().zip([1.0, detune]) {
            *phase = (*phase + hz * ratio / self.sample_rate).fract();
            saw += *phase - 0.5;
        }
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 17;
        self.noise ^= self.noise << 5;
        let noise = self.noise as f32 / u32::MAX as f32 - 0.5;
        let carrier = if voiced > 0.0 {
            saw + 0.05 * noise
        } else {
            noise
        };
        let mut out = 0.0;
        for i in 0..BANDS {
            let level = self.voice_bands[i].run(voice).abs();
            let follow = if level > self.envelopes[i] {
                self.attack
            } else {
                self.release
            };
            self.envelopes[i] += follow * (level - self.envelopes[i]);
            out += self.carrier_bands[i].run(carrier) * self.envelopes[i];
        }
        out * MAKEUP
    }

    pub fn reset(&mut self) {
        self.pitcher.reset();
        for band in self.voice_bands.iter_mut().chain(&mut self.carrier_bands) {
            (band.z1, band.z2) = (0.0, 0.0);
        }
        self.envelopes = [0.0; BANDS];
        self.phases = [0.0; 2];
        self.dry.fill([0.0; 2]);
    }
}
