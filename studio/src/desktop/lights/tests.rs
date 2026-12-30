use super::*;

#[test]
fn offline_adaptations_animate_and_accept_visible_choices() {
    let points = models::centers(&layout(), &Profile::default());
    for &info in ADAPTATIONS {
        let card = crate::desktop::builtin::by_key(info.key).unwrap();
        let mut controls = card.fields.clone();
        filter_controls(info, &mut controls);
        for field in &controls {
            let Some(options) = field["values"].as_str() else {
                continue;
            };
            let property = field["property"].as_str().unwrap();
            for value in options.split(',').map(str::trim) {
                let values = json!({(property): value});
                assert!(
                    Instance::from_fields(info, &card.fields, &values).is_some(),
                    "{}: {property} = {value}",
                    info.title
                );
            }
        }
        let mut fx = Instance::from_fields(info, &card.fields, &Value::Null).unwrap();
        fx.seed.set(SEED);
        let mut tick = |i: usize| {
            let t = i as f64 * 1000. / 30.;
            let audio = if info.audio && i % 10 == 8 {
                json!({"freq": vec![255; 200], "level":-3, "density":0.9})
            } else {
                Value::Null
            };
            fx.tick(t, &audio, None, &points, EPOCH as f64 + t, 720.)
        };
        let first = tick(0);
        assert!(
            (1..120).any(|i| tick(i) != first),
            "{} stayed static",
            info.title
        );
    }
}

#[test]
fn palette_knife_repeats_and_respects_the_seed() {
    let info = &palette_knife::INFO;
    let card = crate::desktop::builtin::by_key(info.key).unwrap();
    let points = models::centers(&layout(), &Profile::default());
    let sample = |seed, t| {
        Instance::from_fields(info, &card.fields, &json!({"seed": seed}))
            .unwrap()
            .frame(t, &Value::Null, None, &points, false)
    };
    assert_eq!(sample(9, 0.), sample(9, 24000.));
    assert_ne!(sample(9, 0.), sample(10, 0.));
    assert_ne!(sample(9, 6000.), sample(9, 0.));
}

pub(in crate::desktop) fn adaptation_preview(html: &str) -> rgb_hub::Frame {
    let info = for_source(html).unwrap();
    let mut fx = Instance::new(html, &Value::Null)
        .unwrap_or_else(|| panic!("{} rejected defaults", info.title));
    fx.seed.set(SEED);
    let points = models::centers(&layout(), &Profile::default());
    let mut peak = 0;
    let mut preview = [[0; 3]; 87];
    for frame in 0..96 {
        let t = frame as f64 * 1000. / 30.;
        let audio = if info.audio {
            json!({"freq":(0..200).map(|k|(k+frame*17)%256).collect::<Vec<_>>(),
                   "level":-8,"density":0.55})
        } else {
            Value::Null
        };
        let colors = fx.tick(t, &audio, None, &points, EPOCH as f64 + t, 720.);
        let score = colors
            .as_flattened()
            .iter()
            .map(|&v| v as usize)
            .sum::<usize>();
        if score > peak {
            peak = score;
            preview.copy_from_slice(&colors[..87]);
        }
    }
    assert!(peak > 0, "{} produced a black preview", info.title);
    preview
}

