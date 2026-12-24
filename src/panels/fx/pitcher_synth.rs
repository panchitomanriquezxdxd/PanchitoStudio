//! PitcherSynth's panel: correction on top, vocoder below.

use honeydew_audio::pitcher_synth::{
    CORRECTION, KEY, LEVEL, MIX, SCALE, SHIFT, SPEED, STRENGTH, VINTAGE, VOCODER,
};

use crate::panels::build::*;

pub(in crate::panels) fn panel() -> Panel {
    Panel::new(vstack([
        hstack([
            toggle(1, "Correction").p(CORRECTION),
            spinner(2, "Key").p(KEY),
            spinner(3, "Scale").p(SCALE),
            knob(4, "Speed").p(SPEED),
            knob(5, "Strength").p(STRENGTH),
        ]),
        hstack([
            toggle(6, "Vocoder").p(VOCODER),
            knob(7, "Shift").p(SHIFT),
            knob(8, "Vintage").p(VINTAGE),
            knob(9, "Level").p(LEVEL),
            knob(10, "Mix").p(MIX),
        ]),
    ]))
}
