//! PitcherSynth, PanchitoStudio's vocal effect: pitch correction (the Pitcher's tracker and resynthesis) into five
//! voice engines (Bio, Vocoder, Digital, Talkbox, Choir), an effect chain and an output stage. The vocoder is 16
//! bands whose carrier is an internal synth playing the corrected note (noise on unvoiced sounds).

use std::f32::consts::TAU;

use crate::biquad::flush;
use crate::pitcher::{self, PitcherState};

mod fx;
mod voices;

use fx::Chain;
use voices::Voices;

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
pub const BIO: usize = 11;
pub const BIO_CLARITY: usize = 12;
pub const BIO_SHIFT: usize = 13;
pub const BIO_NASAL: usize = 14;
pub const BIO_BREATH: usize = 15;
pub const BIO_LEVEL: usize = 16;
pub const VOC_SIZE: usize = 17;
pub const DIGI: usize = 18;
pub const DIGI_BITS: usize = 19;
pub const DIGI_BYTES: usize = 20;
pub const DIGI_BATS: usize = 21;
pub const DIGI_SPELL: usize = 22;
pub const DIGI_LEVEL: usize = 23;
pub const TALK: usize = 24;
pub const TALK_DRIVE: usize = 25;
pub const TALK_SPEAKER: usize = 26;
pub const TALK_FORMANT: usize = 27;
pub const TALK_CLASSIC: usize = 28;
pub const TALK_LEVEL: usize = 29;
pub const CHOIR: usize = 30;
pub const CHOIR_FORMANT: usize = 31;
pub const CHOIR_CHARACTER: usize = 32;
pub const CHOIR_HUMANIZE: usize = 33;
pub const CHOIR_LEVEL: usize = 34;
pub const REGISTER: usize = 35;
pub const VOICE_LEVEL: usize = 36;
pub const CUSTOM: usize = 37;
pub const NOTE_C: usize = 38;
pub const NOTE_CS: usize = 39;
pub const NOTE_D: usize = 40;
pub const NOTE_DS: usize = 41;
pub const NOTE_E: usize = 42;
pub const NOTE_F: usize = 43;
pub const NOTE_FS: usize = 44;
pub const NOTE_G: usize = 45;
pub const NOTE_GS: usize = 46;
pub const NOTE_A: usize = 47;
pub const NOTE_AS: usize = 48;
pub const NOTE_B: usize = 49;
pub const GATE: usize = 50;
pub const PAN: usize = 51;
pub const WIDTH: usize = 52;
pub const OUTPUT: usize = 53;
pub const DIST: usize = 54;
pub const DIST_DRIVE: usize = 55;
pub const DIST_TONE: usize = 56;
pub const DIST_TYPE: usize = 57;
pub const DIST_MIX: usize = 58;
pub const FILTER: usize = 59;
pub const FILTER_FREQ: usize = 60;
pub const FILTER_RES: usize = 61;
pub const FILTER_TYPE: usize = 62;
pub const FILTER_MIX: usize = 63;
pub const CAB: usize = 64;
pub const CAB_TYPE: usize = 65;
pub const CAB_WIDTH: usize = 66;
pub const CAB_MIX: usize = 67;
pub const SHRED: usize = 68;
pub const SHRED_LENGTH: usize = 69;
pub const SHRED_SEQ: usize = 70;
pub const SHRED_RATE: usize = 71;
pub const SHRED_PATTERN: usize = 72;
pub const SHRED_MIX: usize = 73;
pub const CHORUS: usize = 74;
pub const CHORUS_DEPTH: usize = 75;
pub const CHORUS_RATE: usize = 76;
pub const CHORUS_WIDTH: usize = 77;
pub const CHORUS_MIX: usize = 78;
pub const DELAY: usize = 79;
pub const DELAY_SYNC: usize = 80;
pub const DELAY_TIME: usize = 81;
pub const DELAY_FEEDBACK: usize = 82;
pub const DELAY_WIDTH: usize = 83;
pub const DELAY_MIX: usize = 84;
pub const RING: usize = 85;
pub const RING_SYNC: usize = 86;
pub const RING_FREQ: usize = 87;
pub const RING_LFO: usize = 88;
pub const RING_DEPTH: usize = 89;
pub const RING_MIX: usize = 90;
pub const PARAMS: usize = 91;

