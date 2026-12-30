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

#[test]
fn autonomy_is_checked_before_the_first_tick() {
    for code in [
        "const e=engine; if(t>600000)e.audio",
        "window['eng'+'ine']",
        "function onCanvasTapped(){}",
        "engine.getSensorValue('x')",
        "new Date().getHours()",
        "eval('x')",
        "({}).constructor.constructor('return this')()",
        "addEventListener('keydown',f)",
        "globalThis[k]",
        "eng\\u0069ne.audio",
    ] {
        assert!(
            native::autonomy(&format!("<script>{code}</script>")).is_err(),
            "{code}"
        );
    }
    assert!(native::autonomy("<script>/* engine.audio */ function draw(t){ctx.fillStyle='red';ctx.fillRect(0,0,320,200);requestAnimationFrame(draw)} draw(Math.random())</script>").is_ok());
}

fn periodic(_: &str) -> Result<String, String> {
    Ok(r#"<canvas></canvas><script>
    const ctx=document.querySelector('canvas').getContext('2d');
    let i=0;
    function draw(){
        ctx.fillStyle='rgb('+(i++%40)+',0,0)';
        ctx.fillRect(0,0,320,200);
        requestAnimationFrame(draw);
    }
    requestAnimationFrame(draw);
    </script>"#
        .into())
}
#[test]
fn worker_replays_without_ticks_and_invalidates_on_edits() {
    use loops::Phase;
    let mut s = worker::Script::default();
    let mut c = Control::default();
    c.configure(&Value::Null, Some(&layout()), false, 100, 0);
    s.frame("test", periodic, &c).unwrap();
    s.calculate_now(&c);
    assert_eq!(s.cache.status.phase, Phase::Verified);
    s.t = 82.1 * 1000. / 30.;
    assert_eq!(s.frame("test", periodic, &c).unwrap()[0], [2, 0, 0]);
    assert!(s.replaying);
    c.paused = true;
    assert_eq!(s.frame("test", periodic, &c).unwrap()[0], [2, 0, 0]);
    c.configure(&json!({"x":1}), Some(&layout()), false, 100, 0);
    s.frame("test", periodic, &c).unwrap();
    assert_eq!(s.cache.status.phase, Phase::Capture);
    assert!(!s.replaying);
    c.configure(
        &json!({"x":1}),
        Some(&Arc::new(ScriptLayout::new(
            Arc::new(vec![[3, 4]]),
            vec![[3, 4]],
        ))),
        true,
        100,
        0,
    );
    s.frame("test", periodic, &c).unwrap();
    assert_eq!(s.cache.status.reason, "Points LED modifiés");
    c.configure(&json!({"x":1}), None, false, 100, 1);
    s.frame("test", periodic, &c).unwrap();
    assert_eq!(s.cache.status.reason, "Révision modifiée");
    c.tap = Some([0, 0]);
    s.frame("test", periodic, &c).unwrap();
    assert_eq!(s.cache.status.phase, Phase::Capture);
    assert_eq!(s.cache.status.reason, "Interaction");
}

