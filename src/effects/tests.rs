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

#[test]
fn registered_rainbow_preserves_legacy_samples_and_pack_ids_are_unique() {
    let mut ids = HashSet::new();
    let mut hashes = HashSet::new();
    for info in compiled::REGISTRY {
        assert!(ids.insert(info.id), "duplicate {}", info.id);
        if let Some(hash) = info.sha256 {
            assert!(hashes.insert(hash), "duplicate {hash}");
            assert_eq!(hash.len(), 64);
        }
    }
    let info = compiled::REGISTRY
        .iter()
        .find(|i| i.id == "rainbow")
        .unwrap();
    let mut rainbow = (info.create)();
    rainbow.update(&compiled::Context {
        now_ms: 2500.,
        audio: &serde_json::Value::Null,
        clock: [0, 0],
    });
    for p in compiled::grid_points() {
        assert_eq!(
            rainbow.render(*p),
            EFFECTS[0].at(2.5, p.i as usize, p.x as f32, p.y as f32)
        );
    }
}

#[test]
fn direct_catalog_port_accepts_its_own_controls() {
    use serde_json::json;
    let mask = compiled::REGISTRY
        .iter()
        .find(|info| info.id == "openrgb:mask")
        .unwrap();
    let points = [[159, 99], [1, 1]];
    let run = |p| {
        compiled::Instance::new(mask, &p)
            .unwrap()
            .frame(0., &json!(null), [0, 0], &points)
    };
    let ordinary = run(json!({}));
    assert_ne!(ordinary[0], ordinary[1]);
    assert_eq!(
        run(json!({"invert_colors":true})),
        [ordinary[1], ordinary[0]]
    );
    assert!(compiled::Instance::new(mask, &json!({"w":150})).is_none());
}
