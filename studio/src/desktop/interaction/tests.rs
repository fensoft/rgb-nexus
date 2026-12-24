use super::*;
use compositor::{Layer, Reaction, Screen, Source};

fn fixture() -> (Profile, Plan, Arc<models::Points>, Vec<workspace::Tile>) {
    let mut p = Profile::default();
    let live = [workspace::fixture("hid", 87, 1)];
    workspace::reconcile(&mut p.scene, &live);
    let s = Arc::make_mut(&mut p.scene);
    s.enabled = true;
    s.items[0].rect.rotation = 90;
    s.items[0].rect.mirror = true;
    let mix = Arc::make_mut(&mut p.mix);
    mix.layers.push(Layer {
        source: Source::Reactive(Reaction::Typing),
        ..Layer::default()
    });
    mix.layers.push(Layer {
        source: Source::Screen(Screen::default()),
        ..Layer::default()
    });
    let mut points = models::centers(&layout(), &p);
    let mut tiles = workspace::compile(&p.scene, &live, &[], &mut points);
    let plan = Plan::new(&p.mix, &p.scene, &mut tiles, 87, points.len());
    (p, plan, Arc::new(points), tiles)
}

#[test]
fn visible_preview_can_sample_an_offline_zone_but_a_minimized_window_cannot() {
    let (mut p, _, _, _) = fixture();
    let other = workspace::fixture("aura", 4, 2);
    workspace::reconcile(&mut p.scene, &[other.clone()]);
    Arc::make_mut(&mut p.scene)
        .zones
        .named
        .insert("offline".into(), [(0, 1)].into());
    Arc::make_mut(&mut p.mix).layers[2].zone = Some("offline".into());
    for preview in [false, true] {
        let mut points = models::centers(&layout(), &p);
        let mut tiles = workspace::compile(&p.scene, &[other.clone()], &[], &mut points);
        let mut plan = Plan::new(&p.mix, &p.scene, &mut tiles, 87, points.len());
        plan.retain_active(&p.mix, &p.scene, &tiles, preview);
        assert_eq!(!plan.screens.is_empty(), preview);
        assert_eq!(plan.reactions.len(), 1);
    }
}

#[test]
fn permissions_are_session_only_and_inactive_layers_never_request_data() {
    let (mut p, plan, _, _) = fixture();
    assert_eq!(plan.reactions.len(), 1);
    assert_eq!(plan.screens.len(), 1);
    let saved = Profile::parse(&p.encode());
    assert_eq!(saved.mix, p.mix);
    assert_eq!(initial(saved).lock().unwrap().access, Access::default());
    let m = Arc::make_mut(&mut p.mix);
    m.layers[1].zone = Some("missing".into());
    m.layers[2].visible = false;
    let plan = Plan::new(m, &p.scene, &mut [], 0, 0);
    assert!(plan.reactions.is_empty() && plan.screens.is_empty());
}

#[test]
fn two_physical_positions_trigger_together_and_a_held_key_does_not_repeat() {
    let (p, _, points, tiles) = fixture();
    let map = Origins::new(&p.scene, &layout(), &points);
    let mut edges = Edges::default();
    let now = Instant::now();
    let mut pulses = Pulses::default();
    edges.sample(0, &map, now, &mut pulses);
    let mask = (1u128 << 19) | (1u128 << 67);
    edges.sample(mask, &map, now, &mut pulses);
    assert_eq!(
        pulses.take(now),
        [tiles[0].samples[19].center, tiles[0].samples[67].center]
    );
    edges.sample(mask, &map, now, &mut pulses);
    assert!(pulses.take(now).is_empty());
    edges.sample(0, &map, now, &mut pulses);
    edges.sample(mask, &map, now, &mut pulses);
    assert!(pulses.take(now + Duration::from_secs(2)).is_empty());
}

#[test]
fn disabled_and_suspended_sources_are_transparent_and_do_not_poll_hardware() {
    let (p, plan, points, tiles) = fixture();
    let mut engine = Live::default();
    let mut frames = inputs::LayerFrames::default();
    let now = Instant::now();
    let mut pulses = Pulses::default();
    pulses.push(now, tiles[0].samples[19].center);
    let active = Access {
        keyboard: Grant::Allowed,
        screen: Grant::Allowed,
    };
    engine.update(
        &plan,
        &points,
        active,
        true,
        false,
        Duration::ZERO,
        now,
        &mut pulses,
        &mut frames,
        || panic!("polled while suspended"),
    );
    assert!(frames.colors.iter().all(Option::is_none));
    pulses.push(now, tiles[0].samples[19].center);
    let denied = Access {
        keyboard: Grant::Denied,
        screen: Grant::Denied,
    };
    engine.update(
        &plan,
        &points,
        denied,
        false,
        false,
        Duration::ZERO,
        now,
        &mut pulses,
        &mut frames,
        || panic!("polled without consent"),
    );
    assert!(frames.errors[2].is_some() && frames.colors[2].is_none());
    let mut colors = vec![[7; 3]; points.len()];
    plan.render_with(&points, &mut colors, 0., &frames);
    let device = tiles[0].frame(&colors, None).unwrap();
    assert_eq!(device.colors[19][2], 255);
    assert_eq!(device.colors[67], [7; 3]);
    assert!(p.scene.enabled);
}

#[test]
fn sampler_preserves_two_interframe_hits_and_stops_on_drop() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static STEP: AtomicUsize = AtomicUsize::new(0);
    fn switches() -> Option<u128> {
        Some(match STEP.fetch_add(1, Ordering::SeqCst) {
            1 | 3 => 1,
            _ => 0,
        })
    }
    let sampler = Sampler::start(Arc::new(Origins(vec![vec![[30, 70]]])), switches).unwrap();
    let start = Instant::now();
    while STEP.load(Ordering::SeqCst) < 5 {
        assert!(start.elapsed() < Duration::from_secs(3));
        thread::sleep(Duration::from_millis(5));
    }
    let events = std::mem::take(&mut sampler.pending.lock().unwrap().0);
    assert_eq!(events.0.len(), 2);
    assert!(events.0[0].0 < events.0[1].0);
    let weak = Arc::downgrade(&sampler.pending);
    drop(sampler);
    while weak.upgrade().is_some() {
        assert!(start.elapsed() < Duration::from_secs(4));
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn pending_positions_are_bounded_and_only_recent_points_are_consumed_once() {
    let mut events = Pulses::default();
    let now = Instant::now();
    for x in 0..200 {
        events.push(now, [x, 0]);
    }
    let points = events.take(now);
    assert_eq!(points.len(), 64);
    assert_eq!(points[0], [136, 0]);
    assert!(events.take(now).is_empty());
}