#[cfg(target_os = "macos")]
#[test]
#[ignore = "isolated hidden renderer benchmark, run alone in release"]
fn hidden_loop_benchmark() {
    fn snapshot() -> (libc::rusage_info_v4, f64) {
        // SAFETY: proc_pid_rusage writes the V4 layout for our own PID.
        unsafe {
            let mut r: libc::rusage_info_v4 = std::mem::zeroed();
            assert_eq!(
                libc::proc_pid_rusage(
                    libc::getpid(),
                    libc::RUSAGE_INFO_V4,
                    (&mut r as *mut libc::rusage_info_v4).cast()
                ),
                0
            );
            let mut usage = std::mem::zeroed();
            assert_eq!(libc::getrusage(libc::RUSAGE_SELF, &mut usage), 0);
            let ms = |t: libc::timeval| t.tv_sec as f64 * 1000. + t.tv_usec as f64 / 1000.;
            (r, ms(usage.ru_utime) + ms(usage.ru_stime))
        }
    }
    fn animation(_: &str) -> Result<String, String> {
        Ok(r#"<canvas></canvas><script>
        const ctx=document.querySelector('canvas').getContext('2d');
        let i=0;
        function draw(){
            for(let x=0;x<64;x++){
                ctx.fillStyle='rgb('+((i+x)%60*4)+',42,17)';
                ctx.fillRect(x*5,0,5,200);
            }
            i++;requestAnimationFrame(draw);
        }
        requestAnimationFrame(draw);
        </script>"#
            .into())
    }
    let points = models::centers(&super::super::layout(), &Profile::default());
    let mut c = Control {
        layout: Some(Arc::new(ScriptLayout::new(
            Arc::new(points.clone()),
            points,
        ))),
        speed: 100,
        ..Default::default()
    };
    let mut script = worker::Script::default();
    for phase in ["direct", "capture", "replay"] {
        if phase != "replay" {
            script = worker::Script::default();
        }
        let (before, cpu) = snapshot();
        let start = Instant::now();
        for i in 0..120 {
            let frame_start = Instant::now();
            script.t = (i + if phase == "replay" { 120 } else { 0 }) as f64 * 1000. / 30.;
            let result = script.frame("bench", animation, &c);
            if phase == "capture" && i == 119 {
                script.calculate_now(&c);
            }
            if phase == "direct" && i == 0 {
                script.cache = loops::Cache::direct("Baseline");
            }
            assert_eq!(script.replaying, phase == "replay");
            c.publish(c.generation, result);
            assert!(c.latest.is_some());
            thread::sleep(FRAME_INTERVAL.saturating_sub(frame_start.elapsed()));
        }
        let elapsed = start.elapsed().as_secs_f64();
        let (after, end_cpu) = snapshot();
        println!("{phase}: {:.3}s, {} cycles, {} instructions, {:.3}ms CPU, {} RSS bytes, {:.2} FPS, {} cache bytes",elapsed,after.ri_cycles-before.ri_cycles,after.ri_instructions-before.ri_instructions,end_cpu-cpu,after.ri_resident_size,120./elapsed,script.cache.status.bytes);
    }
}
#[test]
#[ignore = "requires local Marketplace downloads"]
fn local_autonomy_coverage() {
    let mut counts = std::collections::BTreeMap::new();
    for file in fs::read_dir(market::cache()).unwrap().flatten() {
        if !file.path().extension().is_some_and(|s| s == "html") {
            continue;
        }
        let key = file
            .path()
            .file_stem()
            .unwrap()
            .to_string_lossy()
            .into_owned();
        let html = store::load(&format!("market:{key}")).unwrap();
        if compiled::for_source(&html).is_some() || lights::for_source(&html).is_some() {
            continue;
        }
        let result = native::autonomy(&html);
        if result.is_ok() {
            assert!(!html.contains("onCanvasTapped") && !html.contains("engine.audio"));
        }
        *counts.entry(result).or_insert(0) += 1;
    }
    println!("{counts:?}");
}

#[test]
fn unused_clock_in_a_template_is_not_a_live_input() {
    let template="<script>(()=>{const {sin,cos}=Math;const sec=new Date().getSeconds()/60;return sin(performance.now())})()</script>";
    assert!(native::autonomy(template).is_ok());
    assert!(native::autonomy(&template.replace("performance.now()", "sec")).is_err());
    assert!(native::autonomy(&template.replace("performance.now()", "s\\u0065c")).is_err());
    assert!(native::autonomy(&template.replace("performance.now()", "eval('sec')")).is_err());
}

#[test]
fn indirect_audio_read_is_detected_by_the_host() {
    let renderer = native::Renderer::load(
        "<script>const e=engine;requestAnimationFrame(()=>{const a=e['au'+'dio']})</script>",
        &Value::Null,
    )
    .unwrap();
    assert!(!renderer.audio.get());
    renderer.tick(1., &Value::Null, None).unwrap();
    assert!(renderer.audio.get());
}
#[test]
fn cached_layer_revalidates_its_revision_before_publishing() {
    let mut pool = LayerFeeds {
        load: periodic,
        ..Default::default()
    };
    let sites = layout();
    let mut mix = Mix::default();
    mix.layers = vec![layer(1, 10)];
    wait_for(&mut pool, &mix, &sites, true, 0, |f| f.colors[0].is_some());
    let frames = pool.update(&mix, true, &sites, None, 1);
    assert!(frames.colors[0].is_none());
    wait_for(&mut pool, &mix, &sites, true, 1, |f| f.colors[0].is_some());
    assert_eq!(pool.statuses()[0].2.reason, "Révision modifiée");
}

