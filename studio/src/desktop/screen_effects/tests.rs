use super::*;
use serde_json::json;

#[test]
fn screen_ambience_variants_differ_even_without_smoothing() {
    let image: Vec<_> = (0..WIDTH * HEIGHT)
        .map(|i| [i as u8, (i / 7) as u8, (i / 13) as u8, 255])
        .collect();
    let points = [[0, 0], [7, 4], [160, 100], [319, 199]];
    let a = render(
        Kind::Cuttlefish,
        json!({"smoothing":0,"saturationBoost":0}),
        &image,
        &points,
    );
    let b = render(
        Kind::Lightloom,
        json!({"smooth":false,"brightness":100}),
        &image,
        &points,
    );
    assert_ne!(a, b);
}

fn render(kind: Kind, params: Value, image: &[[u8; 4]], points: &[[u16; 2]]) -> models::Preview {
    kind.instance(&params)
        .frame(0., &Value::Null, image, points)
}

#[test]
fn lightloom_applies_gain_before_resampling_and_preserves_orientation() {
    let mut image = vec![[0, 0, 0, 255]; WIDTH * HEIGHT];
    image[0] = [32, 64, 200, 0];
    image[WIDTH * HEIGHT - 1] = [120, 30, 10, 255];
    let points = [[0, 0], [1, 0], [319, 199]];
    assert_eq!(
        render(
            Kind::Lightloom,
            json!({"brightness":200,"smooth":false}),
            &image,
            &points
        ),
        [[255, 128, 64], [255, 128, 64], [20, 60, 240]]
    );
    assert_eq!(
        render(Kind::Lightloom, json!({"brightness":200}), &image, &points)[1],
        [191, 96, 48]
    );
}

#[test]
fn cuttlefish_groups_zones_then_smooths_hsl_not_rgb() {
    let mut image = vec![[0, 0, 255, 255]; WIDTH * HEIGHT];
    image[0] = [0, 0, 0, 255];
    let points = [[0, 0], [8, 7], [319, 199]];
    let mut effect = Kind::Cuttlefish.instance(&json!({"smoothing":50}));
    let first = effect.frame(0., &Value::Null, &image, &points);
    assert_eq!(first[0], first[1]);
    assert!(first[0][0] < first[2][0]);
    assert_eq!(first[2], [96, 32, 32]);
    assert_eq!(
        effect.frame(33., &Value::Null, &image, &points)[2],
        [167, 24, 24]
    );
    let muted = vec![[64, 64, 192, 255]; WIDTH * HEIGHT];
    assert_eq!(
        render(
            Kind::Cuttlefish,
            json!({"smoothing":0,"saturationBoost":50}),
            &muted,
            &points
        )[0],
        [255, 1, 1]
    );
}

#[test]
fn better_places_picture_and_only_extends_its_edges_within_reach() {
    let image = vec![[0, 0, 255, 255]; WIDTH * HEIGHT];
    let points = [[160, 100], [79, 100], [70, 100], [0, 0]];
    let params = json!({"picture_mode":"Standard","ambilightStyle":"Contours",
                        "ambilightEdgeReach":10,"ambilightEdgeFade":0});
    assert_eq!(
        render(Kind::Better, params, &image, &points),
        [[255, 0, 0], [255, 0, 0], [0; 3], [0; 3]]
    );
    assert_eq!(
        render(
            Kind::Better,
            json!({"picture_mode":"Mono","ambilightToggle":false}),
            &image,
            &points
        ),
        [[54; 3], [0; 3], [0; 3], [0; 3]]
    );
}

#[test]
fn better_soft_and_classic_differ_and_respect_cutoff() {
    let image = vec![[0, 0, 200, 255]; WIDTH * HEIGHT];
    let points = [[75, 90], [36, 90]];
    let classic = render(Kind::Better, Value::Null, &image, &points);
    let soft = render(
        Kind::Better,
        json!({"ambilightStyle":"Soft"}),
        &image,
        &points,
    );
    assert_ne!(classic, soft);
    for colors in [classic, soft] {
        assert!(colors[0][0] > colors[1][0]);
        assert_eq!(colors[0][1], 0);
    }
    assert_eq!(
        render(Kind::Better, json!({"ambilightCutoff":50}), &image, &points),
        [[0; 3]; 2]
    );
}

#[test]
fn better_beat_pulse_reads_audio_only_when_armed() {
    assert!(!Kind::Better.instance(&Value::Null).needs_audio());
    let mut effect = Kind::Better
        .instance(&json!({"beatPulse":true,"picture_mode":"Standard","ambilightToggle":false}));
    assert!(effect.needs_audio());
    let image = vec![[10, 20, 30, 0]; WIDTH * HEIGHT];
    let points = [[100, 80]];
    assert_eq!(
        effect.frame(0., &json!({"beat":1}), &image, &points),
        [[60, 40, 20]]
    );
    assert_eq!(
        effect.frame(1000., &json!({"beat":0}), &image, &points),
        [[30, 20, 10]]
    );
}

#[test]
fn capture_stays_closed_without_active_output_and_a_session_grant() {
    let mut source = Source::default();
    for (needed, access, blocked, paused) in [
        (false, Grant::Allowed, false, false),
        (true, Grant::Off, false, false),
        (true, Grant::Allowed, true, false),
        (true, Grant::Allowed, false, true),
        (true, Grant::Denied, false, false),
    ] {
        let input = source.update(needed, access, blocked, paused);
        assert!(source.0.is_none());
        assert_eq!(matches!(input, Input::Failed(_)), access == Grant::Denied);
        assert_eq!(matches!(input, Input::Paused), paused);
    }
}

#[test]
fn better_contour_and_picture_advance_at_the_same_rate() {
    let mut effect = Kind::Better.instance(&json!({"frameRate":1,"picture_mode":"Standard",
        "ambilightStyle":"Contours","ambilightEdgeFade":0}));
    let red = vec![[0, 0, 255, 255]; WIDTH * HEIGHT];
    let blue = vec![[255, 0, 0, 255]; WIDTH * HEIGHT];
    let sites = [[79, 100], [80, 100]];
    assert_eq!(
        effect.frame(0., &Value::Null, &red, &sites),
        [[255, 0, 0]; 2]
    );
    assert_eq!(
        effect.frame(500., &Value::Null, &blue, &sites),
        [[255, 0, 0]; 2]
    );
    assert_eq!(
        effect.frame(1000., &Value::Null, &blue, &sites),
        [[0, 0, 255]; 2]
    );
}
