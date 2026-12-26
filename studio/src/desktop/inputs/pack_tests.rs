//! Compare the compiled pack renderer with the original QuickJS + canvas path.
use super::*;
use std::{collections::HashSet, hint::black_box};

const SAMPLE: &[(&str, &str)] = &[
    ("WLED", "Fire 2012"),
    ("WLED", "PS Attractor"),
    ("LedFx", "Scroll"),
    ("OpenRGB", "Clock"),
    ("FastLED", "Audio"),
];

struct Pack {
    html: String,
    info: &'static compiled::EffectInfo,
}

impl Pack {
    fn load(repo: &str, title: &str) -> Self {
        let html = store::test_pack(repo, title);
        let info = compiled::for_source(&html)
            .unwrap_or_else(|| panic!("no native registration for {repo}/{title}"));
        Self { html, info }
    }

    fn reference(&self, values: &Value, points: &models::Points) -> native::Renderer {
        // Start at 17:59 so short runs cover a minute rollover. Pin only the
        // reference clock, after matching the unmodified installed source.
        let clock = r#"<script>
            Date.prototype.getSeconds = () => (1079 + Math.floor(performance.now()/1000)) % 60;
            Date.prototype.getMinutes = () => Math.floor((1079 + performance.now()/1000)/60) % 60;
        </script>"#;
        native::Renderer::load_at(&format!("{clock}{}", self.html), values, Some(points))
            .unwrap_or_else(|e| panic!("{}: {e}", self.info.id))
    }
}

fn clock(t: f64) -> [u8; 2] {
    let seconds = 1079 + (t / 1000.) as u64;
    [(seconds % 60) as u8, (seconds / 60 % 60) as u8]
}

fn sites() -> models::Points {
    let mut points = Vec::new();
    for row in 0..6 {
        for col in 0..22 {
            let (left, right) = (col * 320 / 22, (col + 1) * 320 / 22 - 1);
            let (top, bottom) = (row * 200 / 6, (row + 1) * 200 / 6 - 1);
            // Both sides of every seam matter: adjacent fillRects overlap.
            points.extend([
                [(left + right) / 2, (top + bottom) / 2],
                [left, top],
                [right, top],
                [left, bottom],
                [right, bottom],
            ]);
        }
    }
    points
}

fn signals() -> Vec<Value> {
    (0..32)
        .map(|frame| {
            let bins: Vec<u8> = (0..200)
                .map(|i| match frame {
                    0 => 0,
                    2 => 255,
                    _ => (i * 13 + frame * 37) as u8,
                })
                .collect();
            json!({"freq": bins})
        })
        .collect()
}

fn compare(
    pack: &Pack,
    frames: usize,
    points: &models::Points,
    signals: &[Value],
) -> (usize, usize) {
    // Include both sides of the 65 ms audio history threshold, then 30 fps.
    const TIMES: [f64; 9] = [0., 65., 66., 131., 132., 312.5, 625., 1250., 2500.];
    let mut different = 0;
    let mut outside = 0;
    for values in [
        json!({}),
        json!({"tempo": 147, "hueFx": 219, "gain": 72, "scaleFx": 185, "reverseFx": true}),
    ] {
        let js = pack.reference(&values, points);
        let mut rust = compiled::Instance::new(pack.info, &values).unwrap();
        for n in 0..frames {
            let t = TIMES
                .get(n)
                .copied()
                .unwrap_or_else(|| 2500. + (n + 1 - TIMES.len()) as f64 * 1000. / 30.);
            let audio = if pack.info.audio {
                &signals[n % signals.len()]
            } else {
                &Value::Null
            };
            let expected = js
                .tick_at(t, audio, None, points)
                .unwrap_or_else(|e| panic!("{} at {t} ms: {e}", pack.info.id));
            let actual = rust.frame(t, audio, clock(t), points);
            assert_eq!(actual.len(), expected.len(), "{}", pack.info.id);
            for ((site, got), want) in points.iter().zip(actual).zip(expected) {
                if got == want {
                    continue;
                }
                different += 1;
                if got.iter().zip(want).any(|(&a, b)| a.abs_diff(b) > 1) {
                    if outside == 0 {
                        eprintln!(
                            "{} {}: controls={values} frame={n} t={t} site={site:?} Rust={got:?} QuickJS={want:?}",
                            pack.info.id, pack.info.sha256.unwrap()
                        );
                    }
                    outside += 1;
                }
            }
        }
    }
    (different, outside)
}

