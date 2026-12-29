//! PitcherSynth's panel, everything on one screen: the five voice engines on top, then pitch, a level display and the
//! output, then the effects. Each section is a framed card in its own colour, dimmed while it is off.

use eframe::egui::{Color32, Id, Pos2, Rect, Shape, Stroke, StrokeKind, Ui, vec2};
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

/// A framed section: its number (the leaves' `#n` / 100), colour and on/off param.
struct Section {
    number: u32,
    rgb: (u8, u8, u8),
    switch: Option<usize>,
}

const fn section(number: u32, rgb: (u8, u8, u8), switch: Option<usize>) -> Section {
    Section {
        number,
        rgb,
        switch,
    }
}

const BIO_C: (u8, u8, u8) = (240, 165, 50);
const VOC_C: (u8, u8, u8) = (232, 105, 75);
const DIGI_C: (u8, u8, u8) = (60, 175, 190);
const TALK_C: (u8, u8, u8) = (125, 120, 230);
const CHOIR_C: (u8, u8, u8) = (215, 90, 165);
const PITCH_C: (u8, u8, u8) = (110, 190, 110);
const FX_C: (u8, u8, u8) = (130, 165, 205);

const SECTIONS: [Section; 15] = [
    section(1, BIO_C, Some(BIO)),
    section(2, VOC_C, Some(VOCODER)),
    section(3, DIGI_C, Some(DIGI)),
    section(4, TALK_C, Some(TALK)),
    section(5, CHOIR_C, Some(CHOIR)),
    section(6, PITCH_C, Some(CORRECTION)),
    section(7, PITCH_C, None),
    section(8, FX_C, None),
    section(9, FX_C, Some(DIST)),
    section(10, FX_C, Some(FILTER)),
    section(11, FX_C, Some(CAB)),
    section(12, FX_C, Some(SHRED)),
    section(13, FX_C, Some(CHORUS)),
    section(14, FX_C, Some(DELAY)),
    section(15, FX_C, Some(RING)),
];

fn ink((r, g, b): (u8, u8, u8)) -> Ink {
    Ink::Rgb(r, g, b)
}

/// A section's header switch.
fn switch(id: u32, name: &'static str, p: usize, color: (u8, u8, u8)) -> Part {
    toggle_right(id, name).p(p).ink(ink(color)).h(Size::U(1.25))
}

/// A row of knobs, in a section's colour.
fn knobs<const N: usize>(parts: [Part; N], color: (u8, u8, u8)) -> Part {
    hstack(parts.map(|part| part.ink(ink(color))))
}

/// The space between cards.
fn card(part: Part) -> Part {
    part.margins(0.15, 0.12, 0.15, 0.12)
}

/// One voice engine: its switch, two rows of knobs and its level.
fn engine(
    number: u32,
    name: &'static str,
    p: usize,
    color: (u8, u8, u8),
    top: Part,
    bottom: Part,
    level: usize,
) -> Part {
    let id = number * 100;
    card(vstack([
        switch(id, name, p, color),
        top,
        bottom,
        h_slider(id + 9, "Level")
            .p(level)
            .ink(ink(color))
            .h(Size::U(1.25)),
    ]))
}

