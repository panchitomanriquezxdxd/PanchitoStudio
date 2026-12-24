//! Panchito Vocoder's panel: mixer, envelope, bands and band gains, a row each.

use honeydew_audio::panchito_vocoder::{
    ATTACK, BANDS, CARRIER, FORMANT, FREEZE, HIGH, HOLD, LOW, MID, NOISE, RELEASE, UNISON, VOICE,
    WET, WIDTH,
};

use crate::panels::build::*;

pub(in crate::panels) fn panel() -> Panel {
    Panel::new(vstack([
        hstack([
            knob(1, "Wet").p(WET),
            knob(2, "Voice").p(VOICE),
            knob(3, "Carrier").p(CARRIER),
            knob(4, "Noise").p(NOISE),
        ]),
        hstack([
            knob(7, "Hold").p(HOLD),
            knob(5, "Attack").p(ATTACK),
            knob(6, "Release").p(RELEASE),
            toggle(8, "Freeze").p(FREEZE),
        ]),
        hstack([
            spinner(9, "Bands").p(BANDS),
            knob(10, "Width").p(WIDTH),
            knob(11, "Formant").p(FORMANT),
            knob(12, "Unison").p(UNISON),
        ]),
        hstack([
            knob(13, "Low").p(LOW),
            knob(14, "Mid").p(MID),
            knob(15, "High").p(HIGH),
        ]),
    ]))
}
