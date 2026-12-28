use super::*;
use slint::platform::Key as K;

fn editor() -> App {
    let mut p = Profile::default();
    workspace::reconcile(&mut p.scene, &[workspace::fixture("hid", 87, 1)]);
    let mut app = App::with_state(initial(p));
    app.layers.open = true;
    app
}

#[test]
fn composition_sidebar_manual_hides_shortcuts_and_never_escapes_into_effects() {
    let mut app = editor();
    app.click(73, 670, false);
    app.click(970, 266, false);
    assert!(app.shared.lock().unwrap().p.is_manual());
    assert_eq!(app.layout.tab_tops(true)[sidebar::LAYERS], 90);
    app.click(73, 112, false);
    assert!(app.layers.open);
    app.click(73, 166, false);
    assert_eq!(app.tab, 1);
    app.click(73, 220, false);
    assert_eq!(app.tab, 6);
    app.click(73, 112, false);
    app.click(73, 670, false);
    app.click(745, 266, false);
    assert!(!app.shared.lock().unwrap().p.is_manual());
    assert!(!app.layers.open);
}

#[test]
fn auto_typing_none_survives_switching_and_preserves_layer_settings() {
    let mut app = editor();
    app.shared.lock().unwrap().paused = true;
    app.click(73, 166, false);
    {
        let state = app.shared.lock().unwrap();
        assert!(state.p.scene.enabled && !state.paused);
        assert_eq!(
            state.lighting_access().keyboard,
            interaction::Grant::Allowed
        );
    }
    // The old Pause, output, layer and session switches have no hit targets.
    for (x, y) in [
        (710, 35),
        (1040, 98),
        (910, 210),
        (630, app.layout.bar() + 18),
    ] {
        app.click(x, y, false);
    }
    {
        let state = app.shared.lock().unwrap();
        assert!(state.p.scene.enabled && !state.paused && state.p.mix.layers[1].visible);
        assert_eq!(
            state.lighting_access().keyboard,
            interaction::Grant::Allowed
        );
    }
    app.click(900, 236, false);
    app.drag = -1;
    app.click(1000, 166, false);
    app.drag = -1;
    app.click(250, app.layout.bar() + 180, false);
    let auto = app.shared.lock().unwrap().p.mix.clone();
    assert_eq!(auto.layers[0], Layer::default());
    assert!(!auto.layers[1].visible);
    assert!(auto.layers[1].speed > 100 && auto.layers[1].opacity < 50);
    {
        let mut state = app.shared.lock().unwrap();
        assert!(state.p.scene.enabled && !state.paused);
        assert_eq!(state.lighting_access().keyboard, interaction::Grant::Off);
        assert!(state.pulses.take(Instant::now()).is_empty());
        assert_eq!(Profile::parse(&state.p.encode()).mix, auto);
    }
    app.click(73, 670, false);
    app.click(970, 266, false);
    app.click(73, 112, false);
    assert_eq!(app.shared.lock().unwrap().p.mix, auto);
    app.click(744, app.layout.bar() + 18, false);
    assert_eq!(app.shared.lock().unwrap().p.mix.layers.len(), 3);
    app.click(73, 670, false);
    app.click(745, 266, false);
    app.click(73, 166, false);
    assert_eq!(app.shared.lock().unwrap().p.mix, auto);
    assert!(!app.keyboard_enabled && !app.screen_enabled);
    app.click(460, app.layout.bar() + 180, false);
    let state = app.shared.lock().unwrap();
    assert_eq!(
        state.lighting_access().keyboard,
        interaction::Grant::Allowed
    );
    let mut expected = auto.layers[1].clone();
    expected.visible = true;
    assert_eq!(state.p.mix.layers[1], expected);
}

#[test]
fn sidebar_order_and_hit_targets_match_at_minimum_and_large_sizes() {
    let mut app = editor();
    for (w, h) in [(1100, 720), (1600, 900)] {
        app.layout = Layout { w, h };
        for (y, tab) in [
            (112, 0),
            (166, 0),
            (220, 1),
            (274, 6),
            (316, 6), // separator: stay on Automation
            (358, 2),
            (412, 5),
            (h - 155, 5), // flexible gap: stay on Output
            (h - 104, 4),
            (h - 50, 3),
        ] {
            app.click(73, y, false);
            assert_eq!(app.tab, tab, "y={y}");
            match y {
                112 => assert!(!app.layers.open),
                166 => assert!(app.typing_active(&app.shared.lock().unwrap().p)),
                _ => {}
            }
        }
    }
}

