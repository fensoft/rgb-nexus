use super::*;

fn fixture(family: &str, count: usize) -> Item {
    let mut scene = Arc::new(scene::Scene::default());
    workspace::reconcile(&mut scene, &[workspace::fixture(family, count, 1)]);
    scene.items[0].clone()
}

#[test]
fn static_layer_reuses_the_shell_but_not_its_lighting_or_rotation() {
    let mut item = fixture("kone", 3);
    let mut first = Art::new(&item, 123, 194, true).unwrap();
    first.static_layer(9, |art| art.map.fill(rgba(0x001122, 255)));
    first.map.fill(rgba(0xffffff, 255));
    let mut same = Art::new(&item, 123, 194, true).unwrap();
    same.static_layer(9, |_| panic!("redrew identical shell"));
    assert_eq!(same.map.pixel(0, 0).unwrap().blue(), 0x22);
    item.rect.rotation = 15;
    let mut rotated = Art::new(&item, 123, 194, true).unwrap();
    rotated.static_layer(9, |art| art.map.fill(rgba(0x112233, 255)));
    assert_eq!(rotated.map.pixel(0, 0).unwrap().blue(), 0x33);
    clear_shells();
    rotated.static_layer(9, |art| art.map.fill(rgba(0x000044, 255)));
    assert_eq!(rotated.map.pixel(0, 0).unwrap().blue(), 0x44);
}

#[test]
fn compact_caps_stay_separate_in_the_rotated_preview() {
    let keys = models::shape("mini:ansi-61-fn-right", layout());
    let mut item = fixture("hid", 87);
    for rotation in [0, 90, 180, 270] {
        item.rect.rotation = rotation;
        item.rect.mirror = rotation >= 180;
        let (w, h) = if rotation % 180 == 0 {
            (250, 88)
        } else {
            (88, 250)
        };
        let art = Art::new(&item, w, h, false).unwrap();
        let boxes: Vec<_> = keys
            .iter()
            .filter(|k| k.w > 0)
            .map(|k| {
                let [x, y, w, h] = keyboard::cap(&art, k, (0, 0));
                let mut a = Point::from_xy(x, y);
                let mut b = Point::from_xy(x + w, y + h);
                art.pose.map_point(&mut a);
                art.pose.map_point(&mut b);
                (a.x.min(b.x), a.y.min(b.y), a.x.max(b.x), a.y.max(b.y))
            })
            .collect();
        assert_eq!(boxes.len(), 61);
        for (i, &(x, y, r, b)) in boxes.iter().enumerate() {
            assert!(x >= 0. && y >= 0. && r <= w as f32 && b <= h as f32);
            assert!(boxes[..i]
                .iter()
                .all(|&(ax, ay, ar, ab)| r <= ax || ar <= x || b <= ay || ab <= y));
        }
    }
}

#[test]
fn strip_tracks_mirrored_hardware_order_and_glow_does_not_replace_the_core() {
    let mut item = fixture("aura", 2);
    item.rect.mirror = true;
    for glow in [false, true] {
        let mut art = Art::new(&item, 200, 14, glow).unwrap();
        strip(&mut art, &item, &[0xff0000, 0x0000ff]);
        art.bloom();
        let at = |x, y| art.map.pixel(x + art.pad, y + art.pad).unwrap();
        assert!(at(50, 7).blue() > 160);
        assert!(at(150, 7).red() > 160);
        if glow {
            assert!(art.map.pixel(50 + art.pad, art.pad - 1).unwrap().alpha() > 0);
        }
    }
}

#[test]
fn closed_strip_paints_the_compiled_addresses_including_the_seam() {
    let mut scene = Arc::new(scene::Scene::default());
    let device = workspace::fixture("aura", 6, 1);
    workspace::reconcile(&mut scene, std::slice::from_ref(&device));
    let item = &mut Arc::make_mut(&mut scene).items[0];
    item.rect = scene::Placement::default();
    item.unrotated = Some([200000, 100000]);
    item.strip = scene::Strip::rectangle();
    item.strip.first = 2;
    item.strip.reverse = true;
    let tiles = workspace::compile(&scene, &[device], &[], &mut Vec::new());
    let item = &scene.items[0];
    let mut art = Art::new(item, 320, 200, false).unwrap();
    strip(
        &mut art,
        item,
        &[0xff0000, 0x00ff00, 0x0000ff, 0xff0000, 0x00ff00, 0x0000ff],
    );
    for (i, sample) in tiles[0].samples.iter().enumerate() {
        let [x, y] = sample.center.map(u32::from);
        let p = art.map.pixel(x + art.pad, y + art.pad).unwrap();
        assert!([p.red(), p.green(), p.blue()][i % 3] > 170);
    }
    assert_eq!(
        art.map.pixel(art.pad + 160, art.pad + 100).unwrap().alpha(),
        0
    );
}

