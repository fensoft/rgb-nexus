use super::*;
const MAX_BYTES: usize = 8 * 1024 * 1024;

fn encode(p: &Profile) -> Vec<u8> {
    let mut profile: Value = serde_json::from_str(&p.encode()).unwrap();
    profile["scene"]["desk"]["image"] = json!("");
    for item in profile["scene"]["items"].as_array_mut().unwrap() {
        item.as_object_mut().unwrap().remove("binding");
    }
    serde_json::to_vec(&json!({"format":"rgb-hub/windows","version":2,"profile":profile})).unwrap()
}
fn decode(bytes: &[u8]) -> Result<Profile, &'static str> {
    let invalid = "Invalid or incompatible RGB Nexus settings.";
    let v: Value = serde_json::from_slice(bytes).map_err(|_| invalid)?;
    let p = &v["profile"];
    if v["format"] != "rgb-hub/windows"
        || !matches!(v["version"].as_u64(), Some(1 | 2))
        || !EFFECTS.iter().any(|e| p["effect"] == e.id)
        || !p["level"].as_i64().is_some_and(|x| (0..=100).contains(&x))
        || !p["speed"].as_i64().is_some_and(|x| (10..=300).contains(&x))
        || !p["mode"].as_u64().is_some_and(|x| x <= 2)
        || !p["fixed"].as_u64().is_some_and(|x| x <= 0xffffff)
        || !p["outputs"]
            .as_object()
            .is_some_and(|o| o.values().all(Value::is_boolean))
        || !p["params"]
            .as_object()
            .is_some_and(|o| o.values().all(Value::is_object))
        || !p["positions"].is_object()
        || !p["keys"]
            .as_array()
            .is_some_and(|a| a.len() == 104 || (a.len() == 105 && p["model"] == "full:iso-105"))
        || !["snap", "wled"].iter().all(|k| p[*k].is_boolean())
        || !["favorites", "extra_favs"].iter().all(|k| {
            p[*k]
                .as_array()
                .is_some_and(|a| a.iter().all(Value::is_string))
        })
        || !["language", "keyboard", "model", "script"]
            .iter()
            .all(|k| p[*k].is_string())
    {
        return Err(invalid);
    }
    let mut restored = Profile::parse(&p.to_string());
    if let Some(value) = p.get("composition") {
        let modes: composition_modes::Modes =
            serde_json::from_value(value.clone()).map_err(|_| invalid)?;
        // Local loading can recover damaged settings; an import must instead
        // reject them rather than overwrite a working mode with a fallback.
        if modes != restored.composition
            || modes.other.as_ref().is_some_and(|other| {
                !other
                    .params
                    .as_object()
                    .is_some_and(|o| o.values().all(Value::is_object))
            })
        {
            return Err(invalid);
        }
    }
    if v["version"] == 2 {
        if p.get("mix").is_some_and(|v| {
            serde_json::from_value::<compositor::Mix>(v.clone()).map_or(true, |m| !m.valid())
        }) {
            return Err(invalid);
        }
        let mut scene: scene::Scene =
            serde_json::from_value(p["scene"].clone()).map_err(|_| invalid)?;
        if !workspace::valid_scene(&scene) {
            return Err(invalid);
        }
        for item in &mut scene.items {
            item.binding.clear();
        }
        scene.desk.image.clear();
        restored.scene = Arc::new(scene);
    } else {
        restored.scene = Default::default();
    }
    Ok(restored)
}

pub(super) fn export(path: &std::path::Path, profile: &Profile) -> Result<(), String> {
    verify_destination(path)?;
    let bytes = encode(profile);
    if bytes.len() > MAX_BYTES {
        return Err("Settings exceed 8 MiB.".into());
    }
    let tmp = path.with_extension(format!("json.{}.tmp", std::process::id()));
    let mut file = fs::File::create_new(&tmp).map_err(|e| e.to_string())?;
    let result = file.write_all(&bytes).and_then(|_| file.sync_all());
    drop(file);
    if let Err(e) = result.and_then(|_| fs::rename(&tmp, path)) {
        let _ = fs::remove_file(tmp);
        return Err(e.to_string());
    }
    Ok(())
}

pub(super) fn verify_destination(path: &std::path::Path) -> Result<(), String> {
    let protected = [
        Profile::path(),
        keyboards::settings_path(),
        Profile::path().with_extension("pre-scene.json"),
        Profile::path().with_file_name("calibration.json"),
        Profile::path().with_file_name("layouts.json"),
        automation::path(),
    ];
    if protected.iter().any(|p| path == p) {
        return Err("Choose a backup file outside the active settings files.".into());
    }
    if let Ok(target) = path.canonicalize() {
        if protected
            .iter()
            .any(|file| file.canonicalize().is_ok_and(|f| f == target))
        {
            return Err("Choose a backup file outside the active settings files.".into());
        }
    }
    Ok(())
}

