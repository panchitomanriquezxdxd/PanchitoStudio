use honeydew_audio::pitcher_synth::{DEFAULTS, MIX, PITCHER_SYNTH, PitcherSynthState};

#[test]
fn a_sung_note_comes_out_vocoded_bounded_and_dry_at_no_mix() {
    let voice = |i: usize| (i as f32 * 230.0 * std::f32::consts::TAU / 48_000.0).sin() * 0.5;
    let run = |params: &[f32]| {
        let mut state = PitcherSynthState::new(params, 48_000.0);
        let latency = state.latency_samples();
        let out: Vec<f32> = (0..48_000)
            .map(|i| state.process_frame(voice(i), voice(i)).0)
            .collect();
        (out, latency)
    };
    let (wet, _) = run(&DEFAULTS);
    assert!(wet.iter().all(|v| v.is_finite() && v.abs() < 2.0));
    let rms = (wet[24_000..].iter().map(|v| v * v).sum::<f32>() / 24_000.0).sqrt();
    assert!(rms > 0.02, "{rms}");
    let mut params = DEFAULTS;
    params[MIX] = 0.0;
    let (dry, latency) = run(&params);
    assert_eq!(dry[latency + 100], voice(100));
    assert_eq!(PITCHER_SYNTH, 1009);
}

/// Peak and RMS of a second of a harmonic-rich sung note through `params`, after half a second.
fn render(params: &[f32]) -> (f32, f32, Vec<f32>) {
    let mut state = PitcherSynthState::new(params, 48_000.0);
    state.set_tempo(120.0);
    let voice = |i: usize| {
        let t = i as f32 / 48_000.0 * std::f32::consts::TAU * 220.0;
        0.3 * t.sin() + 0.15 * (2.0 * t).sin() + 0.1 * (5.0 * t).sin()
    };
    let out: Vec<f32> = (0..72_000)
        .map(|i| {
            let (l, r) = state.process_frame(voice(i), voice(i));
            assert!(l.is_finite() && r.is_finite(), "frame {i}");
            0.5 * (l + r)
        })
        .collect();
    let tail = &out[24_000..];
    let peak = tail.iter().fold(0.0_f32, |m, v| m.max(v.abs()));
    let rms = (tail.iter().map(|v| v * v).sum::<f32>() / tail.len() as f32).sqrt();
    (peak, rms, out)
}

#[test]
fn every_engine_and_effect_sounds_stays_bounded_and_changes_the_sound() {
    use honeydew_audio::pitcher_synth::*;
    let mut plain = DEFAULTS;
    plain[VOCODER] = 0.0;
    let (_, _, reference) = render(&plain);
    for switch in [
        BIO, VOCODER, DIGI, TALK, CHOIR, DIST, FILTER, CAB, SHRED, CHORUS, DELAY, RING,
    ] {
        for value in [None, Some(0.0), Some(1.0)] {
            let mut p = plain;
            // Every other knob at its default, then all of the module's at an end.
            if let Some(v) = value {
                let next = [
                    BIO, VOC_SIZE, DIGI, TALK, CHOIR, REGISTER, DIST, FILTER, CAB, SHRED, CHORUS,
                    DELAY, RING, PARAMS,
                ];
                if switch == VOCODER {
                    (p[SHIFT], p[VINTAGE], p[VOC_SIZE]) = (v, v, v);
                } else {
                    let end = next.into_iter().filter(|&n| n > switch).min().unwrap();
                    p[switch + 1..end].fill(v);
                }
            }
            p[switch] = 1.0;
            let (peak, rms, out) = render(&p);
            assert!(peak < 4.0, "{switch} at {value:?}: peak {peak}");
            // Knobs at an end may mute (Mix or Level 0); at the defaults each must be heard and differ.
            if value.is_none() {
                assert!(rms > 0.02, "{switch}: rms {rms}");
                let change = out
                    .iter()
                    .zip(&reference)
                    .map(|(a, b)| (a - b).abs())
                    .sum::<f32>();
                assert!(change > 100.0, "{switch}: change {change}");
            }
        }
    }
}

#[test]
fn a_neutral_output_stage_and_custom_notes() {
    use honeydew_audio::pitcher_synth::*;
    let mut p = DEFAULTS;
    p[OUTPUT] = 0.0;
    assert!(render(&p).1 < 0.3 * render(&DEFAULTS).1);
    p = DEFAULTS;
    p[GATE] = 1.0;
    p[MIX] = 0.0;
    // The note peaks above the -10 dB threshold, so the gate is open.
    assert!(render(&p).1 > 0.02);
    p = DEFAULTS;
    p[CUSTOM] = 1.0;
    p[NOTE_C..=NOTE_B].fill(0.0);
    assert!(render(&p).0.is_finite());
}
