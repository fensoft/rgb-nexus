use super::asset::{parse, rasterize, template};
use super::*;

#[test]
fn adding_without_hardware_then_editing_preserves_remaining_led_addresses() {
    let shared = initial(Profile::default());
    let mut app = App::with_state(shared.clone());
    let panel = (821, 126, 257, 570);
    let view = app.stage_view(&shared.lock().unwrap().p.scene);
    assert!(app.custom_click(891, 200, false, view, panel));
    let bounds = {
        let state = shared.lock().unwrap();
        assert!(state.p.scene.valid());
        assert_eq!(state.p.scene.items.len(), 1);
        assert_eq!(app.stage.edit.selected, [0]);
        view.bounds(state.p.scene.items[0].rect)
    };
    let (x, y, w, h) = bounds;
    assert!(app.custom_click(x + w / 4, y + h / 4, false, view, panel));
    assert_eq!(app.drag, 11);
    app.custom_move(x + w, y + h, view);
    {
        let mut state = shared.lock().unwrap();
        let scene = Arc::make_mut(&mut state.p.scene);
        assert_eq!(
            scene.items[0].custom.as_ref().unwrap().points,
            [[500, 500], [1000, 1000]]
        );
        scene.zones.paint(0, 1, Some([34, 3, 5]));
        scene.zones.named.insert("Edge".into(), [(0, 1)].into());
    }
    assert!(app.custom_click(x + w / 2, y + h / 2, false, view, panel));
    assert!(app.custom_key(char::from(slint::platform::Key::Delete)));
    let state = shared.lock().unwrap();
    let scene = &state.p.scene;
    assert_eq!(scene.items[0].count, 1);
    assert_eq!(
        scene.items[0].custom.as_ref().unwrap().points,
        [[1000, 1000]]
    );
    assert_eq!(scene.zones.color(0, 0), Some([34, 3, 5]));
    assert_eq!(scene.zones.named["Edge"], [(0, 0)].into());
    assert!(scene.valid());
}

#[test]
fn pointer_inverts_the_same_mirror_and_arbitrary_rotation_as_the_preview() {
    let mut item = fresh();
    item.rect.rotation = 37;
    item.rect.mirror = true;
    let bounds = (21, 33, 2000, 2000);
    let [u, v] = item.local(0.25, 0.75);
    let (x, y) = (
        21 + (2000. * u).round() as i32,
        33 + (2000. * v).round() as i32,
    );
    assert_eq!(pointer(&item, bounds, x, y, false), Some([250, 750]));
    assert_eq!(pointer(&item, bounds, 21, 33, false), None);
}

const ART: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="640" height="320"><rect width="320" height="320" fill="red"/></svg>"#;

#[test]
fn mirrored_quarter_turn_places_the_silhouette_and_lit_led_on_the_same_axes() {
    let mut scene = Scene::default();
    let mut item = fresh();
    item.rect.rotation = 90;
    item.rect.mirror = true;
    let model = item.custom.as_mut().unwrap();
    model.points[0] = [750, 250];
    model.png = rasterize(ART).unwrap().0;
    scene.items.push(item);
    let tiles = workspace::compile(&scene, &[], &[], &mut Vec::new());
    let frame = [[0, 255, 0]];
    let (map, margin) =
        render::raster(100, 200, &scene.items[0], tiles.first(), &frame, false).unwrap();
    let pixel = |x: u32, y: u32| map.pixel(x + margin as u32, y + margin as u32).unwrap();
    assert_eq!(pixel(75, 50).red(), 255);
    assert_eq!(pixel(75, 150).alpha(), 0);
    assert_eq!(pixel(25, 150).green(), 255);
    assert!(tiles[0].frame(&frame, None).is_none());
}

#[test]
fn portable_model_includes_raster_and_points_but_never_bindings_or_scene_state() {
    let mut item = fresh();
    let (png, _) = rasterize(ART).unwrap();
    assert!(png.len() <= Custom::MAX_PNG);
    item.custom.as_mut().unwrap().png = png;
    item.name = "Lumière".into();
    item.binding = "private".into();
    item.group = 5;
    item.locked = true;
    let mut value = template(&item);
    assert!(!value.to_string().contains("private"));
    let restored = parse(value.clone()).unwrap();
    assert!(restored.binding.is_empty() && !restored.locked && restored.group == 0);
    assert_eq!(restored.custom, item.custom);
    assert_eq!(restored.name, "Lumière");
    let bytes = restored.custom.unwrap().png_bytes().unwrap();
    let image = image::load_from_memory(&bytes).unwrap().to_rgba8();
    assert_eq!(image.dimensions(), (512, 256));
    assert_eq!(image.get_pixel(10, 10).0, [255, 0, 0, 255]);
    assert_eq!(image.get_pixel(400, 10).0, [0; 4]);
    assert!(rasterize(&bytes).is_ok());
    value["custom"]["points"] = json!([[1100, 0]]);
    assert!(parse(value).is_err());
}