#[test]
fn lighting_returns_to_effects_from_typing_even_after_a_detour() {
    let mut app = editor();
    for detour in [false, true] {
        app.click(73, 166, false);
        assert!(app.typing_active(&app.shared.lock().unwrap().p));
        if detour {
            app.click(73, 220, false);
        }
        app.click(73, 112, false);
        assert_eq!(app.tab, 0);
        assert!(!app.layers.open);
        assert_eq!(app.layers.selected, 1);
        assert_eq!(app.shared.lock().unwrap().p.mix.layers.len(), 2);
        assert!(!app.keyboard_enabled);
    }
}

#[test]
fn sidebar_keeps_the_same_layer_and_the_title_is_not_a_hidden_switcher() {
    let mut app = editor();
    for (w, h) in [(1100, 720), (1600, 900)] {
        app.layout = Layout { w, h };
        app.click(73, 166, false);
        assert!(app.typing_active(&app.shared.lock().unwrap().p));
        let mix = app.shared.lock().unwrap().p.mix.clone();
        assert!(app.layers_key(char::from(K::Escape)));
        assert!(!app.layers.open);
        assert_eq!(app.layers.selected, 1);
        app.click(73, 112, false);
        for x in [285, 435, 580] {
            app.click(x, 35, false);
        }
        assert!(!app.layers.open);
        app.click(73, 166, false);
        assert_eq!(app.shared.lock().unwrap().p.mix, mix);
        assert!(!app.keyboard_enabled && !app.screen_enabled);
        assert!(!app.shared.lock().unwrap().paused);
    }
}

#[test]
fn all_keyboard_presets_and_none_have_distinct_targets() {
    let mut app = editor();
    app.click(73, 166, false);
    for (w, h) in [(1100, 720), (1219, 720), (1450, 720), (1600, 900)] {
        app.layout = Layout { w, h };
        let mut visited = std::collections::BTreeSet::new();
        for (group, (_, range)) in GROUPS.into_iter().enumerate() {
            let pitch = (app.layout.width() + 6) / GROUPS.len() as i32;
            app.click(
                212 + pitch * group as i32 + pitch / 2,
                app.layout.bar() + 138,
                false,
            );
            let (x, y, _, _) = panel::reaction_card(app.layout, 0, true);
            app.click(x + 10, y + 10, false);
            assert!(!app.shared.lock().unwrap().p.mix.layers[1].visible);
            for (n, &reaction) in Reaction::ALL[range].iter().enumerate() {
                assert!(visited.insert(reaction));
                let (x, y, width, height) = panel::reaction_card(app.layout, n + 1, true);
                assert!(x >= 212 && x + width <= app.layout.panel() && y + height <= h - 16);
                app.click(x + width / 2, y + height / 2, false);
                let g = app.shared.lock().unwrap();
                assert_eq!(g.p.mix.layers.len(), 2);
                assert_eq!(g.p.mix.layers[1].source, Source::Reactive(reaction));
                assert!(g.p.mix.layers[1].visible);
                assert_eq!(g.lighting_access().keyboard, interaction::Grant::Allowed);
                assert!(!app.keyboard_enabled && !app.screen_enabled);
                assert!(g.p.mix.valid());
            }
        }
        assert_eq!(visited.len(), 65);
    }
}

#[test]
fn keyboard_family_navigation_never_edits_the_selected_effect() {
    let mut app = editor();
    app.click(73, 166, false);
    let original = app.shared.lock().unwrap().p.mix.clone();
    assert!(app.layers_key(char::from(K::LeftArrow)));
    assert_eq!(app.layers.reaction_group, Some(5));
    assert!(app.layers_key(char::from(K::RightArrow)));
    assert_eq!(app.layers.reaction_group, Some(0));
    assert_eq!(original, app.shared.lock().unwrap().p.mix);
    // The automatic editor offers only the reaction families, never the
    // arbitrary layer source picker.
    app.click(964, 186, false);
    assert!(app.layers.view == View::Interactive);
    app.click(212 + 4 * 97 + 46, app.layout.bar() + 138, false);
    let n = Reaction::ALL[GROUPS[4].1.clone()]
        .iter()
        .position(|k| *k == Reaction::Fireflies)
        .unwrap();
    let (x, y, _, _) = panel::reaction_card(app.layout, n + 1, true);
    app.click(x + 10, y + 10, false);
    assert_eq!(
        app.shared.lock().unwrap().p.mix.layers[1].source,
        Source::Reactive(Reaction::Fireflies)
    );
    app.click(73, 166, false);
    assert_eq!(app.layers.reaction_group, None);
    assert_eq!(reaction_group(Reaction::Fireflies), 4);
    assert!(!app.keyboard_enabled);
}

