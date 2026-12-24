use super::*;

#[test]
fn address_check_distinguishes_sparse_driver_ids_from_missing_and_duplicate_routes() {
    let mut scene = Arc::new(scene::Scene::default());
    let mut surface = workspace::fixture("hid", 5, 1);
    workspace::reconcile(&mut scene, &[surface.clone()]);
    let mut rig = bindings::Rig::default();
    rig.update(vec![scene::Topology {
        device: 1,
        revision: 1,
        stable: None,
        name: "test".into(),
        model: None,
        zones: 0,
        leds: vec![(300, 1), (12, 2), (12, 3), (78, 4)],
    }]);
    Arc::make_mut(&mut rig.boards)[0].keys = vec![Some(0), Some(1), None, Some(99)];
    surface.count = 4;
    let s = Arc::make_mut(&mut scene);
    s.zones.paint(0, 6, Some([25; 3]));
    s.zones.named.insert("test".into(), [(0, 6), (0, 7)].into());
    let issues = inspect(&scene, 0, &[surface], &rig.boards, &layout());
    assert_eq!(issues.missing, [4].into());
    assert_eq!(issues.unmapped, [2].into());
    assert_eq!(issues.duplicates, [1, 2].into());
    assert_eq!(issues.outside, [3, 6, 7].into());
}

fn fixture() -> App {
    let shared = initial(Profile::default());
    {
        let mut g = shared.lock().unwrap();
        let live = vec![workspace::fixture("aura", 3, 1)];
        workspace::reconcile(&mut g.p.scene, &live);
        Arc::make_mut(&mut g.p.scene).enabled = true;
        Arc::make_mut(&mut g.p.scene).items[0].strip.reverse = true;
        g.tiles = Arc::new(workspace::compile(&g.p.scene, &live, &[], &mut Vec::new()));
        g.surfaces = Arc::new(live);
        g.active = "rust".into();
        g.connected = true;
        g.preview_scene = true;
        g.native_channel = true;
        g.rig.v2 = true;
    }
    let mut app = App::with_state(shared);
    app.stage.tool = Tool::Check;
    app
}

#[test]
fn disabled_canvas_never_overrides_legacy_output() {
    let app = fixture();
    let mut g = app.shared.lock().unwrap();
    let now = Instant::now();
    assert!(g.start_led_test(0, 0, now));
    Arc::make_mut(&mut g.p.scene).enabled = false;
    assert!(g.testing_led(now, false).is_none());
    assert!(!g.start_led_test(0, 0, now));
}

#[test]
fn hover_uses_physical_order_expires_on_leave_and_never_changes_the_scene() {
    let mut app = fixture();
    let p = app.shared.lock().unwrap().p.clone();
    let view = app.stage_view(&p.scene);
    let Dot(_, (x, y)) = app
        .zone_dots(&p, view)
        .into_iter()
        .min_by_key(|d| d.1 .0)
        .unwrap();
    assert!(app.check_hover(x, y, view));
    assert_eq!(app.shared.lock().unwrap().led_test.unwrap().led, 2);
    assert!(!app.check_hover(x, y, view));
    assert!(app.check_hover(-1, -1, view));
    assert!(app.shared.lock().unwrap().led_test.is_none());
    assert!(app.check_hover(x, y, view));
    app.check_exit();
    let g = app.shared.lock().unwrap();
    assert!(g.led_test.is_none());
    assert_eq!(g.p.scene, p.scene);
}

#[test]
fn sweep_steps_once_per_interval_stops_after_last_and_cannot_rearm_on_takeover() {
    let mut app = fixture();
    let view = app.stage_view(&app.shared.lock().unwrap().p.scene);
    let start = |app: &mut App| {
        assert!(app.check_click(900, 295, false, view, (821, 126, 257, 570)));
        app.stage.check.sweep.as_ref().unwrap().since
    };
    let t = start(&mut app);
    let current = |a: &App| a.shared.lock().unwrap().led_test.map(|v| v.led);
    assert_eq!(current(&app), Some(0));
    app.advance_check(t + Duration::from_millis(100));
    assert_eq!(current(&app), Some(0));
    app.advance_check(t + STEP);
    assert_eq!(current(&app), Some(1));
    app.advance_check(t + 2 * STEP);
    assert_eq!(current(&app), Some(2));
    app.advance_check(t + 3 * STEP);
    assert_eq!(current(&app), None);
    assert!(app.stage.check.sweep.is_none());
    let t = start(&mut app);
    app.shared.lock().unwrap().wled_active = true;
    app.advance_check(t + STEP);
    app.shared.lock().unwrap().wled_active = false;
    app.advance_check(t + 2 * STEP);
    assert_eq!(current(&app), None);
    assert!(app.stage.check.sweep.is_none());
}

#[test]
fn offline_sweep_stays_local_and_manual_flags_can_be_revisited_and_removed() {
    let mut app = fixture();
    let view = app.stage_view(&app.shared.lock().unwrap().p.scene);
    let click = |app: &mut App, x, y| {
        assert!(app.check_click(x, y, false, view, (821, 126, 257, 570)));
    };
    app.shared.lock().unwrap().native_channel = false;
    click(&mut app, 900, 295);
    let t = app.stage.check.sweep.as_ref().unwrap().since;
    app.shared.lock().unwrap().native_channel = true;
    app.advance_check(t + STEP);
    assert_eq!(app.stage.check.led, 1);
    assert!(app.shared.lock().unwrap().led_test.is_none());
    click(&mut app, 900, 295);
    assert!(app.stage.check.sweep.is_none());
    click(&mut app, 885, 565);
    assert!(app.stage.check.flags.get(&(0, 1)) == Some(&Flag::Missing));
    click(&mut app, 976, 210);
    assert_eq!(app.stage.check.led, 2);
    click(&mut app, 930, 640);
    assert_eq!(app.stage.check.led, 1);
    click(&mut app, 1010, 565);
    assert!(app.stage.check.flags.get(&(0, 1)) == Some(&Flag::Wrong));
    click(&mut app, 1010, 565);
    assert!(app.stage.check.flags.is_empty());
}
