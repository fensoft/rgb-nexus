use super::*;

#[test]
fn canvas_zoom_pan_and_fit_do_not_change_profile() {
    let shared = initial(Profile::default());
    workspace::reconcile(
        &mut shared.lock().unwrap().p.scene,
        &[
            workspace::fixture("hid", 87, 1),
            workspace::fixture("kone", 1, 2),
        ],
    );
    let mut app = App::with_state(shared.clone());
    app.tab = 1;
    app.click(715, 35, false);
    let scene = shared.lock().unwrap().p.scene.clone();
    let before = app.stage_center(scene.items[0].rect);
    app.zoom_stage(before.0, before.1, 1.5);
    let after = app.stage_center(scene.items[0].rect);
    assert!((before.0 - after.0).abs() <= 1 && (before.1 - after.1).abs() <= 1);
    app.pan_start(before.0, before.1);
    app.moving(before.0 - 50, before.1 + 20);
    assert_eq!(
        app.stage_center(scene.items[0].rect),
        (after.0 - 50, after.1 + 20)
    );
    app.stage_release();
    app.fit_stage();
    assert_eq!(app.stage_center(scene.items[0].rect), before);
    assert_eq!(shared.lock().unwrap().p.scene, scene);
}

#[test]
fn layout_switch_is_explicit_and_never_changes_the_scene() {
    let shared = initial(Profile::default());
    let mut app = App::with_state(shared.clone());
    app.tab = 1;
    for (x, open) in [(715, true), (715, true), (570, false), (570, false)] {
        app.click(x, 35, false);
        assert_eq!(app.stage.open, open);
        assert!(!shared.lock().unwrap().p.scene.enabled);
    }
}

#[test]
fn canvas_editor_moves_scales_and_keeps_offline_devices() {
    let shared = initial(Profile::default());
    let surfaces = vec![
        workspace::fixture("hid", 87, 1),
        workspace::fixture("kone", 1, 2),
        workspace::fixture("aura", 16, 3),
    ];
    shared
        .lock()
        .unwrap()
        .apply_status(json!({"surfaces":surfaces,"effectsVersion":2}));
    let mut app = App::with_state(shared.clone());
    app.tab = 1;
    app.click(715, 35, false);
    assert!(app.stage.open);
    app.click(965, 92, false);
    let scene = shared.lock().unwrap().p.scene.clone();
    assert!(scene.enabled);
    let rect = scene.items[0].rect;
    let (x, y) = app.stage_center(rect);
    app.click(x, y, false);
    app.moving(x + 45, y + 22);
    app.finish_stage_drag();
    app.drag = -1;
    let moved = shared.lock().unwrap().p.scene.items[0].rect;
    assert_ne!(moved.x, rect.x);
    app.click(915, 631, false);
    assert!(shared.lock().unwrap().p.scene.items[0].rect.w > moved.w);
    app.click(1020, 428, false);
    for ch in ['9', '0'] {
        app.stage_key(ch, false, false);
    }
    app.click(854, 474, false);
    let mut state = shared.lock().unwrap();
    assert!(state.p.scene.items[0].rect.mirror);
    assert_eq!(state.p.scene.items[0].rect.rotation, 90);
    state.apply_status(json!({"surfaces":[],"effectsVersion":2}));
    assert_eq!(state.p.scene.items.len(), 3);
    let saved = Profile::parse(&state.p.encode());
    assert_eq!(saved.scene, state.p.scene);
}

#[test]
fn v2_layout_detection_probe_and_cancel_are_scoped() {
    let shared = initial(Profile::default());
    let t = scene::Topology {
        device: 22,
        revision: 8,
        name: "test".into(),
        stable: None,
        model: Some("full:iso-105".into()),
        zones: 0,
        leds: vec![(0, 24), (1, 106), (2, 90)],
    };
    let mut app = App::with_state(shared.clone());
    {
        let mut s = shared.lock().unwrap();
        s.apply_status(json!({"active":"rust","keyboards":[t],"effectsVersion":2}));
        s.connected = true;
        s.native_channel = true;
    }
    app.tab = 1;
    app.sync_hardware();
    assert_eq!(app.keys.len(), 105);
    assert_eq!(shared.lock().unwrap().p.keyboard, "0000040c");
    app.click(995, 630, false);
    app.click(228 + app.keys[98].x, 94 + app.keys[98].y, false);
    assert_eq!(
        shared.lock().unwrap().rig.probe.map(|(id, i, _)| (id, i)),
        Some((22, 1))
    );
    app.click(50, 103, false);
    assert!(shared.lock().unwrap().rig.probe.is_none());
    assert_eq!(shared.lock().unwrap().rig.boards[0].keys[1], Some(98));
}

#[test]
fn v2_full_iso_and_calibration_keep_individual_samples() {
    let mut p = Profile::default();
    p.switch_model("full:iso-105".into());
    let keys = models::shape(&p.model, layout());
    assert_eq!(keys.len(), 105);
    p.offsets[104] = (2, 0);
    assert_eq!(Profile::parse(&p.encode()).offsets[104], (2, 0));
    let mut rig = bindings::Rig::default();
    let t = scene::Topology {
        device: 22,
        revision: 8,
        name: "test".into(),
        stable: None,
        model: None,
        zones: 0,
        leds: vec![(0, 24), (1, 106), (2, 90)],
    };
    rig.update(vec![t.clone()]);
    let mut points = models::centers(&keys, &p);
    let routes = bindings::routes(&rig.boards, &mut points);
    assert_eq!(routes[0].indices, [17, 98, 104]);
    let mut colors = vec![[0; 3]; points.len()];
    colors[17] = [0, 0, 255];
    colors[98] = [255, 0, 0];
    let batch = bindings::batch(&colors, &routes, None);
    assert_eq!(batch.devices[0].colors, [[0, 0, 255], [255, 0, 0], [0; 3]]);
    rig.assign(22, 17, 1).unwrap();
    assert_eq!(rig.boards[0].keys, [Some(98), Some(17), Some(104)]);
    rig.update(vec![]);
    rig.update(vec![t]);
    assert_eq!(rig.boards[0].keys[0], Some(17));
}

