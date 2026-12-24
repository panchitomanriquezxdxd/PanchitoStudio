//! PitcherSynth ([`honeydew_audio::pitcher_synth`]): its params and value texts, in the engine's order.

use honeydew_audio::pitcher_synth::{
    self as p, CORRECTION, DEFAULTS, KEY, LEVEL, MIX, PARAMS, SCALE, SHIFT, SPEED, STRENGTH,
    VINTAGE, VOCODER,
};

use super::{Display, ModuleSpec, ParamSpec as P};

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
    s[SPEED] = P::cont(
        "Speed",
        DEFAULTS[SPEED],
        Display::linear(0.0, 100.0, 0, " %"),
    );
    s[STRENGTH] = P::cont(
        "Strength",
        DEFAULTS[STRENGTH],
        Display::linear(0.0, 100.0, 0, " %"),
    );
    s[VOCODER] = P::toggle("Vocoder", DEFAULTS[VOCODER]);
    s[SHIFT] = P::cont(
        "Shift",
        DEFAULTS[SHIFT],
        Display::linear(-12.0, 12.0, 0, " st"),
    );
    s[VINTAGE] = P::cont(
        "Vintage",
        DEFAULTS[VINTAGE],
        Display::linear(0.0, 100.0, 0, " %"),
    );
    s[LEVEL] = P::cont(
        "Level",
        DEFAULTS[LEVEL],
        Display::linear(0.0, 100.0, 0, " %"),
    );
    s[MIX] = P::cont("Mix", DEFAULTS[MIX], Display::linear(0.0, 100.0, 0, " %"));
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