fn engines() -> Part {
    let gap = |id| spacer(id);
    hstack([
        engine(
            1,
            "Bio",
            BIO,
            BIO_C,
            knobs(
                [
                    knob(101, "Clarity").p(BIO_CLARITY),
                    knob(102, "Shift").p(BIO_SHIFT),
                ],
                BIO_C,
            ),
            knobs(
                [
                    knob(103, "Nasal").p(BIO_NASAL),
                    knob(104, "Breath").p(BIO_BREATH),
                ],
                BIO_C,
            ),
            BIO_LEVEL,
        ),
        engine(
            2,
            "Vocoder",
            VOCODER,
            VOC_C,
            knobs(
                [knob(201, "Vintage").p(VINTAGE), knob(202, "Shift").p(SHIFT)],
                VOC_C,
            ),
            hstack([knob(203, "Size").p(VOC_SIZE).ink(ink(VOC_C)), gap(204)]),
            LEVEL,
        ),
        engine(
            3,
            "Digital",
            DIGI,
            DIGI_C,
            knobs(
                [
                    knob(301, "Bits").p(DIGI_BITS),
                    knob(302, "Bytes").p(DIGI_BYTES),
                ],
                DIGI_C,
            ),
            knobs(
                [
                    knob(303, "Bats").p(DIGI_BATS),
                    knob(304, "Spell").p(DIGI_SPELL),
                ],
                DIGI_C,
            ),
            DIGI_LEVEL,
        ),
        engine(
            4,
            "Talkbox",
            TALK,
            TALK_C,
            knobs(
                [
                    knob(401, "Drive").p(TALK_DRIVE),
                    knob(402, "Speaker").p(TALK_SPEAKER),
                ],
                TALK_C,
            ),
            knobs(
                [
                    knob(403, "Formant").p(TALK_FORMANT),
                    knob(404, "Classic").p(TALK_CLASSIC),
                ],
                TALK_C,
            ),
            TALK_LEVEL,
        ),
        engine(
            5,
            "Choir",
            CHOIR,
            CHOIR_C,
            knobs(
                [
                    knob(501, "Formant").p(CHOIR_FORMANT),
                    knob(502, "Character").p(CHOIR_CHARACTER),
                ],
                CHOIR_C,
            ),
            hstack([
                knob(503, "Humanize").p(CHOIR_HUMANIZE).ink(ink(CHOIR_C)),
                gap(504),
            ]),
            CHOIR_LEVEL,
        ),
    ])
    .h(Size::U(7.3))
}

fn note(id: u32, name: &'static str, p: usize) -> Part {
    text_toggle(id, name).p(p).ink(ink(PITCH_C))
}

fn pitch() -> Part {
    card(vstack([
        switch(600, "Correction", CORRECTION, PITCH_C),
        hstack([
            spinner(601, "Key").p(KEY).ink(ink(PITCH_C)),
            spinner(602, "Scale").p(SCALE).ink(ink(PITCH_C)),
            spinner(603, "Register").p(REGISTER).ink(ink(PITCH_C)),
        ]),
        knobs(
            [
                knob(604, "Speed").p(SPEED),
                knob(605, "Strength").p(STRENGTH),
                knob(606, "Voice").p(VOICE_LEVEL),
            ],
            PITCH_C,
        ),
        switch(607, "Custom notes", CUSTOM, PITCH_C),
    ]))
    .w(Size::Flex(1.15))
}

/// The level display, with the note buttons under it while the notes are picked by hand.
fn centre() -> Part {
    let custom = Show::Item(CUSTOM, 1);
    card(vstack([
        display(700).draw(rings),
        hstack([
            note(701, "C", NOTE_C),
            note(702, "C#", NOTE_CS),
            note(703, "D", NOTE_D),
            note(704, "D#", NOTE_DS),
            note(705, "E", NOTE_E),
            note(706, "F", NOTE_F),
        ])
        .h(Size::U(1.25))
        .show(custom),
        hstack([
            note(707, "F#", NOTE_FS),
            note(708, "G", NOTE_G),
            note(709, "G#", NOTE_GS),
            note(710, "A", NOTE_A),
            note(711, "A#", NOTE_AS),
            note(712, "B", NOTE_B),
        ])
        .h(Size::U(1.25))
        .show(custom),
    ]))
}

fn output() -> Part {
    card(hstack([
        v_slider(801, "Mix").p(MIX).w(Size::Flex(0.6)),
        vstack([
            hstack([knob(802, "Gate").p(GATE), knob(803, "Pan").p(PAN)]),
            hstack([knob(804, "Width").p(WIDTH), knob(805, "Level").p(OUTPUT)]),
        ])
        .w(Size::Flex(1.6)),
    ]))
    .w(Size::Flex(0.95))
}