#[cfg(windows)]
#[test]
#[ignore = "run via tools/benchmark-diagnostics.ps1"]
fn benchmark_studio() {
    let scenario = std::env::var("RGB_BENCH").unwrap();
    let effect = scenario.strip_prefix("effect-");
    let hidden = scenario == "hidden" || effect.is_some();
    let seconds: u64 = std::env::var("RGB_SECONDS").unwrap().parse().unwrap();
    let mut p = Profile::default();
    match effect.unwrap_or(&scenario) {
        "solid" => p.mode = 1,
        "audio" => {
            p.mode = 2;
            p.script = "AudioSpectrum.html".into();
        }
        id if effect.is_some() => {
            p.effect = EFFECTS
                .iter()
                .position(|e| e.id == id)
                .unwrap_or_else(|| panic!("unknown benchmark effect: {id}"));
        }
        _ => {}
    }
    let shared = initial(p);
    shared.lock().unwrap().visible = !hidden;
    if scenario != "absent" {
        rgb_hub::output::simulate_device();
    }
    start_engine(shared.clone());
    cache_ui_fonts();
    let (adapter, ui) = headless_window().unwrap();
    let mut buffer = vec![Rgb8Pixel::default(); (W * H) as usize];
    let mut session = Session::new(&ui, App::with_state(shared.clone()));
    ui.show().unwrap();
    let start = Instant::now();
    let mut fps = Vec::new();
    let mut baseline = None;
    let mut writes = None;
    while start.elapsed().as_secs() < seconds + 5 {
        let elapsed = start.elapsed().as_secs();
        if elapsed >= 4 && baseline.is_none() {
            baseline = rgb_hub::output::status()["delivered"].as_u64();
        }
        if elapsed >= seconds + 4 && writes.is_none() {
            if let Some(first) = baseline {
                let status = rgb_hub::output::status();
                assert_eq!(status["active"], "rust");
                writes = Some(status["delivered"].as_u64().unwrap() - first);
            }
        }
        let tick = Instant::now();
        if !hidden {
            session.draw(&ui);
            adapter.draw_if_needed(|renderer| {
                renderer.render(&mut buffer, W as usize);
            });
        }
        if start.elapsed().as_secs() >= (fps.len() as u64 + 4) {
            let s = shared.lock().unwrap();
            assert!(s.connected && s.render_error.is_none());
            let now = Instant::now();
            fps.push((
                s.script_render
                    .as_ref()
                    .map_or_else(|| s.render.fps(now), |m| m.lock().unwrap().fps(now)),
                s.sent.fps(now),
            ));
        }
        let ms = match scenario.as_str() {
            "solid" => 500,
            _ if hidden => 125,
            _ => 33,
        };
        thread::sleep(Duration::from_millis(ms).saturating_sub(tick.elapsed()));
    }
    println!("WRITES {}", writes.unwrap());
    rgb_hub::output::stop();
    assert!(!fps.is_empty());
    println!(
        "FPS {:.2} {:.2}",
        fps.iter().map(|f| f.0).sum::<f64>() / fps.len() as f64,
        fps.iter().map(|f| f.1).sum::<f64>() / fps.len() as f64
    );
}

#[test]
fn diagnostics_navigation_never_toggles_a_device() {
    let mut app = App::with_state(initial(Profile::default()));
    app.tab = 5;
    app.show_all = true;
    let before = app.shared.lock().unwrap().p.clone();
    app.click(715, 35, false);
    assert!(app.diagnostics);
    app.click(590, 110, false);
    {
        let mut s = app.shared.lock().unwrap();
        assert!(s.p == before);
        assert_eq!(s.bridge_label(), "Hors ligne");
        s.apply_status(json!({"active":"rust","outputs":{"lamp":1}}));
        assert_eq!(s.bridge_label(), "Ancienne version");
        s.connected = true;
        s.apply_status(json!({"active":"rust","diagnostics":[{"id":"lamp","online":false}]}));
        assert_eq!(s.bridge_label(), "En ligne");
        assert!(!s.usb);
        assert_eq!(s.devices[0]["online"], false);
        s.apply_status(Value::Null);
        assert!(s.devices.is_null());
        assert_eq!(s.bridge_label(), "Hors ligne");
    }
    app.shared.lock().unwrap().devices = json!(vec![json!({"id":"lamp","online":true}); 7]);
    app.click(1050, 605, false);
    assert_eq!(app.diagnostic_page, 1);
    app.click(950, 605, false);
    assert_eq!(app.diagnostic_page, 0);
    app.click(715, 35, false);
    assert!(!app.diagnostics);
}

#[test]
fn editor_groups_snaps_aligns_and_resets() {
    let mut app = App::with_state(initial(Profile::default()));
    app.tab = 1;
    let key = |n: usize| (228 + app.keys[n].x, 94 + app.keys[n].y);
    let (a, b) = (key(0), key(1));
    app.click(a.0, a.1, false);
    app.click(b.0, b.1, true);
    app.moving(b.0 + 12, b.1 + 9);
    app.drag = -1;
    assert_eq!(&app.shared.lock().unwrap().p.offsets[..2], &[(10, 5); 2]);
    app.click(610, 500, false);
    let x = |n: usize| app.keys[n].x + app.shared.lock().unwrap().p.offsets[n].0;
    assert_eq!(x(0), x(1));
    app.click(955, 510, false);
    assert_eq!(app.shared.lock().unwrap().p.offsets, [(0, 0); 104]);
    assert!(app.selected.is_empty());
}

#[test]
fn all_screens_render_without_hardware() {
    let mut app = App::with_state(initial(Profile::default()));
    for tab in 0..6 {
        app.tab = tab;
        let scene = Canvas::default();

        app.draw(&scene);
        assert!(scene.items.borrow().len() > 20);
    }
}

#[test]
fn invalid_backup_never_changes_the_active_files() {
    for path in [Profile::path(), keyboards::settings_path()] {
        assert!(backup::verify_destination(&path).is_err());
    }
}

