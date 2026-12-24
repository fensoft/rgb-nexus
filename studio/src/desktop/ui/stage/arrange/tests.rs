use super::*;

fn sample() -> Arc<scene::Scene> {
    let mut scene = Arc::new(scene::Scene::default());
    workspace::reconcile(
        &mut scene,
        &[
            workspace::fixture("hid", 87, 1),
            workspace::fixture("kone", 1, 2),
            workspace::fixture("aura", 16, 3),
            workspace::fixture("wled", 96, 4),
        ],
    );
    for (item, (x, w)) in
        Arc::make_mut(&mut scene)
            .items
            .iter_mut()
            .zip([(10, 70), (90, 60), (215, 30), (825, 125)])
    {
        item.rect = Placement {
            x,
            y: x,
            w,
            h: w,
            ..Default::default()
        };
    }
    scene
}

#[test]
fn property_shortcuts_are_scoped_to_arrangement_and_properties() {
    let mut app = App::with_state(initial(Profile::default()));
    app.shared.lock().unwrap().p.scene = sample();
    for tool in [
        Tool::Devices,
        Tool::Desk,
        Tool::Layouts,
        Tool::Zones,
        Tool::Custom,
        Tool::Check,
    ] {
        app.stage.tool = tool;
        assert!(!app.tool_key('c', true));
        assert!(!app.tool_key('v', true));
    }
    app.stage.tool = Tool::Properties;
    assert!(app.tool_key('c', true));
    assert!(app.stage.arrange.copied());
    app.stage.input = Some((Field::X, "25".into()));
    assert!(!app.tool_key('v', true));
}

#[test]
fn groups_keep_offsets_and_locks_act_as_anchors() {
    let mut s = sample();
    let items = &mut Arc::make_mut(&mut s).items;
    items[0].group = 3;
    items[1].group = 3;
    items[2].locked = true;
    let mut e = Edit::default();
    e.select(&s, 0, false);
    e.select(&s, 2, true);
    e.select(&s, 3, true);
    let start = s.clone();
    e.begin(&s);
    arrange(&mut s, &e.selected, 0, Mode::Align(2));
    e.end(&s);
    assert_eq!(s.items[0].rect.x, 105);
    assert_eq!(s.items[1].rect.x, 185);
    assert_eq!(s.items[2], start.items[2]);
    assert_eq!(s.items[3].rect.x, 120);
    e.command(&mut s, Action::Undo);
    assert_eq!(s, start);
}

#[test]
fn distribute_equal_gaps_on_both_axes_independent_of_selection_order() {
    let mut s = sample();
    for axis in 0..2 {
        arrange(&mut s, &[3, 0, 2, 1], axis, Mode::Distribute);
    }
    // Outer span 940 minus 285 of devices leaves 655 split into three gaps.
    for (item, v) in s.items.iter().zip([10, 298, 577, 825]) {
        assert_eq!((item.rect.x, item.rect.y), (v, v));
    }
    Arc::make_mut(&mut s).items[1].locked = true;
    Arc::make_mut(&mut s).items[2].rect.y = 700;
    arrange(&mut s, &[0, 1, 2, 3], 1, Mode::Distribute);
    assert_eq!(s.items[1].rect.y, 298);
    assert_eq!(s.items[2].rect.y, 577);
}

#[test]
fn paste_is_selective_and_undoable() {
    let mut s = sample();
    let items = &mut Arc::make_mut(&mut s).items;
    items[0].brightness = 37;
    items[0].rect.mirror = true;
    edit::fit(&mut items[0], edit::Size::Rotate(41));
    items[1].locked = true;
    items[2].strip = scene::Strip::rectangle();
    items[2].name = "Target".into();
    let mut editor = Edit::default();
    let mut a = Arrange::default();
    let original = s.clone();
    a.properties(&editor, &mut s, false);
    editor.select(&s, 1, false);
    editor.select(&s, 2, true);
    editor.select(&s, 3, true);
    editor.begin(&s);
    a.properties(&editor, &mut s, true);
    editor.end(&s);
    assert_eq!(s.items[..2], original.items[..2]);
    for i in [2, 3] {
        let mut expected = original.items[i].clone();
        expected.brightness = 37;
        expected.rect.mirror = true;
        edit::fit(&mut expected, edit::Size::Rotate(41));
        assert_eq!(s.items[i], expected);
    }
    editor.command(&mut s, Action::Undo);
    assert_eq!(s, original);
}