#[test]
fn effects_search_keeps_presets_and_intersects_filters() {
    let mut app = editor();
    app.click(73, 112, false);
    let p = app.shared.lock().unwrap().p.clone();
    assert!(NEW_EFFECTS.into_iter().all(|i| app.ids(&p).contains(&i)));
    app.page = 3;
    app.hover = 4;
    app.search_effects("LIGHT rail");
    assert_eq!((app.page, app.hover), (0, -1));
    let rail = EFFECTS.iter().position(|fx| fx.id == "light-rail").unwrap();
    assert_eq!(app.ids(&p)[0], rail);
    assert!(app.shared.lock().unwrap().p == p);
    app.only_favs = true;
    assert!(app.ids(&p).is_empty());
    app.only_favs = false;
    app.click(250, app.layout.grid() + 12, false);
    assert_eq!(app.shared.lock().unwrap().p.effect, rail);
    app.filters.sources = vec![1];
    app.search_effects("wave cuttlefish rainbow");
    assert_eq!(app.ids(&p).len(), 1);
    app.filters.sources = vec![3];
    assert!(app.ids(&p).is_empty());
    app.filters.sources = vec![];
    app.search_effects("");
    assert_eq!(app.ids(&p)[0], 0);
}

#[test]
fn typing_search_selects_across_families_and_preserves_none() {
    let mut app = editor();
    app.click(73, 166, false);
    let y = app.layout.bar() + 180;
    app.search_typing("snowfall");
    app.click(240, y, false);
    assert_eq!(
        app.shared.lock().unwrap().p.mix.layers[1].source,
        Source::Reactive(Reaction::Snowfall)
    );
    app.search_typing("eclair");
    app.click(240, y, false);
    assert_eq!(
        app.shared.lock().unwrap().p.mix.layers[1].source,
        Source::Reactive(Reaction::Lightning)
    );
    app.search_typing("no-such-reaction");
    app.click(240, y, false);
    assert_eq!(
        app.shared.lock().unwrap().p.mix.layers[1].source,
        Source::Reactive(Reaction::Lightning)
    );
    app.search_typing("none");
    app.click(240, y, false);
    assert!(!app.shared.lock().unwrap().p.mix.layers[1].visible);
    app.search_typing("");
    app.click(450, y, false);
    assert!(app.shared.lock().unwrap().p.mix.layers[1].visible);
}

#[test]
fn typing_shortcut_creates_one_additive_layer_and_opens_its_settings() {
    let mut app = editor();
    app.tab = 3;
    for _ in 0..2 {
        app.click(73, 166, false);
        assert_eq!(app.tab, 0);
        assert!(app.layers.open && app.layers.view == View::Interactive);
        assert_eq!(app.layers.selected, 1);
        let g = app.shared.lock().unwrap();
        assert!(app.typing_active(&g.p));
        assert_eq!(g.p.mix.layers.len(), 2);
        assert_eq!(g.p.mix.layers[0], Layer::default());
        assert_eq!(g.p.mix.layers[1].source, Source::Reactive(Reaction::Typing));
        assert_eq!(g.p.mix.layers[1].blend, Blend::Add);
        assert!(!app.keyboard_enabled && !app.screen_enabled);
        assert!(g.p.scene.enabled);
    }
}

#[test]
fn typing_shortcut_reopens_the_chosen_reaction_and_preserves_its_mask() {
    let mut app = editor();
    {
        let mut g = app.shared.lock().unwrap();
        Arc::make_mut(&mut g.p.scene)
            .zones
            .named
            .insert("Center".into(), [(0, 42)].into());
        let mix = Arc::make_mut(&mut g.p.mix);
        for kind in [Reaction::Ripple, Reaction::Heatmap] {
            mix.layers.push(Layer {
                source: Source::Reactive(kind),
                zone: Some("Center".into()),
                speed: 300,
                opacity: 65,
                ..Default::default()
            });
        }
    }
    app.focus_layer(1);
    Arc::make_mut(&mut app.shared.lock().unwrap().p.scene).enabled = true;
    let before = app.shared.lock().unwrap().p.clone();
    app.click(73, 112, false); // browse Effects, then return to the selected layer
    app.click(73, 166, false);
    assert_eq!(app.layers.selected, 1);
    assert!(app.layers.view == View::Interactive);
    let mut g = app.shared.lock().unwrap();
    assert!(g.p == before);
    let tiles = workspace::compile(
        &before.scene,
        &[],
        &[],
        &mut models::centers(&app.keys, &before),
    );
    assert_eq!(g.pulses.take(Instant::now()), [tiles[0].samples[42].center]);
    drop(g);
    app.click(742, app.layout.bar() + 18, false);
    let mut g = app.shared.lock().unwrap();
    assert_eq!(g.pulses.take(Instant::now()), [tiles[0].samples[42].center]);
    assert!(app.typing_active(&g.p));
    assert!(!app.keyboard_enabled && g.p == before);
}