#[test]
fn preview_tap_does_not_interrupt_an_autonomous_peer() {
    let mut slot = Control::default();
    slot.status.phase = loops::Phase::Verified;
    slot.publish(0, Ok(vec![[3, 4, 5]]));
    slot.interact([1, 1]);
    assert!(slot.latest.is_some());
    assert!(slot.tap.is_none());
}

#[test]
fn comment_does_not_make_an_animation_reactive() {
    let mut s = worker::Script::default();
    s.frame(
        "test",
        |_| Ok("<script>/* engine.audio */ requestAnimationFrame(()=>{})</script>".into()),
        &Control::default(),
    )
    .unwrap();
    assert_eq!(s.cache.status.phase, loops::Phase::Capture);
}
#[test]
fn replay_respects_the_configured_output_cap() {
    let mut p = Profile::default();
    for (fps, expected) in [(12, 12), (30, 30), (60, 30)] {
        p.outputs = json!({"mapping":{"fps":fps}});
        assert_eq!(playback_fps(&p), expected);
    }
}

#[test]
fn session_clock_and_local_indices_are_not_live_inputs() {
    for code in [
        "const start=Date.now(); const tick=()=>Date.now()-start;",
        "class Pixel { constructor(x){this.x=x} move(){this.x+=Date.now()/100} }",
        "function Point(x){this.x=x} const points=[]; for(let i=0;i<12;i++){points[i*2+1]=new Point(Date.now())}",
        "const pixelIndex=(y*width+x)*4;pixels[pixelIndex+1]=255",
        "const data=[];for(let i=0;i<10;i++){data[i]=i}",
        "window.onload=()=>requestAnimationFrame(draw)",
    ] {
        assert_eq!(native::autonomy(&format!("<script>{code}</script>")),Ok(()),"{code}");
    }
    for code in [
        "const clock=Date;clock.now()",
        "const t=Date.now(); if(t>1000)engine.audio",
        "this.engine.sensors",
        "this['en'+'gine']",
        "this.constructor.constructor('return engine')()",
        "const k='constructor'; x[k]",
        "window[name]",
        "globalThis[i]",
        "for(let i=0;i<5;i++){i=key; colors[i]()}",
        "const pixelIndex=key;pixels[pixelIndex]",
        "class A {constructor(){this.a=engine.audio}}",
    ] {
        assert!(
            native::autonomy(&format!("<script>{code}</script>")).is_err(),
            "{code}"
        );
    }
}

#[test]
fn live_dependency_is_reported_before_an_ambiguous_index() {
    for (script, reason) in [
        ("pixels[k]=engine.sensors.length", "Capteurs"),
        ("function f(){return data[i]} const a=engine.audio", "Audio"),
        ("colors[i]=1;function onCanvasTapped(){}", "Interaction"),
        ("window[key]", "Propriété globale dynamique"),
        ("palette[key]", "Index ou clé non vérifié"),
    ] {
        assert_eq!(
            native::autonomy(&format!("<script>{script}</script>")),
            Err(reason)
        );
    }
}

#[test]
fn templates_only_exclude_actual_clock_users_and_live_inputs() {
    let template = include_str!("../../../runtime/pixelblaze.js")
        .replace("\r\n", "\n")
        .replace("/*CONTROLS*/", "");
    let wrap = |code: &str| {
        format!(
            "<script>\n{}\n</script>",
            template.replace("/*SOURCE*/", code)
        )
    };
    let demo = wrap("function render(index){hsv(time(.1),1,window.pb0/100)}");
    assert_eq!(native::autonomy(&demo), Ok(()));
    assert_eq!(
        native::autonomy(&wrap("function render(i){hsv(clockHour()/24,1,1)}")),
        Err("Horloge externe")
    );
    assert!(native::autonomy(&wrap("function render(i){return engine.audio.freq[i]}")).is_err());
    assert!(
        native::autonomy(&demo.replace("clockHour=", "clockHour=engine.audio,other=")).is_err()
    );
    assert!(native::autonomy(&wrap("function render(i){return window[key]}")).is_err());
}

#[test]
fn mixed_effects_prioritize_audio_regardless_of_declaration_order() {
    for code in [
        "function onCanvasTapped(){}; const a=engine.audio",
        "const e=engine;function onCanvasTapped(){}; const a=e['audio']",
        "const a=engine.audio;engine.sensors",
    ] {
        assert_eq!(
            native::autonomy(&format!("<script>{code}</script>")),
            Err("Audio")
        );
    }
}

