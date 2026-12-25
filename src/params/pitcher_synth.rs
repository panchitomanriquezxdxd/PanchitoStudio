//! PitcherSynth ([`honeydew_audio::pitcher_synth`]): its params and value texts, in the engine's order.

use honeydew_audio::pitcher_synth::{
    self as p, BIO, BIO_BREATH, BIO_CLARITY, BIO_LEVEL, BIO_NASAL, BIO_SHIFT, CAB, CAB_MIX,
    CAB_TYPE, CAB_WIDTH, CHOIR, CHOIR_CHARACTER, CHOIR_FORMANT, CHOIR_HUMANIZE, CHOIR_LEVEL,
    CHORUS, CHORUS_DEPTH, CHORUS_MIX, CHORUS_RATE, CHORUS_WIDTH, CORRECTION, CUSTOM, DEFAULTS,
    DELAY, DELAY_FEEDBACK, DELAY_MIX, DELAY_SYNC, DELAY_TIME, DELAY_WIDTH, DIGI, DIGI_BATS,
    DIGI_BITS, DIGI_BYTES, DIGI_LEVEL, DIGI_SPELL, DIST, DIST_DRIVE, DIST_MIX, DIST_TONE,
    DIST_TYPE, FILTER, FILTER_FREQ, FILTER_MIX, FILTER_RES, FILTER_TYPE, GATE, KEY, LEVEL, MIX,
    NOTE_A, NOTE_AS, NOTE_B, NOTE_C, NOTE_CS, NOTE_D, NOTE_DS, NOTE_E, NOTE_F, NOTE_FS, NOTE_G,
    NOTE_GS, OUTPUT, PAN, PARAMS, REGISTER, RING, RING_DEPTH, RING_FREQ, RING_LFO, RING_MIX,
    RING_SYNC, SCALE, SHIFT, SHRED, SHRED_LENGTH, SHRED_MIX, SHRED_PATTERN, SHRED_RATE, SHRED_SEQ,
    SPEED, STRENGTH, TALK, TALK_CLASSIC, TALK_DRIVE, TALK_FORMANT, TALK_LEVEL, TALK_SPEAKER,
    VINTAGE, VOC_SIZE, VOCODER, VOICE_LEVEL, WIDTH,
};

use super::{Display, ModuleSpec, ParamSpec as P};

const fn percent(name: &'static str, index: usize) -> P {
    P::cont(name, DEFAULTS[index], Display::linear(0.0, 100.0, 0, " %"))
}

