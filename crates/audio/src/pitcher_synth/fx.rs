//! PitcherSynth's effect chain, in this order: Distort, Filter, Transform, Shred, Chorus, Delay, Ring Mod. Nothing
//! here allocates after [`Chain::new`].

use std::f32::consts::{PI, TAU};

use super::*;
use crate::biquad::flush;

/// A state variable filter (trapezoidal), giving low, band and high pass at once.
#[derive(Clone, Copy, Default)]
struct Svf {
    a: f32,
    k: f32,
    z1: f32,
    z2: f32,
}

impl Svf {
    fn tune(&mut self, hz: f32, q: f32, sample_rate: f32) {
        self.a = (PI * (hz / sample_rate).min(0.45)).tan();
        self.k = 1.0 / q;
    }

    fn run(&mut self, x: f32) -> (f32, f32, f32) {
        let g = self.a;
        let high = (x - (self.k + g) * self.z1 - self.z2) / (1.0 + g * (g + self.k));
        let band = g * high + self.z1;
        let low = g * band + self.z2;
        self.z1 = flush(g * high + band);
        self.z2 = flush(g * band + low);
        (low, band, high)
    }
}

/// A stereo delay line.
struct Line {
    data: Vec<[f32; 2]>,
    head: usize,
}

impl Line {
    fn new(samples: usize) -> Self {
        Self {
            data: vec![[0.0; 2]; samples.max(2)],
            head: 0,
        }
    }

    fn push(&mut self, frame: [f32; 2]) {
        self.head = (self.head + 1) % self.data.len();
        self.data[self.head] = frame.map(flush);
    }

    /// Channel `c`, `back` samples before the newest one.
    fn read(&self, c: usize, back: f32) -> f32 {
        let size = self.data.len();
        let back = back.clamp(0.0, (size - 2) as f32);
        let whole = back as usize;
        let t = back - whole as f32;
        let a = self.data[(self.head + size - whole) % size][c];
        let b = self.data[(self.head + size - whole - 1) % size][c];
        a + t * (b - a)
    }

    fn clear(&mut self) {
        self.data.fill([0.0; 2]);
        self.head = 0;
    }
}

/// Transform's boxes: low cut, high cut, resonance (Hz), drive.
const CABINETS: [[f32; 4]; 5] = [
    [250.0, 4000.0, 1200.0, 1.5], // Radio
    [400.0, 3200.0, 1800.0, 2.0], // Phone
    [600.0, 5000.0, 2500.0, 5.0], // Megaphone
    [120.0, 4500.0, 800.0, 3.0],  // Amp
    [80.0, 2000.0, 350.0, 1.0],   // Box
];

/// Delay times in beats.
pub const DIVISIONS: [f32; 6] = [0.125, 0.25, 0.5, 0.75, 1.0, 2.0];

/// Shred's A, B and C: which of eight steps repeat the slice taken at the last step that did not.
const PATTERNS: [u8; 3] = [0b1010_1010, 0b1110_1110, 0b1101_0110];

pub(super) struct Chain {
    params: [f32; PARAMS],
    sample_rate: f32,
    beat: f32,

    tone: [f32; 2],
    crush: [f32; 2],
    filter: [Svf; 2],
    cabinet: [[Svf; 3]; 2],

    shred: Line,
    shred_clock: u32,
    shred_step: u32,
    shred_source: u32,

    chorus: Line,
    chorus_phase: f32,

    delay: Line,
    delay_time: f32,

    ring_phase: f32,
    lfo_phase: f32,
}

impl Chain {
    pub(super) fn new(sample_rate: f32) -> Self {
        let seconds = |s: f32| (s * sample_rate) as usize + 4;
        Self {
            params: DEFAULTS,
            sample_rate,
            beat: 0.5,
            tone: [0.0; 2],
            crush: [0.0; 2],
            filter: Default::default(),
            cabinet: Default::default(),
            shred: Line::new(seconds(4.0)),
            shred_clock: 0,
            shred_step: 0,
            shred_source: 0,
            chorus: Line::new(seconds(0.05)),
            chorus_phase: 0.0,
            delay: Line::new(seconds(2.0)),
            delay_time: 0.0,
            ring_phase: 0.0,
            lfo_phase: 0.0,
        }
    }

    pub(super) fn set_tempo(&mut self, bpm: f32) {
        if bpm.is_finite() && bpm > 0.0 {
            self.beat = 60.0 / bpm;
        }
    }

