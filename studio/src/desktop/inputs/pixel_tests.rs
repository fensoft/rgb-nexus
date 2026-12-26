//! Differential audit of installed Pixelblaze revisions, including their real wrappers.
use super::*;
use sha2::{Digest, Sha256};
use std::{hint::black_box, panic::catch_unwind};

const SEED: u32 = 0x1234_5678;

fn candidates() -> Vec<&'static compiled::EffectInfo> {
    let pixels: Vec<_> = compiled::REGISTRY
        .iter()
        .copied()
        .filter(|info| info.source == "Pixelblaze")
        .collect();
    assert!(!pixels.is_empty(), "no Pixelblaze candidates in this build");
    pixels
}

fn reference_source(info: &compiled::EffectInfo) -> Result<String, String> {
    let key = info.id.strip_prefix("pixelblaze:").ok_or("invalid ID")?;
    let html = store::load(&format!("market:{key}"))?;
    // The catalog hashes the original download. Rust is registered against the
    // source *after* stripping unused hooks and injecting compatibility helpers.
    let digest = format!("{:x}", Sha256::digest(html.as_bytes()));
    if info.sha256 != Some(digest.as_str()) {
        return Err(format!(
            "loaded HTML {digest} != registered {:?}",
            info.sha256
        ));
    }
    if native::metadata(&html, &Value::Null).0 != native::pack_fields(info) {
        return Err("native controls differ from the installed form".into());
    }
    // Seed before top-level pattern code and initial slider calls, not just
    // before the first tick. Start at 17:17:59 on Wednesday to cross a minute.
    Ok(format!(
        r#"<script>
        (() => {{
            let state = {SEED};
            Math.random = () => ((state = (Math.imul(state,1664525)+1013904223)>>>0)/4294967296);
            const seconds = () => 1079 + Math.floor(performance.now()/1000);
            Date.prototype.getSeconds = () => seconds() % 60;
            Date.prototype.getMinutes = () => Math.floor(seconds()/60) % 60;
            Date.prototype.getHours = () => 17;
            Date.prototype.getDay = () => 3;
        }})();
        </script>{html}"#
    ))
}

fn frame(
    rust: &mut compiled::Instance,
    t: f64,
    audio: &Value,
    points: &models::Points,
) -> models::Preview {
    let seconds = 1079 + (t / 1000.) as u64;
    rust.set_calendar(17, 4); // Pixelblaze counts Sunday as 1, JS as 0.
    rust.frame(
        t,
        audio,
        [(seconds % 60) as u8, (seconds / 60 % 60) as u8],
        points,
    )
}

fn sites() -> models::Points {
    let mut points = Vec::new();
    for row in 0..6 {
        for col in 0..22 {
            let (left, right) = (col * 320 / 22, (col + 1) * 320 / 22 - 1);
            let (top, bottom) = (row * 200 / 6, (row + 1) * 200 / 6 - 1);
            // The wrapper overlaps columns and draws at fractional row origins.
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
        .map(|n| {
            let bins: Vec<u8> = (0..200)
                .map(|i| match n {
                    0 => 0,
                    1 => 255,
                    _ => (n * 37 + i * 13) as u8,
                })
                .collect();
            let density = bins.iter().map(|&v| f64::from(v)).sum::<f64>() / (200. * 255.);
            json!({"freq": bins, "density": density})
        })
        .collect()
}

fn audio_at<'a>(info: &compiled::EffectInfo, signals: &'a [Value], n: usize) -> &'a Value {
    if info.audio {
        &signals[n % signals.len()]
    } else {
        &Value::Null
    }
}