/// One effect: its switch over two rows of controls.
fn effect(number: u32, name: &'static str, p: usize, top: [Part; 3], bottom: [Part; 3]) -> Part {
    card(vstack([
        switch(number * 100, name, p, FX_C),
        knobs(top, FX_C),
        knobs(bottom, FX_C),
    ]))
}

fn effects_top() -> Part {
    hstack([
        effect(
            9,
            "Distort",
            DIST,
            [
                knob(901, "Drive").p(DIST_DRIVE),
                knob(902, "Tone").p(DIST_TONE),
                spacer(903),
            ],
            [
                spinner(904, "Type").p(DIST_TYPE),
                knob(905, "Mix").p(DIST_MIX),
                spacer(906),
            ],
        ),
        effect(
            10,
            "Filter",
            FILTER,
            [
                knob(1001, "Freq").p(FILTER_FREQ),
                knob(1002, "Res").p(FILTER_RES),
                spacer(1003),
            ],
            [
                spinner(1004, "Type").p(FILTER_TYPE),
                knob(1005, "Mix").p(FILTER_MIX),
                spacer(1006),
            ],
        ),
        effect(
            11,
            "Transform",
            CAB,
            [
                spinner(1101, "Box").p(CAB_TYPE),
                knob(1102, "Width").p(CAB_WIDTH),
                spacer(1103),
            ],
            [knob(1104, "Mix").p(CAB_MIX), spacer(1105), spacer(1106)],
        ),
        effect(
            12,
            "Shred",
            SHRED,
            [
                knob(1201, "Length").p(SHRED_LENGTH),
                knob(1202, "Seq").p(SHRED_SEQ),
                knob(1203, "Mix").p(SHRED_MIX),
            ],
            [
                spinner(1204, "Rate").p(SHRED_RATE),
                spinner(1205, "Pattern").p(SHRED_PATTERN),
                spacer(1206),
            ],
        ),
    ])
    .h(Size::U(6.8))
}

fn effects_bottom() -> Part {
    hstack([
        effect(
            13,
            "Chorus",
            CHORUS,
            [
                knob(1301, "Depth").p(CHORUS_DEPTH),
                knob(1302, "Rate").p(CHORUS_RATE),
                knob(1303, "Width").p(CHORUS_WIDTH),
            ],
            [knob(1304, "Mix").p(CHORUS_MIX), spacer(1305), spacer(1306)],
        ),
        effect(
            14,
            "Delay",
            DELAY,
            [
                knob(1401, "Time 1/8 dot")
                    .p(DELAY_TIME)
                    .label_fn(delay_time),
                knob(1402, "Fdbk").p(DELAY_FEEDBACK),
                knob(1403, "Width").p(DELAY_WIDTH),
            ],
            [
                knob(1404, "Mix").p(DELAY_MIX),
                toggle(1405, "Sync").p(DELAY_SYNC),
                spacer(1406),
            ],
        ),
        effect(
            15,
            "Ring Mod",
            RING,
            [
                knob(1501, "Freq").p(RING_FREQ),
                knob(1502, "LFO").p(RING_LFO),
                knob(1503, "Depth").p(RING_DEPTH),
            ],
            [
                knob(1504, "Mix").p(RING_MIX),
                toggle(1505, "Sync").p(RING_SYNC),
                spacer(1506),
            ],
        ),
    ])
    .h(Size::U(6.8))
}

pub(in crate::panels) fn panel() -> Panel {
    Panel::new(vstack([
        engines(),
        hstack([pitch(), centre(), output()]).h(Size::U(7.4)),
        effects_top(),
        effects_bottom(),
    ]))
    .underlay(frames)
    .overlay(dim)
}

