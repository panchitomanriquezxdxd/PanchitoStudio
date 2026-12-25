//! PitcherSynth's voice engines besides the vocoder: Bio, Digital, Talkbox and Choir.

use std::f32::consts::TAU;

use super::*;
use crate::biquad::flush;

/// Grains a [`Shifter`] can have sounding at once.
const GRAINS: usize = 6;

#[derive(Clone, Copy, Default)]
struct Grain {
    /// Read position in the ring, and how far it moves per sample (the formant ratio).
    at: f32,
    rate: f32,
    age: f32,
    length: f32,
}

/// Pitch-synchronous grains two periods long: spawned every `period / pitch` samples and read at `formant` times the
/// speed, so pitch and formants move apart from each other.
struct Shifter {
    grains: [Grain; GRAINS],
    wait: f32,
}

impl Shifter {
    fn new() -> Self {
        Self {
            grains: [Grain::default(); GRAINS],
            wait: 0.0,
        }
    }

    /// `ring`'s newest sample is at `head`; `period` is the voice's, in samples.
    fn run(&mut self, ring: &[f32], head: usize, period: f32, pitch: f32, formant: f32) -> f32 {
        let size = ring.len() as f32;
        self.wait -= 1.0;
        if self.wait <= 0.0 {
            self.wait += period / pitch;
            if let Some(grain) = self.grains.iter_mut().find(|g| g.age >= g.length) {
                let length = 2.0 * period;
                // Far enough back that a fast grain never passes the newest sample; a whole number of periods, so
                // grains of a steady note line up.
                let back = (length * formant / period).ceil() * period;
                *grain = Grain {
                    at: (head as f32 - back).rem_euclid(size),
                    rate: formant,
                    age: 0.0,
                    length,
                };
            }
        }
        let mut out = 0.0;
        for grain in &mut self.grains {
            if grain.age >= grain.length {
                continue;
            }
            let window = 0.5 - 0.5 * (TAU * grain.age / grain.length).cos();
            let i = grain.at as usize % ring.len();
            let j = (i + 1) % ring.len();
            let t = grain.at.fract();
            out += window * (ring[i] + t * (ring[j] - ring[i]));
            grain.at = (grain.at + grain.rate).rem_euclid(size);
            grain.age += 1.0;
        }
        out
    }
}

/// Talkbox's formant bands.
const TALK_BANDS: usize = 12;

pub(super) struct Voices {
    sample_rate: f32,
    ring: Vec<f32>,
    head: usize,
    noise: u32,
    env: f32,

    bio: Shifter,
    bio_low: f32,
    bio_nose: Band,
    bio_air: f32,

    hold: f32,
    held: f32,
    comb: Vec<f32>,
    comb_at: usize,
    spell_env: f32,
    spell_left: u32,

    talk_voice: [Band; TALK_BANDS],
    talk_carrier: [Band; TALK_BANDS],
    talk_env: [f32; TALK_BANDS],
    talk_phase: f32,
    talk_low: [f32; 2],
    talk_body: Band,

    choir: [Shifter; 2],
    drift: [f32; 2],
    drift_to: [f32; 2],
    drift_left: u32,
}

impl Voices {
    pub(super) fn new(sample_rate: f32) -> Self {
        let size = (sample_rate * 0.25) as usize + 8;
        Self {
            sample_rate,
            ring: vec![0.0; size],
            head: 0,
            noise: 0x2545_f491,
            env: 0.0,
            bio: Shifter::new(),
            bio_low: 0.0,
            bio_nose: Band::default(),
            bio_air: 0.0,
            hold: 0.0,
            held: 0.0,
            comb: vec![0.0; (sample_rate / 180.0) as usize + 1],
            comb_at: 0,
            spell_env: 0.0,
            spell_left: 0,
            talk_voice: [Band::default(); TALK_BANDS],
            talk_carrier: [Band::default(); TALK_BANDS],
            talk_env: [0.0; TALK_BANDS],
            talk_phase: 0.0,
            talk_low: [0.0; 2],
            talk_body: Band::default(),
            choir: [Shifter::new(), Shifter::new()],
            drift: [0.0; 2],
            drift_to: [0.0; 2],
            drift_left: 0,
        }
    }

