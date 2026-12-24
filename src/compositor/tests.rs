#[test]
fn script_layers_use_stack_slots_not_filtered_pass_indices() {
    let mut mix = Mix::default();
    mix.layers.push(Layer {
        visible: false,
        ..Layer::default()
    });
    for zone in [None, Some("keys".to_string())] {
        mix.layers.push(Layer {
            source: Source::Script {
                id: "AudioSpectrum.html".into(),
                params: serde_json::json!({"gain":5}),
                instance: mix.next_instance(),
            },
            zone,
            blend: Blend::Add,
            ..Layer::default()
        });
    }
    assert!(mix.valid());
    let restored: Mix = serde_json::from_slice(&serde_json::to_vec(&mix).unwrap()).unwrap();
    assert_eq!(restored, mix);
    let mut zones = Zones::default();
    zones.named.insert("keys".into(), [(0, 1)].into());
    let p = Program::new(&mix);
    let at = |led, missing: bool| {
        p.pixel_with(
            p.mask(&zones, Some((0, led))),
            [1, 2, 3],
            0.,
            0,
            [0, 0],
            |slot| match slot {
                2 if !missing => Some([10, 0, 0]),
                3 => Some([0, 20, 0]),
                _ => None,
            },
        )
    };
    assert_eq!(at(1, false), [11, 22, 3]);
    assert_eq!(at(1, true), [1, 22, 3]);
    assert_eq!(at(0, false), [11, 2, 3]);
    mix.layers[2] = mix.layers[3].clone();
    assert!(!mix.valid());
    mix.layers.remove(3);
    if let Source::Script { id, .. } = &mut mix.layers[2].source {
        *id = "../bad.html".into();
    }
    assert!(!mix.valid());
}

#[test]
fn interactive_sources_are_transparent_until_their_frames_are_available() {
    let mut mix = Mix::default();
    for source in [
        Source::Reactive(Reaction::Typing),
        Source::Reactive(Reaction::Ripple),
        Source::Reactive(Reaction::Heatmap),
        Source::Screen(Screen::default()),
    ] {
        mix.layers.push(Layer {
            source,
            ..Default::default()
        });
    }
    let saved = serde_json::to_value(&mix).unwrap();
    assert_eq!(serde_json::from_value::<Mix>(saved.clone()).unwrap(), mix);
    assert!(mix.valid());
    let p = Program::new(&mix);
    let mask = p.mask(&Zones::default(), None);
    assert_eq!(p.pixel(mask, [5; 3], 0., 0, [0, 0]), [5; 3]);
    for slot in 1..=4 {
        assert_eq!(
            p.pixel_with(mask, [5; 3], 0., 0, [0, 0], |i| (i == slot)
                .then_some([44; 3])),
            [44; 3]
        );
    }
    for (field, bad) in [
        ("region", serde_json::json!([95, 1, 6, 9])),
        ("region", serde_json::json!([5, 1, 0, 9])),
        ("fps", serde_json::json!(0)),
        ("fps", serde_json::json!(61)),
        ("smoothing", serde_json::json!(101)),
        ("display", serde_json::json!("bad\nname")),
    ] {
        let mut value = saved.clone();
        value["layers"][4]["source"]["Screen"][field] = bad;
        assert!(!serde_json::from_value::<Mix>(value).unwrap().valid());
    }
}

#[test]
fn all_sixty_five_reactions_have_stable_distinct_profile_ids() {
    let mut ids = std::collections::BTreeSet::new();
    for kind in Reaction::ALL {
        let value = serde_json::to_string(&Source::Reactive(kind)).unwrap();
        assert_eq!(
            serde_json::from_str::<Source>(&value).unwrap(),
            Source::Reactive(kind)
        );
        assert!(ids.insert(value));
    }
    assert_eq!(ids.len(), 65);
}

use super::*;

fn solid(color: [u8; 3]) -> Layer {
    Layer {
        source: Source::Solid(color),
        ..Layer::default()
    }
}

fn sample(layers: Vec<Layer>, base: [u8; 3], x: u16) -> [u8; 3] {
    let program = Program::new(&Mix {
        layers,
        ..Mix::default()
    });
    program.pixel(program.mask(&Zones::default(), None), base, 1., 0, [x, 0])
}

#[test]
fn legacy_mix_is_identity_but_hidden_or_transparent_layers_do_not_contribute() {
    let base = [81, 150, 247];
    let mut layers = Mix::default().layers;
    assert_eq!(sample(layers.clone(), base, 0), base);
    layers.push(Layer {
        opacity: 0,
        ..solid([255; 3])
    });
    layers.push(Layer {
        visible: false,
        ..solid([255; 3])
    });
    assert_eq!(sample(layers.clone(), base, 0), base);
    layers[0].visible = false;
    assert_eq!(sample(layers, base, 0), [0; 3]);
}

