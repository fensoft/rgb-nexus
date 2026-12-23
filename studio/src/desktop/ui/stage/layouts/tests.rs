use super::*;

#[test]
fn import_cannot_paint_a_future_hotplug_slot() {
    let mut p = rig();
    let index = p.scene.items.len();
    Arc::make_mut(&mut p.scene)
        .zones
        .paint(index, 0, Some([255, 0, 0]));
    assert!(Saved::import(Saved::capture("Bad", &p).portable()).is_err());
}

fn rig() -> Profile {
    let mut profile = Profile::default();
    workspace::reconcile(
        &mut profile.scene,
        &[
            workspace::fixture("hid", 87, 1),
            workspace::fixture("wled", 90, 2),
            workspace::fixture("kone", 1, 3),
        ],
    );
    profile
}

#[test]
fn portable_layout_does_not_transfer_outputs_bindings_or_local_art() {
    let mut p = rig();
    p.outputs = json!({"wled":"private-address"});
    p.script = "private-script".into();
    p.params = json!({"token":"private-token"});
    let scene = Arc::make_mut(&mut p.scene);
    scene.desk.image = "c".repeat(64);
    scene.items[0].name = "Clavier".into();
    scene.zones.paint(1, 3, Some([25, 50, 75]));
    let saved = Saved::capture("Nuit", &p);
    let mut v = saved.portable();
    let encoded = v.to_string();
    for key in [
        "private-", "binding", "image", "local-1", "effect", "outputs",
    ] {
        assert!(!encoded.contains(key), "{key} leaked");
    }
    v["layout"]["scene"]["items"][0]["binding"] = json!("foreign/device");
    v["layout"]["scene"]["desk"]["image"] = json!("not-a-local-image");
    let imported = Saved::import(v).unwrap();
    assert!(imported.scene.desk.image.is_empty());
    assert!(imported.scene.items.iter().all(|i| i.binding.is_empty()));
    assert_eq!(imported.scene.items[0].name, "Clavier");
    assert_eq!(imported.scene.zones.color(1, 3), Some([25, 50, 75]));
    assert_eq!(saved.scene.items[0].binding, "local-1");
    assert_eq!(saved.scene.desk.image.len(), 64);
}

#[test]
fn switching_restores_layout_and_reconciles_without_touching_effect_or_activation() {
    let mut source = rig();
    source.switch_model("full:iso-105".into());
    source.offsets[0] = (5, 2);
    source.keyboard = "00000409".into();
    source.auto_model = false;
    Arc::make_mut(&mut source.scene).enabled = true;
    let layout = Saved::import(Saved::capture("Desk", &source).portable()).unwrap();
    let mut p = Profile::default();
    p.offsets[0] = (11, 0);
    p.effect = 5;
    p.level = 88;
    p.mode = 2;
    p.script = "current".into();
    p.params = json!({"gain":12});
    p.outputs = json!({"hid":true});
    layout.apply(&mut p, &[workspace::fixture("hid", 105, 10)]);
    assert_eq!(p.scene.items.len(), 3);
    assert_eq!(p.scene.items[0].binding, "local-10");
    assert_eq!(p.scene.items[0].count, 105);
    assert!(!p.scene.enabled);
    assert_eq!((p.effect, p.level, p.mode), (5, 88, 2));
    assert_eq!(p.script, "current");
    assert_eq!(p.params, json!({"gain":12}));
    assert_eq!(p.outputs, json!({"hid":true}));
    assert_eq!(p.model, "full:iso-105");
    assert!(!p.auto_model);
    assert_eq!(p.keyboard, "00000409");
    assert_eq!(p.offsets.len(), 105);
    assert_eq!(p.offsets[0], (5, 2));
    p.switch_model("tkl".into());
    assert_eq!(p.offsets[0], (11, 0));
}

#[test]
fn malformed_layouts_and_sensitive_paths_are_refused() {
    let saved = Saved::capture("Desk", &rig());
    let good = saved.portable();
    for (pointer, value) in [
        ("/format", json!("rgb-hub/windows")),
        ("/version", json!(99)),
        ("/layout/keys", json!([[1, 2]])),
        ("/layout/model", json!("unknown")),
        ("/layout/name", json!("  ")),
        ("/layout/scene/items/0/rect/x", json!(5000)),
    ] {
        let mut v = good.clone();
        *v.pointer_mut(pointer).unwrap() = value;
        assert!(Saved::import(v).is_err(), "{pointer}");
    }
    for path in [
        Profile::path(),
        keyboards::settings_path(),
        library_path(),
        library_path().with_file_name("LAYOUTS.JSON"),
        library_path().with_file_name("calibration.json"),
    ] {
        assert!(check_path(&path).is_err());
    }
}

#[test]
fn the_four_templates_rearrange_real_devices_and_ambilight_traces_the_monitor() {
    let p = rig();
    let mut positions = Vec::new();
    for preset in PRESETS {
        let layout = template(&p, preset);
        assert!(layout.scene.valid());
        assert_eq!(layout.scene.items.len(), 3);
        assert_eq!(layout.scene.items[1].binding, "local-2");
        assert!(layout.scene.desk.show_monitor);
        let keys = layout.scene.items[0].rect;
        assert!(!positions.contains(&keys));
        positions.push(keys);
        if preset == "Ambilight" {
            assert_eq!(layout.scene.items[1].strip, scene::Strip::rectangle());
            assert_eq!(layout.scene.items[1].rect, layout.scene.desk.monitor);
        }
    }
}