#[test]
fn typing_shortcut_never_overwrites_a_full_stack_or_disables_session_access() {
    let mut app = editor();
    app.keyboard_enabled = true;
    app.screen_enabled = true;
    {
        let mut g = app.shared.lock().unwrap();
        Arc::make_mut(&mut g.p.mix)
            .layers
            .resize(MAX_LAYERS, Layer::default());
    }
    let before = app.shared.lock().unwrap().p.clone();
    app.click(155, app.layout.h - 160, false);
    app.click(155, app.layout.h - 116, false);
    app.click(73, 166, false);
    assert!(app.screen_enabled && app.keyboard_enabled);
    assert!(app.shared.lock().unwrap().p == before);
    assert!(app.layers.import_error.is_some());
}

#[test]
fn top_row_and_move_buttons_follow_the_same_layer_across_reorders() {
    let mut app = editor();
    let y = app.layout.bar();
    app.layers_click(744, y + 18, false);
    assert_eq!(app.layers.selected, 1);
    app.layers_click(232, y + 72, false);
    app.layers_click(481, y + 18, false);
    assert_eq!(app.layers.selected, 0);
    let mix = app.shared.lock().unwrap().p.mix.clone();
    assert!(matches!(mix.layers[0].source, Source::Solid(_)));
    assert!(!mix.layers[0].visible);
    assert!(mix.layers[1].visible);
    app.layers_click(442, y + 18, false);
    app.layers_click(552, y + 18, false);
    assert_eq!(app.layers.selected, 2);
    let mix = app.shared.lock().unwrap().p.mix.clone();
    assert!(matches!(mix.layers[0].source, Source::Base));
    assert_eq!(mix.layers[1], mix.layers[2]);
    app.layers_click(360, y + 172, false);
    assert_eq!(app.layers.selected, 0);
}

#[test]
fn full_stack_remains_editable_and_the_last_layer_is_retained() {
    let mut app = editor();
    let y = app.layout.bar() + 18;
    for _ in 0..20 {
        app.layers_click(744, y, false);
    }
    app.layers_click(552, y, false);
    assert_eq!(app.shared.lock().unwrap().p.mix.layers.len(), 16);
    assert_eq!(app.layers.selected, 15);
    for _ in 0..20 {
        app.layers_click(645, y, false);
    }
    assert_eq!(app.shared.lock().unwrap().p.mix.layers.len(), 1);
    assert_eq!(app.layers.selected, 0);
}

#[test]
fn zone_creation_assigns_physical_addresses_without_replacing_existing_groups() {
    let mut app = editor();
    let name = |app: &mut App, text: &str| {
        app.layers_click(350, 671, false);
        for ch in text.chars().chain([char::from(K::Return)]) {
            assert!(app.layers_key(ch));
        }
    };
    app.layers.selection = [(0, 3), (0, 7)].into();
    name(&mut app, " Équipe ");
    let p = app.shared.lock().unwrap().p.clone();
    assert_eq!(p.scene.zones.named["Équipe"], [(0, 3), (0, 7)].into());
    assert_eq!(p.mix.layers[0].zone.as_deref(), Some("Équipe"));
    app.layers.selection = [(0, 17)].into();
    name(&mut app, "Équipe");
    assert_eq!(app.shared.lock().unwrap().p.scene, p.scene);
    assert_eq!(app.layers.selection, [(0, 17)].into());
    app.layers_click(940, 411, false);
    app.layers_click(300, app.layout.bar() + 72, false);
    assert!(app.shared.lock().unwrap().p.mix.layers[0].zone.is_none());
}

#[test]
fn source_and_slider_edits_are_local_except_for_fade() {
    let mut app = editor();
    let before = app.shared.lock().unwrap().p.clone();
    app.layers_click(744, app.layout.bar() + 18, false);
    app.layers_click(964, 186, false);
    app.layers_click(550, app.layout.bar() + 18, false);
    app.layers_click(500, app.layout.bar() + 122, false);
    app.layers_click(946, 548, false);
    app.layers_click(944, 479, false);
    app.layers_move(780, 650);
    app.layers_click(1064, 651, false);
    app.layers_click(940, 100, false);
    let p = app.shared.lock().unwrap().p.clone();
    assert_eq!(p.scene.enabled, before.scene.enabled);
    assert_eq!(p.mix.fade_ms, 5000);
    assert_eq!(p.mix.layers[0], before.mix.layers[0]);
    assert_eq!(p.mix.layers[1].source, Source::Native(EFFECTS[0].id.into()));
    assert_eq!(p.mix.layers[1].blend, Blend::Add);
    assert_eq!(p.mix.layers[1].opacity, 0);
    app.layers_click(1032, 186, false);
    let p = app.shared.lock().unwrap().p.clone();
    assert_eq!(p.mix.layers[1].source, Source::Gradient);
    assert!(p.mix.layers[1].palette.is_some());
    assert!(p.mix.valid());
}