#[test]
fn each_mode_blends_over_the_previous_result_without_wrapping() {
    let base = [100, 200, 80];
    let mut top = solid([200, 100, 255]);
    let draw = |layer: &Layer| sample(vec![Layer::default(), layer.clone()], base, 0);
    assert_eq!(draw(&top), [200, 100, 255]);
    top.opacity = 50;
    assert_eq!(draw(&top), [150, 150, 168]);
    top.blend = Blend::Multiply;
    assert_eq!(draw(&top), [89, 139, 80]);
    top.opacity = 100;
    assert_eq!(draw(&top), [78, 78, 80]);
    top.blend = Blend::Add;
    assert_eq!(draw(&top), [255, 255, 255]);
    assert_eq!(sample(vec![top, Layer::default()], base, 0), base);
}

#[test]
fn overlapping_masks_respect_order_and_never_leak_to_unaddressed_pixels() {
    let mut zones = Zones::default();
    zones.named.insert("left".into(), [(0, 0), (0, 1)].into());
    zones.named.insert("right".into(), [(0, 1), (1, 0)].into());
    zones.named.insert("empty".into(), Default::default());
    let masked = |name: &str, color| Layer {
        zone: Some(name.into()),
        ..solid(color)
    };
    let program = Program::new(&Mix {
        layers: vec![
            Layer::default(),
            masked("left", [255, 0, 0]),
            masked("right", [0, 0, 255]),
            masked("empty", [123; 3]),
            masked("deleted", [240; 3]),
        ],
        ..Mix::default()
    });
    let draw = |address| program.pixel(program.mask(&zones, address), [22; 3], 0., 0, [0; 2]);
    assert_eq!(draw(Some((0, 0))), [255, 0, 0]);
    assert_eq!(draw(Some((0, 1))), [0, 0, 255]);
    assert_eq!(draw(Some((1, 0))), [0, 0, 255]);
    assert_eq!(draw(Some((1, 1))), [22; 3]);
    assert_eq!(draw(None), [22; 3]);
}

fn palette() -> Palette {
    Palette {
        name: "Dusk".into(),
        stops: vec![
            Stop {
                at: 0,
                color: [0; 3],
            },
            Stop {
                at: 0,
                color: [100, 0, 0],
            },
            Stop {
                at: 500,
                color: [200, 0, 0],
            },
            Stop {
                at: 500,
                color: [0, 100, 0],
            },
            Stop {
                at: 1000,
                color: [0, 200, 0],
            },
            Stop {
                at: 1000,
                color: [0, 0, 255],
            },
        ],
    }
}

#[test]
fn duplicate_stops_create_hard_edges_and_last_stop_wins_at_both_ends() {
    let mut p = palette();
    assert_eq!(p.at(0), [100, 0, 0]);
    assert_eq!(p.at(250), [150, 0, 0]);
    assert_eq!(p.at(500), [0, 100, 0]);
    assert_eq!(p.at(750), [0, 150, 0]);
    assert_eq!(p.at(1000), [0, 0, 255]);
    p.stops = p.stops[2..4].to_vec();
    assert_eq!(p.at(0), [200, 0, 0]);
    assert_eq!(p.at(1000), [0, 100, 0]);
}

#[test]
fn gradient_covers_entire_canvas_and_base_palette_uses_intensity() {
    let mut layer = Layer {
        source: Source::Gradient,
        palette: Some(palette()),
        ..Layer::default()
    };
    assert_eq!(sample(vec![layer.clone()], [0; 3], 0), [100, 0, 0]);
    assert_eq!(sample(vec![layer.clone()], [0; 3], 319), [0, 0, 255]);
    layer.source = Source::Base;
    assert_eq!(sample(vec![layer], [0, 255, 0], 0), [0, 0, 255]);
}

#[test]
fn native_layer_uses_its_own_speed_and_studio_coordinates() {
    let mut layer = Layer {
        source: Source::Native("rainbow".into()),
        speed: 200,
        ..Layer::default()
    };
    // At 1 s the rainbow hue is 80/320 - 2/8 = 0.
    assert_eq!(sample(vec![layer.clone()], [0; 3], 80), [255, 11, 11]);
    layer.palette = Some(palette());
    assert_eq!(sample(vec![layer], [0; 3], 80), [0, 0, 255]);
}

