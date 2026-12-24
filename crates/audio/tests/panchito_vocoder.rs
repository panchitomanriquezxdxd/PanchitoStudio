use honeydew_audio::panchito_vocoder::{BANDS, DEFAULTS, PanchitoVocoderState, VOICE, WET};

#[test]
fn every_band_count_vocodes_a_note_within_bounds_and_no_wet_is_silent() {
    let voice = |i: usize| (i as f32 * 200.0 * std::f32::consts::TAU / 48_000.0).sin() * 0.5;
    let rms = |params: &[f32]| {
        let mut state = PanchitoVocoderState::new(params, 48_000.0);
        let out: Vec<f32> = (0..24_000)
            .map(|i| state.process_frame(voice(i), voice(i)).0)
            .collect();
        assert!(out.iter().all(|v| v.is_finite() && v.abs() < 3.0));
        (out[12_000..].iter().map(|v| v * v).sum::<f32>() / 12_000.0).sqrt()
    };
    for bands in [0.0, 0.25, 0.5, 0.75, 1.0] {
        let mut params = DEFAULTS;
        params[BANDS] = bands;
        assert!(rms(&params) > 0.01, "{bands}: {}", rms(&params));
    }
    let mut params = DEFAULTS;
    (params[WET], params[VOICE]) = (0.0, 0.0);
    assert_eq!(rms(&params), 0.0);
}