/// The first eleven are the first version's; the rest came later and are appended, off or neutral, so a saved song
/// sounds as it did. `VINTAGE`, `SHIFT` and `LEVEL` are the vocoder's, `MIX` the output's.
pub const DEFAULTS: [f32; PARAMS] = [
    1.0, 1.0, 0.0, 0.0, 0.7, 1.0, 1.0, 0.5, 0.25, 1.0, 1.0, 0.0, 0.7, 0.5, 0.3, 0.2, 1.0, 0.5, 0.0,
    0.3, 0.3, 0.3, 0.0, 1.0, 0.0, 0.4, 0.6, 0.5, 0.5, 1.0, 0.0, 0.5, 0.5, 0.3, 1.0, 0.5, 0.0, 0.0,
    1.0, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.5, 0.5, 0.5, 0.0, 0.4, 0.5,
    0.0, 1.0, 0.0, 0.7, 0.2, 0.0, 1.0, 0.0, 0.0, 0.5, 1.0, 0.0, 0.5, 0.5, 0.6666667, 0.0, 1.0, 0.0,
    0.5, 0.3, 1.0, 0.5, 0.0, 1.0, 0.5, 0.35, 0.5, 0.35, 0.0, 0.0, 0.4, 0.0, 1.0, 0.5,
];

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

    /// At `hz` and `q`, 0 dB at its centre, keeping what it holds.
    pub(crate) fn retune(&mut self, hz: f32, q: f32, sample_rate: f32) {
        let w = TAU * (hz / sample_rate).min(0.45);
        let alpha = w.sin() / (2.0 * q);
        let a0 = 1.0 + alpha;
        self.b0 = alpha / a0;
        self.a1 = -2.0 * w.cos() / a0;
        self.a2 = (1.0 - alpha) / a0;
    }

    pub(crate) fn run(&mut self, x: f32) -> f32 {
        let y = self.b0 * x + self.z1;
        self.z1 = flush(self.z2 - self.a1 * y);
        self.z2 = flush(-self.b0 * x - self.a2 * y);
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
    voices: Voices,
    chain: Chain,
    gate_env: f32,
    gate_gain: f32,
}

