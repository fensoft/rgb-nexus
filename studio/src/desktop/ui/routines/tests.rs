use super::*;
use slint::platform::Key;

fn type_text(app: &mut App, text: &str) {
    for ch in text.chars() {
        assert!(app.routines_key(ch));
    }
}

#[test]
fn profile_switches_only_belong_to_profiles() {
    let mut app = App::with_state(initial(Profile::default()));
    for tab in [Tab::Apps, Tab::Schedule, Tab::Startup, Tab::Shortcuts] {
        app.routines.tab = tab;
        for x in [830, 980] {
            assert!(!matches!(
                app.routine_controls(None, Some((x, 148)), 0),
                Some(Command::Run(Action::Use(_) | Action::Auto))
            ));
        }
    }
    app.routines.tab = Tab::Profiles;
    app.routines_click(830, 148);
    assert!(app.automation.manual);
    app.routines_click(980, 148);
    assert!(!app.automation.manual);
}

#[test]
fn replacement_uses_the_lighting_at_the_time_of_the_request() {
    let mut app = App::with_state(initial(Profile::default()));
    app.automate(Action::Save("Desk".into()));
    app.shared.lock().unwrap().p.level = 42;
    app.routines_click(895, 332);
    app.shared.lock().unwrap().p.level = 85;
    app.routines_click(980, 250);
    assert_eq!(app.automation.config.profiles["Desk"].active.level, 42);
}

#[test]
fn profile_replacement_and_removal_require_separate_confirmation() {
    let mut app = App::with_state(initial(Profile::default()));
    app.routines_click(310, 250);
    type_text(&mut app, " Été bleu ");
    assert!(app.routines_key(char::from(Key::Return)));
    let level = app.automation.config.profiles["Été bleu"].active.level;
    app.shared.lock().unwrap().p.level = 19;
    app.routines_click(310, 250);
    type_text(&mut app, "Été bleu");
    app.routines_click(980, 250);
    assert_eq!(
        app.automation.config.profiles["Été bleu"].active.level,
        level
    );
    assert!(app.routines_key(char::from(Key::Escape)));
    app.routines_click(895, 332);
    assert_eq!(
        app.automation.config.profiles["Été bleu"].active.level,
        level
    );
    app.routines_click(980, 250);
    assert_eq!(app.automation.config.profiles["Été bleu"].active.level, 19);
    app.routines_click(1010, 332);
    app.routines_click(768, 332); // the underlying Use button must be inert
    assert!(app.automation.config.profiles.contains_key("Été bleu"));
    app.routines_click(980, 250);
    assert!(app.automation.config.profiles.is_empty());
}

#[test]
fn rule_editor_copies_the_last_application_only_on_request() {
    let mut app = App::with_state(initial(Profile::default()));
    app.automation.observe_app(Some("org.example.game".into()));
    app.automation.observe_app(None);
    app.routines_click(471, 94);
    app.routines_click(983, 188);
    assert!(app.automation.config.apps.is_empty());
    app.routines_click(691, 144);
    app.automation.observe_app(Some("org.example.mail".into()));
    app.routines_click(983, 188);
    assert_eq!(app.automation.config.apps["org.example.game"], "");
    app.routines_click(1010, 270);
    assert!(app.automation.config.apps.is_empty());
}

#[test]
fn typed_rule_and_clock_choose_the_saved_profile_not_the_current_one() {
    let mut app = App::with_state(initial(Profile::default()));
    app.routines_click(310, 250);
    type_text(&mut app, "Bureau");
    app.routines_click(980, 250);
    app.routines_click(830, 148); // pin the default
    app.routines_click(471, 94);
    app.routines_click(310, 188);
    type_text(&mut app, "Demo.exe");
    app.routines_click(887, 188);
    app.routines_click(983, 188);
    assert_eq!(app.automation.config.apps["demo.exe"], "Bureau");
    app.routines_click(645, 94);
    app.routines_click(622, 254); // wrap backwards from disabled
    assert_eq!(app.automation.config.night.as_deref(), Some("Bureau"));
    assert!(app.automation.manual);
    assert!(app.automation.current.is_none());
}