#[test]
fn corrupt_embedded_artwork_is_rejected_at_scene_import() {
    use base64::{engine::general_purpose::STANDARD, Engine};
    let mut scene = Scene::default();
    scene.items.push(fresh());
    let png = rasterize(ART).unwrap().0;
    scene.items[0].custom.as_mut().unwrap().png = png.clone();
    assert!(workspace::valid_scene(&scene));
    let mut bytes = STANDARD.decode(png.as_bytes()).unwrap();
    bytes.drain(33..bytes.len() - 12);
    scene.items[0].custom.as_mut().unwrap().png = STANDARD.encode(bytes).into();
    assert!(!workspace::valid_scene(&scene));
}

#[test]
fn dense_custom_preview_keeps_all_pixels_addressable_with_glow() {
    let mut item = fresh();
    let points: Vec<_> = (0..4096)
        .map(|i| [(i % 64) * 15 + 20, (i / 64) * 15 + 20])
        .collect();
    item.count = points.len();
    item.custom.as_mut().unwrap().points = points;
    let mut scene = Scene::default();
    scene.items.push(item);
    let tiles = workspace::compile(&scene, &[], &[], &mut Vec::new());
    let colors: Vec<_> = (0..4096).map(|i| [i as u8, (i >> 8) as u8, 255]).collect();
    for size in [640, 1000] {
        let (map, margin) =
            render::raster(size, size, &scene.items[0], Some(&tiles[0]), &colors, true).unwrap();
        // Margin is in display units, not texture pixels. Above the raster
        // budget the whole bitmap (including its padding) is scaled by Slint.
        let at = |n: i32| {
            let display = margin as f64 + (20 + n * 15) as f64 * size as f64 / 1000.;
            (display * map.width() as f64 / (size + 2 * margin) as f64).floor() as u32
        };
        for (i, &expected) in colors.iter().enumerate() {
            let p = map.pixel(at(i as i32 % 64), at(i as i32 / 64)).unwrap();
            assert_eq!(
                [p.red(), p.green(), p.blue()],
                expected,
                "size={size}, LED={i}"
            );
        }
    }
}

#[test]
fn inserting_a_virtual_device_does_not_shift_physical_effect_indices() {
    let mut scene = Arc::new(Scene::default());
    let live = [workspace::fixture("aura", 5, 1)];
    workspace::reconcile(&mut scene, &live);
    let mut before = vec![];
    workspace::compile(&scene, &live, &[], &mut before);
    Arc::make_mut(&mut scene).items.insert(0, fresh());
    let mut points = vec![];
    let tiles = workspace::compile(&scene, &live, &[], &mut points);
    assert_eq!(points[..5], before);
    let colors: Vec<_> = (0..6).map(|k| [k; 3]).collect();
    assert!(tiles[0].frame(&colors, None).is_none());
    assert_eq!(tiles[1].frame(&colors, None).unwrap().colors, colors[..5]);
}

#[test]
fn rejects_blank_svg_external_images_and_invalid_png() {
    assert!(rasterize(br#"<svg xmlns="http://www.w3.org/2000/svg" width="10" height="8"><image href="file:///not-here.png" width="10" height="8"/></svg>"#).is_err());
    assert!(rasterize(b"\x89PNG\r\n\x1a\n").is_err());
    assert!(rasterize(b"not an image").is_err());
}

#[test]
fn removal_never_follows_a_reindexed_replacement_or_edits_a_locked_or_hidden_item() {
    let mut scene = Arc::new(Scene::default());
    let mut item = fresh();
    item.custom.as_mut().unwrap().points.push([100, 100]);
    item.count = 2;
    Arc::make_mut(&mut scene).items = vec![item.clone(), item];
    let mut editor = CustomEditor::default();
    editor.select(&scene, 0, 1);
    Arc::make_mut(&mut scene).items.remove(0);
    assert!(!editor.remove(&mut scene, 0));
    for (hidden, locked) in [(true, false), (false, true)] {
        let item = &mut Arc::make_mut(&mut scene).items[0];
        item.hidden = hidden;
        item.locked = locked;
        editor.select(&scene, 0, 1);
        assert!(!editor.remove(&mut scene, 0));
    }
    assert_eq!(scene.items[0].count, 2);
}

#[test]
fn template_file_round_trip_is_independent_of_the_original_artwork() {
    let dir = std::env::temp_dir().join(format!("rgb-device-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("device.json");
    let source = dir.join("original.svg");
    fs::write(&source, ART).unwrap();
    let mut item = fresh();
    item.custom.as_mut().unwrap().png = asset::silhouette(&source).unwrap().0;
    asset::save(&path, &item).unwrap();
    fs::remove_file(source).unwrap();
    let copy = asset::load(&path).unwrap();
    assert_eq!(copy.custom, item.custom);
    assert_eq!(copy.dimensions(), item.dimensions());
    assert!(layouts::storage::check_path(&Profile::path()).is_err());
    fs::remove_file(path).unwrap();
    fs::remove_dir(dir).unwrap();
}
