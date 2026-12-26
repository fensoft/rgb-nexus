#[test]
fn script_frames_follow_the_physical_mask_and_survive_missing_siblings() {
    let mut scene = Arc::new(Scene::default());
    let live = [fixture("aura", 3, 1)];
    reconcile(&mut scene, &live);
    let s = Arc::make_mut(&mut scene);
    s.enabled = true;
    s.zones.named.insert("ends".into(), [(0, 0), (0, 2)].into());
    let mut mix = compositor::Mix::default();
    for zone in [Some("ends".into()), None] {
        mix.layers.push(Layer {
            source: Source::Script {
                id: "AudioSpectrum.html".into(),
                params: json!({}),
                instance: mix.next_instance(),
            },
            zone,
            ..Layer::default()
        });
    }
    let mut frame = vec![[10; 3]; 3];
    let mut points = vec![];
    let mut tiles = compile(s, &live, &[], &mut points);
    let plan = Plan::new(&mix, s, &mut tiles, 0, points.len());
    let scripts = inputs::LayerFrames {
        colors: vec![None, Some(Arc::new(vec![[5; 3], [6; 3], [7; 3]])), None],
        errors: vec![None, None, Some("missing".into())],
    };
    plan.render_with(&points, &mut frame, 1., &scripts);
    assert_eq!(
        tiles[0].frame(&frame, None).unwrap().colors,
        [[5; 3], [10; 3], [7; 3]]
    );
    assert_eq!(tiles[0].samples[1].color(&frame, 100), [10; 3]);
}

#[test]
fn solo_restores_base_output_and_hover_without_losing_the_script_layer() {
    let mut p = Profile::default();
    let live = [fixture("aura", 3, 1)];
    reconcile(&mut p.scene, &live);
    Arc::make_mut(&mut p.scene).enabled = true;
    Arc::make_mut(&mut p.mix).layers = vec![Layer {
        source: Source::Script {
            id: "AudioSpectrum.html".into(),
            instance: 1,
            params: json!({}),
        },
        ..Default::default()
    }];
    let scripts = inputs::LayerFrames {
        colors: vec![Some(Arc::new(vec![[0, 0, 200]; 3]))],
        errors: vec![None],
    };
    let render = |p: &Profile, hover: bool| {
        let mut points = vec![];
        let mut tiles = compile(&p.scene, &live, &[], &mut points);
        let plan = Plan::new(p.playback_mix(), &p.scene, &mut tiles, 0, points.len());
        let mut frame = vec![[220, 30, 0]; 3];
        plan.render_preview(
            &points,
            &mut frame,
            1.,
            &scripts,
            hover && !p.base_visible(),
        );
        (
            plan.needs_base,
            plan.scripts.is_some(),
            tiles[0].frame(&frame, None).unwrap().colors,
        )
    };
    assert_eq!(render(&p, false), (false, true, vec![[0, 0, 200]; 3]));
    assert_eq!(render(&p, true).2, vec![[220, 30, 0]; 3]);
    p.play_effect();
    assert_eq!(render(&p, false), (true, false, vec![[220, 30, 0]; 3]));
    p.solo = false;
    assert_eq!(render(&p, false), (false, true, vec![[0, 0, 200]; 3]));
}

use super::*;
use compositor::{Blend, Layer, Source};

#[test]
fn shared_point_addresses_get_distinct_layers_before_brightness_and_gain() {
    let mut scene = Arc::new(Scene::default());
    let mut live = [fixture("kone", 3, 1)];
    live[0].gain = 50;
    reconcile(&mut scene, &live);
    let s = Arc::make_mut(&mut scene);
    s.enabled = true;
    s.zones.paint(0, 0, Some([220, 0, 0]));
    s.zones.named.insert("edge".into(), [(0, 0), (0, 2)].into());
    s.zones.named.insert("badge".into(), [(0, 2)].into());
    let mut mix = compositor::Mix::default();
    mix.layers.push(Layer {
        source: Source::Solid([80, 20, 0]),
        zone: Some("edge".into()),
        blend: Blend::Add,
        ..Default::default()
    });
    mix.layers.push(Layer {
        source: Source::Solid([0, 0, 240]),
        zone: Some("badge".into()),
        ..Default::default()
    });
    let mut points = vec![[0, 0]; 87];
    let mut tiles = compile(s, &live, &[], &mut points);
    assert_eq!(points.len(), 88);
    let plan = Plan::new(&mix, s, &mut tiles, 87, points.len());
    let mut frame = vec![[20, 40, 60]; points.len()];
    plan.render(&points, &mut frame, 0.);
    brightness(&mut frame, 50);
    let device = tiles[0].frame(&frame, None).unwrap();
    assert_eq!(device.colors, [[63, 5, 0], [5, 10, 15], [0, 0, 60]]);
    for (i, sample) in tiles[0].samples.iter().enumerate() {
        assert_eq!(sample.color(&frame, tiles[0].gain), device.colors[i]);
    }
    assert_eq!(frame[0], [10, 20, 30]);
}

#[test]
fn disabled_scene_preserves_legacy_output_and_masks_are_not_broadened() {
    let mut scene = Arc::new(Scene::default());
    let live = [fixture("aura", 2, 3)];
    reconcile(&mut scene, &live);
    let mut mix = compositor::Mix::default();
    mix.layers.push(Layer {
        source: Source::Solid([255, 0, 0]),
        ..Default::default()
    });
    mix.layers.push(Layer {
        source: Source::Solid([0, 255, 0]),
        zone: Some("absent".into()),
        ..Default::default()
    });
    let mut points = vec![[0, 0]; 87];
    let mut tiles = compile(&scene, &live, &[], &mut points);
    let plan = Plan::new(&mix, &scene, &mut tiles, 87, points.len());
    let mut frame = vec![[10; 3]; points.len()];
    plan.render(&points, &mut frame, 0.);
    assert_eq!(bindings::batch(&frame, &[], None).legacy, [[10; 3]; 87]);
    assert_eq!(tiles[0].samples[0].color(&frame, 100), [255, 0, 0]);
}