#[test]
fn day_and_night_can_select_the_default_or_disable_independently() {
    let mut app = App::with_state(initial(Profile::default()));
    app.routines_click(645, 94);
    app.routines_click(1040, 190);
    assert_eq!(app.automation.config.day.as_deref(), Some(""));
    assert_eq!(app.automation.config.night, None);
    app.routines_click(1040, 254);
    app.routines_click(1040, 190);
    assert_eq!(app.automation.config.day, None);
    assert_eq!(app.automation.config.night.as_deref(), Some(""));
    app.routines_click(482, 190);
    type_text(&mut app, "23:59");
    app.routines_key(char::from(Key::Return));
    assert_eq!(app.automation.config.day_start, 1439);
    app.routines_click(482, 190);
    type_text(&mut app, "24:60");
    app.routines_key(char::from(Key::Return));
    assert_eq!(app.automation.config.day_start, 1439);
}

#[test]
fn idle_fields_preserve_other_settings_and_refuse_inverted_thresholds() {
    let mut app = App::with_state(initial(Profile::default()));
    app.routines_click(645, 94);
    for (y, value) in [(387, "12"), (490, "30"), (439, "17"), (387, "40")] {
        app.routines_click(911, y);
        type_text(&mut app, value);
        app.routines_key(char::from(Key::Return));
    }
    let policy = app.automation.config.idle;
    assert_eq!(
        (policy.dim_minutes, policy.dim_percent, policy.off_minutes),
        (12, 17, 30)
    );
}

#[test]
fn navigation_and_direction_segments_keep_distinct_bindings() {
    use automation::FnAction::*;
    let mut app = App::with_state(initial(Profile::default()));
    app.open_x51_shortcuts();
    for (x, y, action) in [
        (720, 218, Previous),
        (950, 218, Next),
        (690, 366, Left),
        (840, 366, Reverse),
        (985, 366, Right),
    ] {
        app.routines_click(x, y);
        assert_eq!(app.automation.config.fn_action(1), action);
    }
    app.routines_click(840, 145);
    for (x, y, slot) in [
        (310, 154, 19),
        (490, 154, 2),
        (280, 360, 12),
        (400, 360, 20),
        (520, 360, 13),
    ] {
        app.routines_click(x, y);
        assert_eq!(app.routines.slot, slot);
    }
    app.routines_click(680, 145);
    app.routines_click(310, 271);
    assert_eq!(app.routines.slot, 19);
    app.routines_click(490, 271);
    assert_eq!(app.routines.slot, 2);
}

#[test]
fn split_controls_bind_minus_and_plus_independently() {
    use automation::FnAction::*;
    let mut app = App::with_state(initial(Profile::default()));
    app.open_x51_shortcuts();
    for (row, actions) in [
        [Dimmer, Brighter],
        [Slower, Faster],
        [ColorBack, ColorForward],
    ]
    .into_iter()
    .enumerate()
    {
        for (side, action) in actions.into_iter().enumerate() {
            app.routines_click(730 + side as i32 * 220, 255 + row as i32 * 37);
            assert_eq!(app.automation.config.fn_action(1), action);
        }
    }
    app.routines_click(840, 145);
    for (row, slots) in [[6, 7], [8, 9], [11, 10]].into_iter().enumerate() {
        for (side, slot) in slots.into_iter().enumerate() {
            app.routines_click(310 + side as i32 * 180, 206 + row as i32 * 51);
            assert_eq!(app.routines.slot, slot);
        }
    }
    app.routines_click(680, 145);
    app.routines_click(310, 505);
    assert_eq!(app.routines.slot, 6);
    app.routines_click(490, 505);
    assert_eq!(app.routines.slot, 7);
}

#[test]
fn rgb_shortcuts_share_global_slots_and_accept_standard_keys() {
    let mut app = App::with_state(initial(Profile::default()));
    app.routines_click(993, 94);
    app.routines_click(870, 145); // RGB
    app.routines_click(310, 257); // Speed down
    app.routines_click(650, 214); // Ctrl
    app.routines_click(982, 432); // minus
    app.routines_click(960, 508);
    let cfg = &app.automation.config;
    assert_eq!((cfg.shortcut(8).modifiers, cfg.shortcut(8).key), (1, 189));
    assert_eq!(cfg.shortcuts[0].key, 0);
    let restored: Config = serde_json::from_str(&serde_json::to_string(cfg).unwrap()).unwrap();
    assert_eq!(restored.shortcut(8).key, 189);
    let mut legacy = serde_json::to_value(cfg).unwrap();
    legacy.as_object_mut().unwrap().remove("rgb_shortcuts");
    let old: Config = serde_json::from_value(legacy).unwrap();
    assert_eq!(old.shortcut(8).key, 0);
    app.routines_click(490, 148); // Next effect is shared with the Studio view.
    app.routines_click(650, 214);
    app.routines_click(982, 432);
    app.routines_click(960, 508);
    assert!(!app.automation.message.is_empty());
    assert_eq!(app.automation.config.shortcuts[2].key, 0);
}