    pub(super) fn refresh(&mut self, p: &[f32; PARAMS], sample_rate: f32) {
        self.params = *p;
        // Freq: 40 Hz to 16 kHz.
        let hz = 40.0 * 400.0_f32.powf(p[FILTER_FREQ]);
        let q = 0.7 * 14.0_f32.powf(p[FILTER_RES]);
        let cab = CABINETS[(p[CAB_TYPE] * 4.0).round() as usize];
        // Width: the box's band from narrower to wider.
        let wide = (p[CAB_WIDTH] - 0.5).exp2();
        for c in 0..2 {
            self.filter[c].tune(hz, q, sample_rate);
            self.cabinet[c][0].tune(cab[0] / wide, 0.7, sample_rate);
            self.cabinet[c][1].tune(cab[1] * wide, 0.7, sample_rate);
            self.cabinet[c][2].tune(cab[2], 2.0, sample_rate);
        }
    }

    pub(super) fn process(&mut self, mut x: [f32; 2]) -> [f32; 2] {
        let p = self.params;
        let on = |i: usize| p[i] >= 0.5;
        let blend = |x: [f32; 2], wet: [f32; 2], mix: f32| {
            [x[0] + mix * (wet[0] - x[0]), x[1] + mix * (wet[1] - x[1])]
        };
        if on(DIST) {
            let wet = self.distort(x);
            x = blend(x, wet, p[DIST_MIX]);
        }
        if on(FILTER) {
            let mut wet = [0.0; 2];
            for c in 0..2 {
                let (low, band, high) = self.filter[c].run(x[c]);
                wet[c] = match (p[FILTER_TYPE] * 2.0).round() as usize {
                    0 => low,
                    1 => high,
                    _ => band,
                };
            }
            x = blend(x, wet, p[FILTER_MIX]);
        }
        if on(CAB) {
            let drive = CABINETS[(p[CAB_TYPE] * 4.0).round() as usize][3];
            let mut wet = [0.0; 2];
            for c in 0..2 {
                let [low_cut, high_cut, peak] = &mut self.cabinet[c];
                let v = high_cut.run(low_cut.run(x[c]).2).0;
                let v = v + peak.run(v).1;
                wet[c] = (v * drive).tanh() / drive.sqrt();
            }
            x = blend(x, wet, p[CAB_MIX]);
        }
        // Shred and Delay keep listening while off, so switching them on has sound at once.
        x = self.shred(x);
        if on(CHORUS) {
            let wet = self.chorus(x);
            x = blend(x, wet, p[CHORUS_MIX]);
        }
        x = self.echo(x);
        if on(RING) {
            let wet = self.ring(x);
            x = blend(x, wet, p[RING_MIX]);
        }
        x.map(flush)
    }

    fn distort(&mut self, x: [f32; 2]) -> [f32; 2] {
        let p = &self.params;
        let kind = (p[DIST_TYPE] * 3.0).round() as usize;
        let gain = 1.0 + 30.0 * p[DIST_DRIVE] * p[DIST_DRIVE];
        // Tone: a low pass from 700 Hz to 16 kHz.
        let cut = (TAU * 700.0 * 23.0_f32.powf(p[DIST_TONE]) / self.sample_rate).min(1.0);
        let mut out = [0.0; 2];
        for c in 0..2 {
            let v = x[c] * gain;
            let shaped = match kind {
                0 => v.tanh(),             // Warm
                1 => v.clamp(-0.8, 0.8),   // Hard
                2 => (v * PI * 0.5).sin(), // Fold
                _ => {
                    // Crush
                    let steps = 2.0 + 30.0 * (1.0 - p[DIST_DRIVE]);
                    (x[c] * steps).round() / steps
                }
            };
            self.crush[c] = shaped / gain.sqrt().min(2.5);
            self.tone[c] = flush(self.tone[c] + (self.crush[c] - self.tone[c]) * cut);
            out[c] = self.tone[c];
        }
        out
    }

    /// Cuts time into steps of `Rate`; on the pattern's repeat steps the last fresh step plays again, each slice
    /// `Length` of the step long.
    fn shred(&mut self, x: [f32; 2]) -> [f32; 2] {
        self.shred.push(x);
        let p = &self.params;
        // 1/32, 1/16, 1/8, 1/4.
        let beats = [0.125, 0.25, 0.5, 1.0][(p[SHRED_RATE] * 3.0).round() as usize];
        let longest = self.shred.data.len() as f32 / 9.0;
        let step = (beats * self.beat * self.sample_rate)
            .min(longest)
            .max(32.0) as u32;
        self.shred_clock += 1;
        if self.shred_clock >= step {
            self.shred_clock = 0;
            self.shred_step = (self.shred_step + 1) % 8;
        }
        let pattern = PATTERNS[(p[SHRED_PATTERN] * 2.0).round() as usize];
        // Seq: how many of the pattern's repeats happen.
        let repeats = pattern >> self.shred_step & 1 == 1
            && f32::from((self.shred_step as u8).wrapping_mul(5) % 8) < 8.0 * p[SHRED_SEQ] + 0.5;
        if !repeats {
            if self.shred_clock == 0 {
                self.shred_source = 0;
            }
        } else if self.shred_clock == 0 {
            self.shred_source += 1;
        }
        if p[SHRED] < 0.5 || !repeats {
            return x;
        }
        // Length: the slice, from an eighth of the step to all of it.
        let slice = (step as f32 * (0.125 + 0.875 * p[SHRED_LENGTH])).max(16.0) as u32;
        let within = self.shred_clock % slice;
        let back = (self.shred_source.max(1) * step + self.shred_clock - within) as f32;
        // 2 ms fades at the slice's ends.
        let edge = 0.002 * self.sample_rate;
        let fade = (within.min(slice - within) as f32 / edge).min(1.0);
        let mix = p[SHRED_MIX];
        [0, 1].map(|c| x[c] + mix * (fade * self.shred.read(c, back) - x[c]))
    }

