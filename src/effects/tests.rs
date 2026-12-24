use super::*;
use std::collections::HashSet;

const ADDITIONS: [&str; 30] = [
    "koi",
    "stained-glass",
    "polar-night",
    "firestorm",
    "blue-hour",
    "lily-pond",
    "sunbeams",
    "frost",
    "jellyfish",
    "heat-haze",
    "light-rail",
    "chevrons",
    "crossfade",
    "marquee",
    "slalom",
    "crossfire",
    "neon-grid",
    "steps",
    "light-leak",
    "pinball",
    "quasar",
    "star-trails",
    "supernova",
    "gravity",
    "eclipse-path",
    "polar-clock",
    "interference",
    "silk",
    "kaleido-bloom",
    "honeycomb",
];

#[test]
fn native_presets_keep_their_saved_indices() {
    assert_eq!(EFFECTS[71].id, "origami");
    let ids: Vec<_> = EFFECTS[NEW_EFFECTS].iter().map(|fx| fx.id).collect();
    assert_eq!(ids, ADDITIONS);
}

// A custom palette only sees the brightest channel; hue changes alone disappear.
fn intensity(rgb: [u8; 3]) -> u8 {
    *rgb.iter().max().unwrap()
}

#[test]
fn animations_stay_distinct_even_with_a_monochrome_palette() {
    let mut signatures = HashSet::new();
    for fx in &EFFECTS[NEW_EFFECTS] {
        let id = fx.id;
        let frames = [0., 0.6, 1.25, 2.7, 4.1].map(|t| fx.render(t).map(intensity));
        let start = &frames[0];
        assert!(
            start.iter().max().unwrap() - start.iter().min().unwrap() > 45,
            "{id}: flat opening frame"
        );
        assert!(frames.iter().any(|frame| *frame != frames[0]), "{id}");
        assert!(signatures.insert(frames), "{id}");
    }
}

#[test]
fn new_effects_have_contrast_in_thumbnails_and_motion_on_strips() {
    for fx in &EFFECTS[NEW_EFFECTS] {
        let id = fx.id;
        let preview =
            (0..60).map(|i| intensity(fx.at(1.25, i, (i % 15) as f32 / 14., (i / 15) as f32 / 3.)));
        let low = preview.clone().min().unwrap();
        let high = preview.max().unwrap();
        assert!(
            high >= 130 && high - low > 65,
            "{id}: preview {low}..{high}"
        );

        let strip =
            |t| std::array::from_fn::<_, 32, _>(|i| intensity(fx.at(t, i, i as f32 / 31., 0.5)));
        let start = strip(0.);
        let later = strip(1.25);
        assert!(
            later.iter().zip(start).any(|(a, b)| a.abs_diff(b) > 25),
            "{id}: static strip"
        );
        assert!(
            later.iter().max().unwrap() - later.iter().min().unwrap() > 35,
            "{id}: flat strip"
        );
    }
}
