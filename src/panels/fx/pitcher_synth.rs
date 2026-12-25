//! PitcherSynth's panel: a page each for the voice engines, pitch, output and two of effects.

use eframe::egui::{Id, Pos2, Rect, Shape, Stroke, Ui, vec2};
use honeydew_audio::pitcher_synth::{
    BIO, BIO_BREATH, BIO_CLARITY, BIO_LEVEL, BIO_NASAL, BIO_SHIFT, CAB, CAB_MIX, CAB_TYPE,
    CAB_WIDTH, CHOIR, CHOIR_CHARACTER, CHOIR_FORMANT, CHOIR_HUMANIZE, CHOIR_LEVEL, CHORUS,
    CHORUS_DEPTH, CHORUS_MIX, CHORUS_RATE, CHORUS_WIDTH, CORRECTION, CUSTOM, DELAY, DELAY_FEEDBACK,
    DELAY_MIX, DELAY_SYNC, DELAY_TIME, DELAY_WIDTH, DIGI, DIGI_BATS, DIGI_BITS, DIGI_BYTES,
    DIGI_LEVEL, DIGI_SPELL, DIST, DIST_DRIVE, DIST_MIX, DIST_TONE, DIST_TYPE, FILTER, FILTER_FREQ,
    FILTER_MIX, FILTER_RES, FILTER_TYPE, GATE, KEY, LEVEL, MIX, NOTE_A, NOTE_AS, NOTE_B, NOTE_C,
    NOTE_CS, NOTE_D, NOTE_DS, NOTE_E, NOTE_F, NOTE_FS, NOTE_G, NOTE_GS, OUTPUT, PAN, REGISTER,
    RING, RING_DEPTH, RING_FREQ, RING_LFO, RING_MIX, RING_SYNC, SCALE, SHIFT, SHRED, SHRED_LENGTH,
    SHRED_MIX, SHRED_PATTERN, SHRED_RATE, SHRED_SEQ, SPEED, STRENGTH, TALK, TALK_CLASSIC,
    TALK_DRIVE, TALK_FORMANT, TALK_LEVEL, TALK_SPEAKER, VINTAGE, VOC_SIZE, VOCODER, VOICE_LEVEL,
    WIDTH,
};

use crate::panels::PanelState;
use crate::panels::build::*;
use crate::ui::UiCtx;