    fn chorus(&mut self, x: [f32; 2]) -> [f32; 2] {
        self.chorus.push(x);
        let p = &self.params;
        // Rate: 0.1 to 8 Hz.
        self.chorus_phase =
            (self.chorus_phase + 0.1 * 80.0_f32.powf(p[CHORUS_RATE]) / self.sample_rate).fract();
        [0, 1].map(|c| {
            let phase = self.chorus_phase + c as f32 * 0.25 * p[CHORUS_WIDTH];
            let ms = 12.0 + 8.0 * p[CHORUS_DEPTH] * (TAU * phase).sin();
            self.chorus.read(c, ms * 0.001 * self.sample_rate)
        })
    }

    fn echo(&mut self, x: [f32; 2]) -> [f32; 2] {
        let p = &self.params;
        let seconds = match p[DELAY_SYNC] >= 0.5 {
            true => DIVISIONS[(p[DELAY_TIME] * 5.0).round() as usize] * self.beat,
            // 20 ms to 1.5 s.
            false => 0.02 * 75.0_f32.powf(p[DELAY_TIME]),
        };
        let target = (seconds * self.sample_rate).min((self.delay.data.len() - 4) as f32);
        if self.delay_time == 0.0 {
            self.delay_time = target;
        }
        self.delay_time += (target - self.delay_time) * (20.0 / self.sample_rate).min(1.0);
        let tap = [0, 1].map(|c| self.delay.read(c, self.delay_time - 1.0));
        if p[DELAY] < 0.5 {
            self.delay.push(x);
            return x;
        }
        // Width: from straight repeats to ping-pong.
        let (w, fb) = (p[DELAY_WIDTH], 0.95 * p[DELAY_FEEDBACK]);
        let mono = 0.5 * (x[0] + x[1]);
        self.delay.push([
            x[0] + w * (mono - x[0]) + fb * (tap[0] + w * (tap[1] - tap[0])),
            x[1] * (1.0 - w) + fb * (tap[1] + w * (tap[0] - tap[1])),
        ]);
        let mix = p[DELAY_MIX];
        [x[0] + mix * tap[0], x[1] + mix * tap[1]]
    }

    fn ring(&mut self, x: [f32; 2]) -> [f32; 2] {
        let p = &self.params;
        // Sync: a whole number of cycles per beat instead of 20 Hz to 5 kHz.
        let hz = match p[RING_SYNC] >= 0.5 {
            true => (1.0 + (p[RING_FREQ] * 63.0).round()) / self.beat,
            false => 20.0 * 250.0_f32.powf(p[RING_FREQ]),
        };
        // LFO: its speed up to 10 Hz, sweeping the carrier an octave either way; off at 0.
        self.lfo_phase = (self.lfo_phase + 10.0 * p[RING_LFO] / self.sample_rate).fract();
        let sweep = if p[RING_LFO] > 0.0 {
            (TAU * self.lfo_phase).sin()
        } else {
            0.0
        };
        self.ring_phase = (self.ring_phase + hz * sweep.exp2() / self.sample_rate).fract();
        let depth = p[RING_DEPTH];
        let gain = 1.0 - depth + depth * (TAU * self.ring_phase).sin();
        x.map(|v| v * gain)
    }

    pub(super) fn reset(&mut self) {
        (self.tone, self.crush) = ([0.0; 2], [0.0; 2]);
        for f in self
            .filter
            .iter_mut()
            .chain(self.cabinet.iter_mut().flatten())
        {
            (f.z1, f.z2) = (0.0, 0.0);
        }
        self.shred.clear();
        (self.shred_clock, self.shred_step, self.shred_source) = (0, 0, 0);
        self.chorus.clear();
        self.delay.clear();
        (self.chorus_phase, self.delay_time) = (0.0, 0.0);
        (self.ring_phase, self.lfo_phase) = (0.0, 0.0);
    }
}