#[test]
fn reverse_direction_toggles_from_either_direction_and_keeps_speed() {
    let mut app = App::with_state(initial(Profile::default()));
    app.open_x51_shortcuts();
    app.routines_click(840, 366); // Bind Fn+F9 to reverse direction.
    app.x51_command(5);
    for (id, left) in [
        (1, true),
        (1, false),
        (8, true),
        (1, false),
        (9, false),
        (1, true),
    ] {
        assert!(app.x51_command(id));
        let s = app.shared.lock().unwrap();
        assert_eq!((s.p.motion.left, s.p.speed), (left, 110));
    }
    app.routines_click(840, 145); // RGB · Any keyboard
    app.routines_click(400, 360);
    app.routines_click(650, 214);
    app.routines_click(1030, 276);
    app.routines_click(960, 508);
    assert_eq!(app.automation.config.shortcut(20).key, 123);
    let mut legacy = serde_json::to_value(&app.automation.config).unwrap();
    legacy["rgb_shortcuts"].as_array_mut().unwrap().truncate(12);
    let cfg: Config = serde_json::from_value(legacy).unwrap();
    assert_eq!(cfg.shortcut(20).key, 0);
}

#[test]
fn previous_effect_wraps_in_filtered_library_and_preserves_old_bindings() {
    let mut app = App::with_state(initial(Profile::default()));
    app.only_favs = true;
    {
        let mut g = app.shared.lock().unwrap();
        g.p.favorites = vec![1, 7, 9];
        g.p.effect = 1;
    }
    app.open_x51_shortcuts();
    app.routines_click(730, 218);
    assert!(app.x51_command(1));
    assert_eq!(app.shared.lock().unwrap().p.effect, 9);
    assert!(app.x51_command(1));
    assert_eq!(app.shared.lock().unwrap().p.effect, 7);
    let mut legacy = serde_json::to_value(&app.automation.config).unwrap();
    legacy["rgb_shortcuts"].as_array_mut().unwrap().truncate(11);
    let cfg: Config = serde_json::from_value(legacy).unwrap();
    assert_eq!(cfg.shortcut(19).key, 0);
}

#[test]
fn x51_number_keys_pick_independent_effects_without_playing_during_setup() {
    let mut app = App::with_state(initial(Profile::default()));
    app.open_x51_shortcuts();
    let initial = app.shared.lock().unwrap().p.effect;
    for (id, name) in (10..=14).zip(["plasma", "vortex", "scanner", "honeycomb", "aurora"]) {
        assert!(app.capture_x51(id));
        app.click(950, 180, false);
        let picker = app.picker.as_mut().expect("preset search");
        for ch in name.chars() {
            picker.input(ch as u32);
        }
        app.click(415, 154, false);
        assert!(app.picker.is_none());
        assert_eq!(app.shared.lock().unwrap().p.effect, initial);
    }
    app.automation.config =
        serde_json::from_str(&serde_json::to_string(&app.automation.config).unwrap()).unwrap();
    for (id, name) in (10..=14).zip(["plasma", "vortex", "scanner", "honeycomb", "aurora"]) {
        assert!(app.x51_command(id));
        let s = app.shared.lock().unwrap();
        assert_eq!(EFFECTS[s.p.effect].id, name);
        assert_ne!(s.p.level, 0);
    }
    app.routines_click(730, 553);
    assert_eq!(
        app.automation.config.fn_action(14),
        automation::FnAction::Off
    );
}

#[test]
fn x51_script_preset_tracks_installation_not_catalog_order() {
    let mut app = App::with_state(initial(Profile::default()));
    let script = app
        .market
        .rows
        .iter()
        .find_map(|r| r.local.clone())
        .unwrap();
    app.automate(Action::X51(
        12,
        automation::FnAction::Preset(script.clone()),
    ));
    app.market.rows.reverse();
    app.x51_command(14);
    assert!(app.x51_command(12));
    {
        let g = app.shared.lock().unwrap();
        assert_eq!((g.p.mode, &g.p.script, g.p.level), (2, &script, 55));
    }
    app.market.rows.clear();
    app.x51_command(11);
    assert!(!app.x51_command(12));
    assert_eq!(app.shared.lock().unwrap().p.mode, 0);
}