/// Pages `VOICES` (0), `PITCH` (1), `OUTPUT` (2), `FX 1` (3) and `FX 2` (4).
pub(in crate::panels) fn panel() -> Panel {
    Panel::new(vstack([
        tabs(1, "VOICES · PITCH · OUTPUT · FX 1 · FX 2").h(Size::U(1.25)),
        hstack([
            toggle(2, "Vocoder").p(VOCODER),
            knob(3, "Vintage").p(VINTAGE),
            knob(4, "Shift").p(SHIFT),
            knob(5, "Size").p(VOC_SIZE),
            knob(6, "Level").p(LEVEL),
        ])
        .show(Show::Tab(0)),
        hstack([
            toggle(7, "Bio").p(BIO),
            knob(8, "Clarity").p(BIO_CLARITY),
            knob(9, "Shift").p(BIO_SHIFT),
            knob(10, "Nasal").p(BIO_NASAL),
            knob(11, "Breath").p(BIO_BREATH),
            knob(12, "Level").p(BIO_LEVEL),
        ])
        .show(Show::Tab(0)),
        hstack([
            toggle(13, "Digital").p(DIGI),
            knob(14, "Bits").p(DIGI_BITS),
            knob(15, "Bytes").p(DIGI_BYTES),
            knob(16, "Bats").p(DIGI_BATS),
            knob(17, "Spell").p(DIGI_SPELL),
            knob(18, "Level").p(DIGI_LEVEL),
        ])
        .show(Show::Tab(0)),
        hstack([
            toggle(19, "Talkbox").p(TALK),
            knob(20, "Drive").p(TALK_DRIVE),
            knob(21, "Speaker").p(TALK_SPEAKER),
            knob(22, "Formant").p(TALK_FORMANT),
            knob(23, "Classic").p(TALK_CLASSIC),
            knob(24, "Level").p(TALK_LEVEL),
        ])
        .show(Show::Tab(0)),
        hstack([
            toggle(25, "Choir").p(CHOIR),
            knob(26, "Formant").p(CHOIR_FORMANT),
            knob(27, "Character").p(CHOIR_CHARACTER),
            knob(28, "Humanize").p(CHOIR_HUMANIZE),
            knob(29, "Level").p(CHOIR_LEVEL),
        ])
        .show(Show::Tab(0)),
        hstack([
            toggle(30, "Correction").p(CORRECTION),
            spinner(31, "Register").p(REGISTER),
            spinner(32, "Key").p(KEY),
            spinner(33, "Scale").p(SCALE),
        ])
        .show(Show::Tab(1)),
        hstack([
            knob(34, "Speed").p(SPEED),
            knob(35, "Strength").p(STRENGTH),
            knob(36, "Voice Level").p(VOICE_LEVEL),
            toggle(37, "Custom").p(CUSTOM),
        ])
        .show(Show::Tab(1)),
        hstack([
            toggle(38, "C").p(NOTE_C),
            toggle(39, "C#").p(NOTE_CS),
            toggle(40, "D").p(NOTE_D),
            toggle(41, "D#").p(NOTE_DS),
            toggle(42, "E").p(NOTE_E),
            toggle(43, "F").p(NOTE_F),
        ])
        .show(Show::Tab(1)),
        hstack([
            toggle(44, "F#").p(NOTE_FS),
            toggle(45, "G").p(NOTE_G),
            toggle(46, "G#").p(NOTE_GS),
            toggle(47, "A").p(NOTE_A),
            toggle(48, "A#").p(NOTE_AS),
            toggle(49, "B").p(NOTE_B),
        ])
        .show(Show::Tab(1)),
        display(50)
            .draw(rings)
            .h(Size::Flex(2.5))
            .show(Show::Tab(2)),
        hstack([
            knob(51, "Mix").p(MIX),
            knob(52, "Gate").p(GATE),
            knob(53, "Pan").p(PAN),
            knob(54, "Width").p(WIDTH),
            knob(55, "Level").p(OUTPUT),
        ])
        .show(Show::Tab(2)),
        hstack([
            toggle(56, "Distort").p(DIST),
            knob(57, "Drive").p(DIST_DRIVE),
            knob(58, "Tone").p(DIST_TONE),
            spinner(59, "Type").p(DIST_TYPE),
            knob(60, "Mix").p(DIST_MIX),
        ])
        .show(Show::Tab(3)),
        hstack([
            toggle(61, "Filter").p(FILTER),
            knob(62, "Freq").p(FILTER_FREQ),
            knob(63, "Res").p(FILTER_RES),
            spinner(64, "Type").p(FILTER_TYPE),
            knob(65, "Mix").p(FILTER_MIX),
        ])
        .show(Show::Tab(3)),
        hstack([
            toggle(66, "Transform").p(CAB),
            spinner(67, "Box").p(CAB_TYPE),
            knob(68, "Width").p(CAB_WIDTH),
            knob(69, "Mix").p(CAB_MIX),
        ])
        .show(Show::Tab(3)),
        hstack([
            toggle(70, "Shred").p(SHRED),
            knob(71, "Length").p(SHRED_LENGTH),
            knob(72, "Seq").p(SHRED_SEQ),
            spinner(73, "Rate").p(SHRED_RATE),
            spinner(74, "Pattern").p(SHRED_PATTERN),
            knob(75, "Mix").p(SHRED_MIX),
        ])
        .show(Show::Tab(3)),
        hstack([
            toggle(76, "Chorus").p(CHORUS),
            knob(77, "Depth").p(CHORUS_DEPTH),
            knob(78, "Rate").p(CHORUS_RATE),
            knob(79, "Width").p(CHORUS_WIDTH),
            knob(80, "Mix").p(CHORUS_MIX),
        ])
        .show(Show::Tab(4)),
        hstack([
            toggle(81, "Delay").p(DELAY),
            toggle(82, "Sync").p(DELAY_SYNC),
            knob(83, "Time 1/8 dot").p(DELAY_TIME).label_fn(delay_time),
            knob(84, "Feedback").p(DELAY_FEEDBACK),
            knob(85, "Width").p(DELAY_WIDTH),
            knob(86, "Mix").p(DELAY_MIX),
        ])
        .show(Show::Tab(4)),
        hstack([
            toggle(87, "Ring Mod").p(RING),
            toggle(88, "Sync").p(RING_SYNC),
            knob(89, "Freq").p(RING_FREQ),
            knob(90, "LFO").p(RING_LFO),
            knob(91, "Depth").p(RING_DEPTH),
            knob(92, "Mix").p(RING_MIX),
        ])
        .show(Show::Tab(4)),
    ]))
}

/// Delay's `Time` with the note value it picks while synced; free, the knob's own value is all there is.
fn delay_time(params: &[f32]) -> String {
    const NOTES: [&str; 6] = ["1/32", "1/16", "1/8", "1/8 dot", "1/4", "1/2"];
    if params[DELAY_SYNC] < 0.5 {
        return "Time".into();
    }
    format!(
        "Time {}",
        NOTES[(params[DELAY_TIME] * 5.0).round() as usize]
    )
}

/// Concentric wavy rings that swell with the module's output.
fn rings(
    ui: &mut Ui,
    _: &UiCtx,
    _: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    color: eframe::egui::Color32,
) -> Vec<usize> {
    let meter = super::leveller::live_meter(ui, module.instance_id);
    let level = meter.map_or(0.0, |m| m.peak_left.max(m.peak_right).min(1.0).sqrt());
    let time = ui.input(|i| i.time) as f32;
    let radius = 0.42 * rect.width().min(rect.height());
    for ring in 0..8 {
        let depth = ring as f32 / 7.0;
        let points: Vec<Pos2> = (0..72)
            .map(|i| {
                let a = i as f32 / 72.0 * std::f32::consts::TAU;
                let wave = (3.0 * a + 2.0 * time).sin() + 0.6 * (7.0 * a - 3.0 * time).sin();
                let r = radius * (0.45 + 0.4 * depth) * (1.0 + level * (0.25 + 0.12 * wave));
                rect.center() + r * vec2(a.cos(), a.sin())
            })
            .collect();
        let stroke = Stroke::new(1.0_f32, color.gamma_multiply(0.25 + 0.75 * depth));
        ui.painter().add(Shape::closed_line(points, stroke));
    }
    Vec::new()
}