#[test]
fn preview_only_edits_never_fade_the_legacy_route_and_backdrop_does_not_interrupt() {
    let mut p = Profile::default();
    p.level = 100;
    Arc::make_mut(&mut p.mix).fade_ms = 1000;
    let mut playback = Playback::default();
    let mut at = |ms, p: &Profile, color, background: bool| {
        let mut frame = vec![[color; 3]; 2 + if background { BACKDROP_LEN } else { 0 }];
        let len = frame.len();
        playback.apply(p, Duration::from_millis(ms), false, &mut frame, [1, 2, len]);
        (frame[0][0], frame[1][0])
    };
    assert_eq!(at(0, &p, 10, false), (10, 10));
    Arc::make_mut(&mut p.mix).layers[0].opacity = 10;
    assert_eq!(at(1, &p, 110, false), (110, 10));
    assert_eq!(at(501, &p, 110, true), (110, 60));
    assert_eq!(at(801, &p, 110, false), (110, 90));
}

#[test]
fn base_effect_change_and_interruption_use_the_last_displayed_color() {
    let mut p = Profile::default();
    p.level = 100;
    Arc::make_mut(&mut p.mix).fade_ms = 1000;
    let mut playback = Playback::default();
    let mut at = |ms, p: &Profile, color, blocked| {
        let mut frame = [[color; 3]; 3];
        playback.apply(p, Duration::from_millis(ms), blocked, &mut frame, [1, 2, 3]);
        frame[0][0]
    };
    assert_eq!(at(0, &p, 10, false), 10);
    p.mode = 1;
    assert_eq!(at(100, &p, 210, false), 10);
    assert_eq!(at(600, &p, 210, false), 110);
    p.fixed = 0;
    assert_eq!(at(610, &p, 0, false), 110);
    assert_eq!(at(1110, &p, 0, false), 55);
    assert_eq!(at(1111, &p, 80, true), 80);
    assert_eq!(at(1112, &p, 0, false), 0);
    p.level = 20;
    assert_eq!(at(1113, &p, 255, false), 51);
    p.level = 100;
    p.mode = 0;
    assert_eq!(at(1114, &p, 255, false), 51);
    p.level = 0;
    assert_eq!(at(1115, &p, 255, false), 0);
}

#[test]
fn hidden_screen_script_targets_do_not_start_capture_for_unrelated_outputs() {
    let mut scene = Arc::new(Scene::default());
    let live = [fixture("aura", 3, 1), fixture("kone", 3, 1)];
    reconcile(&mut scene, &live);
    let s = Arc::make_mut(&mut scene);
    s.enabled = true;
    s.items[0].hidden = true;
    s.zones.named.insert("offline".into(), [(0, 1)].into());
    let mut mix = Mix::default();
    mix.layers.push(Layer {
        source: Source::Script {
            id: "market:0945f2fe2801857bfea1dc0b261521da9d96e5e3bb4b66d7422c384b2f2276cb".into(),
            params: json!({}),
            instance: 1,
        },
        zone: Some("offline".into()),
        ..Default::default()
    });
    let enabled = |devices: &[Surface]| {
        let mut points = vec![];
        let mut tiles = compile(s, devices, &[], &mut points);
        let mut plan = Plan::new(&mix, s, &mut tiles, 0, points.len());
        plan.retain_active(&mix, s, &tiles, true);
        plan.scripts
            .as_ref()
            .is_some_and(|workers| workers.layers[1].visible)
    };
    assert!(!enabled(&live[1..]));
    assert!(enabled(&live));
}

#[test]
fn screen_base_requires_a_lit_connected_or_previewed_member_of_its_zone() {
    let mut scene = Arc::new(Scene::default());
    let mut devices = [fixture("aura", 3, 1), fixture("kone", 2, 2)];
    reconcile(&mut scene, &devices);
    let s = Arc::make_mut(&mut scene);
    s.enabled = true;
    s.zones.named.insert("masked".into(), [(0, 1)].into());
    let mut mix = Mix::default();
    mix.layers[0].zone = Some("masked".into());
    let active = |scene: &Scene, live: &[Surface], preview: bool| {
        let mut points = vec![[5, 5]; 87];
        let mut tiles = compile(scene, live, &[], &mut points);
        let mut plan = Plan::new(&mix, scene, &mut tiles, 87, points.len());
        plan.retain_active(&mix, scene, &tiles, preview);
        plan.screen_base_active
    };
    assert!(!active(s, &devices[1..], false));
    assert!(active(s, &devices[1..], true));
    s.items[0].hidden = true;
    assert!(!active(s, &devices[1..], true));
    assert!(active(s, &devices, false));
    devices[0].gain = 0;
    assert!(!active(s, &devices, true));
    s.items[0].hidden = false;
    s.items[0].brightness = 0;
    assert!(!active(s, &devices[1..], true));
}

#[test]
fn screen_base_still_supports_the_legacy_keyboard_without_scene_tiles() {
    let scene = Scene::default();
    let mix = Mix::default();
    for preview in [false, true] {
        let mut plan = Plan::new(&mix, &scene, &mut [], 87, 87);
        plan.retain_active(&mix, &scene, &[], preview);
        assert!(plan.screen_base_active);
    }
}