#[test]
fn x51_preset_can_recall_a_saved_look_and_survive_its_removal() {
    let mut app = App::with_state(initial(Profile::default()));
    app.automate(Action::Save("Desk blue".into()));
    app.open_x51_shortcuts();
    app.capture_x51(10);
    app.click(950, 180, false);
    app.pick_choice(0);
    app.shared.lock().unwrap().p.level = 21;
    assert!(app.x51_command(10));
    assert_eq!(app.shared.lock().unwrap().p.level, 55);
    app.automate(Action::Delete("Desk blue".into()));
    assert_eq!(
        app.automation.config.fn_action(10),
        automation::FnAction::Radial
    );
}

#[test]
fn x51_bindings_select_by_id_persist_and_reset() {
    use automation::FnAction;
    let mut app = App::with_state(initial(Profile::default()));
    app.tab = 6;
    app.routines_click(993, 94);
    app.routines_click(990, 145);
    assert!(app.capture_x51(4));
    app.routines_click(950, 292); // Speed up
    let cfg: Config =
        serde_json::from_str(&serde_json::to_string(&app.automation.config).unwrap()).unwrap();
    assert_eq!(cfg.fn_action(4), FnAction::Faster);
    assert_eq!(cfg.fn_action(5), FnAction::Faster);
    app.automation.config = cfg;
    assert!(app.x51_command(4));
    assert_eq!(app.shared.lock().unwrap().p.speed, 110);
    app.routines_click(930, 511); // Disabled
    assert_eq!(app.automation.config.fn_action(4), FnAction::Disabled);
    assert!(!app.x51_command(4));
    assert_eq!(app.shared.lock().unwrap().p.speed, 110);
    app.routines_click(730, 553); // Restore this ID
    assert_eq!(app.automation.config.fn_action(4), FnAction::Slower);
    assert!(app.automation.config.x51.is_empty());
    assert!(app.x51_command(4));
    assert_eq!(app.shared.lock().unwrap().p.speed, 100);
    app.routines_click(685, 145);
    assert!(!app.capture_x51(4));
    assert_eq!(app.automation.config.shortcuts[0].key, 0);
}

#[test]
fn shortcut_grid_stages_a_valid_chord_before_binding_its_selected_slot() {
    let mut app = App::with_state(initial(Profile::default()));
    app.routines_click(993, 94);
    app.routines_click(490, 271);
    app.routines_click(1030, 276); // F12
    app.routines_click(960, 508);
    assert_eq!(app.automation.config.shortcuts[2].key, 0);
    app.routines_click(625, 215); // Ctrl
    assert_eq!(app.automation.config.shortcuts[2].key, 0);
    app.routines_click(960, 508);
    let bound = app.automation.config.shortcuts[2];
    assert_eq!((bound.modifiers, bound.key), (1, 123));
    assert_eq!(app.automation.config.shortcuts[0].key, 0);
    app.routines_click(645, 508);
    assert_eq!(app.automation.config.shortcuts[2].key, 0);
}

#[test]
fn installer_managed_login_does_not_lock_unrelated_tray_options() {
    let mut app = App::with_state(initial(Profile::default()));
    app.automation.managed = true;
    let initial = (
        app.automation.login,
        app.automation.config.hidden,
        app.automation.config.close_to_tray,
    );
    app.routines_click(818, 94);
    app.routines_click(1010, 185);
    app.routines_click(1010, 266);
    app.routines_click(1010, 347);
    assert_eq!(app.automation.login, initial.0);
    assert_eq!(app.automation.config.hidden, initial.1);
    assert_ne!(app.automation.config.close_to_tray, initial.2);
}

#[test]
fn new_profile_on_later_page_can_be_selected_then_returned_to_auto() {
    let mut app = App::with_state(initial(Profile::default()));
    for i in 1..=6 {
        app.routines_click(310, 250);
        type_text(&mut app, &format!("Night {i}"));
        app.routines_key(char::from(Key::Return));
    }
    app.routines_click(768, 332);
    assert_eq!(app.automation.current.as_deref(), Some("Night 6"));
    assert!(app.automation.manual);
    app.routines_click(980, 148);
    assert!(!app.automation.manual);
    app.layout = Layout { w: 1440, h: 900 };
    app.routines_click(1108, 332);
    assert_eq!(app.automation.current.as_deref(), Some("Night 1"));
}