#[test]
fn picker_cancels_without_changing_the_layer_and_handles_empty_search() {
    let mut app = editor();
    let before = app.shared.lock().unwrap().p.mix.clone();
    app.layers_click(964, 186, false);
    for ch in "[never-a-wildcard]*".chars() {
        assert!(app.layers_key(ch));
    }
    assert!(app.layers_key(char::from(K::Return)));
    assert!(app.layers_key(char::from(K::Escape)));
    assert_eq!(app.shared.lock().unwrap().p.mix, before);
    app.layers_click(964, 186, false);
    app.layers_click(550, app.layout.bar() + 18, false);
    assert!(app.layers_key(char::from(K::PageDown)));
    assert!(app.layers_key(char::from(K::Return)));
    assert_eq!(
        app.shared.lock().unwrap().p.mix.layers[0].source,
        Source::Native(EFFECTS[11].id.into())
    );
}

#[test]
fn script_selection_and_duplication_keep_independent_parameters_and_speed() {
    let mut app = editor();
    let id = "AudioSpectrum.html";
    app.market.rows[0].local = Some(id.into());
    app.shared.lock().unwrap().p.params[id] = json!({"gain": 4});
    app.layers_click(744, app.layout.bar() + 18, false);
    app.layers_click(964, 186, false);
    for ch in "audiospectrum.HTML".chars().chain([char::from(K::Return)]) {
        assert!(app.layers_key(ch));
    }
    let first = app.shared.lock().unwrap().p.mix.clone();
    let Source::Script {
        id: picked,
        params,
        instance,
    } = &first.layers[1].source
    else {
        panic!("expected installed script");
    };
    assert_eq!(picked, id);
    assert_eq!(params, &json!({"gain": 4}));
    app.layers_click(552, app.layout.bar() + 18, false);
    app.layers_click(1064, 292, false);
    {
        let mut s = app.shared.lock().unwrap();
        let Source::Script { params, .. } = &mut Arc::make_mut(&mut s.p.mix).layers[2].source
        else {
            panic!("expected script copy");
        };
        params["gain"] = json!(7);
    }
    app.layers_click(940, 232, false);
    app.layers_click(456, app.layout.bar() + 18, false);
    app.layers_click(300, app.layout.bar() + 72, false);
    app.layers_click(885, 333, false);
    assert!(app.layer_settings);
    let s = app.shared.lock().unwrap();
    assert!(s.p.mix.valid());
    assert_eq!(s.p.mix.layers[..2], first.layers);
    assert_eq!(s.p.mix.layers[2].speed, 300);
    assert_eq!(s.p.params[id]["gain"], 4);
    assert!(matches!(&s.p.mix.layers[2].source,
        Source::Script { id: copy, params, instance: other }
        if copy == id && other != instance && params["gain"] == 7));
}

#[test]
fn picker_only_assigns_installed_rows_including_market_and_imports() {
    let mut app = editor();
    let key = format!("market:{}", app.market.rows[1].key);
    app.market.rows.truncate(2);
    app.market.rows[0].local = None;
    // A downloadable script, not a built-in catalog revision.
    app.market.rows[1].native = false;
    app.market.rows[1].local = Some(key.clone());
    app.layers_click(964, 186, false);
    app.layers_click(456, app.layout.bar() + 18, false);
    app.layers_click(300, app.layout.bar() + 72, false);
    assert!(matches!(&app.shared.lock().unwrap().p.mix.layers[0].source,
        Source::Script { id, params, .. } if id == &key && params == &json!({})));
    app.layers_click(964, 186, false);
    app.layers_click(630, app.layout.bar() + 18, false);
    assert!(app.import_layer);
}

#[test]
fn keyboard_effects_are_additive_and_only_an_explicit_click_grants_session_access() {
    let mut app = editor();
    app.set_composition_manual(true);
    let y = app.layout.bar();
    for (x, kind) in [
        (300, Reaction::Typing),
        (500, Reaction::Ripple),
        (695, Reaction::Heatmap),
    ] {
        app.layers_click(964, 186, false);
        app.layers_click(x, y + 72, false);
        let mix = app.shared.lock().unwrap().p.mix.clone();
        assert_eq!(mix.layers[0].source, Source::Reactive(kind));
        assert_eq!(mix.layers[0].blend, Blend::Add);
        assert!(!app.keyboard_enabled && !app.screen_enabled);
        app.layers_click(x, y + 72, false);
        assert!(!app.keyboard_enabled && !app.screen_enabled);
        app.layers_click(630, y + 18, false);
        assert!(app.keyboard_enabled && !app.screen_enabled);
        assert!(app.layers_key(char::from(K::Escape)));
        app.layers_click(885, 333, false);
        app.layers_click(630, y + 18, false);
        assert!(!app.keyboard_enabled && !app.screen_enabled);
        assert_eq!(app.shared.lock().unwrap().p.mix, mix);
    }
}