pub(super) fn prepare_import(
    path: &std::path::Path,
    market: &market::Market,
) -> Result<(Profile, String), String> {
    let mut bytes = Vec::new();
    fs::File::open(path)
        .map_err(|e| e.to_string())?
        .take(MAX_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    if bytes.len() > MAX_BYTES {
        return Err("Settings exceed 8 MiB.".into());
    }
    let mut p = decode(&bytes)?;
    let mut msg = String::from(
        "Replace current RGB Nexus settings? Device connection details will stay unchanged.",
    );
    let installed = |id: &str| {
        market
            .rows
            .iter()
            .any(|r| r.variants().any(|v| v.local.as_deref() == Some(id)))
    };
    let mut missing_base = false;
    let mut missing_layer = false;
    let mut check_scripts = |mode: &mut usize, script: &mut String, mix: &compositor::Mix| {
        if !script.is_empty() && !installed(script) {
            if *mode == 2 {
                *mode = 0;
                missing_base = true;
            }
            script.clear();
        }
        missing_layer |= mix.layers.iter().any(|layer| {
            matches!(&layer.source, compositor::Source::Script { id, .. } if !installed(id))
        });
    };
    check_scripts(&mut p.mode, &mut p.script, &p.mix);
    if let Some(other) = &mut p.composition.other {
        let other = Arc::make_mut(other);
        check_scripts(&mut other.mode, &mut other.script, &other.mix);
    }
    if missing_base {
        msg.push_str(
            "\nThe selected plugin is not installed. The native effect will be used instead.",
        );
    }
    if missing_layer {
        msg.push_str("\nSome layer scripts are not installed. They will remain transparent until installed or imported.");
    }
    Ok((p, msg))
}
pub(super) fn restore(app: &mut App, mut p: Profile) -> Result<(), String> {
    workspace::reconcile(&mut p.scene, &app.shared.lock().unwrap().surfaces);
    app.stage = Default::default();
    app.layers = Default::default();
    app.layers.open = p.is_manual();
    app.layer_settings = false;
    app.import_layer = false;
    app.palette = Default::default();
    p.save().map_err(|e| e.to_string())?;
    app.automation.restore_default();
    use_language(&p.language);
    app.language_name = language_name(&p.language);
    app.keys = models::shape(&p.model, legends(&p.keyboard));
    app.selected.clear();
    app.fields.clear();
    app.schema.clear();
    app.field_page = 0;
    app.error = false;
    #[cfg(target_os = "macos")]
    rgb_hub::mac_output::configure(&p.outputs);
    app.keyboard_enabled = false;
    app.screen_enabled = false;
    app.refresh_screens = false;
    {
        let mut state = app.shared.lock().unwrap();
        state.access = Default::default();
        state.pulses = Default::default();
        state.p = p;
    }
    app.sync_page();
    Ok(())
}
#[test]
fn backup_checks_the_inactive_composition_before_restore() {
    let mut p = Profile::default();
    p.level = 87;
    p.set_manual(true);
    p.level = 17;
    let mut restored = decode(&encode(&p)).unwrap();
    assert!(restored.is_manual());
    restored.set_manual(false);
    assert_eq!(restored.level, 87);
    let mut bad: Value = serde_json::from_slice(&encode(&p)).unwrap();
    bad["profile"]["composition"]["other"]["mix"]["layers"][0]["opacity"] = json!(101);
    assert!(decode(&serde_json::to_vec(&bad).unwrap()).is_err());
}

#[test]
fn composition_round_trips_and_invalid_layers_do_not_silently_disappear() {
    let mut p = Profile::default();
    assert_eq!(Profile::parse(r#"{"version":2}"#).mix, p.mix);
    p.set_manual(true);
    let mix = Arc::make_mut(&mut p.mix);
    mix.fade_ms = 575;
    mix.palettes.push(Default::default());
    mix.layers.push(compositor::Layer {
        source: compositor::Source::Solid([22, 43, 78]),
        zone: Some("ZQSD".into()),
        ..Default::default()
    });
    assert_eq!(Profile::parse(&p.encode()).mix, p.mix);
    assert_eq!(decode(&encode(&p)).unwrap().mix, p.mix);
    let mut bad: Value = serde_json::from_slice(&encode(&p)).unwrap();
    bad["profile"]["mix"]["layers"][0]["opacity"] = json!(101);
    assert!(decode(&serde_json::to_vec(&bad).unwrap()).is_err());
}

#[test]
fn canvas_backup_does_not_transfer_device_identity() {
    let mut p = Profile::parse(r#"{"model":"tkl","keys":[[5,3]]}"#);
    assert_eq!(p.offsets[0], (5, 3));
    assert!(!p.scene.enabled);
    let mut v: Value = serde_json::from_slice(&encode(&p)).unwrap();
    v["version"] = json!(1);
    v["profile"].as_object_mut().unwrap().remove("scene");
    assert_eq!(
        decode(&serde_json::to_vec(&v).unwrap()).unwrap().offsets[0],
        (5, 3)
    );
    let surface = workspace::fixture("aura", 16, 1);
    workspace::reconcile(&mut p.scene, &[surface]);
    Arc::make_mut(&mut p.scene).enabled = true;
    let saved = encode(&p);
    let restored = decode(&saved).unwrap();
    assert!(restored.scene.enabled);
    assert_eq!(restored.scene.items[0].rect, p.scene.items[0].rect);
    assert!(restored.scene.items[0].binding.is_empty());
    assert_eq!(Profile::parse(&p.encode()).scene, p.scene);
}

#[test]
fn round_trip() {
    let mut p = Profile::default();
    p.level = 37;
    p.outputs = json!({"lamp":false});
    p.offsets[1] = (10, 2);
    p.favorites.push(3);
    let bytes = encode(&p);
    assert_eq!(decode(&bytes).unwrap().encode(), p.encode());
    assert!(decode(b"{}").is_err());
    assert!(decode(b"not JSON").is_err());
    let mut v: Value = serde_json::from_slice(&bytes).unwrap();
    v["version"] = json!(3);
    assert!(decode(&v.to_string().into_bytes()).is_err());
}