#[test]
fn mouse_silhouette_has_transparent_corners_even_at_thumbnail_size() {
    let item = fixture("kone", 1);
    let mut art = Art::new(&item, 30, 36, false).unwrap();
    mouse::draw(&mut art, &[0x21fdd4]);
    for (x, y) in [(0, 0), (29, 0), (0, 35), (29, 35)] {
        assert_eq!(art.map.pixel(x, y).unwrap().alpha(), 0);
    }
    assert_eq!(art.map.pixel(15, 18).unwrap().alpha(), 255);
    assert!(art.map.pixels().iter().any(|p| p.green() > 170));
}

#[test]
fn keyboard_zoom_keeps_visible_pixels_at_display_resolution() {
    let mut item = fixture("hid", 87);
    item.shape = Shape::Keys;
    let (art, bounds) = keyboard::viewport(
        &item,
        (-1000, -400, 5000, 1500),
        (0, 0, 960, 400),
        2.,
        false,
    )
    .unwrap();
    assert_eq!(bounds, (0, 0, 960, 400));
    // At 2x DPI only the visible 960 x 400 logical pixels need painting.
    assert_eq!((art.map.width(), art.map.height()), (1920, 800));
    let mut point = Point::from_xy(1200., 450.);
    art.pose.map_point(&mut point);
    assert_eq!(point, Point::from_xy(400., 100.));
}

#[test]
fn cropped_keyboard_keeps_rotated_and_mirrored_keys_aligned_with_glow() {
    let mut item = fixture("hid", 87);
    item.shape = Shape::Keys;
    item.rect.rotation = 90;
    item.rect.mirror = true;
    let keys = models::shape("mini:ansi-61-fn-right", layout());
    let board = (0, 0, 360, 1200);
    let (full, _) = keyboard::viewport(&item, board, board, 1., false).unwrap();
    let key = keys.iter().find(|k| k.w > 0).unwrap();
    let [x, y, w, h] = keyboard::cap(&full, key, (0, 0));
    let mut center = Point::from_xy(x + w * 0.5, y + h * 0.5);
    full.pose.map_point(&mut center);
    let clip = (center.x as i32 - 24, center.y as i32 - 24, 48, 48);
    let (mut art, (left, top, _, _)) = keyboard::viewport(&item, board, clip, 1.5, true).unwrap();
    keyboard::draw(&mut art, &keys, None, &[], &vec![0xff0000; keys.len()]);
    art.bloom();
    let pixel = art
        .map
        .pixel(
            ((center.x - left as f32) * 1.5) as u32,
            ((center.y - top as f32) * 1.5) as u32,
        )
        .unwrap();
    assert!(pixel.red() > pixel.blue());
}

#[test]
fn large_zoom_limits_allocation_without_distorting_the_device() {
    let item = fixture("hid", 87);
    let art = Art::new(&item, 5000, 2500, true).unwrap();
    assert!(art.map.data().len() < 4 * 1024 * 1024);
    assert!((art.w - 2. * art.h).abs() <= 1.);
}

#[test]
fn full_corner_keeps_the_diffuser_beyond_the_curve_center_even_without_glow() {
    let mut item = fixture("aura", 3);
    item.bend = 100;
    item.corner = true;
    let mut art = Art::new(&item, 240, 64, false).unwrap();
    strip(&mut art, &item, &[0xf00000, 0x00ff00, 0x0000f0]);
    let center = art.map.pixel(art.pad + 120, art.pad + 65).unwrap();
    assert!(center.green() > 150);
    assert_eq!(
        art.map.pixel(art.pad + 120, art.pad + 32).unwrap().alpha(),
        0
    );
}

#[test]
fn single_led_pad_is_visible_with_no_gradient_neighbors() {
    let mut item = fixture("mp750", 1);
    item.shape = Shape::Point;
    let mut art = Art::new(&item, 150, 100, false).unwrap();
    pad(&mut art, &[0x09ecad]);
    assert!(art.map.pixels().iter().any(|p| p.green() > 200));
}
#[test]
fn grid_keeps_regular_pitch_when_sampling_is_quantized_and_serpentine() {
    let mut scene = Arc::new(scene::Scene::default());
    let mut device = workspace::fixture("aura", 6, 1);
    device.shape = Shape::Grid;
    device.columns = 3;
    device.serpentine = true;
    workspace::reconcile(&mut scene, std::slice::from_ref(&device));
    let rect = &mut Arc::make_mut(&mut scene).items[0].rect;
    rect.x = 0;
    rect.y = 0;
    rect.w = 4;
    rect.h = 10;
    let tiles = workspace::compile(&scene, &[device], &[], &mut Vec::new());
    let item = &scene.items[0];
    let mut art = Art::new(item, 150, 100, false).unwrap();
    grid(
        &mut art,
        item,
        Some(&tiles[0]),
        &[0, 0xff0000, 0, 0x00ff00, 0, 0x0000ff],
    );
    assert!(art.map.pixel(75, 25).unwrap().red() > 200);
    assert!(art.map.pixel(125, 75).unwrap().green() > 200);
    assert!(art.map.pixel(25, 75).unwrap().blue() > 200);
}
