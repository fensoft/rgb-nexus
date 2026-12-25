use super::*;

#[test]
fn legacy_named_look_restores_the_original_stack_instead_of_the_previous_modes() {
    let mut p = Profile::default();
    p.set_manual(true);
    p.level = 8;
    let mut legacy = serde_json::to_value(Look::capture(&Profile::default())).unwrap();
    legacy.as_object_mut().unwrap().remove("composition");
    legacy["mix"]["layers"][0]["source"] = json!({"Solid":[1,2,3]});
    let look: Look = serde_json::from_value(legacy).unwrap();
    assert!(look.valid());
    look.apply(&mut p);
    assert!(p.is_manual());
    p.set_manual(false);
    assert_eq!(p.mix.layers, [compositor::Layer::default()]);
    p.set_manual(true);
    assert_eq!(p.mix.layers[0].source, compositor::Source::Solid([1, 2, 3]));
    assert_eq!(p.level, 55);
}

#[test]
fn named_look_keeps_both_modes_but_not_unrelated_plugin_settings_or_device_edits() {
    let mut baseline = Profile::default();
    baseline.set_manual(true);
    baseline.level = 25;
    baseline.set_manual(false);
    let shared = initial(baseline);
    let mut state = shared.lock().unwrap();
    let mut a = Automation::default();
    let mut named = Profile {
        mode: 2,
        script: "AudioSpectrum.html".into(),
        params: json!({"AudioSpectrum.html":{"gain":8}, "Other.html":{"key":"private"}}),
        ..Default::default()
    };
    named.set_manual(true);
    named.params["AudioSpectrum.html"]["gain"] = json!(2);
    named.level = 32;
    a.change(Action::Save("Desk".into()), &named).unwrap();
    let saved = serde_json::to_string(&a.config).unwrap();
    assert!(!saved.contains("private"));
    a.config = serde_json::from_str(&saved).unwrap();
    a.config.night = Some("Desk".into());
    assert!(a.resolve(&mut state, None, false));
    assert!(state.p.is_manual());
    assert_eq!(state.p.params["AudioSpectrum.html"]["gain"], 2);
    state.p.set_manual(false);
    assert_eq!(state.p.params["AudioSpectrum.html"]["gain"], 8);
    state.p.language = "de".into();
    let mut disk = a.for_disk(state.p.clone());
    assert!(!disk.is_manual());
    assert_eq!(disk.language, "de");
    disk.set_manual(true);
    assert_eq!(disk.level, 25);
    assert_eq!(disk.mode, 0);
}

#[test]
fn leaving_a_game_releases_the_match_but_keeps_the_last_external_name_for_linking() {
    let shared = initial(Profile::default());
    let mut s = shared.lock().unwrap();
    let mut a = Automation::default();
    a.change(
        Action::Save("Game".into()),
        &Profile {
            level: 90,
            ..Default::default()
        },
    )
    .unwrap();
    a.change(Action::Bind("game.exe".into(), "Game".into()), &s.p)
        .unwrap();
    a.observe_app(Some("Game.exe".into()));
    a.resolve(&mut s, None, false);
    assert_eq!(s.p.level, 90);
    a.observe_app(None);
    a.resolve(&mut s, None, false);
    assert_eq!(s.p.level, Profile::default().level);
    assert_eq!(a.last_app, "game.exe");
}

#[test]
fn default_effect_edits_pin_but_favorites_do_not() {
    let shared = initial(Profile::default());
    let mut s = shared.lock().unwrap();
    let mut a = Automation::default();
    a.change(
        Action::Save("Game".into()),
        &Profile {
            level: 90,
            ..Default::default()
        },
    )
    .unwrap();
    a.change(Action::Bind("game.exe".into(), "Game".into()), &s.p)
        .unwrap();
    a.resolve(&mut s, None, false);
    s.p.favorites.push(2);
    a.for_disk(s.p.clone());
    assert!(!a.manual);
    s.p.level = 12;
    a.for_disk(s.p.clone());
    assert!(a.manual);
    a.foreground = "game.exe".into();
    a.resolve(&mut s, None, false);
    assert_eq!(s.p.level, 12);
}

#[test]
fn game_runs_through_midnight_and_sleep_then_releases_to_current_schedule() {
    let shared = initial(Profile::default());
    let mut s = shared.lock().unwrap();
    let mut a = Automation::default();
    for (name, level) in [("Day", 80), ("Night", 20), ("Game", 90)] {
        let p = Profile {
            level,
            ..Default::default()
        };
        a.change(Action::Save(name.into()), &p).unwrap();
    }
    a.change(Action::Bind("Demo.EXE".into(), "Game".into()), &s.p)
        .unwrap();
    a.change(
        Action::Schedule {
            day: Some("Day".into()),
            night: Some("Night".into()),
            day_start: 480,
            night_start: 1320,
        },
        &s.p,
    )
    .unwrap();
    for (minute, app, source, sleep, percent, level, reason) in [
        (1319, "mail.exe", "rust", false, 100, 80, "Day"),
        (1320, "demo.exe", "sdk", false, 100, 90, "SDK"),
        (1439, "demo.exe", "sdk", false, 25, 90, "25%"),
        (0, "demo.exe", "sdk", false, 0, 90, "0%"),
        (60, "demo.exe", "sdk", true, 100, 90, "0%"),
        (180, "demo.exe", "sdk", false, 100, 90, "SDK"),
        (120, "mail.exe", "rust", false, 100, 20, "Night"),
        (480, "mail.exe", "rust", false, 100, 80, "Day"),
    ] {
        a.minute = minute;
        a.foreground = app.into();
        s.apply_status(json!({"active":source,"idlePercent":percent,"suspended":sleep}));
        a.resolve(&mut s, None, false);
        assert_eq!(s.p.level, level);
        assert_eq!(a.idle_percent, if sleep { 0 } else { percent });
        assert!(a.status.contains(reason), "{}", a.status);
    }
    s.wled_active = true;
    a.resolve(&mut s, None, false);
    assert!(a.status.contains("WLED"));
    s.active = "chroma".into();
    a.resolve(&mut s, None, false);
    assert!(a.status.contains("SDK"));
    assert!(!a.status.contains("WLED"));
}