#[test]
fn drag_uses_scene_rotation_sign_and_wraps_at_zero() {
    let drag = Turn::start((100, 100), (100, 70), 350);
    assert_eq!(drag.angle(70, 100), 80);
    assert_eq!(drag.angle(130, 100), 260);
    assert_eq!(drag.angle(100, 70), 350);
}

#[test]
fn rotation_handle_tracks_the_unmirrored_top_normal_and_respects_locks() {
    let mut scene = sample();
    let view = View::new(
        (0, 0, 899, 456),
        &scene,
        Some(Camera {
            center: [500.; 2],
            zoom: 1.,
        }),
        true,
    );
    let item = &mut Arc::make_mut(&mut scene).items[2];
    let ((x, y), (a, b)) = handle(item, view).unwrap();
    assert!(x == a && y > b);
    item.rect.mirror = true;
    edit::fit(item, edit::Size::Rotate(90));
    let ((x, y), (a, b)) = handle(item, view).unwrap();
    assert!(x > a && y == b);
    item.locked = true;
    assert!(handle(item, view).is_none());
    item.locked = false;
    item.hidden = true;
    assert!(handle(item, view).is_none());
}

#[test]
fn virtual_address_edits_undo_atomically_and_paste_never_replaces_the_map() {
    let mut s = sample();
    let items = &mut Arc::make_mut(&mut s).items;
    items[0].custom_shape = true;
    items[0].shape = scene::Shape::Line;
    items[0].brightness = 42;
    let item = &mut items[1];
    item.family = "virtual".into();
    item.binding.clear();
    item.shape = scene::Shape::Grid;
    item.custom = Some(scene::Custom {
        points: vec![[500; 2]],
        ..Default::default()
    });
    item.count = 1;
    item.columns = 1;
    let original = s.clone();
    let mut editor = Edit::default();
    let mut clipboard = Arrange::default();
    clipboard.properties(&editor, &mut s, false);
    editor.select(&s, 1, false);
    editor.begin(&s);
    let item = &mut Arc::make_mut(&mut s).items[1];
    item.custom.as_mut().unwrap().points.push([1000; 2]);
    item.count = 2;
    item.columns = 2;
    editor.end(&s);
    let expanded = s.clone();
    editor.command(&mut s, Action::Undo);
    assert_eq!(s, original);
    editor.command(&mut s, Action::Redo);
    assert_eq!(s, expanded);
    clipboard.properties(&editor, &mut s, true);
    let mut wanted = expanded.items[1].clone();
    wanted.brightness = 42;
    assert_eq!(s.items[1], wanted);
}

#[test]
fn map_changes_focus_not_zoom_and_distances_are_physical() {
    let s = sample();
    let camera = map_camera((10, 30, 200, 100), 2., 160, 55);
    assert_eq!(camera.center, [750., 250.]);
    assert_eq!(camera.zoom, 2.);
    let gap = measure(&s, &Edit::default()).unwrap();
    assert_eq!(gap.start, [80, 80]);
    assert_eq!(gap.end, [90, 90]);
    assert_eq!(gap.mm, [17, 8]);
    let mut editor = Edit::default();
    editor.select(&s, 0, false);
    editor.select(&s, 3, true);
    let gap = measure(&s, &editor).unwrap();
    assert_eq!(gap.mm, [1244, 584]);
}
