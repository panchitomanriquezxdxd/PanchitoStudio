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