#[test]
fn save_during_an_override_never_replaces_the_default_or_reverts_device_edits() {
    let shared = initial(Profile::default());
    let mut s = shared.lock().unwrap();
    let mut a = Automation::default();
    let base = s.p.clone();
    let mut p = Profile {
        level: 90,
        mode: 2,
        script: "AudioSpectrum.html".into(),
        ..Default::default()
    };
    p.params = json!({"AudioSpectrum.html":{"gain":8},"unrelated":"private"});
    p.outputs = json!({"credential":"private"});
    Arc::make_mut(&mut p.mix).fade_ms = 800;
    a.change(Action::Save("Desk".into()), &p).unwrap();
    assert!(!serde_json::to_string(&a.config)
        .unwrap()
        .contains("private"));
    a.config.night = Some("Desk".into());
    assert!(a.resolve(&mut s, None, false));
    assert_eq!(s.p.params["AudioSpectrum.html"]["gain"], 8);
    assert_eq!(s.p.mix.fade_ms, 800);
    assert_eq!(s.p.outputs, base.outputs);
    s.p.language = "de".into();
    let disk = a.for_disk(s.p.clone());
    assert_eq!(disk.language, "de");
    assert_eq!(disk.level, base.level);
    assert!(!a.manual);
    s.p.level = 42;
    assert_eq!(a.for_disk(s.p.clone()).level, base.level);
    assert!(a.manual);
    a.minute = 600;
    assert!(!a.resolve(&mut s, None, false));
    assert_eq!(s.p.level, 42);
    a.change(Action::Auto, &s.p).unwrap();
    assert!(a.resolve(&mut s, None, true));
    assert_eq!(s.p.level, base.level);
    assert_eq!(s.p.params, base.params);
    assert_eq!(s.p.language, "de");
}

#[test]
fn invalid_rules_and_duplicate_chords_leave_previous_configuration_in_place() {
    let mut a = Automation::default();
    let p = Profile::default();
    let key = Hotkey {
        key: b'N',
        modifiers: 5,
    };
    a.change(Action::Shortcut(2, key), &p).unwrap();
    for action in [
        Action::Shortcut(1, key),
        Action::Shortcut(
            2,
            Hotkey {
                key: b'M',
                modifiers: 4,
            },
        ),
        Action::Shortcut(8, key),
        Action::Save(" ".into()),
        Action::Save("a".repeat(41)),
        Action::Bind("demo.exe".into(), "missing".into()),
        Action::Bind("../bad".into(), "".into()),
        Action::Schedule {
            day: None,
            night: None,
            day_start: 120,
            night_start: 120,
        },
    ] {
        assert!(a.change(action, &p).is_err());
    }
    assert_eq!(a.config.shortcuts[2].key, b'N');
    assert_eq!(a.config.shortcuts[1].key, 0);
    assert!(a.config.profiles.is_empty() && a.config.apps.is_empty());
}

#[test]
fn deleting_the_active_profile_cleans_links_and_restores_default() {
    let shared = initial(Profile::default());
    let mut s = shared.lock().unwrap();
    let mut a = Automation::default();
    a.change(
        Action::Save("A".into()),
        &Profile {
            level: 35,
            ..Default::default()
        },
    )
    .unwrap();
    a.change(Action::Bind("a".into(), "A".into()), &s.p)
        .unwrap();
    a.config.night = Some("A".into());
    let requested = a.change(a.cycle(-1), &s.p).unwrap();
    a.resolve(&mut s, requested.as_deref(), true);
    assert!(a.manual);
    assert_eq!(s.p.level, 35);
    a.change(Action::Delete("A".into()), &s.p).unwrap();
    a.resolve(&mut s, None, false);
    assert_eq!(s.p.level, Profile::default().level);
    assert!(a.config.apps.is_empty() && a.config.night.is_none() && !a.manual);
}

#[test]
fn clock_rollover_foreground_and_manual_priority() {
    let mut c = Config::default();
    for name in ["Day", "Night", "Game"] {
        c.profiles
            .insert(name.into(), Look::capture(&Profile::default()));
    }
    c.day = Some("Day".into());
    c.night = Some("Night".into());
    c.day_start = 480;
    c.night_start = 1320;
    c.apps.insert("demo.exe".into(), "Game".into());
    assert_eq!(c.resolve(479, "", None).0, Some("Night"));
    assert_eq!(c.resolve(480, "", None).0, Some("Day"));
    assert_eq!(c.resolve(1319, "", None).0, Some("Day"));
    assert_eq!(c.resolve(1320, "", None).0, Some("Night"));
    assert_eq!(c.resolve(0, "demo.exe", None).0, Some("Game"));
    assert_eq!(c.resolve(0, "demo.exe", Some("Day")).0, Some("Day"));
    assert_eq!(c.resolve(0, "demo.exe", Some("")).0, None);
    c.day_start = 1320;
    c.night_start = 480;
    assert_eq!(c.resolve(0, "", None).0, Some("Day"));
    assert_eq!(c.resolve(480, "", None).0, Some("Night"));
}