#[test]
fn interactive_search_respects_filters_and_preserves_layer_controls() {
    let mut app = editor();
    app.set_composition_manual(true);
    let y = app.layout.bar();
    app.layers_click(744, y + 18, false);
    app.layers_click(944, 479, false);
    app.layers_click(964, 186, false);
    app.layers_click(456, y + 18, false);
    app.market.rows.clear();
    for ch in "Ripple".chars().chain([char::from(K::Return)]) {
        assert!(app.layers_key(ch));
    }
    assert!(matches!(
        app.shared.lock().unwrap().p.mix.layers[1].source,
        Source::Solid(_)
    ));
    app.layers_click(550, y + 18, false);
    assert!(app.layers_key(char::from(K::Return)));
    app.layers_click(1064, 292, false);
    let mix = app.shared.lock().unwrap().p.mix.clone();
    assert_eq!(mix.layers[0], Layer::default());
    assert_eq!(mix.layers[1].source, Source::Reactive(Reaction::Ripple));
    assert_eq!((mix.layers[1].opacity, mix.layers[1].speed), (48, 300));
    assert!(!app.keyboard_enabled && !app.screen_enabled);
}

#[test]
fn screen_controls_keep_the_crop_valid_without_granting_capture_access() {
    let mut app = editor();
    let y = app.layout.bar();
    app.screen_list.push(("a".repeat(64), "Desk".into()));
    app.layers_click(744, y + 18, false);
    app.layers_click(946, 548, false);
    app.layers_click(964, 186, false);
    app.layers_click(300, y + 122, false);
    assert!(std::mem::take(&mut app.refresh_screens));
    app.layers_click(430, y + 143, false);
    app.layers_click(490, y + 143, false);
    assert!(std::mem::take(&mut app.refresh_screens));
    app.layers_click(725, y + 143, false);
    for (x, dy) in [
        (250, 208),
        (250, 263),
        (450, 208),
        (450, 263),
        (650, 208),
        (650, 263),
    ] {
        app.drag = -1;
        app.layers_click(x, y + dy, false);
        assert_eq!(app.drag, 13);
        app.layers_move(1200, y + dy);
        assert!(app.shared.lock().unwrap().p.mix.valid());
    }
    let mix = app.shared.lock().unwrap().p.mix.clone();
    assert_eq!(mix.layers[1].blend, Blend::Normal);
    let Source::Screen(settings) = &mix.layers[1].source else {
        panic!("expected Ambilight")
    };
    assert_eq!(settings.display, "a".repeat(64));
    assert!(settings.edges);
    assert_eq!(settings.region, [99, 99, 1, 1]);
    assert_eq!((settings.fps, settings.smoothing), (60, 100));
    assert!(!app.keyboard_enabled && !app.screen_enabled);
    app.layers_click(630, y + 18, false);
    assert!(!app.keyboard_enabled && app.screen_enabled);
    app.layers_click(742, y + 18, false);
    app.layers_click(885, 333, false);
    assert!(app.refresh_screens);
    app.layers_click(630, y + 18, false);
    assert!(!app.keyboard_enabled && !app.screen_enabled);
    app.layers_click(964, 186, false);
    app.layers_click(300, y + 122, false);
    assert_eq!(app.shared.lock().unwrap().p.mix, mix);
}

#[test]
fn wide_picker_and_missing_screen_never_redirect_or_enable_capture() {
    let mut app = editor();
    app.layout = Layout { w: 1550, h: 720 };
    let l = app.layout;
    let y = l.bar();
    let right = 212 + l.width();
    let source = Source::Screen(Screen {
        display: "1".repeat(64),
        ..Default::default()
    });
    Arc::make_mut(&mut app.shared.lock().unwrap().p.mix).layers[0].source = source.clone();
    app.layers_click(l.panel() + 142, 186, false);
    for _ in 0..2 {
        app.layers_click(212 + 3 * ((l.width() + 6) / l.cols()) + 80, y + 72, false);
    }
    assert!(std::mem::take(&mut app.refresh_screens));
    app.layers_click(right - 283, y + 143, false);
    assert!(app.refresh_screens);
    assert_eq!(app.shared.lock().unwrap().p.mix.layers[0].source, source);
    app.layers_click(right - 362, y + 143, false);
    assert_eq!(
        app.shared.lock().unwrap().p.mix.layers[0].source,
        Source::Screen(Screen::default())
    );
    assert!(!app.keyboard_enabled && !app.screen_enabled);
}