#[test]
fn largest_mix_round_trips_and_uses_the_sixteenth_mask_bit() {
    let mut mix = Mix {
        layers: vec![Layer::default(); 16],
        palettes: vec![Palette::default(); 32],
        fade_ms: 5000,
    };
    mix.layers[0].zone = Some("é".repeat(128));
    mix.layers[0].speed = 10;
    mix.layers[1].source = Source::Native("rainbow".into());
    mix.layers[1].speed = 300;
    mix.layers[15] = solid([66; 3]);
    mix.palettes[0].name = "é".repeat(40);
    mix.palettes[0].stops = vec![
        Stop {
            at: 1000,
            color: [0; 3]
        };
        16
    ];
    assert!(mix.valid());
    let restored: Mix = serde_json::from_slice(&serde_json::to_vec(&mix).unwrap()).unwrap();
    assert_eq!(restored, mix);
    assert_eq!(sample(restored.layers, [0; 3], 0), [66; 3]);
    mix.layers.push(Layer::default());
    assert!(!mix.valid());
    mix.layers.clear();
    assert!(!mix.valid());
    mix.layers.push(Layer::default());
    mix.palettes.push(Palette::default());
    assert!(!mix.valid());
}

#[test]
fn malformed_layer_settings_and_palette_imports_are_rejected() {
    let invalid = |edit: fn(&mut Layer)| {
        let mut mix = Mix::default();
        edit(&mut mix.layers[0]);
        assert!(!mix.valid());
    };
    invalid(|l| l.opacity = 101);
    invalid(|l| l.speed = 9);
    invalid(|l| l.speed = 301);
    invalid(|l| l.zone = Some("  ".into()));
    invalid(|l| l.zone = Some("a".repeat(129)));
    invalid(|l| l.source = Source::Native("missing".into()));
    invalid(|l| {
        l.palette = Some(Palette {
            name: "a\nb".into(),
            ..palette()
        })
    });
    let mut mix = Mix {
        palettes: vec![palette()],
        ..Mix::default()
    };
    assert!(mix.valid());
    mix.fade_ms = 5001;
    assert!(!mix.valid());
    mix.fade_ms = 0;
    mix.palettes[0].name = "a".repeat(41);
    assert!(!mix.valid());
    mix.palettes[0] = palette();
    mix.palettes[0].stops[3].at = 499;
    assert!(!mix.valid());
    mix.palettes[0] = palette();
    mix.palettes[0].stops[5].at = 1001;
    assert!(!mix.valid());
    mix.palettes[0].stops.truncate(1);
    assert!(!mix.valid());
    mix.palettes[0].stops.resize(
        17,
        Stop {
            at: 0,
            color: [0; 3],
        },
    );
    assert!(!mix.valid());
}

#[test]
fn interrupted_fade_restarts_from_visible_frame_and_tracks_live_target() {
    let mut transition = Transition::default();
    let mut step = |ms, changed, value| {
        let mut frame = [[value; 3]];
        transition.apply(Duration::from_millis(ms), 100, changed, &mut frame);
        (frame[0], transition.active())
    };
    assert_eq!(step(0, true, 0), ([0; 3], false));
    assert_eq!(step(10, true, 255), ([0; 3], true));
    assert_eq!(step(60, false, 200), ([100; 3], true));
    assert_eq!(step(70, true, 20), ([100; 3], true));
    assert_eq!(step(120, false, 20), ([60; 3], true));
    assert_eq!(step(170, false, 20), ([20; 3], false));
}

#[test]
fn duration_edits_do_not_rewind_the_current_fade() {
    let mut t = Transition::default();
    t.apply(Duration::ZERO, 1000, false, &mut [[0; 3]]);
    t.apply(Duration::ZERO, 1000, true, &mut [[200; 3]]);
    let mut frame = [[200; 3]];
    t.apply(Duration::from_millis(500), 5000, false, &mut frame);
    assert_eq!(frame, [[100; 3]]);
    t.apply(Duration::from_millis(501), 0, false, &mut frame);
    assert!(!t.active());
}

#[test]
fn zero_duration_and_layout_size_changes_cancel_active_fade() {
    let mut t = Transition::default();
    t.apply(Duration::ZERO, 0, false, &mut [[5; 3]]);
    t.apply(Duration::ZERO, 80, true, &mut [[120; 3]]);
    assert!(t.active());
    let mut frame = [[220; 3]; 2];
    t.apply(Duration::ZERO, 80, false, &mut frame);
    assert_eq!(frame, [[220; 3]; 2]);
    assert!(!t.active());
    t.apply(Duration::ZERO, 80, true, &mut [[50; 3]; 2]);
    t.apply(Duration::ZERO, 0, false, &mut frame);
    assert_eq!(frame, [[220; 3]; 2]);
    assert!(!t.active());
}
