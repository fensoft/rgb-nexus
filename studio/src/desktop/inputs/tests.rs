use super::*;
use compositor::{Layer, Mix, Source};
use worker::elapsed_ms;

fn layer(instance: u64, red: u8) -> Layer {
    Layer {
        source: Source::Script {
            id: "counter.html".into(),
            params: json!({"red": red}),
            instance,
        },
        ..Layer::default()
    }
}

fn fixture(id: &str) -> Result<String, String> {
    match id {
        "counter.html" => Ok(r#"<meta property="red" type="number" default="0">
          <canvas></canvas><script>
            const ctx = document.querySelector("canvas").getContext("2d");
            let count = 0, tapped = 0;
            function onCanvasTapped(x, y) { tapped = x; }
            function draw() {
              if (red === 99) throw Error("bad parameter");
              ctx.fillStyle = 'rgb(' + red + ',' + (++count) + ',' + tapped + ')';
              ctx.fillRect(0, 0, 320, 200);
              requestAnimationFrame(draw);
            }
            requestAnimationFrame(draw);
          </script>"#
            .into()),
        _ => Err("not installed".into()),
    }
}

fn layout() -> Arc<ScriptLayout> {
    Arc::new(ScriptLayout::new(Arc::new(vec![[5, 6]]), vec![[5, 6]]))
}

#[test]
fn script_worker_renders_at_most_30_frames_per_second() {
    let feed = Feed::script(
        "counter.html",
        fixture,
        Control {
            layout: Some(layout()),
            speed: 100,
            ..Control::default()
        },
    )
    .unwrap();
    let start = Instant::now();
    while feed.read().is_none() {
        assert!(start.elapsed() < Duration::from_secs(5));
        thread::sleep(Duration::from_millis(5));
    }
    thread::sleep(Duration::from_millis(900));
    let frames = feed.read().unwrap()[0][1];
    assert!(frames <= 30, "rendered {frames} frames in 900 ms");
    assert!(frames >= 2, "animation did not continue");
}