    pub(super) fn refresh(&mut self, p: &[f32; PARAMS], sample_rate: f32) {
        self.bio_nose.retune(1100.0, 4.0, sample_rate);
        self.talk_body.retune(550.0, 1.2, sample_rate);
        // Formant: the talkbox's mouth -12..12 semitones from the voice's.
        let shift = (p[TALK_FORMANT] * 2.0 - 1.0).exp2();
        for i in 0..TALK_BANDS {
            let hz = 200.0 * 25.0_f32.powf(i as f32 / (TALK_BANDS - 1) as f32);
            self.talk_voice[i].retune(hz, 6.0, sample_rate);
            self.talk_carrier[i].retune(hz * shift, 6.0, sample_rate);
        }
    }

    fn random(&mut self) -> f32 {
        self.noise ^= self.noise << 13;
        self.noise ^= self.noise >> 17;
        self.noise ^= self.noise << 5;
        self.noise as f32 / u32::MAX as f32 - 0.5
    }

    /// The sum of the engines that are on, and the loudest one's level.
    pub(super) fn process(
        &mut self,
        p: &[f32; PARAMS],
        voice: f32,
        note: f32,
        voiced: f32,
    ) -> ([f32; 2], f32) {
        self.head = (self.head + 1) % self.ring.len();
        self.ring[self.head] = voice;
        let fall = (-1.0 / (0.02 * self.sample_rate)).exp();
        self.env = flush(voice.abs().max(self.env * fall));
        // The sung period; 5 ms grains on unvoiced sounds.
        let hz = if voiced > 0.0 { voiced } else { 200.0 };
        let period = (self.sample_rate / hz.clamp(60.0, 1500.0)).max(8.0);
        let mut sum = [0.0; 2];
        let mut level = 0.0_f32;
        let mut add = |out: [f32; 2], amount: f32| {
            sum = [sum[0] + amount * out[0], sum[1] + amount * out[1]];
            level = level.max(amount);
        };
        if p[BIO] >= 0.5 {
            let v = self.bio(p, voice, period);
            add([v, v], p[BIO_LEVEL]);
        }
        if p[DIGI] >= 0.5 {
            let v = self.digital(p, voice);
            add([v, v], p[DIGI_LEVEL]);
        }
        if p[TALK] >= 0.5 {
            let v = self.talkbox(p, voice, note);
            add([v, v], p[TALK_LEVEL]);
        }
        if p[CHOIR] >= 0.5 {
            let v = self.choir(p, period);
            add(v, p[CHOIR_LEVEL]);
        }
        (sum, level)
    }

    fn bio(&mut self, p: &[f32; PARAMS], voice: f32, period: f32) -> f32 {
        // Shift: the throat's size, -7..7 semitones of formants.
        let formant = ((p[BIO_SHIFT] - 0.5) * 14.0 / 12.0).exp2();
        let body = match p[BIO_SHIFT] == 0.5 {
            true => voice,
            false => self.bio.run(&self.ring, self.head, period, 1.0, formant),
        };
        let step = (TAU * 2500.0 / self.sample_rate).min(1.0);
        self.bio_low = flush(self.bio_low + (body - self.bio_low) * step);
        // Clarity: -100..+200 % of what is above 2.5 kHz added back.
        let clarity = (p[BIO_CLARITY] - 0.5) * if p[BIO_CLARITY] > 0.5 { 4.0 } else { 2.0 };
        let bright = body + clarity * (body - self.bio_low);
        let nasal = self.bio_nose.run(body) * 2.5 * p[BIO_NASAL];
        let noise = self.random();
        self.bio_air += (noise - self.bio_air) * (TAU * 3000.0 / self.sample_rate).min(1.0);
        let breath = (noise - self.bio_air) * self.env * 1.5 * p[BIO_BREATH];
        bright * (1.0 - 0.4 * p[BIO_NASAL]) + nasal + breath
    }

    fn digital(&mut self, p: &[f32; PARAMS], voice: f32) -> f32 {
        // Bytes: a sample rate from the full one down to 2 kHz.
        let step = (2000.0 / self.sample_rate).powf(p[DIGI_BYTES]);
        self.hold += step;
        if self.hold >= 1.0 {
            self.hold -= 1.0;
            // Bits: 12 bits down to 3.
            let steps = (11.0 - 9.0 * p[DIGI_BITS]).exp2();
            self.held = (voice * steps).round() / steps;
        }
        // Bats: a metallic comb.
        let echo = self.comb[self.comb_at];
        let out = self.held + 0.85 * p[DIGI_BATS] * echo;
        self.comb[self.comb_at] = flush(out);
        self.comb_at = (self.comb_at + 1) % self.comb.len();
        // Spell: the loudness in steps of up to 60 ms, like a talking toy.
        if self.spell_left == 0 {
            self.spell_left = (0.06 * p[DIGI_SPELL] * self.sample_rate) as u32;
            self.spell_env = self.env;
        } else {
            self.spell_left -= 1;
        }
        let stepped = match p[DIGI_SPELL] > 0.0 && self.env > 1e-4 {
            true => (self.spell_env / self.env).min(4.0),
            false => 1.0,
        };
        out * stepped * (1.0 - 0.5 * p[DIGI_BATS])
    }