impl PitcherSynthState {
    pub fn new(params: &[f32], sample_rate: f32) -> Self {
        let mut pitcher = PitcherState::new(&pitcher::DEFAULT_PARAMS, sample_rate)
            .expect("the Pitcher's defaults at a valid rate");
        pitcher.set_steady(true);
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
            voices: Voices::new(sample_rate),
            chain: Chain::new(sample_rate),
            gate_env: 0.0,
            gate_gain: 0.0,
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
        // Size: the vocoder's bands from narrow (0) to wide (1), the first version's Q of 5 in the middle.
        let q = 5.0 * (2.0 - 4.0 * self.params[VOC_SIZE]).exp2();
        for i in 0..BANDS {
            let hz = 120.0 * (8000.0_f32 / 120.0).powf(i as f32 / (BANDS - 1) as f32);
            self.voice_bands[i].retune(hz, q, sample_rate);
            self.carrier_bands[i].retune(hz, q, sample_rate);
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
        if self.params[CUSTOM] >= 0.5 {
            for (i, note) in notes.iter_mut().enumerate() {
                *note = self.params[NOTE_C + i] >= 0.5;
            }
        }
        self.pitcher.set_notes(notes);
        if sample_rate != self.sample_rate {
            self.sample_rate = sample_rate;
            self.tune(sample_rate);
            self.dry = vec![[0.0; 2]; self.pitcher.latency_samples().max(1)];
            self.voices = Voices::new(sample_rate);
            self.chain = Chain::new(sample_rate);
            self.reset();
        }
        self.voices.refresh(&self.params, sample_rate);
        self.chain.refresh(&self.params, sample_rate);
    }

    /// The song tempo, for the synced Shred, Delay and Ring Mod.
    pub fn set_tempo(&mut self, bpm: f32) {
        self.chain.set_tempo(bpm);
    }

    pub fn process_frame(&mut self, left: f32, right: f32) -> (f32, f32) {
        let dry = std::mem::replace(&mut self.dry[self.at], [left, right]);
        self.at = (self.at + 1) % self.dry.len();
        let (l, r) = self.pitcher.process_frame(left, right);
        if self.params[0] < 0.5 {
            return (dry[0], dry[1]);
        }
        let mut wet = self.engines(l, r);
        wet = self.chain.process(wet);
        let mix = self.params[MIX];
        let out = [
            dry[0] + mix * (wet[0] - dry[0]),
            dry[1] + mix * (wet[1] - dry[1]),
        ];
        let [l, r] = self.output(out, 0.5 * (dry[0] + dry[1]));
        (flush(l), flush(r))
    }

    /// The corrected voice, replaced by the engines that are on: by as much as the loudest one's level.
    fn engines(&mut self, l: f32, r: f32) -> [f32; 2] {
        let p = self.params;
        let mono = 0.5 * (l + r);
        let voiced = self.pitcher.voiced_frequency();
        if voiced > 0.0 {
            self.carrier_hz = match p[CORRECTION] >= 0.5 {
                // The note the correction holds, so that the synths do not flutter either.
                true => self.pitcher.held_frequency(),
                false => voiced,
            };
        }
        // Register: the synths an octave down (Low), as sung (Mid) or an octave up (High).
        let note = self.carrier_hz * ((p[REGISTER] * 2.0).round() - 1.0).exp2();
        let mut sum = [0.0; 2];
        let mut blend = 0.0_f32;
        if p[VOCODER] >= 0.5 {
            let v = p[LEVEL] * self.vocode(mono, note, voiced > 0.0);
            sum = sum.map(|s| s + v);
            blend = blend.max(p[LEVEL]);
        }
        let (others, level) = self.voices.process(&p, mono, note, voiced);
        sum = [sum[0] + others[0], sum[1] + others[1]];
        blend = blend.max(level);
        let direct = 1.0 - blend + p[VOICE_LEVEL];
        [l * direct + sum[0], r * direct + sum[1]]
    }

    /// Gate (keyed by the input), Pan, Width and Level; each does nothing at its neutral value.
    fn output(&mut self, [mut l, mut r]: [f32; 2], input: f32) -> [f32; 2] {
        let p = &self.params;
        if p[GATE] > 0.0 {
            let fall = (-1.0 / (0.05 * self.sample_rate)).exp();
            self.gate_env = flush(input.abs().max(self.gate_env * fall));
            // -70..-10 dB.
            let threshold = 10.0_f32.powf((60.0 * p[GATE] - 70.0) / 20.0);
            let open = f32::from(self.gate_env > threshold);
            let step = (200.0 / self.sample_rate).min(1.0);
            self.gate_gain = flush(self.gate_gain + (open - self.gate_gain) * step);
            l *= self.gate_gain;
            r *= self.gate_gain;
        }
        if p[WIDTH] != 0.5 {
            let (mid, side) = (0.5 * (l + r), 0.5 * (l - r) * 2.0 * p[WIDTH]);
            (l, r) = (mid + side, mid - side);
        }
        if p[PAN] != 0.5 {
            l *= (2.0 - 2.0 * p[PAN]).min(1.0);
            r *= (2.0 * p[PAN]).min(1.0);
        }
        if p[OUTPUT] != 0.5 {
            // -18..18 dB.
            let gain = 10.0_f32.powf((36.0 * p[OUTPUT] - 18.0) / 20.0);
            l *= gain;
            r *= gain;
        }
        [l, r]
    }

    fn vocode(&mut self, voice: f32, note: f32, voiced: bool) -> f32 {
        // Shift: -12..12 semitones.
        let semitones = (self.params[SHIFT] * 24.0).round() - 12.0;
        let hz = note * (semitones / 12.0).exp2();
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
        let carrier = if voiced { saw + 0.05 * noise } else { noise };
        let mut out = 0.0;
        for i in 0..BANDS {
            let level = self.voice_bands[i].run(voice).abs();
            let follow = if level > self.envelopes[i] {
                self.attack
            } else {
                self.release
            };
            self.envelopes[i] = flush(self.envelopes[i] + follow * (level - self.envelopes[i]));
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
        self.voices.reset();
        self.chain.reset();
        (self.gate_env, self.gate_gain) = (0.0, 0.0);
    }
}