static PARAM_SPECS: [P; PARAMS] = {
    let mut s = [P::ENABLE; PARAMS];
    s[CORRECTION] = P::toggle("Correction", DEFAULTS[CORRECTION]);
    s[KEY] = P::menu(
        "Key",
        DEFAULTS[KEY],
        &[
            "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
        ],
    );
    s[SCALE] = P::menu("Scale", DEFAULTS[SCALE], &["Chromatic", "Major", "Minor"]);
    s[SPEED] = percent("Speed", SPEED);
    s[STRENGTH] = percent("Strength", STRENGTH);
    s[VOCODER] = P::toggle("Vocoder", DEFAULTS[VOCODER]);
    s[SHIFT] = P::cont(
        "Shift",
        DEFAULTS[SHIFT],
        Display::linear(-12.0, 12.0, 0, " st"),
    );
    s[VINTAGE] = percent("Vintage", VINTAGE);
    s[LEVEL] = percent("Level", LEVEL);
    s[MIX] = percent("Mix", MIX);
    s[BIO] = P::toggle("Bio", DEFAULTS[BIO]);
    s[BIO_CLARITY] = percent("Bio Clarity", BIO_CLARITY);
    s[BIO_SHIFT] = P::cont(
        "Bio Shift",
        DEFAULTS[BIO_SHIFT],
        Display::linear(-7.0, 7.0, 0, " st"),
    );
    s[BIO_NASAL] = percent("Bio Nasal", BIO_NASAL);
    s[BIO_BREATH] = percent("Bio Breath", BIO_BREATH);
    s[BIO_LEVEL] = percent("Bio Level", BIO_LEVEL);
    s[VOC_SIZE] = percent("Vocoder Size", VOC_SIZE);
    s[DIGI] = P::toggle("Digital", DEFAULTS[DIGI]);
    s[DIGI_BITS] = percent("Digital Bits", DIGI_BITS);
    s[DIGI_BYTES] = percent("Digital Bytes", DIGI_BYTES);
    s[DIGI_BATS] = percent("Digital Bats", DIGI_BATS);
    s[DIGI_SPELL] = percent("Digital Spell", DIGI_SPELL);
    s[DIGI_LEVEL] = percent("Digital Level", DIGI_LEVEL);
    s[TALK] = P::toggle("Talkbox", DEFAULTS[TALK]);
    s[TALK_DRIVE] = percent("Talkbox Drive", TALK_DRIVE);
    s[TALK_SPEAKER] = percent("Talkbox Speaker", TALK_SPEAKER);
    s[TALK_FORMANT] = P::cont(
        "Talkbox Formant",
        DEFAULTS[TALK_FORMANT],
        Display::linear(-12.0, 12.0, 0, " st"),
    );
    s[TALK_CLASSIC] = percent("Talkbox Classic", TALK_CLASSIC);
    s[TALK_LEVEL] = percent("Talkbox Level", TALK_LEVEL);
    s[CHOIR] = P::toggle("Choir", DEFAULTS[CHOIR]);
    s[CHOIR_FORMANT] = P::cont(
        "Choir Formant",
        DEFAULTS[CHOIR_FORMANT],
        Display::linear(-7.0, 7.0, 0, " st"),
    );
    s[CHOIR_CHARACTER] = percent("Choir Character", CHOIR_CHARACTER);
    s[CHOIR_HUMANIZE] = percent("Choir Humanize", CHOIR_HUMANIZE);
    s[CHOIR_LEVEL] = percent("Choir Level", CHOIR_LEVEL);
    s[REGISTER] = P::menu("Register", DEFAULTS[REGISTER], &["Low", "Mid", "High"]);
    s[VOICE_LEVEL] = percent("Voice Level", VOICE_LEVEL);
    s[CUSTOM] = P::toggle("Custom Notes", DEFAULTS[CUSTOM]);
    s[NOTE_C] = P::toggle("Note C", DEFAULTS[NOTE_C]);
    s[NOTE_CS] = P::toggle("Note C#", DEFAULTS[NOTE_CS]);
    s[NOTE_D] = P::toggle("Note D", DEFAULTS[NOTE_D]);
    s[NOTE_DS] = P::toggle("Note D#", DEFAULTS[NOTE_DS]);
    s[NOTE_E] = P::toggle("Note E", DEFAULTS[NOTE_E]);
    s[NOTE_F] = P::toggle("Note F", DEFAULTS[NOTE_F]);
    s[NOTE_FS] = P::toggle("Note F#", DEFAULTS[NOTE_FS]);
    s[NOTE_G] = P::toggle("Note G", DEFAULTS[NOTE_G]);
    s[NOTE_GS] = P::toggle("Note G#", DEFAULTS[NOTE_GS]);
    s[NOTE_A] = P::toggle("Note A", DEFAULTS[NOTE_A]);
    s[NOTE_AS] = P::toggle("Note A#", DEFAULTS[NOTE_AS]);
    s[NOTE_B] = P::toggle("Note B", DEFAULTS[NOTE_B]);
    s[GATE] = percent("Gate", GATE);
    s[PAN] = P::cont(
        "Pan",
        DEFAULTS[PAN],
        Display::linear(-100.0, 100.0, 0, " %"),
    );
    s[WIDTH] = P::cont(
        "Width",
        DEFAULTS[WIDTH],
        Display::linear(0.0, 200.0, 0, " %"),
    );
    s[OUTPUT] = P::cont(
        "Output",
        DEFAULTS[OUTPUT],
        Display::linear(-18.0, 18.0, 0, " dB"),
    );
    s[DIST] = P::toggle("Distort", DEFAULTS[DIST]);
    s[DIST_DRIVE] = percent("Distort Drive", DIST_DRIVE);
    s[DIST_TONE] = percent("Distort Tone", DIST_TONE);
    s[DIST_TYPE] = P::menu(
        "Distort Type",
        DEFAULTS[DIST_TYPE],
        &["Warm", "Hard", "Fold", "Crush"],
    );
    s[DIST_MIX] = percent("Distort Mix", DIST_MIX);
    s[FILTER] = P::toggle("Filter", DEFAULTS[FILTER]);
    s[FILTER_FREQ] = percent("Filter Freq", FILTER_FREQ);
    s[FILTER_RES] = percent("Filter Res", FILTER_RES);
    s[FILTER_TYPE] = P::menu(
        "Filter Type",
        DEFAULTS[FILTER_TYPE],
        &["Low Pass", "High Pass", "Band Pass"],
    );
    s[FILTER_MIX] = percent("Filter Mix", FILTER_MIX);
    s[CAB] = P::toggle("Transform", DEFAULTS[CAB]);
    s[CAB_TYPE] = P::menu(
        "Transform Type",
        DEFAULTS[CAB_TYPE],
        &["Radio", "Phone", "Megaphone", "Amp", "Box"],
    );
    s[CAB_WIDTH] = percent("Transform Width", CAB_WIDTH);
    s[CAB_MIX] = percent("Transform Mix", CAB_MIX);
    s[SHRED] = P::toggle("Shred", DEFAULTS[SHRED]);
    s[SHRED_LENGTH] = percent("Shred Length", SHRED_LENGTH);
    s[SHRED_SEQ] = percent("Shred Seq", SHRED_SEQ);
    s[SHRED_RATE] = P::menu(
        "Shred Rate",
        DEFAULTS[SHRED_RATE],
        &["1/32", "1/16", "1/8", "1/4"],
    );
    s[SHRED_PATTERN] = P::menu("Shred Pattern", DEFAULTS[SHRED_PATTERN], &["A", "B", "C"]);
    s[SHRED_MIX] = percent("Shred Mix", SHRED_MIX);
    s[CHORUS] = P::toggle("Chorus", DEFAULTS[CHORUS]);
    s[CHORUS_DEPTH] = percent("Chorus Depth", CHORUS_DEPTH);
    s[CHORUS_RATE] = percent("Chorus Rate", CHORUS_RATE);
    s[CHORUS_WIDTH] = percent("Chorus Width", CHORUS_WIDTH);
    s[CHORUS_MIX] = percent("Chorus Mix", CHORUS_MIX);
    s[DELAY] = P::toggle("Delay", DEFAULTS[DELAY]);
    s[DELAY_SYNC] = P::toggle("Delay Sync", DEFAULTS[DELAY_SYNC]);
    s[DELAY_TIME] = percent("Delay Time", DELAY_TIME);
    s[DELAY_FEEDBACK] = percent("Delay Feedback", DELAY_FEEDBACK);
    s[DELAY_WIDTH] = percent("Delay Width", DELAY_WIDTH);
    s[DELAY_MIX] = percent("Delay Mix", DELAY_MIX);
    s[RING] = P::toggle("Ring Mod", DEFAULTS[RING]);
    s[RING_SYNC] = P::toggle("Ring Sync", DEFAULTS[RING_SYNC]);
    s[RING_FREQ] = percent("Ring Freq", RING_FREQ);
    s[RING_LFO] = percent("Ring LFO", RING_LFO);
    s[RING_DEPTH] = percent("Ring Depth", RING_DEPTH);
    s[RING_MIX] = percent("Ring Mix", RING_MIX);
    s
};

/// The module. Not in [`super::modules`]: that is FL Studio Mobile's effects.
pub static MODULE: ModuleSpec = ModuleSpec::effect(
    p::PITCHER_SYNTH,
    "PitcherSynth",
    "PitcherSynth",
    false,
    &PARAM_SPECS,
    &[],
);
