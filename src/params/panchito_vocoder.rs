//! Panchito Vocoder ([`honeydew_audio::panchito_vocoder`]): its params, in the engine's order.

use honeydew_audio::panchito_vocoder::{
    self as p, ATTACK, BANDS, CARRIER, DEFAULTS, FORMANT, FREEZE, HIGH, HOLD, LOW, MID, NOISE,
    PARAMS, RELEASE, UNISON, VOICE, WET, WIDTH,
};

use super::{Display, ModuleSpec, ParamSpec as P};

static PARAM_SPECS: [P; PARAMS] = {
    let mut s = [P::ENABLE; PARAMS];
    s[WET] = P::cont("Wet", DEFAULTS[WET], Display::linear(0.0, 100.0, 0, " %"));
    s[VOICE] = P::cont(
        "Voice",
        DEFAULTS[VOICE],
        Display::linear(0.0, 100.0, 0, " %"),
    );
    s[CARRIER] = P::cont(
        "Carrier",
        DEFAULTS[CARRIER],
        Display::linear(0.0, 100.0, 0, " %"),
    );
    s[NOISE] = P::cont(
        "Noise",
        DEFAULTS[NOISE],
        Display::linear(0.0, 100.0, 0, " %"),
    );
    s[ATTACK] = P::cont(
        "Attack",
        DEFAULTS[ATTACK],
        Display::linear(0.0, 100.0, 0, " %"),
    );
    s[RELEASE] = P::cont(
        "Release",
        DEFAULTS[RELEASE],
        Display::linear(0.0, 100.0, 0, " %"),
    );
    s[HOLD] = P::cont(
        "Hold",
        DEFAULTS[HOLD],
        Display::linear(0.0, 200.0, 0, " ms"),
    );
    s[FREEZE] = P::toggle("Freeze", DEFAULTS[FREEZE]);
    s[BANDS] = P::menu("Bands", DEFAULTS[BANDS], &["8", "16", "24", "32", "40"]);
    s[WIDTH] = P::cont(
        "Width",
        DEFAULTS[WIDTH],
        Display::linear(0.0, 100.0, 0, " %"),
    );
    s[FORMANT] = P::cont(
        "Formant",
        DEFAULTS[FORMANT],
        Display::linear(-12.0, 12.0, 0, " st"),
    );
    s[UNISON] = P::cont(
        "Unison",
        DEFAULTS[UNISON],
        Display::linear(0.0, 100.0, 0, " %"),
    );
    s[LOW] = P::cont("Low", DEFAULTS[LOW], Display::linear(-12.0, 12.0, 0, " dB"));
    s[MID] = P::cont("Mid", DEFAULTS[MID], Display::linear(-12.0, 12.0, 0, " dB"));
    s[HIGH] = P::cont(
        "High",
        DEFAULTS[HIGH],
        Display::linear(-12.0, 12.0, 0, " dB"),
    );
    s
};

/// The module. Not in [`super::modules`]: that is FL Studio Mobile's effects.
pub static MODULE: ModuleSpec = ModuleSpec::effect(
    p::PANCHITO_VOCODER,
    "Panchito Vocoder",
    "Panchito Vocoder",
    false,
    &PARAM_SPECS,
    &[],
);