#[test]
fn local_library_retains_identity_and_rejects_duplicate_names() {
    let saved = Saved::capture("Soir", &rig());
    let mut encoded = library_value(std::slice::from_ref(&saved));
    let rows = decode_library(encoded.clone()).unwrap();
    assert_eq!(rows[0].scene, saved.scene);
    let duplicate = encoded["layouts"][0].clone();
    encoded["layouts"].as_array_mut().unwrap().push(duplicate);
    encoded["layouts"][1]["name"] = json!("soir");
    assert!(decode_library(encoded).is_err());
}

#[test]
fn create_duplicate_select_replace_and_delete_are_independent_transactions() {
    use slint::platform::Key;
    use Command::*;
    let p = rig();
    let mut app = App::with_state(initial(p.clone()));
    assert!(app.stage.layouts.library.get().is_none());
    app.layout_command(New, false).unwrap();
    for ch in "Soirée".chars() {
        assert!(app.layouts_key(ch));
    }
    assert!(app.layouts_key(char::from(Key::Return)));
    assert_eq!(app.stage.layouts.rows().unwrap()[0].name, "Soirée");
    app.layout_command(Duplicate, false).unwrap();
    assert_eq!(app.stage.layouts.rows().unwrap()[1].name, "Soirée (2)");
    app.layout_command(Rename, false).unwrap();
    app.stage.layouts.name = "soirée".into();
    assert!(app.layout_command(Accept, false).is_err());
    app.stage.layouts.name = "Bureau".into();
    app.layout_command(Accept, false).unwrap();
    assert_eq!(app.stage.layouts.rows().unwrap()[1].name, "Bureau");
    app.layout_command(Preset("Ambilight"), false).unwrap();
    let current = app.shared.lock().unwrap().p.scene.clone();
    assert_ne!(current, p.scene);
    app.layout_command(Load(1), true).unwrap();
    assert_eq!(app.shared.lock().unwrap().p.scene, current);
    app.layout_command(Replace, false).unwrap();
    assert_eq!(app.stage.layouts.rows().unwrap()[1].scene, p.scene);
    app.layout_command(Accept, false).unwrap();
    assert_eq!(app.stage.layouts.rows().unwrap()[1].scene, current);
    assert_eq!(app.stage.layouts.rows().unwrap()[0].scene, p.scene);
    app.layout_command(Load(0), false).unwrap();
    assert_eq!(app.shared.lock().unwrap().p.scene, p.scene);
    app.layout_command(Previous, false).unwrap();
    assert_eq!(app.shared.lock().unwrap().p.scene, current);
    app.layout_command(Load(1), true).unwrap();
    app.layout_command(Delete, false).unwrap();
    assert!(app.layouts_key(char::from(Key::Escape)));
    assert_eq!(app.stage.layouts.rows().unwrap().len(), 2);
    app.layout_command(Delete, false).unwrap();
    app.layout_command(Accept, false).unwrap();
    assert_eq!(app.stage.layouts.rows().unwrap().len(), 1);
    assert_eq!(app.shared.lock().unwrap().p.scene, current);
}

#[test]
fn previous_and_next_pages_target_the_correct_saved_row() {
    let p = rig();
    let mut app = App::with_state(initial(p.clone()));
    let panel = (821, 126, 257, 570);
    let view = app.stage_view(&p.scene);
    let click = |app: &mut App, x, y| {
        assert!(app.layouts_click(x, y, true, view, panel));
    };
    for n in 1..=5 {
        app.stage
            .layouts
            .append(Saved::capture(&format!("Saved {n}"), &p))
            .unwrap();
    }
    assert_eq!(app.stage.layouts.page, 1);
    click(&mut app, 1010, 150);
    assert_eq!(app.stage.layouts.page, 0);
    click(&mut app, 925, 194);
    assert_eq!(app.stage.layouts.selected, Some(0));
    click(&mut app, 1050, 150);
    click(&mut app, 925, 194);
    assert_eq!(app.stage.layouts.selected, Some(4));
    assert!(!app.layouts_click(350, 240, false, view, panel));
}

#[test]
fn updating_a_library_round_trips_locally_without_overwriting_other_files() {
    let dir = std::env::temp_dir().join(format!("nexus-layouts-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let library = dir.join("layouts.json");
    let file = dir.join("soiree.json");
    let mut rows = vec![Saved::capture("Soirée", &rig())];
    assert!(read_library(&library).unwrap().is_empty());
    assert!(!library.exists());
    save_library(&library, &rows).unwrap();
    export_file(&file, &rows[0]).unwrap();
    rows.push(Saved::capture("Autre", &rig()));
    save_library(&library, &rows).unwrap();
    let loaded = read_library(&library).unwrap();
    assert_eq!(loaded.len(), 2);
    assert_eq!(loaded[0].scene.items[0].binding, "local-1");
    let portable = import_file(&file).unwrap();
    assert_eq!(portable.name, "Soirée");
    assert!(portable.scene.items[0].binding.is_empty());
    fs::write(&library, b"not-json").unwrap();
    assert!(read_library(&library).is_err());
    assert_eq!(fs::read(&library).unwrap(), b"not-json");
    fs::remove_file(file).unwrap();
    fs::remove_file(library).unwrap();
    fs::remove_dir(dir).unwrap();
}