fn validate(packs: &[Pack], frames: usize) {
    assert!(!packs.is_empty() && frames > 0);
    let points = sites();
    let signals = signals();
    let mut different = 0;
    let mut outside = 0;
    thread::scope(|scope| {
        let points = &points;
        let signals = &signals;
        let workers: Vec<_> = packs
            .chunks(packs.len().div_ceil(4))
            .map(|chunk| {
                scope.spawn(move || {
                    chunk
                        .iter()
                        .map(|pack| compare(pack, frames, points, signals))
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        for worker in workers {
            for (diff, bad) in worker.join().unwrap() {
                different += diff;
                outside += bad;
            }
        }
    });
    let total = packs.len() * frames * 2;
    println!(
        "{} digests, {total} frames, {} RGB samples: {different} non-exact, {outside} outside ±1",
        packs.len(),
        total * points.len()
    );
    assert_eq!(outside, 0, "native pack colors differ from QuickJS");
}

#[test]
fn representative_transpiled_packs_match_quickjs() {
    let packs: Vec<_> = SAMPLE
        .iter()
        .map(|&(repo, title)| Pack::load(repo, title))
        .collect();
    validate(&packs, 8);
}

#[test]
#[ignore = "full QuickJS comparison; run in release, RGB_PACK_FRAMES=1000 for a soak test"]
fn validate_transpiled_packs() {
    let rows: Vec<Value> =
        serde_json::from_str(include_str!("../../../../assets/catalogs/packs.json")).unwrap();
    let mut seen = HashSet::new();
    let mut packs = Vec::new();
    for row in rows.iter().filter(|row| row["recipe"].is_string()) {
        let pack = Pack::load(
            row["repo"].as_str().unwrap(),
            row["title"].as_str().unwrap(),
        );
        assert_eq!(pack.info.sha256, row["sha256"].as_str(), "{}", pack.info.id);
        assert_eq!(pack.info.audio, row["audio"] == true, "{}", pack.info.id);
        // Check every alias's lookup, but render each source revision only once.
        if seen.insert(pack.info.sha256.unwrap()) {
            packs.push(pack);
        }
    }
    let frames = std::env::var("RGB_PACK_FRAMES").map_or(12, |s| s.parse().unwrap());
    validate(&packs, frames);
}

#[test]
#[ignore = "run alone in release with --nocapture to measure steady-state frame costs"]
fn benchmark_transpiled_packs() {
    let points: models::Points = sites().into_iter().step_by(5).collect();
    let signals = signals();
    let values = json!({});
    for &(repo, title) in SAMPLE {
        let pack = Pack::load(repo, title);
        let js = pack.reference(&values, &points);
        let mut rust = compiled::Instance::new(pack.info, &values).unwrap();
        let measure = |render: &mut dyn FnMut(f64, &Value) -> models::Preview| {
            let mut start = Instant::now();
            for n in 0..128 {
                if n == 8 {
                    start = Instant::now();
                }
                let audio = if pack.info.audio {
                    &signals[n % signals.len()]
                } else {
                    &Value::Null
                };
                black_box(render(n as f64 * 1000. / 30., audio));
            }
            start.elapsed().as_secs_f64() * 1e6 / 120.
        };
        let quickjs = measure(&mut |t, audio| js.tick_at(t, audio, None, &points).unwrap());
        let native = measure(&mut |t, audio| rust.frame(t, audio, clock(t), &points));
        println!(
            "{repo}/{title}: QuickJS {quickjs:.2} µs, Rust {native:.2} µs per frame ({:.1}×)",
            quickjs / native
        );
    }
}

#[test]
fn native_controls_preserve_the_installed_form() {
    let pack = Pack::load("WLED", "Gravimeter");
    let fields = native::metadata(&pack.html, &Value::Null).0;
    let generated = native::pack_fields(pack.info);
    assert_eq!(fields, generated);
}

#[test]
fn audio_history_is_private_to_each_native_instance() {
    let pack = Pack::load("LedFx", "Scroll");
    let mut a = compiled::Instance::new(pack.info, &Value::Null).unwrap();
    let mut b = compiled::Instance::new(pack.info, &Value::Null).unwrap();
    let points = sites();
    let signal = signals();
    let bright = a.frame(100., &signal[2], [0, 0], &points);
    let dark = b.frame(100., &signal[0], [0, 0], &points);
    assert_ne!(bright, dark);
    assert_eq!(a.frame(100., &signal[0], [0, 0], &points), bright);
    assert_eq!(b.frame(100., &signal[0], [0, 0], &points), dark);
}

#[test]
fn registry_matches_all_pack_revisions() {
    let rows: Vec<Value> =
        serde_json::from_str(include_str!("../../../../assets/catalogs/packs.json")).unwrap();
    let hashes: HashSet<_> = rows
        .iter()
        .filter(|row| {
            (row["recipe"].is_string() && row["unsupported"] != true) || row["nativePort"] == true
        })
        .map(|r| r["sha256"].as_str().unwrap())
        .collect();
    let registered: HashSet<_> = compiled::REGISTRY
        .iter()
        .filter(|i| matches!(i.source, "WLED" | "LedFx" | "FastLED" | "OpenRGB"))
        .map(|i| i.sha256.unwrap())
        .collect();
    assert_eq!(hashes, registered);
}

#[test]
fn pixelblaze_fractional_rows_match_canvas() {
    let template = include_str!("../../../runtime/pixelblaze.js")
        .replace("/*CONTROLS*/", "")
        .replace(
            "/*SOURCE*/",
            "function render(i){rgb(floor(i/22)%2,1-floor(i/22)%2,(i%22)%2)}",
        );
    let points: Vec<[u16; 2]> = [
        32, 33, 34, 65, 66, 67, 99, 100, 132, 133, 134, 165, 166, 167,
    ]
    .into_iter()
    .flat_map(|y| [0, 14, 15, 16].map(|x| [x, y]))
    .collect();
    let js = native::Renderer::load_at(
        &format!("<canvas></canvas><script>var hubTempo=100;{template}</script>"),
        &Value::Null,
        Some(&points),
    )
    .unwrap();
    let actual = js.tick_at(12., &Value::Null, None, &points).unwrap();
    let colors = std::array::from_fn(|i| {
        let a = ((i / 22) % 2 * 255) as u8;
        [a, 255 - a, ((i % 22) % 2 * 255) as u8]
    });
    let samples = points
        .iter()
        .map(|&p| compiled::pixel_sample(&colors, p))
        .collect::<Vec<_>>();
    assert_eq!(samples, actual);
}
