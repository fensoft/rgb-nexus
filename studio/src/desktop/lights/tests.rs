use super::*;

#[test]
fn canvas_matches_the_quickjs_drawing_contract() {
    let source = r#"<script>
    let c=document.querySelector('canvas').getContext('2d');
    c.save();c.translate(103,46);c.rotate(.27);c.scale(1.2,.9);
    c.globalAlpha=.6;c.fillStyle='#ffac32';c.fillRect(0,0,124,80);
    c.restore();c.beginPath();c.arc(107,83,42,0,Math.PI*2);
    c.strokeStyle='cyan';c.lineWidth=7;c.stroke();
    </script>"#;
    let points = (0..64000)
        .map(|i| [(i % 320) as u16, (i / 320) as u16])
        .collect();
    let reference = native::Renderer::load(source, &Value::Null).unwrap();
    let mut c = Canvas::default();
    c.save();
    c.translate(103., 46.);
    c.rotate(0.27);
    c.scale(1.2, 0.9);
    c.alpha = 0.6;
    c.fill_rect(0., 0., 124., 80., "#ffac32");
    c.restore();
    c.begin();
    c.arc(107., 83., 42., 0., std::f64::consts::TAU);
    c.width = 7.;
    c.stroke("cyan");
    assert_eq!(
        canvas::sample(&c.surface, &points),
        reference.resample(&points)
    );
}

#[test]
fn edited_script_is_not_routed_to_a_native_module() {
    assert!(for_source("<script>requestAnimationFrame(f)</script>").is_none());
}

use crate::desktop::{json, layout, store, Instant, Profile};
const SEED: u32 = 0x12345678;
const EPOCH: u64 = 1_700_000_039_000;