#[test]
fn missing_script_falls_back_without_installing() {
    let mut p = Profile::default();
    p.mode = 2;
    p.script = "market:missing".into();
    let dir = std::env::temp_dir().join(format!("backup-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let file = dir.join("settings.json");
    backup::export(&file, &p).unwrap();
    let (import, msg) = backup::prepare_import(&file, &market::Market::new()).unwrap();
    assert_eq!(import.mode, 0);
    assert!(import.script.is_empty() && msg.contains("not installed"));
    assert_eq!(p.mode, 2);
    fs::remove_file(file).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
fn mapping_preview_tracks_mirror_crop_and_brightness() {
    let mut fields = output_form::defaults("lamp");
    let original = dialog::preview(&fields);
    let change = |fields: &mut [output_form::Field], key: &str, v: &str| {
        fields.iter_mut().find(|f| f.key == key).unwrap().value = v.into();
    };
    change(&mut fields, "mirror", "true");
    assert_eq!(dialog::preview(&fields)[0], original[15]);
    change(&mut fields, "width", "0.5");
    assert_ne!(dialog::preview(&fields)[96 + 19], original[96 + 19]);
    change(&mut fields, "brightness", "0");
    assert_eq!(dialog::preview(&fields)[0], color(0));
}

// Exercise the real cache, background installer, profile and output files in a
// separate process. Never redirect HOME while other test threads are running.
#[test]
fn offline_workflows() {
    if std::env::var_os("NEXUS_TEST_CHILD").is_some() {
        let root = PathBuf::from(std::env::var_os("NEXUS_TEST_CHILD").unwrap());
        assert!(Profile::path().starts_with(&root));
        assert!(market::cache().starts_with(&root));
        let mut app = App::with_state(initial(Profile::default()));
        app.tab = 4;
        app.market.query = "Gravimeter".into();
        app.market.source = 3;
        assert!(app.market.matches().is_empty());
        let row=app.market.rows.iter().find(|row|row.title=="Gravimeter").unwrap();
        let script=row.local.clone().unwrap();
        assert!(row.native && row.preview.is_some());
        assert!(store::load(&script).is_err(),"no Marketplace file should be needed");
        app.click(950,200,false);
        assert!(app.market.pending.is_none());
        app.filters.native = Some(true);
        let mut p = Profile::default();
        let id = app
            .ids(&p)
            .into_iter()
            .find(|&id| {
                id > EFFECTS.len()
                    && app.market.rows[id - EFFECTS.len() - 1].local.as_ref() == Some(&script)
            })
            .unwrap();
        app.choose(&mut p, id);
        app.toggle_star(&mut p, id);
        assert!(app.favorite(&p, id));
        assert_eq!(p.script, script);
        let source = store::test_pack("WLED","Gravimeter");
        assert!(!native::metadata(&source, &Value::Null).0.is_empty());
        assert!(native::probe(&source)
            .unwrap()
            .as_flattened()
            .iter()
            .any(|&v| v > 0));
        app.shared.lock().unwrap().p = p;
        app.save();
        let path = root.join("studio-backup.json");
        backup::export(&path, &app.shared.lock().unwrap().p).unwrap();
        app.click(950, 200, false);
        assert_eq!(app.shared.lock().unwrap().p.mode, 2);
        assert!(store::load(&script).is_err());
        let (p, _) = backup::prepare_import(&path, &app.market).unwrap();
        backup::restore(&mut app, p).unwrap();
        assert_eq!(
            Profile::parse(&fs::read_to_string(Profile::path()).unwrap()).script,
            script
        );
        let fields = output_form::load("mqtt").unwrap();
        let mut values: Vec<_> = fields.iter().map(|f| f.value.clone()).collect();
        let brightness = fields.iter().position(|f| f.key == "brightness").unwrap();
        values[brightness] = "38".into();
        output_form::save("mqtt", &values).unwrap();
        values[brightness] = "110".into();
        assert!(output_form::save("mqtt", &values).is_err());
        assert_eq!(output_form::load("mqtt").unwrap()[brightness].value, "38");
        canvas_shortcuts_in_disposable_profile();
        filtered_downloads(&root);
        return;
    }
    let dir = std::env::temp_dir().join(format!("nexus-workflows-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let result = std::process::Command::new(std::env::current_exe().unwrap())
        .env("HOME", &dir)
        .env("LOCALAPPDATA", &dir)
        .env("NEXUS_TEST_CHILD", &dir)
        .arg("offline_workflows")
        .arg("--nocapture")
        .status()
        .unwrap();
    fs::remove_dir_all(&dir).unwrap();
    assert!(result.success());
}

fn canvas_shortcuts_in_disposable_profile() {
    let shared = initial(Profile::default());
    let devices = [
        workspace::fixture("hid", 87, 1),
        workspace::fixture("kone", 1, 2),
    ];
    shared
        .lock()
        .unwrap()
        .apply_status(json!({"surfaces":devices,"effectsVersion":2}));
    let mut app = App::with_state(shared.clone());
    app.tab = 1;
    app.click(715, 35, false);
    let scene = || shared.lock().unwrap().p.scene.clone();
    let saved = || Profile::parse(&fs::read_to_string(Profile::path()).unwrap()).scene;
    // Commit a numeric field by clicking on the mouse without moving it.
    let (x, y) = app.stage_center(scene().items[1].rect);
    app.click(855, 319, false);
    for ch in "12.5".chars() {
        app.stage_key(ch, false, false);
    }
    app.click(x, y, false);
    app.stage_release();
    assert_eq!(saved().items[0].rect.x, 125);
    let (kx, ky) = app.stage_center(scene().items[0].rect);
    app.click(kx, ky, true);
    app.stage_key('g', true, false);
    let group = scene().items[0].group;
    assert!(group != 0 && group == scene().items[1].group);
    let old = scene();
    app.stage_key(slint::platform::Key::RightArrow.into(), false, false);
    assert_eq!(scene().items[1].rect.x, old.items[1].rect.x + 1);
    app.stage_key('z', true, false);
    assert_eq!(scene(), old);
    app.stage_key('y', true, false);
    assert_eq!(saved().items[0].rect.x, 126);
    app.context_stage(kx, ky);
    app.click(kx + 30, ky.min(H - 400) + 55, false);
    assert!(scene().items.iter().all(|i| i.locked));
    app.stage_key(slint::platform::Key::F11.into(), false, false);
    assert!(app.stage.full);
    app.stage_key(slint::platform::Key::Escape.into(), false, false);
    assert!(app.stage.open && !app.stage.full);
}

#[test]
fn live_library_search_keeps_spaces_and_separates_typing_from_effects() {
    use slint::platform::{Key, PointerEventButton, WindowEvent};
    let (_adapter, ui) = headless_window().unwrap();
    let shared = initial(Profile::default());
    let session = Rc::new(RefCell::new(Session::new(&ui, App::with_state(shared.clone()))));
    connect(&ui, &session);
    ui.show().unwrap();
    session.borrow_mut().draw(&ui);
    let key = |ch: char| {
        let text = slint::SharedString::from(ch.to_string());
        ui.window().dispatch_event(WindowEvent::KeyPressed { text: text.clone() });
        ui.window().dispatch_event(WindowEvent::KeyReleased { text });
    };
    let focus = || {
        let position = slint::LogicalPosition::new(
            ui.get_search_x() as f32 + 22., ui.get_search_y() as f32 + 16.);
        let button = PointerEventButton::Left;
        ui.window().dispatch_event(WindowEvent::PointerPressed { position, button });
        ui.window().dispatch_event(WindowEvent::PointerReleased { position, button });
    };
    focus();
    for ch in "light rail".chars() { key(ch); }
    assert_eq!(session.borrow().app.search.effects, "light rail");
    assert!(!shared.lock().unwrap().paused);
    {
        let mut s = session.borrow_mut();
        s.app.click(73, 166, false);
        s.draw(&ui);
    }
    assert_eq!(ui.get_search_query(), "");
    focus();
    for ch in "snow".chars() { key(ch); }
    assert_eq!(session.borrow().app.search.typing, "snow");
    key(Key::Escape.into());
    assert!(session.borrow().app.search.typing.is_empty());
    assert_eq!(session.borrow().app.search.effects, "light rail");
    assert!(ui.window().is_visible());
    ui.hide().unwrap();
}

#[test]
fn sidebar_shows_app_icon_before_title() {
    let (_adapter, ui) = headless_window().unwrap();
    let app = App::with_state(initial(Profile::default()));
    let mut session = Session::new(&ui, app);
    session.draw(&ui);
    let nodes: Vec<_> = session.model.iter().collect();
    let title = nodes.iter().find(|n| n.label == "RGB Nexus").unwrap();
    let icon = ui.get_app_icon();
    assert!(icon.size().width > 0);
    assert!(nodes.iter().any(|n| {
        n.size < 0 && n.bitmap == icon && n.w == n.h
            && n.x + n.w <= title.x && n.y + n.h / 2 == title.y + title.h / 2
    }));
}

#[test]
fn settings_switches_lighting_navigation_and_effect_header() {
    let mut app = App::with_state(initial(Profile { language: "en".into(), ..Profile::default() }));
    let labels = |app: &App| {
        let c = Canvas::default();
        app.draw(&c);
        let nodes = c.items.borrow();
        nodes.iter().filter(|n| n.x < 190 && n.y >= 90)
            .map(|n| n.label.to_string()).collect::<Vec<_>>()
    };
    let sidebar = labels(&app);
    assert!(sidebar.iter().any(|s| s == "Effect"));
    assert!(sidebar.iter().any(|s| s == "Typing"));
    assert!(!sidebar.iter().any(|s| s == "Layers"));
    let c = Canvas::default();
    app.draw(&c);
    let name = layers::panel::effect_name(EFFECTS[app.shared.lock().unwrap().p.effect].id);
    let nodes = c.items.borrow();
    for (x, top, bottom) in [(56, 90, 134), (220, 0, 76)] {
        let line = |text: &str| nodes.iter().find(|n| {
            n.x == x && n.y >= top && n.y + n.h <= bottom && n.label.as_str() == text
        }).unwrap();
        let title = line("Effect");
        assert!(line(&name).y >= title.y + title.h);
    }
    app.click(710, 35, false);
    assert!(!app.shared.lock().unwrap().paused);
    app.click(73, 670, false);
    let settings = Canvas::default();
    app.draw(&settings);
    let settings = settings.items.borrow();
    for hint in ["Default:", "Custom:"] {
        assert!(settings.iter().any(|n| n.label.starts_with(hint) && n.x + n.w <= 642));
    }
    app.click(970, 266, false);
    assert_eq!(app.tab, 3);
    assert!(app.shared.lock().unwrap().p.is_manual());
    let sidebar = labels(&app);
    assert!(sidebar.iter().any(|s| s == "Layers"));
    assert!(!sidebar.iter().any(|s| s == "Typing" || s == "Effect"));
    app.click(745, 266, false);
    assert!(!app.shared.lock().unwrap().p.is_manual());
    assert!(!app.layers.open);
}

#[test]
fn keyboard_labels_are_independent_of_menu_language() {
    for (language, keyboard, escape, shift) in [
        ("fr", "00000409", "Esc", "Shift"),
        ("en", "0000040c", "Éch", "Maj"),
    ] {
        let mut app = App::with_state(initial(Profile {
            language: language.into(),
            keyboard: keyboard.into(),
            ..Profile::default()
        }));
        for tab in [0, 1] {
            app.tab = tab;
            let c = Canvas::default();
            app.draw(&c);
            let nodes = c.items.borrow();
            for label in [escape, shift] {
                assert!(nodes.iter().any(|n| n.y >= 76 && n.y < 356 && n.label.as_str() == label),
                    "{language}/{keyboard}: missing {label} on tab {tab}");
            }
        }
    }
}

#[test]
fn compact_keyboard_fits_long_legends_inside_the_key() {
    let app = App::with_state(initial(Profile::default()));
    let canvas = Canvas::default();
    app.draw(&canvas);
    let nodes = canvas.items.borrow();
    for label in ["Menu", "Pause"] {
        let key = nodes.iter().find(|n| n.label.as_str() == label && n.y >= 76 && n.y < app.layout.bar()).unwrap();
        assert!(key.size <= 9, "{label}: {}px in {}px", key.size, key.w);
    }
}

#[test]
fn typing_cards_do_not_stretch_low_resolution_color_grids() {
    let mut app = App::with_state(initial(Profile::default()));
    app.click(73, 166, false);
    let canvas = Canvas::default();
    app.draw(&canvas);
    let nodes = canvas.items.borrow();
    let mut samples = nodes.iter().filter(|n| {
        n.y >= app.layout.bar() + 166 && n.w == 42 && n.size < 0
    }).peekable();
    assert!(samples.peek().is_some());
    assert!(samples.all(|n| n.bitmap.size().width >= n.w as u32));
}

#[test]
fn typing_has_none_but_no_pause_output_or_disable_controls() {
    let profile = Profile {
        language: "en".into(),
        ..Profile::default()
    };
    let mut app = App::with_state(initial(profile));
    app.click(73, 166, false);
    for selected_none in [false, true] {
        if selected_none {
            app.click(250, app.layout.bar() + 180, false);
        }
        let canvas = Canvas::default();
        app.draw(&canvas);
        let nodes = canvas.items.borrow();
        assert!(nodes.iter().any(|n| {
            n.label.as_str() == "None" && n.y >= app.layout.bar() + 166
        }));
        assert!(!nodes.iter().any(|n| n.x == 162 && n.y == 163 && n.w == 7 && n.h == 7));
        // The physical Pause key is still drawn in the keyboard preview.
        for label in ["Pause", "Reprendre"] {
            assert!(!nodes.iter().any(|n| n.y < 76 && n.label.as_str() == tr(label)));
        }
        for label in [
            "Sortie scène", "Aperçu seul", "Activer", "Désactiver",
            "Désactiver le calque", "Activer le calque", "Cette session",
        ] {
            assert!(
                !nodes.iter().any(|n| n.label.as_str() == tr(label)),
                "{label}"
            );
        }
        assert!(app.layers_key(' '));
    }
}

#[test]
fn download_button_counts_all_pages_in_english() {
    let profile = Profile {
        language: "en".into(),
        ..Profile::default()
    };
    let mut app = App::with_state(initial(profile.clone()));
    app.market.source = 3;
    app.market.page = 1;
    let count = app
        .market
        .matches()
        .iter()
        .filter(|r| r.downloadable())
        .count();
    let canvas = Canvas::default();

    app.market.draw(&canvas, &profile);
    let label = format!("Download all ({count})");
    assert!(canvas
        .items
        .borrow()
        .iter()
        .any(|n| n.label.as_str() == label));
    app.market.filter = 3;
    app.market.click(740, 630);
    assert!(app.market.pending.is_none());
}

fn filtered_downloads(root: &std::path::Path) {
    // Exercise the downloader in a build without native modules.
    let mut m = market::Market::without_native_modules();
    // Keep a small set of real local recipes, plus unrelated and unsupported rows.
    let mut kept = 0;
    m.rows.retain(|r| {
        if r.source != 3 || r.category == market::Category::Audio || r.missing_api().is_some() {
            return true;
        }
        kept += 1;
        kept <= 12
    });
    m.source = 3;
    m.filter = 2;
    m.query = "wled".into();
    let keys: Vec<_> = m
        .matches()
        .iter()
        .filter(|r| r.missing_api().is_none())
        .map(|r| r.key.clone())
        .collect();
    assert!(keys.len() > market::PAGE);
    let dir = market::cache();
    assert!(dir.starts_with(root));
    // A previous install must not be overwritten. One failed install must
    // not prevent the final page from being processed.
    m.install(keys[0].clone());
    wait_for_downloads(&mut m);
    let existing = dir.join(format!("{}.json", keys[0]));
    fs::write(&existing, br#"{"ok":true,"previous":true}"#).unwrap();
    fs::create_dir(dir.join(format!("{}.html", keys[1]))).unwrap();
    m.page = 1;
    m.click(740, 630);
    assert!(
        m.pending.is_some(),
        "all-pages button should start a download"
    );
    m.query = "no longer matches".into();
    m.source = 2;
    wait_for_downloads(&mut m);
    let progress = m.batch.as_ref().unwrap();
    assert_eq!(
        (progress.done, progress.total, progress.failed),
        (keys.len() - 1, keys.len() - 1, 1)
    );
    assert!(fs::read_to_string(existing).unwrap().contains("previous"));
    for r in &m.rows {
        if r.key == keys[1] {
            assert!(!r.reason.is_empty());
        } else if keys.contains(&r.key) {
            assert!(r.local.is_some(), "missing {}", r.title);
        } else {
            assert!(
                !dir.join(format!("{}.json", r.key)).exists(),
                "unexpected {}",
                r.title
            );
        }
    }
    m.click(740, 630);
    assert!(m.pending.is_none());

    m.source = 4;
    m.filter = 0;
    m.query.clear();
    m.click(740, 630);
    m.click(740, 630);
    wait_for_downloads(&mut m);
    let batch = m.batch.unwrap();
    assert!(batch.cancelled && batch.done < batch.total);
}

fn wait_for_downloads(m: &mut market::Market) {
    let start = Instant::now();
    while m.pending.is_some() {
        assert!(start.elapsed() < Duration::from_secs(30));
        m.poll();
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn wled_live_and_release() {
    let socket = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let dest = socket.local_addr().unwrap();
    let feed = inputs::Feed::listen(socket).unwrap();
    let sender = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
    let frame = [[19, 25, 45]; 87];
    sender.send_to(&packet(&frame), dest).unwrap();
    let wait_for = |expected| {
        let until = Instant::now() + Duration::from_secs(2);
        while feed.read() != expected {
            assert!(Instant::now() < until);
            thread::sleep(Duration::from_millis(5));
        }
    };
    wait_for(Some(models::expand(frame)));
    sender.send_to(&[2, 0], dest).unwrap();
    wait_for(None);
}

#[test]
#[ignore = "fetches pinned effects into a disposable cache"]
fn online_workflows() {
    // When run explicitly, prepare the full input test corpus without touching
    // the user's installed scripts or enabling macOS audio capture.
    if let Some(dir) = std::env::var_os("NEXUS_ONLINE_TEST_CHILD") {
        assert!(market::cache().starts_with(&dir));
        let m = market::Market::new();
        for (repo, title) in [
            ("", "Perlin Hue"),
            ("", "Audio Bubbles"),
            ("Pixelblaze", "KITT"),
            ("WLED", "Rainbow"),
            ("LedFx", "Bands"),
            ("OpenRGB", "Comet"),
            ("FastLED", "Pacifica"),
        ] {
            let item = m
                .rows
                .iter()
                .find(|r| {
                    r.variants()
                        .any(|v| v.title == title && (repo.is_empty() || v.repo == repo))
                })
                .unwrap();
            store::install(&item.key).unwrap_or_else(|e| panic!("{title}: {e}"));
        }
        return;
    }
    let dir = std::env::temp_dir().join(format!("nexus-network-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let ok = [
        "online_workflows",
        "marketplace_streams",
        "community_streams",
        "native::tests::audit",
    ]
    .iter()
    .all(|test| {
        std::process::Command::new(std::env::current_exe().unwrap())
            .env("HOME", &dir)
            .env("LOCALAPPDATA", &dir)
            .env("NEXUS_ONLINE_TEST_CHILD", &dir)
            .env_remove("RGB_NEXUS_LOOPBACK_DEVICE")
            .args(["--ignored", "--nocapture", test])
            .status()
            .unwrap()
            .success()
    });
    fs::remove_dir_all(&dir).unwrap();
    assert!(ok);
}

#[test]
fn unchanged_previews_keep_their_image_handles() {
    let a = Canvas::default();
    a.bitmap(0, 0, 10, 10, 1, 1, &[0x227788]);
    let first = a.items.borrow()[0].clone();
    let b = Canvas {
        previous: Some(Rc::new(VecModel::from(vec![first.clone()]))),
        ..Default::default()
    };
    b.bitmap(0, 0, 10, 10, 1, 1, &[0x227788]);
    assert_eq!(b.items.borrow()[0], first);
    b.items.borrow_mut().clear();
    b.bitmap(0, 0, 10, 10, 1, 1, &[0x227789]);
    assert_ne!(b.items.borrow()[0], first);
}

#[test]
fn scene_node_comparison_ignores_unused_images_but_detects_visible_changes() {
    let text = Node {
        x: 10,
        y: 20,
        w: 100,
        h: 30,
        size: 15,
        label: "Échap".into(),
        ..Default::default()
    };
    assert!(same_scene_node(&text, &text.clone()));
    let mut edited = text.clone();
    edited.label = "Esc".into();
    assert!(!same_scene_node(&text, &edited));
    edited = text.clone();
    edited.crop_w = 20;
    assert!(!same_scene_node(&text, &edited));
    edited = text.clone();
    edited.ink = color(0xff0000);
    assert!(!same_scene_node(&text, &edited));
    let a = Canvas::default();
    a.bitmap(0, 0, 10, 10, 1, 1, &[0x123456]);
    let image = a.items.borrow()[0].clone();
    assert!(same_scene_node(&image, &image.clone()));
    a.items.borrow_mut().clear();
    a.bitmap(0, 0, 10, 10, 1, 1, &[0x654321]);
    assert!(!same_scene_node(&image, &a.items.borrow()[0]));
}

#[test]
fn effect_preview_marks_only_dynamic_nodes() {
    let c = Canvas::default();
    c.rect(0, 0, 10, 10, 0, 0x112233);
    c.begin_effect_preview();
    c.rect(1, 1, 8, 8, 0, 0x445566);
    c.end_effect_preview();
    c.rect(2, 2, 2, 2, 0, 0x778899);
    assert_eq!(c.effect_preview.get(), Some((1, 2)));
    assert_eq!(c.items.borrow().len(), 3);
}

#[test]
fn scene_segments_isolate_animated_thumbnails_without_reordering() {
    let segments = scene_segments(8, (2, 4), &[5, 7]).unwrap();
    assert_eq!(segments, vec![
        (0, 2, true), (2, 4, false), (4, 5, true),
        (5, 6, false), (6, 7, true), (7, 8, false),
    ]);
    assert_eq!(scene_segments(4, (1, 3), &[3]).unwrap(), vec![
        (0, 1, true), (1, 4, false),
    ]);
    assert!(scene_segments(4, (1, 5), &[]).is_none());
    assert!(scene_segments(4, (1, 2), &[4]).is_none());
}

#[test]
fn animated_thumbnail_records_its_original_scene_position() {
    let c = Canvas::default();
    c.rect(0, 0, 10, 10, 0, 0);
    c.animated_bitmap(0, 0, 10, 10, 1, 1, &[0xabcdef]);
    assert_eq!(&*c.animated_nodes.borrow(), &[1]);
    assert_eq!(c.items.borrow().len(), 2);
}

#[test]
fn split_scene_reuses_full_model_for_images_and_resynchronizes_on_exit() {
    let c = Canvas::default();
    c.rect(1, 2, 10, 10, 0, 0x112233);
    c.bitmap(3, 4, 10, 10, 1, 1, &[0x112233]);
    let original = c.items.into_inner();
    let model = VecModel::from(original.clone());
    let next = Canvas::default();
    next.rect(1, 2, 10, 10, 0, 0xaabbcc);
    next.bitmap(3, 4, 10, 10, 1, 1, &[0xaabbcc]);
    let changed = next.items.into_inner();
    sync_full_scene(&model, changed.clone(), true);
    assert!(same_scene_node(&model.row_data(0).unwrap(), &original[0]));
    assert!(same_scene_node(&model.row_data(1).unwrap(), &changed[1]));
    sync_full_scene(&model, changed.clone(), false);
    assert!(same_scene_node(&model.row_data(0).unwrap(), &changed[0]));
    assert!(same_scene_node(&model.row_data(1).unwrap(), &changed[1]));
}

#[test]
fn experimental_layers_do_not_mix_with_partial_rendering() {
    assert!(experimental_layers_allowed(true, false));
    assert!(!experimental_layers_allowed(true, true));
    assert!(!experimental_layers_allowed(false, false));
}

#[test]
fn layered_scene_preserves_paint_order_and_dynamic_updates() {
    let (_adapter, ui) = headless_window().unwrap();
    ui.show().unwrap();
    let c = Canvas::default();
    c.rect(20, 20, 120, 80, 0, 0x112233);
    c.rect(30, 30, 80, 60, 0, 0x55aa44);
    c.text(35, 40, 70, 30, 15, WHITE, "Preview", true);
    let nodes = c.items.into_inner();
    ui.set_scene(Rc::new(VecModel::from(nodes.clone())).into());
    let original = ui.window().take_snapshot().unwrap();
    let before = Rc::new(VecModel::from(vec![nodes[0].clone()]));
    let dynamic = Rc::new(VecModel::from(vec![nodes[1].clone()]));
    let after = Rc::new(VecModel::from(vec![nodes[2].clone()]));
    ui.set_scene_parts(Rc::new(VecModel::from(vec![
        ScenePart { items: before.into(), cached: true },
        ScenePart { items: dynamic.clone().into(), cached: false },
        ScenePart { items: after.into(), cached: true },
    ])).into());
    ui.set_split_scene(true);
    let layered = ui.window().take_snapshot().unwrap();
    assert_eq!(layered.as_bytes(), original.as_bytes());
    let mut changed = nodes[1].clone();
    changed.ink = color(0xcc2233);
    dynamic.set_row_data(0, changed);
    let updated = ui.window().take_snapshot().unwrap();
    assert_ne!(updated.as_bytes(), layered.as_bytes());
    ui.hide().unwrap();
}

#[test]
fn experimental_layers_only_split_effects_and_keep_all_nodes() {
    let (_adapter, ui) = headless_window().unwrap();
    let mut session = Session::new(&ui, App::with_state(initial(Profile::default())));
    session.use_layers = true;
    session.draw(&ui);
    assert!(ui.get_split_scene());
    let count: usize = session.layers.iter().map(|l| l.model.row_count()).sum();
    assert_eq!(count, session.model.row_count());
    let flattened: Vec<_> = session.layers.iter().flat_map(|l| l.model.iter()).collect();
    for (i, node) in flattened.iter().enumerate() {
        assert!(same_scene_node(node, &session.model.row_data(i).unwrap()));
    }
    session.app.layers.open = true;
    session.draw(&ui);
    assert!(!ui.get_split_scene());
    session.app.layers.open = false;
    session.app.set_composition_manual(true);
    session.draw(&ui);
    assert!(!ui.get_split_scene());
    session.app.tab = 2;
    session.draw(&ui);
    assert!(!ui.get_split_scene());
}

#[test]
fn hovered_native_thumbnail_gets_its_own_dynamic_layer() {
    let (_adapter, ui) = headless_window().unwrap();
    ui.show().unwrap();
    let mut session = Session::new(&ui, App::with_state(initial(Profile::default())));
    session.use_layers = true;
    session.app.hover = 0;
    session.draw(&ui);
    let dynamic: Vec<_> = session.layers.iter().filter(|layer| !layer.cached).collect();
    assert_eq!(dynamic.len(), 2);
    assert_eq!(dynamic[1].model.row_count(), 1);
    assert!(dynamic[1].model.row_data(0).unwrap().size < 0);
    let previous: Vec<_> = session.layers.iter().map(|layer| layer.model.clone()).collect();
    session.draw(&ui);
    assert_eq!(previous.len(), session.layers.len());
    for (old, layer) in previous.iter().zip(&session.layers) {
        assert!(Rc::ptr_eq(old, &layer.model));
    }
    session.app.hover = -1;
    session.draw(&ui);
    assert_eq!(session.layers.iter().filter(|layer| !layer.cached).count(), 1);
    let layered = ui.window().take_snapshot().unwrap();
    session.use_layers = false;
    session.draw(&ui);
    let unsplit = ui.window().take_snapshot().unwrap();
    assert_eq!(layered.as_bytes(), unsplit.as_bytes());
    ui.hide().unwrap();
}

#[test]
fn live_script_thumbnail_gets_its_own_dynamic_layer() {
    let (_adapter, ui) = headless_window().unwrap();
    let mut profile = Profile::default();
    profile.mode = 2;
    profile.script = "AudioSpectrum.html".into();
    let script = profile.script.clone();
    let shared = initial(profile);
    shared.lock().unwrap().receiving = true;
    let mut app = App::with_state(shared.clone());
    // The user's installation may have disabled the bundled audio script.
    // Only the in-memory fixture needs it for this thumbnail test.
    app.market
        .rows
        .iter_mut()
        .find(|row| row.title == "Aurore sonore")
        .unwrap()
        .local = Some(script);
    let mut session = Session::new(&ui, app);
    session.use_layers = true;
    let position = {
        let state = shared.lock().unwrap();
        session.app.ids(&state.p).iter().position(|&i| session.app.selected_id(&state.p, i)).unwrap()
    };
    session.app.page = position / session.app.layout.count();
    session.draw(&ui);
    let dynamic: Vec<_> = session.layers.iter().filter(|layer| !layer.cached).collect();
    assert_eq!(dynamic.len(), 2);
    assert_eq!(dynamic[1].model.row_count(), 1);
    let hover = {
        let state = shared.lock().unwrap();
        let ids = session.app.ids(&state.p);
        ids.iter()
            .skip(session.app.page * session.app.layout.count())
            .take(session.app.layout.count())
            .position(|&id| id < EFFECTS.len())
            .unwrap()
    };
    session.app.hover = hover as i32;
    session.draw(&ui);
    assert_eq!(session.layers.iter().filter(|layer| !layer.cached).count(), 3);
}

#[test]
fn hovered_thumbnail_layers_match_unsplit_pixels() {
    let (_adapter, ui) = headless_window().unwrap();
    ui.show().unwrap();
    let mut session = Session::new(&ui, App::with_state(initial(Profile::default())));
    session.use_layers = true;
    session.app.hover = 0;
    session.draw(&ui);
    let layered = ui.window().take_snapshot().unwrap();
    ui.set_split_scene(false);
    let unsplit = ui.window().take_snapshot().unwrap();
    assert_eq!(layered.as_bytes(), unsplit.as_bytes());
    ui.hide().unwrap();
}

#[test]
fn experimental_effect_layers_match_original_screen() {
    let (_adapter, ui) = headless_window().unwrap();
    ui.show().unwrap();
    let mut session = Session::new(&ui, App::with_state(initial(Profile::default())));
    session.draw(&ui);
    let original = ui.window().take_snapshot().unwrap();
    session.use_layers = true;
    session.draw(&ui);
    let layered = ui.window().take_snapshot().unwrap();
    assert_eq!(layered.as_bytes(), original.as_bytes());
    session.app.page = 1;
    session.draw(&ui);
    let next_layered = ui.window().take_snapshot().unwrap();
    session.use_layers = false;
    session.draw(&ui);
    let next_original = ui.window().take_snapshot().unwrap();
    assert_eq!(next_layered.as_bytes(), next_original.as_bytes());
    ui.hide().unwrap();
}

#[test]
#[ignore = "timing benchmark; run in release mode"]
fn prism_preview_benchmark() {
    cache_ui_fonts();
    use slint::platform::{
        software_renderer::{MinimalSoftwareWindow, RepaintBufferType},
        Platform, WindowAdapter,
    };
    struct Display(Rc<MinimalSoftwareWindow>);
    impl Platform for Display {
        fn create_window_adapter(&self) -> Result<Rc<dyn WindowAdapter>, slint::PlatformError> {
            Ok(self.0.clone())
        }
    }
    let adapter = MinimalSoftwareWindow::new(RepaintBufferType::NewBuffer);
    slint::platform::set_platform(Box::new(Display(adapter.clone()))).unwrap();
    let ui = Studio::new().unwrap();
    adapter.set_size(slint::PhysicalSize::new(W as u32, H as u32));
    let state = initial(Profile::parse(
        r#"{"effect":"prism","level":100,"language":"en","speed":189}"#,
    ));
    let effect = &EFFECTS[state.lock().unwrap().p.effect];
    let mut session = Session::new(&ui, App::with_state(state.clone()));
    ui.show().unwrap();
    let mut timings = Vec::new();
    for frame in 0..65 {
        state.lock().unwrap().frame = models::expand(effect.render(frame as f32 * 1.89 / 30.));
        let start = Instant::now();
        session.draw(&ui);
        std::hint::black_box(ui.window().take_snapshot().unwrap());
        if frame >= 5 {
            timings.push(start.elapsed());
        }
    }
    timings.sort();
    println!(
        "Prism (60 full previews): median {:?}, p95 {:?}",
        timings[30], timings[56]
    );
    ui.hide().unwrap();
}

#[test]
fn preview_fonts_do_not_reopen_files_on_every_frame() {
    use i_slint_common::sharedfontdb::{fontdb, FONT_DB};
    cache_ui_fonts();
    if std::env::var_os("SLINT_DEFAULT_FONT").is_some() {
        return;
    }
    FONT_DB.with_borrow(|db| {
        for weight in [fontdb::Weight::NORMAL, fontdb::Weight::SEMIBOLD] {
            let query = fontdb::Query {
                weight,
                ..Default::default()
            };
            let id = db.query_with_family(query, None).unwrap();
            let (source, _) = db.face_source(id).unwrap();
            if let fontdb::Source::File(path) = source {
                assert!(
                    path.metadata().unwrap().len() > 2 * 1024 * 1024,
                    "ordinary UI fonts should be cached"
                );
            }
        }
    });
}

#[test]
fn tray_release_requires_continuous_hiding() {
    let mut hidden = None;
    let t = Instant::now();
    let later = t + Duration::from_secs(10);
    assert!(!release_due(&mut hidden, true, t));
    assert!(!release_due(&mut hidden, true, t + Duration::from_millis(500)));
    assert!(!release_due(&mut hidden, false, later));
    assert!(!release_due(&mut hidden, true, later));
    assert!(release_due(&mut hidden, true, later + Duration::from_secs(10)));
    assert!(!release_due(&mut hidden, false, later + Duration::from_secs(11)));
}

#[test]
fn tray_release_preserves_unsaved_dialog_and_rebinds_session() {
    let (_adapter, ui) = headless_window().unwrap();
    let session = Rc::new(RefCell::new(Session::new(
        &ui,
        App::with_state(initial(Profile::default())),
    )));
    session.borrow_mut().app.tab = 2;
    ui.set_dialog("Editing".into());
    let weak = ui.as_weak();
    let mut window = TrayWindow { ui: Some(ui), ..Default::default() };
    let t = Instant::now();
    window.collect(t);
    window.collect(t + Duration::from_secs(8));
    assert_eq!(window.ui.as_ref().unwrap().get_dialog(), "Editing");
    window.ui.as_ref().unwrap().set_dialog(Default::default());
    window.collect(t + Duration::from_secs(9));
    window.collect(t + Duration::from_secs(13));
    assert!(window.ui.is_none() && weak.upgrade().is_none());
    window.reveal(&session).unwrap();
    let ui = window.ui.as_ref().unwrap();
    session.borrow_mut().draw(ui);
    assert_eq!(session.borrow().app.tab, 2);
    assert!(ui.get_scene().row_count() > 0);
    ui.hide().unwrap();
}

#[test]
fn preview_ticks_follow_visibility_and_activity() {
    assert_eq!(preview_interval(true, true, true), Duration::from_millis(33));
    assert_eq!(preview_interval(true, true, false), Duration::from_millis(66));
    assert!(preview_interval(true, false, true) >= Duration::from_millis(66));
    assert_eq!(preview_interval(false, true, false), Duration::from_millis(500));
}

#[test]
fn native_action_wakes_hidden_ui_timer() {
    let timer = Rc::new(Timer::default());
    timer.start(TimerMode::Repeated, Duration::from_millis(500), || {});
    install_platform_waker(&timer);
    wake_platform_events();
    assert!(timer.interval() <= Duration::from_millis(1));
}

#[test]
fn narrow_windows_use_the_same_geometry_for_draw_and_resize_checks() {
    assert_eq!(scene_size(900, 850), (W, H));
    assert_eq!(scene_size(1400, 620), (W, H));
    assert_eq!(scene_size(1400, 850), (1400, 850));
    assert_eq!(scene_size(3840, 2160), (1600, 900));
    assert_eq!(scene_size(2560, 1600), (1440, 900));
}

#[test]
fn quickjs_status_badges_render_and_reveal_diagnostics_on_hover() {
    use inputs::loops::{Phase, Status};
    let (_adapter, ui) = headless_window().unwrap();
    let mut profile = Profile::default();
    profile.mode = 2;
    profile.script = "user:badge-test".into();
    let shared = initial(profile);
    let mut session = Session::new(&ui, App::with_state(shared.clone()));
    // Keep the mock script installed when Settings switches to the custom stack.
    session.app.market.register_script(store::imports::Script {
        id: "user:badge-test".into(),
        title: "Test effect".into(),
        html: "<script>const level = engine.audio;</script>".into(),
        preview: [[0; 3]; 87],
    });
    for phase in [Phase::Direct, Phase::Capture, Phase::Checking, Phase::Verified, Phase::Approximate] {
        shared.lock().unwrap().base_cache = Some(("user:badge-test".into(), Status {
            phase,
            captured_ms: 12500.,
            ..Default::default()
        }));
        session.draw(&ui);
        let (x, y, _) = session.app.badges.borrow()[0];
        let count = session.model.row_count();
        assert!(session.app.move_badge(x+10, y+10));
        session.draw(&ui);
        assert!(session.model.row_count() > count);
        assert!(session.app.move_badge(-1,-1));
    }
    session.app.set_composition_manual(true);
    session.draw(&ui);
    assert_eq!(session.app.badges.borrow().len(),1);
}

#[test]
fn native_badge_shows_render_fps_instead_of_loop_progress_on_hover() {
    use inputs::loops::{Phase, Status};
    let (_adapter, ui) = headless_window().unwrap();
    for (language, expected) in [
        (
            "fr",
            ["natif Rust", "Sans QuickJS", "précalcul", "cache de boucle"],
        ),
        (
            "en",
            ["Native Rust", "No QuickJS", "precomputation", "loop cache"],
        ),
    ] {
        let profile = Profile {
            mode: 2,
            script: "AudioSpectrum.html".into(),
            language: language.into(),
            ..Profile::default()
        };
        let shared = initial(profile);
        shared.lock().unwrap().base_cache = Some((
            "AudioSpectrum.html".into(),
            Status {
                phase: Phase::Native,
                calculated: 29.8,
                ..Default::default()
            },
        ));
        let mut session = Session::new(&ui, App::with_state(shared));
        session.draw(&ui);
        let (x, y, _) = session.app.badges.borrow()[0];
        let count = session.model.row_count();
        assert!(session.app.move_badge(x + 10, y + 10));
        session.draw(&ui);
        let tip = session
            .model
            .iter()
            .skip(count)
            .map(|node| node.label.to_string())
            .collect::<Vec<_>>()
            .join("\n");
        for part in expected {
            assert!(tip.contains(part), "{tip}");
        }
        assert!(tip.contains("29.8 FPS"), "{tip}");
        assert!(!tip.contains('%') && !tip.contains("MiB"), "{tip}");
        assert!(session.app.move_badge(-1, -1));
        session.draw(&ui);
        assert_eq!(session.model.row_count(), count);
    }
}