    fn talkbox(&mut self, p: &[f32; PARAMS], voice: f32, note: f32) -> f32 {
        self.talk_phase = (self.talk_phase + note / self.sample_rate).fract();
        // A pulse-and-saw source through the tube's overdrive.
        let source = (self.talk_phase - 0.5) + 0.3 * if self.talk_phase < 0.2 { 0.8 } else { -0.2 };
        let gain = 1.0 + 15.0 * p[TALK_DRIVE] * p[TALK_DRIVE];
        let driven = (source * gain).tanh() / gain.tanh() * 0.5;
        // Speaker: a two-pole low pass from 1 to 9 kHz.
        let cut = (TAU * 1000.0 * 9.0_f32.powf(p[TALK_SPEAKER]) / self.sample_rate).min(1.0);
        self.talk_low[0] = flush(self.talk_low[0] + (driven - self.talk_low[0]) * cut);
        self.talk_low[1] = flush(self.talk_low[1] + (self.talk_low[0] - self.talk_low[1]) * cut);
        let carrier = self.talk_low[1];
        let mut out = 0.0;
        for i in 0..TALK_BANDS {
            let level = self.talk_voice[i].run(voice).abs();
            let speed = if level > self.talk_env[i] {
                200.0
            } else {
                40.0
            };
            self.talk_env[i] += (level - self.talk_env[i]) * (speed / self.sample_rate).min(1.0);
            self.talk_env[i] = flush(self.talk_env[i]);
            out += self.talk_carrier[i].run(carrier) * self.talk_env[i];
        }
        out *= 7.0;
        // Classic: the tube's low-mid honk.
        out + self.talk_body.run(out) * 1.5 * p[TALK_CLASSIC]
    }

    fn choir(&mut self, p: &[f32; PARAMS], period: f32) -> [f32; 2] {
        if self.drift_left == 0 {
            self.drift_left = (0.12 * self.sample_rate) as u32;
            self.drift_to = [self.random(), self.random()];
        }
        self.drift_left -= 1;
        let formant = ((p[CHOIR_FORMANT] - 0.5) * 14.0 / 12.0).exp2();
        let mut out = [0.0; 2];
        for (i, side) in [1.0_f32, -1.0].into_iter().enumerate() {
            self.drift[i] += (self.drift_to[i] - self.drift[i]) * (8.0 / self.sample_rate);
            // Character: up to 35 cents apart; Humanize: up to 25 cents of wander.
            let cents = side * 35.0 * p[CHOIR_CHARACTER] + 50.0 * p[CHOIR_HUMANIZE] * self.drift[i];
            let pitch = (cents / 1200.0).exp2();
            out[i] = self.choir[i].run(&self.ring, self.head, period, pitch, formant);
        }
        out
    }

    pub(super) fn reset(&mut self) {
        self.ring.fill(0.0);
        self.comb.fill(0.0);
        (
            self.head,
            self.comb_at,
            self.env,
            self.bio_low,
            self.bio_air,
        ) = (0, 0, 0.0, 0.0, 0.0);
        (self.hold, self.held, self.spell_env, self.spell_left) = (0.0, 0.0, 0.0, 0);
        self.bio = Shifter::new();
        self.choir = [Shifter::new(), Shifter::new()];
        (self.drift, self.drift_to, self.drift_left) = ([0.0; 2], [0.0; 2], 0);
        (self.talk_env, self.talk_phase, self.talk_low) = ([0.0; TALK_BANDS], 0.0, [0.0; 2]);
        for band in self
            .talk_voice
            .iter_mut()
            .chain(&mut self.talk_carrier)
            .chain([&mut self.bio_nose, &mut self.talk_body])
        {
            (band.z1, band.z2) = (0.0, 0.0);
        }
    }
}