fn variations(html: &str) -> Vec<Value> {
    let (fields, mut other, _) = native::metadata(html, &Value::Null);
    let mut cases = vec![Value::Null];
    for field in &fields {
        let key = field["property"].as_str().unwrap();
        let kind = field["type"].as_str().unwrap_or("").to_ascii_lowercase();
        let number = |k: &str| field[k].as_str().and_then(|n| n.parse::<f64>().ok());
        match kind.as_str() {
            "boolean" => other[key] = json!(other[key] != true),
            "number" | "hue" => {
                if let (Some(a), Some(b)) = (number("min"), number("max")) {
                    if a <= b {
                        other[key] = json!((a + (b - a) * 0.63).round().clamp(a, b));
                    }
                }
            }
            "color" => {
                other[key] = json!(if key.ends_with('1') || key.ends_with('A') {
                    "#51ca6e"
                } else {
                    "#e73281"
                })
            }
            "list" | "combobox" => {
                if let Some(values) = field["values"].as_str() {
                    let options = values.split(',').map(str::trim).collect::<Vec<_>>();
                    other[key] = json!(options.last().unwrap());
                    if key == "flag" && html.contains("drawPuertoRicoFlag") {
                        // The compatibility host has no network loader. These
                        // image-backed choices must not silently become native.
                        for &v in &options {
                            let values = json!({(key):v});
                            let image = matches!(
                                v,
                                "Australia"
                                    | "Brazil"
                                    | "Canada"
                                    | "India"
                                    | "Malaysia"
                                    | "Mexico"
                                    | "New Zealand"
                                    | "Philippines"
                                    | "Saudi Arabia"
                                    | "SignalRGB"
                                    | "Spain"
                                    | "United Kingdom"
                                    | "Custom"
                            );
                            assert_eq!(Instance::new(html, &values).is_none(), image, "{v}");
                            if !image {
                                cases.push(values);
                            }
                        }
                        other[key] = json!("Vietnam");
                        continue;
                    }
                    if matches!(
                        key,
                        "keyMode" | "staticMode" | "audioMode" | "scene" | "visMode"
                    ) || (key == "mode" && html.contains("Candy Cane"))
                    {
                        for v in options {
                            cases.push(json!({(key):v}));
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if !fields.is_empty() {
        cases.push(other);
    }
    cases
}

fn compare(info: &'static Info, frames: usize) -> Result<(usize, f64, f64), String> {
    let src = store::load(&format!("market:{}", info.key))?;
    let html = format!(
        r#"<script>(()=>{{
        let state={SEED};
        Math.random=()=>((state=(Math.imul(state,1664525)+1013904223)>>>0)/4294967296);
        Date.prototype.getHours=()=>Math.floor(Date.now()/3600000)%24;
        Date.prototype.getMinutes=()=>Math.floor(Date.now()/60000)%60;
        Date.prototype.getSeconds=()=>Math.floor(Date.now()/1000)%60;
        Date.prototype.getMilliseconds=()=>Date.now()%1000;
        for (const k of ["getDay","getDate","getMonth"]) {{
            const original=Date.prototype[k];
            Date.prototype[k]=()=>original.call(new Date(Date.now()));
        }}
    }})();</script>{src}"#
    );
    let mut points = models::centers(&layout(), &Profile::default());
    points.truncate(87);
    points.extend([
        [0, 0],
        [319, 199],
        [319, 0],
        [0, 199],
        [160, 100],
        [160, 100],
        [153, 102],
        [47, 51],
        [1, 1],
    ]);
    points.extend((0..180).map(|i| [((i * 197) % 320) as u16, ((i * 73) % 200) as u16]));
    let (mut count, mut js, mut rs) = (0, 0., 0.);
    for (case, values) in variations(&src).iter().enumerate() {
        let mut rust = Instance::new(&src, values).ok_or("native metadata rejected")?;
        rust.seed.set(SEED);
        let reference = native::Renderer::simulated(&html, values, Some(&points), EPOCH, || false)?;
        // Init runs at t=0 before the first RAF callback in both hosts.
        for n in 0..frames {
            let t = if n == 0 {
                0.
            } else {
                n as f64 * 1000. / 30. + (n / 12) as f64 * 753.
            };
            let now = EPOCH as f64 + t.floor();
            // Drive each renderer as the worker does. Injection itself reads
            // engine.audio in the JS host, so don't inject until a real getter
            // access is observed. A mistaken catalog flag cannot mask a dependency.
            let js_audio = reference.audio.get();
            let rust_audio = rust.needs_audio();
            let audio = if js_audio || rust_audio {
                let bins: Vec<u8> = (0..200)
                    .map(|i| match n % 11 {
                        0 => 0,
                        1 => 255,
                        _ => (n * 37 + i * 13) as u8,
                    })
                    .collect();
                json!({"freq":bins,"level":-100.+(n*13%100)as f64,"density":(n%8)as f64/8.})
            } else {
                Value::Null
            };
            let tap = match n % 17 {
                1 => Some([160, 100]),
                5 => Some([47, 51]),
                6 => Some([0, 0]),
                _ => None,
            };
            let start = Instant::now();
            let expected = reference.tick_at(
                t,
                if js_audio { &audio } else { &Value::Null },
                tap,
                &points,
            )?;
            js += start.elapsed().as_secs_f64();
            if reference.audio.get() && !info.audio {
                return Err(format!(
                    "case {case}, frame {n}: undeclared audio dependency"
                ));
            }
            let start = Instant::now();
            let actual = rust.tick(
                t,
                if rust_audio { &audio } else { &Value::Null },
                tap.filter(|_| info.taps),
                &points,
                now,
                (now / 60000.).floor() % 1440.,
            );
            rs += start.elapsed().as_secs_f64();
            if let Some(i) = expected.iter().zip(&actual).position(|(a, b)| a != b) {
                return Err(format!(
                    "case {case}, frame {n}, LED {:?}: JS {:?} Rust {:?}",
                    points[i], expected[i], actual[i]
                ));
            }
            count += expected.len();
        }
    }
    Ok((count, js, rs))
}

#[test]
#[ignore = "uses locally installed Lightscripts"]
fn validate_transpiled_lights() {
    let frames = std::env::var("RGB_LIGHT_FRAMES").map_or(64, |v| v.parse().unwrap());
    assert!(frames > 0 && !REGISTRY.is_empty());
    let (mut passed, mut failed, mut pixels, mut js, mut rs) = (0, 0, 0, 0., 0.);
    for &info in REGISTRY {
        match std::panic::catch_unwind(|| compare(info, frames))
            .unwrap_or_else(|_| Err("native panic".into()))
        {
            Ok((n, j, r)) => {
                pixels += n;
                js += j;
                rs += r;
                passed += 1;
                eprintln!(
                    "PASS {} {} ({n} RGB, JS {j:.4}s, Rust {r:.4}s)",
                    info.key, info.title
                );
            }
            Err(e) => {
                failed += 1;
                eprintln!("FAIL {} {}: {e}", info.key, info.title);
            }
        }
    }
    eprintln!("{passed} passed, {failed} failed; passing revisions: {pixels} RGB, QuickJS {js:.4}s, Rust {rs:.4}s");
    assert_eq!(failed, 0, "lights audit failed");
}

#[test]
#[ignore = "uses locally installed Lightscripts"]
fn benchmark_transpiled_lights() {
    validate_transpiled_lights();
}

#[test]
#[ignore = "requires locally generated Custom Color Cycle"]
fn cycle_observes_the_exact_speed_boundary_and_interpolates_when_enabled() {
    let src =
        store::load("market:b745446be6ac5d34b8babf13ae43b41a48e4dba62fe041051a07208e2dafb99c")
            .unwrap();
    let sites = vec![[160, 100]];
    for smooth in [false, true] {
        let mut effect = Instance::new(&src, &json!({"interpolateColors":smooth})).unwrap();
        let mut tick = |t: f64| effect.tick(t, &Value::Null, None, &sites, EPOCH as f64 + t, 0.)[0];
        assert_eq!(tick(0.), [255, 0, 0]);
        assert_eq!(tick(500.), [255, if smooth { 64 } else { 0 }, 0]);
        assert_eq!(tick(1000.), [255, if smooth { 128 } else { 0 }, 0]);
        assert_eq!(tick(1001.), [255, 128, 0]);
    }
    assert!(Instance::new(&src, &json!({"speed":-1})).is_none());
}

#[test]
fn raw_pixels_clamp_ties_even_and_are_sampled_in_layout_order() {
    let mut c = Canvas::default();
    c.put(7., 10., [byte(-1.), byte(0.5), byte(1.5)]);
    c.put(319., 199., [byte(254.5), byte(300.), byte(f64::NAN)]);
    assert_eq!(
        canvas::sample(&c.surface, &vec![[319, 199], [7, 10], [319, 199]]),
        [[254, 255, 0], [0, 0, 2], [254, 255, 0]]
    );
}

#[test]
#[ignore = "requires locally generated Custom Color Cycle"]
fn date_based_animation_uses_layer_time_not_wall_time() {
    let src =
        store::load("market:b745446be6ac5d34b8babf13ae43b41a48e4dba62fe041051a07208e2dafb99c")
            .unwrap();
    let mut effect = Instance::new(&src, &Value::Null).unwrap();
    let sites = vec![[100, 50]];
    let mut frame = |t, paused| effect.frame(t, &Value::Null, None, &sites, paused)[0];
    assert_eq!(frame(300., false), [255, 0, 0]);
    assert_eq!(frame(300., true), [255, 0, 0]);
    assert_eq!(frame(1300., false), [255, 0, 0]);
    assert_eq!(frame(1301., false), [255, 128, 0]);
}

#[test]
#[ignore = "requires local Lightscripts"]
fn paused_sparse_remap_does_not_consume_a_frame() {
    let info = REGISTRY
        .iter()
        .find(|i| i.key.starts_with("ee56701a"))
        .unwrap();
    let src = store::load(&format!("market:{}", info.key)).unwrap();
    let mut live = Instance::new(&src, &Value::Null).unwrap();
    let mut remapped = Instance::new(&src, &Value::Null).unwrap();
    let points = vec![[11, 15], [20, 10], [40, 89]];
    let mut moved = vec![[20, 10], [11, 15]];
    remapped.frame(0., &Value::Null, None, &moved, false);
    moved.reverse();
    let expected = live.frame(0., &Value::Null, None, &points, false);
    assert_eq!(
        remapped.frame(0., &Value::Null, None, &moved, true),
        expected[..2]
    );
    assert_eq!(
        remapped.frame(0., &Value::Null, None, &points, true),
        expected
    );
    assert_eq!(
        remapped.frame(33., &Value::Null, None, &points, false),
        live.frame(33., &Value::Null, None, &points, false)
    );
}

#[test]
#[ignore = "uses locally installed Lightscripts"]
fn dormant_audio_branch_does_not_subscribe_to_capture() {
    let info = REGISTRY
        .iter()
        .find(|i| i.key.starts_with("dbeb074e"))
        .unwrap();
    let src = store::load(&format!("market:{}", info.key)).unwrap();
    for enabled in [false, true] {
        let mut light = Instance::new(&src, &json!({"audioReact":enabled})).unwrap();
        assert!(!light.needs_audio());
        light.frame(33., &Value::Null, None, &vec![[20, 30]], false);
        assert_eq!(light.needs_audio(), enabled);
    }
}

#[test]
#[ignore = "uses locally installed Lightscripts"]
fn calendar_accent_and_flag_revisions_are_native() {
    for prefix in ["c10ef760", "12ec5bde", "24b3ee37", "2e62bed2"] {
        let info = REGISTRY
            .iter()
            .find(|i| i.key.starts_with(prefix))
            .unwrap_or_else(|| panic!("missing {prefix}"));
        let src = store::load(&format!("market:{}", info.key)).unwrap();
        assert!(Instance::new(&src, &Value::Null).is_some());
        assert!(Instance::new(&(src + " "), &Value::Null).is_none());
    }
}

// Fast development check only. Promotion always runs validate_transpiled_lights
// on the entire staged registry, never on this selection.
#[test]
#[ignore = "set RGB_LIGHT_ONLY to comma-separated digest prefixes"]
fn compare_light_subset() {
    let keys = std::env::var("RGB_LIGHT_ONLY").unwrap();
    let frames = std::env::var("RGB_LIGHT_FRAMES").map_or(5, |v| v.parse().unwrap());
    assert!(frames > 0);
    let mut failures = 0;
    for key in keys.split(',') {
        let info = REGISTRY
            .iter()
            .find(|i| i.key.starts_with(key))
            .unwrap_or_else(|| panic!("missing {key}"));
        let result = std::panic::catch_unwind(|| compare(info, frames))
            .unwrap_or_else(|_| Err("panic".into()));
        eprintln!("{key} {}: {result:?}", info.title);
        failures += usize::from(result.is_err());
    }
    assert_eq!(failures, 0);
}

#[test]
#[ignore = "uses locally installed Lightscripts"]
fn native_controls_reject_stale_choices_and_fractional_array_sizes() {
    for (prefix, settings) in [
        ("82e23cf3", json!({"barCount":8.5})),
        ("d08970ea", json!({"distanceFormula":"old-mode"})),
    ] {
        let info = REGISTRY.iter().find(|i| i.key.starts_with(prefix)).unwrap();
        let html = store::load(&format!("market:{}", info.key)).unwrap();
        assert!(Instance::new(&html, &Value::Null).is_some());
        assert!(Instance::new(&html, &settings).is_none(), "{prefix}");
    }
}

#[test]
#[ignore = "uses locally installed Lightscripts"]
fn promoted_lightscript_controls_are_supported() {
    assert!(!REGISTRY.is_empty());
    for info in REGISTRY {
        let html = store::load(&format!("market:{}", info.key)).unwrap();
        for values in variations(&html) {
            assert!(
                Instance::new(&html, &values).is_some(),
                "{} {values}",
                info.title
            );
        }
    }
}