fn compare(
    info: &'static compiled::EffectInfo,
    frames: usize,
    points: &models::Points,
    signals: &[Value],
) -> Result<usize, String> {
    // Exercise both ends of clamp(delta, 1, 100), then settle at 30 fps.
    const TIMES: [f64; 8] = [0., 0.5, 1.5, 101.5, 202., 502., 999., 1000.];
    let html = reference_source(info)?;
    let mut changed = json!({"hubTempo": 147});
    for (i, p) in info
        .parameters
        .iter()
        .filter(|p| p.key.starts_with("pb"))
        .enumerate()
    {
        // Distinct odd percentages ensure none silently keep the 50% default.
        changed[p.key] = json!(13 + 2 * ((i * 23) % 41));
    }
    let mut lit = false;
    let mut different = 0;
    for values in [json!({}), changed] {
        let js = native::Renderer::load_at(&html, &values, Some(points))?;
        let mut rust = compiled::Instance::new_seeded(info, &values, SEED)
            .ok_or_else(|| format!("rejected controls {values}"))?;
        for n in 0..frames {
            let t = TIMES
                .get(n)
                .copied()
                .unwrap_or_else(|| 1000. + (n + 1 - TIMES.len()) as f64 * 1000. / 30.);
            let audio = audio_at(info, signals, n);
            let tap =
                store::button_pattern(info.id.trim_start_matches("pixelblaze:")) && n % 14 == 2;
            if tap {
                rust.tap(t);
            }
            let expected = js
                .tick_at(t, audio, tap.then_some([160, 100]), points)
                .map_err(|e| format!("QuickJS controls={values} frame={n} t={t}: {e}"))?;
            if !info.audio && js.audio.get() {
                return Err("installed script reads audio but Rust declares no audio input".into());
            }
            let actual = frame(&mut rust, t, audio, points);
            if expected.len() != points.len() || actual.len() != points.len() {
                return Err(format!(
                    "wrong sample count: QuickJS={} Rust={}",
                    expected.len(),
                    actual.len()
                ));
            }
            for ((site, got), want) in points.iter().zip(actual).zip(expected) {
                lit |= want != [0; 3] && got != [0; 3];
                if got != want {
                    if got.iter().zip(want).any(|(&a, b)| a.abs_diff(b) > 1) {
                        return Err(format!("controls={values} frame={n} t={t} site={site:?} Rust={got:?} QuickJS={want:?}"));
                    }
                    different += 1;
                }
            }
        }
    }
    if !lit && frames >= 20 {
        return Err("no visible output in either configuration".into());
    }
    Ok(different)
}

fn audit(
    info: &'static compiled::EffectInfo,
    frames: usize,
    points: &models::Points,
    signals: &[Value],
) -> Option<usize> {
    let key = info.id.trim_start_matches("pixelblaze:");
    let result = catch_unwind(|| compare(info, frames, points, signals)).unwrap_or_else(|panic| {
        let message = panic
            .downcast_ref::<String>()
            .map(String::as_str)
            .or_else(|| panic.downcast_ref::<&str>().copied())
            .unwrap_or("unknown payload");
        Err(format!("panic: {message}"))
    });
    match result {
        Ok(diff) => {
            eprintln!("PASS {key}");
            Some(diff)
        }
        Err(error) => {
            eprintln!(
                "FAIL {key} {:?} {}",
                info.name,
                error.replace(['\n', '\r'], " ")
            );
            None
        }
    }
}

#[test]
#[ignore = "installed Pixelblaze audit; run in release with RGB_PIXEL_FRAMES=1000 for a soak test"]
fn validate_transpiled_pixels() {
    let pixels = candidates();
    let frames = std::env::var("RGB_PIXEL_FRAMES").map_or(48, |s| s.parse().unwrap());
    assert!(frames > 0);
    let points = sites();
    let signals = signals();
    let pending = Mutex::new(pixels.iter().copied());
    let (passed, different) = thread::scope(|scope| {
        let workers: Vec<_> = (0..pixels.len().min(4))
            .map(|_| {
                scope.spawn(|| {
                    let mut passed = 0;
                    let mut different = 0;
                    let jobs = std::iter::from_fn(|| pending.lock().unwrap().next());
                    for info in jobs {
                        if let Some(diff) = audit(info, frames, &points, &signals) {
                            passed += 1;
                            different += diff;
                        }
                    }
                    (passed, different)
                })
            })
            .collect();
        workers
            .into_iter()
            .map(|w| w.join().unwrap())
            .fold((0, 0), |(p, d), (ok, diff)| (p + ok, d + diff))
    });
    let failed = pixels.len() - passed;
    let total = passed * frames * 2;
    eprintln!("{passed} passed, {failed} failed; passing revisions: {total} frames, {} RGB samples, {different} non-exact (within ±1)", total * points.len());
    assert_eq!(failed, 0, "pixels audit failed");
}