#[test]
fn bundled_spectrum_matches_canvas() {
    let src = include_str!("../../../../assets/AudioSpectrum.html");
    let mut points = models::centers(&layout(), &Profile::default());
    points
        .extend((0..320).flat_map(|x| [0, 1, 49, 96, 97, 99, 100, 102, 150, 199].map(|y| [x, y])));
    points.extend((0..200).flat_map(|y| [2, 7, 63, 160, 212, 312].map(|x| [x, y])));
    assert!(Instance::new(&format!("{src} "), &Value::Null).is_none());
    for params in [
        json!({}),
        json!({"bassColor":"#117744","trebleColor":"#ffeecc","decay":50,"sensitivity":80}),
    ] {
        let mut fx = Instance::new(src, &params).expect("native spectrum");
        let js = native::Renderer::load_at(src, &params, Some(&points)).unwrap();
        for (frame, time) in [0., 33., 66., 99., 200., 500., 5000., 5100., 5200.]
            .into_iter()
            .enumerate()
        {
            let bins: Vec<_> = (0..200)
                .map(|i| match frame {
                    1 | 8 => (i * 13 + frame * 17) % 256,
                    2 => i,
                    _ => 0,
                })
                .collect();
            let audio = json!({"freq":bins});
            let expected = js.tick_at(time, &audio, None, &points).unwrap();
            let actual = fx.frame(time, &audio, None, &points, false);
            assert!(fx.needs_audio());
            let compare =
                |actual: models::Preview, expected: models::Preview, sites: &models::Points| {
                    assert_eq!(actual.len(), sites.len());
                    let worst = actual
                        .iter()
                        .zip(expected)
                        .zip(sites)
                        .map(|((a, b), p)| {
                            let delta = a.iter().zip(b).map(|(x, y)| x.abs_diff(y)).max().unwrap();
                            (delta, p, a, b)
                        })
                        .max()
                        .unwrap();
                    assert!(worst.0 <= 1, "frame {frame}: {worst:?}");
                };
            compare(actual, expected, &points);
            let moved = vec![[73, 82], [73, 82], [252, 29]];
            compare(
                fx.frame(time, &Value::Null, None, &moved, true),
                js.resample(&moved),
                &moved,
            );
        }
    }
}

#[test]
fn spectrum_skips_silent_repaints_but_tracks_layout_changes() {
    let src = include_str!("../../../../assets/AudioSpectrum.html");
    let mut fx = Instance::new(src, &Value::Null).unwrap();
    let sites = vec![[7, 100]];
    let quiet = fx.frame(0., &Value::Null, None, &sites, false);
    // A sentinel lets us distinguish reusing the surface from repainting it.
    fx.canvas.put(7., 100., [1, 2, 3]);
    assert_eq!(
        fx.frame(33., &Value::Null, None, &sites, false),
        [[1, 2, 3]]
    );
    let moved = vec![[201, 101]];
    assert_ne!(fx.frame(66., &Value::Null, None, &moved, false), [[0; 3]]);
    assert_eq!(fx.frame(99., &Value::Null, None, &sites, false), quiet);
    let loud = json!({"freq":vec![255;200]});
    assert_ne!(fx.frame(132., &loud, None, &sites, false), quiet);
    assert_eq!(fx.frame(5000., &Value::Null, None, &sites, false), quiet);
}

#[test]
#[ignore = "release renderer timing, no live capture"]
fn benchmark_bundled_spectrum() {
    let src = include_str!("../../../../assets/AudioSpectrum.html");
    let sites = models::centers(&layout(), &Profile::default());
    let audio: Vec<_> = (0..310)
        .map(|i| json!({"freq":(0..200).map(|j| (j + i * 7) % 211).collect::<Vec<_>>()}))
        .collect();
    let mut fx = Instance::new(src, &Value::Null).unwrap();
    let js = native::Renderer::load_at(src, &Value::Null, Some(&sites)).unwrap();
    let measure = |mut render: Box<dyn FnMut(f64, &Value) -> models::Preview + '_>| {
        let mut start = Instant::now();
        for (i, bins) in audio.iter().enumerate() {
            if i == 10 {
                start = Instant::now();
            }
            std::hint::black_box(render(i as f64 * 1000. / 30., bins));
        }
        start.elapsed().as_secs_f64() * 1e6 / 300.
    };
    let canvas = measure(Box::new(|t, a| js.tick_at(t, a, None, &sites).unwrap()));
    let rust = measure(Box::new(|t, a| fx.frame(t, a, None, &sites, false)));
    eprintln!(
        "{} sites: QuickJS {canvas:.2} us/frame, Rust {rust:.2} us/frame",
        sites.len()
    );
}