#[test]
fn local_effect_search_survives_settings_and_keeps_layer_controls() {
    let mut app = editor();
    app.market.rows.truncate(1);
    let id = format!("user:{}", "a".repeat(64));
    app.market.rows[0].title = "Lune [2]".into();
    app.market.rows[0].search = "lune [2] lightscript local".into();
    app.market.rows[0].local = Some(id.clone());
    {
        let mut s = app.shared.lock().unwrap();
        let layer = &mut Arc::make_mut(&mut s.p.mix).layers[0];
        layer.zone = Some("Desk".into());
        layer.opacity = 37;
        layer.blend = Blend::Multiply;
        layer.palette = Some(Palette::default());
        layer.speed = 125;
    }
    app.layers_click(964, 186, false);
    app.layers_click(456, app.layout.bar() + 18, false);
    for ch in "LUNE [2]".chars().chain([char::from(K::Return)]) {
        assert!(app.layers_key(ch));
    }
    let first = app.shared.lock().unwrap().p.mix.clone();
    let layer = &first.layers[0];
    assert!(matches!(&layer.source, Source::Script { id: picked, .. } if picked == &id));
    assert_eq!(layer.zone.as_deref(), Some("Desk"));
    assert_eq!(
        (layer.opacity, layer.speed, layer.blend),
        (37, 125, Blend::Multiply)
    );
    assert_eq!(layer.palette, Some(Palette::default()));
    app.layers_click(964, 186, false);
    for ch in "dual ".chars() {
        assert!(app.layers_key(ch));
    }
    app.layers_click(885, 333, false);
    assert!(app.layer_settings);
    app.layer_settings = false;
    for ch in "scan".chars().chain([char::from(K::Return)]) {
        assert!(app.layers_key(ch));
    }
    assert_eq!(
        app.shared.lock().unwrap().p.mix.layers[0].source,
        Source::Native("dual-scan".into())
    );
}

#[test]
fn short_wide_window_never_edits_an_off_page_layer() {
    let mut app = editor();
    app.layout = Layout { w: 1550, h: 720 };
    let top = app.layout.bar();
    let right = 212 + app.layout.width();
    for _ in 0..5 {
        app.layers_click(right - 46, top + 18, false);
    }
    app.layers_click(212 + app.layout.width() / 2 + 68, 590, false);
    // Two rows fit. Page two shows layer four, then layer three.
    assert_eq!(app.layers.selected, 3);
    app.layers_click(360, top + 122, false);
    assert_eq!(app.layers.selected, 2);
    app.layout.w = 1100;
    app.layers_click(360, app.layout.bar() + 72, false);
    assert_eq!(app.layers.selected, 5);
}

#[test]
fn solid_accepts_hex_and_swatches_but_not_partial_edits() {
    let mut app = editor();
    app.layers_click(910, 186, false);
    app.layers_click(850, 224, false);
    let source = || app.shared.lock().unwrap().p.mix.layers[0].source.clone();
    assert_eq!(source(), Source::Solid([255; 3]));
    app.layers_click(930, 285, false);
    for ch in "#01a".chars().chain([char::from(K::Return)]) {
        assert!(app.layers_key(ch));
    }
    assert_eq!(
        app.shared.lock().unwrap().p.mix.layers[0].source,
        Source::Solid([255; 3])
    );
    for ch in "F05".chars().chain([char::from(K::Return)]) {
        assert!(app.layers_key(ch));
    }
    assert_eq!(
        app.shared.lock().unwrap().p.mix.layers[0].source,
        Source::Solid([1, 175, 5])
    );
}

#[test]
fn empty_scene_test_flashes_a_visible_key_without_keyboard_access() {
    let mut app = App::with_state(initial(Profile::default()));
    app.click(73, 166, false);
    // Preview-only routing can still be selected outside Typing.
    Arc::make_mut(&mut app.shared.lock().unwrap().p.scene).enabled = false;
    app.shared.lock().unwrap().pulses = Default::default();
    app.click(742, app.layout.bar() + 18, false);
    let mut g = app.shared.lock().unwrap();
    let p = g.p.clone();
    assert!(p.scene.items.is_empty() && !app.keyboard_enabled);
    let points = Arc::new(models::centers(&app.keys, &p));
    let now = Instant::now();
    let pulses = g.pulses.take(now);
    assert_eq!(pulses.len(), 1);
    assert!(app
        .keys
        .iter()
        .zip(points.iter())
        .any(|(k, site)| k.w > 0 && *site == pulses[0]));
    let mut plan = Plan::new(&p.mix, &p.scene, &mut [], points.len(), points.len());
    plan.retain_active(&p.mix, &p.scene, &[], true);
    assert!(plan.animated && !plan.reactions.is_empty());
    let mut frames = inputs::LayerFrames::default();
    g.pulses.push(now, pulses[0]);
    interaction::Live::default().update(
        &plan,
        &points,
        Default::default(),
        false,
        false,
        Duration::ZERO,
        now,
        &mut g.pulses,
        &mut frames,
        || panic!("keyboard access"),
    );
    let mut frame = vec![[0; 3]; points.len()];
    plan.render_with(&points, &mut frame, 0., &frames);
    assert!(frame.iter().all(|rgb| *rgb == [0; 3]));
    plan.render_keyboard_preview(&points, &mut frame, &frames, 100);
    assert!(app
        .keys
        .iter()
        .zip(frame)
        .any(|(k, rgb)| k.w > 0 && rgb[2] > 200));
    drop(g);
    let key = app.keys.iter().find(|k| k.w > 0).unwrap();
    let x = app.layout.board_x() + (14 + key.x + key.w / 2) * app.layout.board() / 866;
    let y = 76 + (16 + key.y + key.h / 2) * app.layout.board() / 866;
    app.click(x, y, false);
    let mut g = app.shared.lock().unwrap();
    assert_eq!(g.pulses.take(Instant::now()).len(), 1);
    assert!(g.tap.is_none());
}