fn wait_for(
    pool: &mut LayerFeeds,
    mix: &Mix,
    layout: &Arc<ScriptLayout>,
    paused: bool,
    revision: u64,
    ready: impl Fn(&LayerFrames) -> bool,
) -> LayerFrames {
    let start = Instant::now();
    loop {
        let frames = pool.update(mix, paused, layout, None, revision);
        if ready(&frames) {
            return frames;
        }
        assert!(
            start.elapsed() < Duration::from_secs(5),
            "frames: {:?}, errors: {:?}",
            frames.colors,
            frames.errors
        );
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn paused_layers_keep_independent_state_across_reorders_and_parameter_edits() {
    let mut pool = LayerFeeds {
        load: fixture,
        ..Default::default()
    };
    let layout = layout();
    let mut mix = Mix::default();
    mix.layers.extend([layer(1, 10), layer(2, 20)]);
    let first = wait_for(&mut pool, &mix, &layout, true, 0, |f| {
        f.colors[1].is_some() && f.colors[2].is_some()
    });
    assert!(first.colors[0].is_none());
    assert_eq!(first.colors[1].as_ref().unwrap()[0], [10, 1, 0]);
    assert_eq!(first.colors[2].as_ref().unwrap()[0], [20, 1, 0]);
    // Installing another effect must not make healthy, paused layers blink off.
    let unchanged = pool.update(&mix, true, &layout, None, 1);
    assert_eq!(unchanged.colors, first.colors);
    mix.layers.swap(1, 2);
    mix.layers[2] = layer(1, 30);
    let edited = wait_for(&mut pool, &mix, &layout, true, 0, |f| f.colors[2].is_some());
    assert_eq!(edited.colors[2].as_ref().unwrap()[0], [30, 1, 0]);
    assert!(Arc::ptr_eq(
        first.colors[2].as_ref().unwrap(),
        edited.colors[1].as_ref().unwrap()
    ));
    pool.update(&mix, false, &layout, Some([17, 7]), 0);
    wait_for(&mut pool, &mix, &layout, false, 0, |f| {
        f.colors[1..]
            .iter()
            .all(|c| c.as_ref().is_some_and(|p| p[0][2] == 17))
    });
    mix.layers[1].visible = false;
    mix.layers[2].opacity = 0;
    let hidden = pool.update(&mix, false, &layout, None, 0);
    assert!(hidden.colors.iter().all(Option::is_none));
    assert!(pool.feeds.is_empty());
}

#[test]
fn failed_layers_are_transparent_and_can_recover_without_restarting_peers() {
    let mut pool = LayerFeeds {
        load: fixture,
        ..Default::default()
    };
    let layout = layout();
    let mut mix = Mix::default();
    mix.layers = vec![layer(1, 10), layer(2, 99), layer(3, 30)];
    if let Source::Script { id, .. } = &mut mix.layers[2].source {
        *id = "missing.html".into();
    }
    let failed = wait_for(&mut pool, &mix, &layout, true, 0, |f| {
        f.colors[0].is_some() && f.errors[1].is_some() && f.errors[2].is_some()
    });
    assert!(failed.colors[1..].iter().all(Option::is_none));
    assert!(failed.errors[0].is_none());
    mix.layers[1] = layer(2, 20);
    let fixed = wait_for(&mut pool, &mix, &layout, true, 0, |f| f.colors[1].is_some());
    assert_eq!(fixed.colors[1].as_ref().unwrap()[0], [20, 1, 0]);
    assert!(fixed.errors[1].is_none());
    assert!(fixed.errors[2].is_some());
    mix.layers.truncate(1);
    let frames = pool.update(&mix, true, &layout, None, 0);
    assert_eq!(frames.colors.len(), 1);
    assert_eq!(pool.feeds.len(), 1);
    if let Source::Script { id, .. } = &mut mix.layers[0].source {
        *id = "missing.html".into();
    }
    let replaced = pool.update(&mix, true, &layout, None, 0);
    assert!(replaced.colors[0].is_none());
    wait_for(&mut pool, &mix, &layout, true, 0, |f| f.errors[0].is_some());
}

#[test]
fn missing_script_retries_on_install_not_on_every_frame() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static ATTEMPTS: AtomicUsize = AtomicUsize::new(0);
    let mut pool = LayerFeeds {
        load: |id| {
            if ATTEMPTS.fetch_add(1, Ordering::SeqCst) == 0 {
                Err("missing".into())
            } else {
                fixture(id)
            }
        },
        ..Default::default()
    };
    let layout = layout();
    let mut mix = Mix::default();
    mix.layers[0] = layer(1, 7);
    wait_for(&mut pool, &mix, &layout, false, 0, |f| {
        f.errors[0].is_some()
    });
    for _ in 0..10 {
        assert!(pool.update(&mix, false, &layout, None, 0).errors[0].is_some());
    }
    let reinstalled = wait_for(&mut pool, &mix, &layout, false, 1, |f| {
        f.colors[0].is_some()
    });
    assert!(reinstalled.errors[0].is_none());
    assert_eq!(ATTEMPTS.load(Ordering::SeqCst), 2);
}

#[test]
fn scaled_clock_advances_only_during_playback_and_never_rescales_the_past() {
    let mut t = 0.;
    for (paused, speed, expected) in [
        (false, 10, 10.),
        (true, 300, 10.),
        (false, 300, 310.),
        (false, 100, 410.),
    ] {
        t += elapsed_ms(Duration::from_millis(100), paused, speed);
        assert_eq!(t, expected);
    }
}

#[test]
fn in_flight_frames_cannot_overwrite_new_sites_or_parameters() {
    let before = layout();
    let after = Arc::new(ScriptLayout::new(before.points.clone(), vec![[7, 9]]));
    let mut slot = Control::default();
    slot.configure(&Value::Null, Some(&before), false, 100, 0);
    let generation = slot.generation;
    slot.publish(generation, Ok(vec![[1, 2, 3]]));
    assert!(slot.latest.is_some());
    slot.configure(&Value::Null, Some(&after), false, 100, 0);
    slot.publish(generation, Ok(vec![[4, 5, 6]]));
    assert!(slot.latest.is_none());
    let remapped = slot.generation;
    slot.configure(&json!({"red": 15}), Some(&after), false, 100, 0);
    slot.publish(remapped, Err("obsolete".into()));
    assert!(slot.error.is_none());
}

#[test]
fn preview_sites_cannot_change_a_stateful_dense_script() {
    let src = r#"<canvas></canvas><script>
      const ctx = document.querySelector("canvas").getContext("2d");
      let count = 0;
      function draw() {
        for(let y=0;y<200;y++) for(let x=0;x<320;x++) {
          ctx.fillStyle = 'rgb('+(++count)+',0,0)';
          ctx.fillRect(x, y, 1, 1);
        }
        requestAnimationFrame(draw);
      }
      requestAnimationFrame(draw);
    </script>"#;
    let sites = vec![[50, 50], [200, 150]];
    let render = native::Renderer::load_at(src, &Value::Null, Some(&sites)).unwrap();
    let mut points = sites.clone();
    points.push([49, 50]);
    workspace::append_backdrop(&mut points);
    let preview = ScriptLayout::new(Arc::new(points), sites.clone());
    let hidden = ScriptLayout::new(Arc::new(sites.clone()), sites);
    for (frame, layout) in [&hidden, &preview, &hidden].into_iter().enumerate() {
        let colors = render
            .tick_at(frame as f64, &Value::Null, None, layout.sites(&render))
            .unwrap();
        let samples = layout.expand(colors);
        let start = 1 + frame as u8 * 2;
        assert_eq!(samples[..2], [[start, 0, 0], [start + 1, 0, 0]]);
        if frame == 1 {
            assert_eq!(samples[2], [start, 0, 0]);
            assert_eq!(samples[802], [start + 1, 0, 0]);
        }
    }
}

#[test]
fn a_script_frame_cannot_be_reused_after_a_same_length_move() {
    let before = Arc::new(vec![[5, 6]]);
    let after = Arc::new(vec![[20, 6]]);
    let feed = Feed {
        render: Default::default(),
        control: Arc::new(Mutex::new(Control {
            layout: Some(Arc::new(ScriptLayout::new(
                before.clone(),
                (*before).clone(),
            ))),
            latest: Some(Arc::new(vec![[200, 0, 0]])),
            ..Control::default()
        })),
    };
    assert_eq!(feed.read_at(&before), Some(vec![[200, 0, 0]]));
    assert_eq!(feed.read_at(&after), None);
}

#[test]
#[ignore = "requires local audio"]
fn audio_stream() {
    check_stream("AudioSpectrum.html");
}
#[test]
#[ignore = "requires installed marketplace cache"]
fn marketplace_streams() {
    let market = super::super::market::Market::new();
    for title in ["Perlin Hue", "Audio Bubbles"] {
        let item = market.rows.iter().find(|r| r.title == title).unwrap();
        check_stream(item.local.as_deref().unwrap());
    }
}
#[test]
#[ignore = "requires installed community packs"]
fn community_streams() {
    let market = super::super::market::Market::new();
    for (repo, title) in [
        ("Pixelblaze", "KITT"),
        ("WLED", "Rainbow"),
        ("LedFx", "Bands"),
        ("OpenRGB", "Comet"),
        ("FastLED", "Pacifica"),
    ] {
        let row = market
            .rows
            .iter()
            .find(|r| r.variants().any(|v| v.repo == repo && v.title == title))
            .unwrap();
        println!("{repo}: {title}");
        check_stream(row.local.as_deref().unwrap());
    }
}
fn check_stream(script: &str) {
    let start = Instant::now();
    let feed = Feed::open(2, script).unwrap();
    for _ in 0..3000 {
        if let Some(frame) = feed.read() {
            println!("first frame {script}: {:?}", start.elapsed());
            assert!(
                frame.iter().any(|c| *c != [16, 24, 40]),
                "renderer fallback"
            );
            return;
        }
        thread::sleep(Duration::from_millis(5));
    }
    panic!("no frame");
}