#[test]
fn array_indices_require_known_numeric_values() {
    for code in [
        "for(let i=0;i<100;i+=4){pixels[i+1]=1}",
        "let n=colors[Math.floor(Math.random()*colors.length)]",
        "for(var i=0;i<10;i++){data[i]=0}",
        "const base=2; const idx=base*4; if(b){pixels[idx]=1}",
    ] {
        assert_eq!(
            native::autonomy(&format!("<script>{code}</script>")),
            Ok(()),
            "{code}"
        );
    }
    for code in [
        "Math.floor=()=>key; palette[Math.floor(1)]",
        "function render(index){colors[index]=1}render('constructor')",
        "for(let i=0;i<8;i+=key){colors[i]=1}",
        "const f=Math;f.floor=()=>key;palette[Math.floor(1)]",
    ] {
        assert!(
            native::autonomy(&format!("<script>{code}</script>")).is_err(),
            "{code}"
        );
    }
}

#[test]
fn numeric_keys_survive_unrelated_destructuring_but_not_overrides() {
    for code in [
        "const [r,g,b]=rgb;const pixelIndex=i*4;pixels[pixelIndex]=r",
        "const {a,b}=other; const j=x*3;colors[j]=1",
    ] {
        assert_eq!(
            native::autonomy(&format!("<script>{code}</script>")),
            Ok(())
        );
    }
    for code in [
        "const j=3;{const [j]=other;colors[j]=1}",
        "function mutate(){i=key} for(var i=0;i<5;i++){mutate();colors[i]=1}",
    ] {
        assert!(native::autonomy(&format!("<script>{code}</script>")).is_err());
    }
}

#[test]
#[ignore = "compares installed Marketplace files with their published categories"]
fn installed_marketplace_categories() {
    let market = market::Market::without_native_modules();
    let mut totals = [0; 3];
    for row in market.rows.iter().flat_map(|r| r.variants()) {
        let Some(id) = row.local.as_ref().filter(|id| id.starts_with("market:")) else {
            continue;
        };
        let html = store::load_installed(id).unwrap();
        let kind = native::classify(&html).0;
        assert_eq!(kind, row.category, "{}", row.title);
        totals[match kind {
            market::Category::Visual => 0,
            market::Category::Audio => 1,
            market::Category::Reactive => 2,
        }] += 1;
    }
    println!("installed visual, audio, reactive: {totals:?}");
}

#[test]
#[ignore = "audit the locally installed, digest-checked Marketplace revisions"]
fn installed_loop_decisions() {
    use sha2::{Digest, Sha256};
    let mut unresolved = vec![];
    let mut rows = Vec::new();
    let mut totals = std::collections::BTreeMap::new();
    let market = market::Market::without_native_modules();
    for row in market.rows.iter().flat_map(|r| r.variants()) {
        let Some(id) = row.local.as_ref().filter(|id| id.starts_with("market:")) else {
            continue;
        };
        let html = store::load_installed(id).unwrap();
        let policy = if let Some(audio) = compiled::for_source(&html)
            .map(|i| i.audio)
            .or_else(|| lights::for_source(&html).map(|i| i.audio))
        {
            assert_eq!(
                audio,
                row.category == market::Category::Audio,
                "{}",
                row.title
            );
            Err("Rendu natif Rust")
        } else {
            native::admission(&html)
        };
        let decision = policy.map(|_| ());
        let category = match row.category {
            market::Category::Visual => "Visuel",
            market::Category::Audio => "Audio",
            market::Category::Reactive => "Interaction/capteur",
        };
        let (eligible, reason) = match policy {
            Ok(reason) => ("Oui", reason),
            Err(reason) => ("Non", reason),
        };
        if policy.is_ok() && reason != "Animation autonome" {
            // An edit, even one that only changes whitespace, must unpin the review.
            assert!(
                native::admission(&format!("{html} ")).is_err(),
                "{}",
                row.title
            );
        }
        rows.push(format!(
            "{}\t{}\t{}\t{}\t{}\t{}\t{:x}\n",
            row.title,
            row.repo,
            category,
            eligible,
            reason,
            row.key,
            Sha256::digest(html.as_bytes())
        ));
        *totals.entry(decision).or_insert(0) += 1;
        match (row.category, decision) {
            (_, Err("Rendu natif Rust"))
            | (market::Category::Visual, Ok(()) | Err("Horloge externe"))
            | (market::Category::Audio, Err("Audio"))
            | (
                market::Category::Reactive,
                Err("Interaction" | "Capteurs" | "Interaction et horloge"),
            ) => {}
            _ => unresolved.push((&row.title, decision)),
        }
    }
    rows.sort();
    let report =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../target/quickjs-cache-audit.tsv");
    fs::create_dir_all(report.parent().unwrap()).unwrap();
    fs::write(report,format!("Effet\tSource\tCatégorie\tCache admissible\tMotif\tSHA-256 catalogue\tSHA-256 chargé\n{}",rows.concat())).unwrap();
    println!("loop decisions: {totals:?}");
    assert!(unresolved.is_empty(), "{unresolved:?}");
}

