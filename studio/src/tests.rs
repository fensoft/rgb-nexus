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
    use std::fs::OpenOptions;
    let scenario = std::env::var("RGB_BENCH").unwrap();
    let seconds: u64 = std::env::var("RGB_SECONDS").unwrap().parse().unwrap();
    let pid: u32 = std::env::var("RGB_BENCH_PID").unwrap().parse().unwrap();
    let mut p = Profile::default();
    if scenario == "solid" {
        p.mode = 1;
    }
    if scenario == "audio" {
        p.mode = 2;
        p.script = "AudioSpectrum.html".into();
    }
    let shared = initial(p);
    start_engine(shared.clone(), move || {
        let mut pipe = OpenOptions::new()
            .write(true)
            .open(format!(r"\\.\pipe\RgbBench-{pid}"))
            .ok()?;
        Some((
            false,
            Box::new(move |f| pipe.write_all(grid(&f.legacy).as_flattened())),
        ))
    });
    cache_ui_fonts();
    let (adapter, ui) = headless_window().unwrap();
    let mut buffer = vec![Rgb8Pixel::default(); (W * H) as usize];
    let mut session = Session::new(&ui, App::with_state(shared.clone()));
    ui.show().unwrap();
    let start = Instant::now();
    let mut fps = Vec::new();
    while start.elapsed().as_secs() < seconds + 5 {
        let tick = Instant::now();
        if scenario != "hidden" {
            session.draw(&ui);
            adapter.draw_if_needed(|renderer| {
                renderer.render(&mut buffer, W as usize);
            });
        }
        if start.elapsed().as_secs() >= (fps.len() as u64 + 5) {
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
            "hidden" => 125,
            _ => 33,
        };
        thread::sleep(Duration::from_millis(ms).saturating_sub(tick.elapsed()));
    }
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
        let key = app.market.matches()[0].key.clone();
        app.click(950, 200, false);
        assert!(app.market.pending.is_some());
        let start = Instant::now();
        while app.market.pending.is_some() {
            assert!(start.elapsed() < Duration::from_secs(10));
            app.market.poll();
            thread::sleep(Duration::from_millis(10));
        }
        let script = format!("market:{key}");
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
        let source = store::load(&script).unwrap();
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
        assert_eq!(app.shared.lock().unwrap().p.mode, 0);
        assert!(store::load(&script).is_err());
        let (p, _) = backup::prepare_import(&path, &app.market).unwrap();
        backup::restore(&mut app, p).unwrap();
        assert_eq!(
            Profile::parse(&fs::read_to_string(Profile::path()).unwrap()).mode,
            0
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
    let mut m = market::Market::new();
    // Keep a small set of real local recipes, plus unrelated and unsupported rows.
    let mut kept = 0;
    m.rows.retain(|r| {
        if r.source != 3 || r.audio || r.missing_api().is_some() {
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
fn preview_ticks_follow_visibility_and_activity() {
    assert_eq!(preview_interval(true, true), Duration::from_millis(33));
    assert!(preview_interval(true, false) >= Duration::from_millis(66));
    assert_eq!(preview_interval(false, true), Duration::from_millis(500));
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