/// The rect around section `number`'s controls.
fn around(drawn: &[(u32, Rect)], number: u32) -> Option<Rect> {
    drawn
        .iter()
        .filter(|(id, _)| id / 100 == number)
        .map(|&(_, rect)| rect)
        .reduce(Rect::union)
}

fn is_off(module: &ModuleInstance, section: &Section) -> bool {
    section
        .switch
        .is_some_and(|p| module.params.get(p).is_some_and(|&v| v < 0.5))
}

/// Each section's card, under its controls: outlined in its colour while it is on.
fn frames(
    ui: &Ui,
    cx: &UiCtx,
    module: &ModuleInstance,
    _: &PanelState,
    drawn: &[(u32, Rect)],
    _: Rect,
    _: Color32,
) {
    let colors = &cx.theme.colors;
    for section in &SECTIONS {
        let Some(rect) = around(drawn, section.number) else {
            continue;
        };
        let (r, g, b) = section.rgb;
        let stroke = if is_off(module, section) {
            colors.background.to_color32()
        } else {
            Color32::from_rgb(r, g, b).gamma_multiply(0.7)
        };
        ui.painter().rect(
            rect,
            cx.m.u(0.3),
            colors.control_fill.to_color32().gamma_multiply(0.45),
            Stroke::new(1.5_f32, stroke),
            StrokeKind::Outside,
        );
    }
}

/// Greys a switched-off section under its switch. Only paint: its controls still take input.
fn dim(
    ui: &Ui,
    cx: &UiCtx,
    module: &ModuleInstance,
    _: &PanelState,
    drawn: &[(u32, Rect)],
    _: Rect,
    _: Color32,
) {
    let veil = cx
        .theme
        .colors
        .module_fill
        .to_color32()
        .gamma_multiply(0.55);
    // Custom notes' own switch and the Correction card stay readable.
    for section in SECTIONS
        .iter()
        .filter(|s| s.number != 6 && is_off(module, s))
    {
        if let Some(mut rect) = around(drawn, section.number) {
            rect.min.y += cx.m.u(1.25);
            ui.painter().rect_filled(rect, cx.m.u(0.3), veil);
        }
    }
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

/// Concentric wavy rings that swell with the module's output, in the colours of the engines that are on.
fn rings(
    ui: &mut Ui,
    _: &UiCtx,
    _: Id,
    rect: Rect,
    module: &mut ModuleInstance,
    _: &mut PanelState,
    color: Color32,
) -> Vec<usize> {
    let meter = super::leveller::live_meter(ui, module.instance_id);
    let level = meter.map_or(0.0, |m| m.peak_left.max(m.peak_right).min(1.0).sqrt());
    let time = ui.input(|i| i.time) as f32;
    let radius = 0.42 * rect.width().min(rect.height());
    let mut colors: Vec<Color32> = SECTIONS[..5]
        .iter()
        .filter(|s| !is_off(module, s))
        .map(|s| Color32::from_rgb(s.rgb.0, s.rgb.1, s.rgb.2))
        .collect();
    if colors.is_empty() {
        colors.push(color);
    }
    for ring in 0..10 {
        let depth = ring as f32 / 9.0;
        let points: Vec<Pos2> = (0..72)
            .map(|i| {
                let a = i as f32 / 72.0 * std::f32::consts::TAU;
                let wave = (3.0 * a + 2.0 * time).sin() + 0.6 * (7.0 * a - 3.0 * time).sin();
                let r = radius * (0.35 + 0.5 * depth) * (1.0 + level * (0.25 + 0.12 * wave));
                rect.center() + r * vec2(a.cos(), a.sin())
            })
            .collect();
        let tint = colors[ring * colors.len() / 10];
        let stroke = Stroke::new(1.0_f32, tint.gamma_multiply(0.3 + 0.7 * depth));
        ui.painter().add(Shape::closed_line(points, stroke));
    }
    Vec::new()
}