#[test]
fn layer_browser_can_limit_scripts_to_audio_or_interaction() {
    let mut app = editor();
    for row in &mut app.market.rows {
        row.local = Some(format!("market:{}", row.key));
    }
    app.layers.view = View::Effects;
    for (x, wanted, other) in [(240, "Audio Pack", "Foudre"), (696, "Foudre", "Audio Pack")] {
        app.layers_click(x, app.layout.h - 130, false);
        let mut titles = app
            .layers
            .picker
            .choices(&app.market)
            .filter_map(|choice| match choice {
                Choice::Installed(i) => Some(app.market.rows[i].title.as_str()),
                _ => None,
            });
        assert!(titles.clone().any(|t| t == wanted));
        assert!(!titles.any(|t| t == other));
    }
}

#[test]
fn native_catalog_effects_are_available_in_the_layer_picker_without_installation() {
    let mut app = editor();
    let picker = &mut app.layers.picker;
    picker.query = "Gravimeter".into();
    picker.update_search();
    picker.filter = Filter::Installed;
    assert_eq!(picker.choices(&app.market).count(), 0);
    picker.filter = Filter::Native;
    let choice = picker.choices(&app.market).next().unwrap();
    let Choice::Installed(i) = choice else {
        panic!("missing built-in catalog effect")
    };
    let id = app.market.rows[i].local.clone().unwrap();
    app.choose_layer_effect(choice);
    assert!(
        matches!(&app.shared.lock().unwrap().p.mix.layers[0].source,Source::Script{id:chosen,..} if chosen==&id)
    );
}

#[test]
fn layer_search_does_not_expose_colorpalette_alias() {
    let mut app = editor();
    let picker = &mut app.layers.picker;
    picker.filter = Filter::Native;
    picker.query = "ColorPalette".into();
    picker.update_search();
    assert!(!picker
        .choices(&app.market)
        .any(|x| matches!(x, Choice::Installed(_))));
    picker.query = "wled rainbow".into();
    picker.update_search();
    assert!(picker
        .choices(&app.market)
        .any(|x| matches!(x,Choice::Installed(i) if app.market.rows[i].title=="Rainbow")));
}

#[test]
fn reselecting_rainbow_preserves_a_legacy_colorpalette_layer() {
    let mut app = editor();
    let alias = "market:3ad92829a35a852113d39b736d9d37c2de88055171b273e91fbbfa27fba7f06d";
    let index = app
        .market
        .rows
        .iter()
        .position(|row| row.installed_as(alias))
        .unwrap();
    let saved = Source::Script {
        id: alias.into(),
        params: json!({"tempo":175}),
        instance: 33,
    };
    Arc::make_mut(&mut app.shared.lock().unwrap().p.mix).layers[0].source = saved.clone();
    app.choose_layer_effect(Choice::Installed(index));
    assert_eq!(app.shared.lock().unwrap().p.mix.layers[0].source, saved);
}

#[test]
fn screen_effect_selection_needs_a_separate_session_toggle() {
    let mut app = editor();
    let top = app.layout.tab_tops(false)[4] - 64;
    app.click(89, top + 28, false);
    assert!(!app.screen_enabled);
    {
        let mut state = app.shared.lock().unwrap();
        state.p.mode = 2;
        state.p.script =
            "market:0945f2fe2801857bfea1dc0b261521da9d96e5e3bb4b66d7422c384b2f2276cb".into();
    }
    app.sync_fields();
    assert!(!app.screen_enabled);
    let before = app.shared.lock().unwrap().p.encode();
    app.click(89, top + 28, false);
    assert!(app.screen_enabled);
    app.click(89, top + 28, false);
    assert!(!app.screen_enabled);
    assert_eq!(before, app.shared.lock().unwrap().p.encode());
}