#[test]
#[ignore = "run alone in release with --nocapture to measure steady-state frame costs"]
fn benchmark_transpiled_pixels() {
    let points = sites().into_iter().step_by(5).collect();
    let signals = signals();
    let values = json!({});
    let pixels = candidates();
    let mut totals = [0.; 2];
    for &info in &pixels {
        let html = reference_source(info).unwrap();
        let js = native::Renderer::load_at(&html, &values, Some(&points)).unwrap();
        let mut rust = compiled::Instance::new_seeded(info, &values, SEED).unwrap();
        let measure = |render: &mut dyn FnMut(f64, &Value) -> models::Preview| {
            let mut start = Instant::now();
            for n in 0..128 {
                if n == 8 {
                    start = Instant::now();
                }
                let audio = audio_at(info, &signals, n);
                black_box(render(n as f64 * 1000. / 30., audio));
            }
            start.elapsed().as_secs_f64() * 1e6 / 120.
        };
        let quickjs = measure(&mut |t, audio| js.tick_at(t, audio, None, &points).unwrap());
        let native = measure(&mut |t, audio| frame(&mut rust, t, audio, &points));
        totals[0] += quickjs;
        totals[1] += native;
        println!(
            "{}: QuickJS {quickjs:.2} µs, Rust {native:.2} µs per frame ({:.1}×)",
            info.name,
            quickjs / native
        );
    }
    let [quickjs, native] = totals.map(|v| v / pixels.len() as f64);
    println!(
        "{} revisions: mean QuickJS {quickjs:.2} µs, Rust {native:.2} µs per frame ({:.1}×)",
        pixels.len(),
        quickjs / native
    );
}

#[test]
#[ignore = "exercise a locally validated Pixelblaze effect through the live worker"]
fn pixelblaze_worker_is_native_and_resamples_the_frozen_grid() {
    let info = candidates().into_iter().find(|p| p.name == "KITT").unwrap();
    let raw = info.id.strip_prefix("pixelblaze:").unwrap();
    let id = format!("market:{raw}");
    let points: models::Points = sites().into_iter().step_by(5).collect();
    let mut slot = Control::default();
    let layout = |p: models::Points| Arc::new(ScriptLayout::new(Arc::new(p.clone()), p));
    slot.configure(&Value::Null, Some(&layout(points.clone())), false, 100, 0);
    let mut script = worker::Script::default();
    let source = store::load_installed(&id).unwrap();
    let mut oracle =
        compiled::Instance::new(compiled::for_source(&source).unwrap(), &Value::Null).unwrap();
    for t in [10., 42., 75., 101.] {
        script.t = t;
        let actual = script.frame(&id, store::load_installed, &slot).unwrap();
        assert_eq!(actual, oracle.frame(t, &Value::Null, [0, 0], &points));
        assert!(script.is_native_only());
        assert_eq!(script.cache.status.phase, loops::Phase::Native);
        assert_eq!(script.cache.status.bytes, 0);
    }
    let remap = vec![points[8], points[5], points[8], points[0]];
    slot.configure(&Value::Null, Some(&layout(remap.clone())), true, 100, 1);
    script.t += 50.;
    assert_eq!(
        script.frame(&id, store::load_installed, &slot).unwrap(),
        oracle.sample(&remap)
    );
    assert!(compiled::for_source(&format!("{source} ")).is_none());
}