// Keep the clock, sample positions and random sequence identical. Matching
// one thumbnail (or two black frames) is not evidence of equivalence.
#[test]
#[ignore = "differential audit of Lightscript homonyms"]
fn compare_homonyms() {
    let mut points = models::centers(&layout(), &Profile::default());
    // Include the first scanline: packed-index kernels can otherwise be
    // entirely black on a sparse keyboard layout.
    points.extend((0..320).map(|x| [x, 0]));
    points.extend((0..640).map(|i| [((i % 32) * 10 + 5) as u16, ((i / 32) * 10 + 5) as u16]));
    let make = |prefix: &str, values: &Value| {
        let info = *REGISTRY.iter().find(|r| r.key.starts_with(prefix)).unwrap();
        let fields = &crate::desktop::builtin::by_key(info.key).unwrap().fields;
        let effect = Instance::from_fields(info, fields, values).unwrap();
        effect.seed.set(SEED);
        effect
    };
    for (a, b, values) in [
        (
            "ea1e27db",
            "90cc027c",
            json!({"speed":10,"distance":100,"bg":"#00141e","fg":"#2aff5d"}),
        ),
        (
            "b09688e8",
            "40895d2c",
            json!({"color":"#ff0040","colorA":"#ff0040","colorB":"#000000","cycle":false,"minimum":0,"speed":17,"period":4}),
        ),
        (
            "63af365d",
            "9909818a",
            json!({"intensity":60,"palette":"Fire","flame":"Fire"}),
        ),
        (
            "32ae7786",
            "221684f3",
            json!({"speed":50,"rarity":100,"random_colors":true}),
        ),
        (
            "32ae7786",
            "221684f3",
            json!({"speed":120,"rarity":50,"random_colors":false}),
        ),
        ("8e963b38", "24aeac9a", json!({"speed":50,"saturation":100})),
        ("c9ae501d", "92429551", json!({"scale":60,"speed":30})),
        (
            "ee56701a",
            "62cecd05",
            json!({"speed":20,"saturation":100,"direction":"Right","width":320,"spread":100}),
        ),
        // Same physical scroll rate (54 degrees/s at 30 Hz), not just the same slider value.
        (
            "ee56701a",
            "62cecd05",
            json!({"speed":64,"saturation":100,"direction":"Right","width":320,"spread":100}),
        ),
        ("59b160cc", "5e7cb0bd", json!({"speed":1})),
        (
            "59b160cc",
            "5e7cb0bd",
            json!({"speed":3,"enableFlares":false,"sunColor":"#2aff5d"}),
        ),
        (
            "9d49774c",
            "094c9e02",
            json!({"color":"#3ad1c3","breathe":false}),
        ),
        (
            "9d49774c",
            "094c9e02",
            json!({"color":"#ee7391","breathe":false}),
        ),
    ] {
        let mut right_values = values.clone();
        if a == "ee56701a" && values["speed"] == 64 {
            right_values["speed"] = json!(15);
        }
        let (mut left, mut right) = (make(a, &values), make(b, &right_values));
        let mut different = 0;
        let mut lit = 0;
        for i in 0..120 {
            let t = i as f64 * 1000. / 30.;
            let x = left.tick(t, &Value::Null, None, &points, EPOCH as f64 + t, 0.);
            let y = right.tick(t, &Value::Null, None, &points, EPOCH as f64 + t, 0.);
            different += x.iter().zip(&y).filter(|(p, q)| p != q).count();
            lit += x.iter().filter(|&&c| c != [0; 3]).count();
        }
        println!(
            "{} {a}/{b}: {different}/{} differing RGB, {lit} lit",
            left.info.title,
            points.len() * 120
        );
        if matches!(a, "32ae7786" | "59b160cc" | "9d49774c") {
            assert!(lit > 0);
            assert_eq!(different, 0);
        } else {
            assert_ne!(different, 0);
        }
    }
}