#[test]
fn calendar_takes_priority_over_syntax_and_resize() {
    let source="<script>let p=colors[k];window.addEventListener('resize',fit);function draw(){return new Date().getHours()}</script>";
    assert_eq!(native::autonomy(source), Err("Horloge externe"));
}

#[test]
fn accelerated_worker_publishes_now_and_does_not_play_at_simulation_speed() {
    fn cycle(_: &str) -> Result<String, String> {
        Ok(r#"<canvas></canvas><script>
            const ctx=document.querySelector('canvas').getContext('2d');
            const start=Date.now();
            function draw(){
                const phase=(Date.now()-start)%6000;
                ctx.fillStyle=phase<3000?'red':'blue';
                ctx.fillRect(0,0,320,200);
                requestAnimationFrame(draw);
            }
            requestAnimationFrame(draw);
        </script>"#
            .into())
    }
    let feed = Feed::script(
        "clock",
        cycle,
        Control {
            layout: Some(layout()),
            speed: 100,
            ..Default::default()
        },
    )
    .unwrap();
    let start = Instant::now();
    loop {
        let slot = feed.control.lock().unwrap();
        assert!(slot.error.is_none(), "{:?}", slot.error);
        if let Some(frame) = &slot.latest {
            assert_eq!(
                frame[0],
                [255, 0, 0],
                "the blue second half must not be published early"
            );
        }
        if slot.status.phase == loops::Phase::Verified && slot.status.replayed > 0. {
            assert!((slot.status.loop_ms - 6000.).abs() < 1.);
            assert!(slot.status.elapsed_ms > 11000.);
            break;
        }
        assert!(
            start.elapsed() < Duration::from_secs(2),
            "{:?}",
            slot.status
        );
        drop(slot);
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
#[ignore = "timed release measurement, installed Custom Color Cycle and full nonperiodic simulation"]
fn accelerated_hidden_precompute() {
    fn custom(_: &str) -> Result<String, String> {
        store::load_installed(
            "market:b745446be6ac5d34b8babf13ae43b41a48e4dba62fe041051a07208e2dafb99c",
        )
    }
    fn noise(_: &str) -> Result<String, String> {
        Ok(r#"<canvas></canvas><script>
            const ctx=document.querySelector("canvas").getContext("2d");
            function draw(){
                ctx.fillStyle='rgb('+Math.floor(Math.random()*256)+', '+Math.floor(Math.random()*256)+', 30)';
                ctx.fillRect(0,0,320,200);
                requestAnimationFrame(draw);
            } requestAnimationFrame(draw);
        </script>"#.into())
    }
    let points = models::centers(&super::super::layout(), &Profile::default());
    let layout = Arc::new(ScriptLayout::new(Arc::new(points.clone()), points));
    for (name, load, expected) in [
        (
            "Custom Color Cycle",
            custom as Loader,
            loops::Phase::Verified,
        ),
        ("noise", noise as Loader, loops::Phase::Approximate),
    ] {
        let start = Instant::now();
        let feed = Feed::script(
            name,
            load,
            Control {
                layout: Some(layout.clone()),
                speed: 100,
                ..Default::default()
            },
        )
        .unwrap();
        let mut first = None;
        let mut previous = None;
        let mut publications = 0;
        loop {
            let c = feed.control.lock().unwrap();
            assert!(c.error.is_none(), "{:?}", c.error);
            if let Some(frame) = &c.latest {
                first.get_or_insert(start.elapsed());
                if !previous.as_ref().is_some_and(|p| Arc::ptr_eq(p, frame)) {
                    publications += 1;
                    previous = Some(frame.clone());
                }
            }
            if c.status.phase == expected && c.status.replayed > 0. {
                println!(
                    "{name}: first={:?} elapsed={:?} publications={publications} {:?}",
                    first.unwrap(),
                    start.elapsed(),
                    c.status
                );
                if name == "noise" {
                    assert_eq!(c.status.elapsed_ms, 600000.);
                }
                assert!(publications >= 2);
                break;
            }
            assert!(start.elapsed() < Duration::from_secs(90), "{:?}", c.status);
            drop(c);
            thread::sleep(Duration::from_millis(4));
        }
    }
}

#[test]
fn exact_native_pack_bypasses_quickjs_and_cache() {
    fn load(_: &str) -> Result<String, String> {
        Ok(store::test_pack("WLED", "Gravimeter"))
    }
    // Avoid opening system audio in this test: use a visual sibling.
    fn visual(_: &str) -> Result<String, String> {
        Ok(store::test_pack("WLED", "Blink"))
    }
    let mut s = worker::Script::default();
    let mut c = Control::default();
    let points = layout();
    c.configure(&Value::Null, Some(&points), false, 100, 0);
    s.frame("pack", visual, &c).unwrap();
    assert_eq!(s.cache.status.phase, loops::Phase::Native);
    assert_eq!(s.cache.status.bytes, 0);
    assert!(!s.cache.searching());
    assert!(s.is_native_only());
    let info = compiled::for_source(&load("").unwrap()).unwrap();
    assert!(info.audio);
    c.configure(&json!({"gain":0}), Some(&points), true, 100, 0);
    assert_eq!(s.frame("pack", visual, &c).unwrap()[0], [0; 3]);
    c.configure(&Value::Null, Some(&points), false, 100, 1);
    s.frame("pack", |_| Ok(format!("{} ", visual("")?)), &c)
        .unwrap();
    assert!(!s.is_native_only());
    assert_ne!(s.cache.status.phase, loops::Phase::Native);
}

#[test]
fn paused_native_pack_resamples_without_advancing_or_recreating_state() {
    fn visual(_: &str) -> Result<String, String> {
        Ok(store::test_pack("WLED", "Blink"))
    }
    let mut s = worker::Script::default();
    let mut c = Control::default();
    c.configure(&Value::Null, Some(&layout()), false, 100, 0);
    let first = s.frame("pack", visual, &c).unwrap();
    assert_ne!(first[0], [0; 3]);
    // A resample must not run update(), even if an external clock has advanced.
    s.t = 1550.;
    let points = vec![[44, 12], [5, 6]];
    let sites = Arc::new(ScriptLayout::new(Arc::new(points.clone()), points));
    c.configure(&Value::Null, Some(&sites), true, 100, 1);
    assert_eq!(s.frame("pack", visual, &c).unwrap(), [first[0]; 2]);
    c.paused = false;
    assert_eq!(s.frame("pack", visual, &c).unwrap(), [[0; 3]; 2]);
}

#[test]
#[ignore = "requires local Lightscript modules"]
fn native_lightscript_handles_pause_controls_remap_taps_and_modified_source() {
    fn cycle(_: &str) -> Result<String, String> {
        store::load("market:b745446be6ac5d34b8babf13ae43b41a48e4dba62fe041051a07208e2dafb99c")
    }
    fn shockwave(_: &str) -> Result<String, String> {
        store::load("market:667efbf01b524ef03d8727fcbd1ac138c0ac9b733f149ebca640ee4d6d2221bd")
    }
    let mut script = worker::Script::default();
    let mut c = Control::default();
    let first = layout();
    c.configure(&Value::Null, Some(&first), false, 100, 0);
    assert_eq!(script.frame("", cycle, &c).unwrap(), [[255, 0, 0]]);
    assert!(script.is_native_only());
    assert_eq!(script.cache.status.bytes, 0);
    assert!(!script.cache.searching());
    c.status = script.cache.status;
    c.interact([10, 10]);
    assert!(c.tap.is_none());
    let p = vec![[5, 6], [319, 199], [5, 6]];
    let second = Arc::new(ScriptLayout::new(Arc::new(p.clone()), p));
    c.configure(&Value::Null, Some(&second), true, 200, 0);
    assert_eq!(script.frame("", cycle, &c).unwrap(), [[255, 0, 0]; 3]);
    c.configure(&json!({"color1":"#0102ab"}), Some(&second), true, 200, 0);
    assert_eq!(script.frame("", cycle, &c).unwrap(), [[1, 2, 171]; 3]);
    c.configure(&Value::Null, Some(&second), false, 100, 1);
    script.frame("", shockwave, &c).unwrap();
    c.status = script.cache.status;
    c.interact([5, 6]);
    assert_eq!(c.tap, Some([5, 6]));
    script.frame("", shockwave, &c).unwrap();
    assert!(script.is_native_only());
    c.tap = None;
    c.configure(&Value::Null, Some(&second), false, 100, 2);
    script.frame("", |id| Ok(shockwave(id)? + " "), &c).unwrap();
    assert!(!script.is_native_only());
    assert_eq!(script.cache.status.phase, loops::Phase::Direct);
}

#[test]
fn remap_drops_a_tap_addressed_to_the_previous_layout() {
    let mut slot = Control::default();
    slot.status.phase = loops::Phase::Native;
    slot.status.accepts_taps = true;
    slot.interact([1, 1]);
    assert!(slot.tap.is_some());
    slot.configure(&Value::Null, Some(&layout()), false, 100, 0);
    assert!(slot.tap.is_none());
}

#[test]
fn native_led_adaptations_work_without_downloads_or_quickjs() {
    let sites = layout();
    for prefix in [
        "19c69c74", "190e5eb4", "5d8173f3", "82811c34", "f8d219df", "a998da08", "da3f5c18",
        "ffb85c34", "6ca23090", "424afac4",
    ] {
        let row = store::catalog()
            .iter()
            .find(|r| r["sha256"].as_str().unwrap().starts_with(prefix))
            .unwrap();
        let id = format!("market:{}", row["sha256"].as_str().unwrap());
        let card = builtin::by_id(&id).unwrap_or_else(|| panic!("missing {}", row["title"]));
        assert!(card.preview.as_flattened().iter().any(|&v| v != 0), "{id}");
        let mut c = Control::default();
        c.configure(&Value::Null, Some(&sites), true, 100, 0);
        let mut script = worker::Script::default();
        let frame = script
            .frame(&id, |_| panic!("unexpected source read"), &c)
            .unwrap();
        assert_eq!(frame.len(), 1);
        assert!(script.is_native_only(), "{id}");
    }
}

#[test]
fn builtins_render_without_loading_any_marketplace_files() {
    fn no_file(_: &str) -> Result<String, String> {
        panic!("attempted to load a built-in from disk")
    }
    let market = market::Market::new();
    let points = layout();
    for (repo, title) in [
        ("WLED", "Blink"),
        ("Pixelblaze", "KITT"),
        ("Derek4aty1/signalrgb-extras", "Custom Color Cycle"),
    ] {
        let row = market
            .rows
            .iter()
            .flat_map(|r| r.variants())
            .find(|r| r.repo == repo && r.title == title)
            .unwrap();
        if !row.native {
            assert!(builtin::by_key(&row.key).is_none());
            continue;
        }
        let id = row.local.as_deref().unwrap();
        assert!(row.preview.is_some());
        assert!(!builtin::by_id(id).unwrap().fields.is_empty());
        let mut script = worker::Script::default();
        let mut c = Control::default();
        c.configure(&Value::Null, Some(&points), false, 100, 0);
        let frame = script.frame(id, no_file, &c).unwrap();
        assert!(script.is_native_only());
        assert_eq!(script.cache.status.phase, loops::Phase::Native);
        assert_eq!(frame.len(), 1);
        if title == "Custom Color Cycle" {
            c.configure(&json!({"color1":"#123456"}), Some(&points), true, 100, 1);
            assert_eq!(script.frame(id, no_file, &c).unwrap(), [[18, 52, 86]]);
        }
    }
}

#[test]
fn screen_worker_drops_image_and_history_on_pause_and_revocation() {
    use screen_effects::Input;
    let id = "market:0945f2fe2801857bfea1dc0b261521da9d96e5e3bb4b66d7422c384b2f2276cb";
    let mut worker = worker::Script::default();
    let mut control = Control {
        layout: Some(layout()),
        ..Default::default()
    };
    let frame = |worker: &mut worker::Script, c: &Control| {
        worker
            .frame(id, |_| panic!("screen native loaded script"), c)
            .unwrap()
    };
    assert_eq!(frame(&mut worker, &control), [[0; 3]]);
    let image = Arc::new(vec![[5, 10, 75, 255]; 160 * 100]);
    let probe = Arc::downgrade(&image);
    control.set_screen(id, &Input::Ready(image));
    let active = control.generation;
    let result = frame(&mut worker, &control);
    assert_eq!(result, [[75, 10, 5]]);
    let active_token = control.invalid.clone();
    control.set_screen(id, &control.screen.clone());
    assert!(Arc::ptr_eq(&active_token, &control.invalid));
    control.publish(active, Ok(result));
    control.set_screen(id, &Input::Paused);
    assert!(probe.upgrade().is_none());
    assert_eq!(frame(&mut worker, &control), [[75, 10, 5]]);
    control.set_screen(id, &Input::Off);
    control.publish(active, Ok(vec![[255; 3]]));
    assert!(control.latest.is_none());
    assert_eq!(frame(&mut worker, &control), [[0; 3]]);
    // Both transitions can happen while the worker is sleeping.
    control.set_screen(
        id,
        &Input::Ready(Arc::new(vec![[5, 10, 75, 255]; 160 * 100])),
    );
    let previous = control.invalid.clone();
    control.set_screen(id, &Input::Off);
    control.set_screen(id, &Input::Ready(Arc::new(vec![[0, 0, 0, 255]; 160 * 100])));
    assert!(!Arc::ptr_eq(&previous, &control.invalid));
    assert_eq!(frame(&mut worker, &control), [[0; 3]]);
}

#[test]
fn only_native_screen_layers_receive_display_pixels() {
    let mut mix = Mix::default();
    mix.layers = vec![layer(1, 10), layer(2, 20)];
    let Source::Script { id, .. } = &mut mix.layers[1].source else {
        unreachable!()
    };
    *id = "market:0945f2fe2801857bfea1dc0b261521da9d96e5e3bb4b66d7422c384b2f2276cb".into();
    let mut pool = LayerFeeds {
        load: fixture,
        screen: screen_effects::Input::Ready(Arc::new(vec![[1, 2, 3, 255]; 160 * 100])),
        ..Default::default()
    };
    let sites = layout();
    let frames = wait_for(&mut pool, &mix, &sites, false, 0, |frames| {
        frames.colors[1]
            .as_deref()
            .is_some_and(|c| c[0] == [3, 2, 1])
    });
    assert!(frames.errors[1].is_none());
    pool.screen = screen_effects::Input::Off;
    let disabled = pool.update(&mix, false, &sites, None, 0);
    assert!(disabled.colors[1].is_none());
    pool.screen = screen_effects::Input::Ready(Arc::new(vec![[1, 2, 3, 255]; 160 * 100]));
    let mut control = Control::default();
    control.set_screen("counter.html", &pool.screen);
    control.set_screen(
        "user:0945f2fe2801857bfea1dc0b261521da9d96e5e3bb4b66d7422c384b2f2276cb",
        &pool.screen,
    );
    assert!(matches!(control.screen, screen_effects::Input::Off));
}

#[test]
fn native_debounced_switch_consumes_preview_taps_without_quickjs() {
    let id = "market:28eb3adffb14b7feabc34e1da2558f77e5c1bbf0ddff5709aeaf14c6d85eb790";
    let mut script = worker::Script::default();
    let mut control = Control {
        layout: Some(layout()),
        ..Default::default()
    };
    let render = |s: &mut worker::Script, c: &Control| {
        s.frame(id, |_| panic!("button loaded external code"), c)
            .unwrap()
    };
    assert_eq!(render(&mut script, &control), [[255, 0, 0]]);
    control.status = script.cache.status;
    control.interact([5, 6]);
    assert!(control.tap.is_some());
    script.t = 33.;
    assert_eq!(render(&mut script, &control), [[255, 0, 0]]);
    control.tap = None;
    script.t = 66.;
    assert_eq!(render(&mut script, &control), [[0, 255, 0]]);
    script.t = 99.;
    assert_eq!(render(&mut script, &control), [[0, 255, 0]]);
    assert!(script.is_native_only());
}