#[test]
#[ignore = "requires the two catalog Pixel Fill HTML files in RGB_COMPARE_DIR"]
fn compare_pixel_fill() {
    let root = std::path::PathBuf::from(std::env::var_os("RGB_COMPARE_DIR").unwrap());
    let points = models::centers(&layout(), &Profile::default());
    let scripts: Vec<_> = store::catalog().iter().filter(|r| r["title"] == "Pixel Fill").map(|r| {
        let key = r["sha256"].as_str().unwrap();
        let data = std::fs::read(root.join(format!("{key}.html"))).unwrap();
        assert_eq!(format!("{:x}", Sha256::digest(&data)), key);
        let html = String::from_utf8(data).unwrap();
        // SignalRGB calls the property handler; the bare compatibility host
        // only calls onEngineReady. Exercise the actual fill algorithm here.
        format!("<script>let __seed=123;Math.random=()=>((__seed=(Math.imul(__seed,1664525)+1013904223)>>>0)/4294967296);</script>{html}<script>requestAnimationFrame(()=>onfillMethodChanged())</script>")
    }).collect();
    assert_eq!(scripts.len(), 2);
    for method in ["Random", "Snake", "Inward Spiral", "Outward Spiral"] {
        let params = json!({"fillMethod":method,"fillSpeed":8,"scale":15,"instantFill":false});
        let effects: Vec<_> = scripts
            .iter()
            .map(|s| {
                native::Renderer::simulated(s, &params, Some(&points), EPOCH, || false).unwrap()
            })
            .collect();
        let mut changed = false;
        let mut last = vec![];
        for i in 0..120 {
            let render = |j: usize| {
                effects[j]
                    .tick_at(i as f64 * 1000. / 30., &Value::Null, None, &points)
                    .unwrap()
            };
            let a = render(0);
            assert_eq!(a, render(1), "{method} at {i}");
            changed |= i > 0 && last != a;
            last = a;
        }
        println!("Pixel Fill {method}: identical, animated={changed}");
        assert!(changed);
    }
}

#[test]
fn star_discs_match_canvas_including_overlap_trails_and_edges() {
    let mut reference = Canvas::default();
    let mut actual = Canvas::default();
    for frame in 0..15 {
        let stars = (0..160)
            .map(|i| {
                (
                    ((i * 73 + frame) % 320) as f64 + 0.125,
                    ((i * 53 + frame) % 200) as f64 + 0.75,
                    0.6 + (i % 25) as f64 / 10.,
                )
            })
            .chain([(319.9, 199.9, 1.), (0., 0., 0.6), (0.25, 0.25, 1.8)]);
        for c in [&mut reference, &mut actual] {
            c.fill_rect(0., 0., 320., 200., "rgba(0,0,0,0.35)");
        }
        let style = if frame % 2 == 0 {
            "#ffeedd"
        } else {
            "rgba(0,128,255,0.7)"
        };
        for (x, y, radius) in stars.clone() {
            reference.begin();
            reference.arc(x, y, radius, 0., std::f64::consts::TAU);
            reference.fill(style);
        }
        actual.star_discs(style, stars);
        assert!(
            reference.surface.borrow()[0].data() == actual.surface.borrow()[0].data(),
            "different pixels on frame {frame}"
        );
    }
}

#[test]
#[ignore = "requires installed Starfield Lightscript"]
fn starfield_matches_quickjs() {
    let info = REGISTRY
        .iter()
        .find(|i| i.key.starts_with("bd3b544f"))
        .unwrap();
    let (samples, js, rust) = compare(info, 120).unwrap();
    println!("Starfield: {samples} RGB samples; JS {js:.4}s, native {rust:.4}s");
}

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
