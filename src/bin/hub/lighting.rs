//! Normalized canvas mapping and isolated, latest-frame output workers.
use super::*;
pub(crate) fn remote(id: &str) -> bool {
    network::IDS.contains(&id)
}
use rgb_hub::keyboards::{settings_path, DEFAULTS};
#[path = "network.rs"]
mod network;
static SETTINGS: LazyLock<Mutex<Value>> =
    LazyLock::new(|| Mutex::new(serde_json::from_str(DEFAULTS).unwrap()));
static RUNNING: LazyLock<
    Mutex<HashMap<&'static str, (Value, Arc<AtomicBool>, thread::JoinHandle<()>)>>,
> = LazyLock::new(Default::default);
pub(super) fn options(id: &str) -> Value {
    SETTINGS.lock().unwrap()[id].clone()
}
fn mapping(id: &str) -> Value {
    let all = SETTINGS.lock().unwrap();
    merged(&all, id)
}
fn merged(all: &Value, id: &str) -> Value {
    let mut m = all["mapping"].clone();
    if !m.is_object() {
        m = json!({});
    }
    if let Some(fields) = all[id]["mapping"].as_object() {
        for (k, v) in fields {
            m[k] = v.clone()
        }
    }
    m
}
fn configure(s: &mut scene::Surface, all: &Value) {
    use scene::Shape::*;
    let id = s.family.as_str();
    let cfg = &all[id];
    let m = merged(all, id);
    s.region = scene::Placement::from_mapping(&m);
    s.gain = m["brightness"].as_u64().unwrap_or(100).min(100) as u8;
    let leds = |cap| cfg["leds"].as_u64().unwrap_or(1).clamp(1, cap) as usize;
    s.count = match id {
        "a1" => leds(60),
        "node" | "aura" => leds(120),
        "nzxt" => leds(40),
        "uni" => cfg["fans"].as_u64().unwrap_or(1).clamp(1, 4) as usize,
        "g203" => 3,
        "arctis" | "g933" | "qck" => 2,
        "wled" if cfg["protocol"] == "drgb" => leds(490),
        "wled" | "artnet" | "sacn" | "adalight" => leds(4096),
        "nano" => cfg["panels"]
            .as_array()
            .map_or(1, |v| v.len().clamp(1, 150)),
        _ => s.count,
    };
    s.columns = cfg["columns"]
        .as_u64()
        .unwrap_or(s.count as u64)
        .clamp(1, s.count as u64) as usize;
    s.serpentine = cfg["serpentine"] == true;
    if s.shape != Keys {
        s.shape = if s.keyboard.is_some() || m["mode"] == "average" || id == "uni" {
            Zone
        } else if s.count == 1 {
            Point
        } else if s.columns < s.count {
            Grid
        } else {
            Line
        };
    }
}
pub(super) fn register(
    key: diagnostics::Key,
    t: Option<&Topology>,
    count: usize,
    serial: Option<String>,
) {
    use std::sync::atomic::AtomicU64;
    static NEXT: LazyLock<AtomicU64> = LazyLock::new(|| {
        AtomicU64::new(
            scene::CANVAS_ID
                | std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap_or_default()
                    .as_nanos() as u64,
        )
    });
    let mut surface = scene::Surface {
        device: NEXT.fetch_add(1, Ordering::Relaxed),
        revision: t.map_or(1, |t| t.revision),
        keyboard: t.map(|t| t.device),
        family: key.0.into(),
        binding: serial.map_or_else(
            || format!("{:016x}", key.1),
            |sn| format!("{sn}/{:016x}", key.1),
        ),
        count: t.map_or(count, |t| t.leds.len().max(t.zones)),
        columns: 1,
        serpentine: false,
        shape: if t.is_some_and(|t| !t.leds.is_empty()) {
            scene::Shape::Keys
        } else {
            scene::Shape::Point
        },
        gain: 100,
        region: Default::default(),
    };
    configure(&mut surface, &SETTINGS.lock().unwrap());
    let mut s = state();
    if s.surfaces.len() < scene::MAX_DEVICES && surface.valid() {
        s.surfaces.insert(key, surface);
    }
}

fn refresh_surfaces(all: &Value) {
    let mut s = state();
    let mut invalid = Vec::new();
    for surface in s.surfaces.values_mut() {
        let old = surface.clone();
        configure(surface, all);
        if *surface != old {
            surface.revision = old.revision.wrapping_add(1);
            invalid.push(surface.device);
        }
    }
    if !invalid.is_empty() {
        s.native.retain(|d| !invalid.contains(&d.device));
    }
}
pub(super) fn interval(id: &str) -> u64 {
    let cfg = SETTINGS.lock().unwrap();
    let fps = cfg[id]["mapping"]["fps"]
        .as_u64()
        .or_else(|| cfg["mapping"]["fps"].as_u64());
    fps.map_or(0, |f| 1000 / f.clamp(1, 200))
}
pub(super) fn mapped(id: &str, g: &Grid) -> Grid {
    transform(g, &mapping(id))
}
pub(super) fn map_native(id: &str, t: &Topology, colors: &mut [Color]) {
    let mut m = mapping(id);
    let gain = m["brightness"].as_f64().unwrap_or(100.).clamp(0., 100.) / 100.;
    if m["mode"] == "average" {
        let mut sum = [0usize; 3];
        for rgb in colors.iter() {
            for (v, c) in sum.iter_mut().zip(rgb) {
                *v += *c as usize;
            }
        }
        let n = colors.len();
        colors.fill(sum.map(|v| (v / n) as u8));
    } else if m["mirror"] == true
        || m["rotation"].as_i64().unwrap_or(0) != 0
        || [("x", 0.), ("y", 0.), ("width", 1.), ("height", 1.)]
            .iter()
            .any(|&(k, d)| m[k].as_f64().unwrap_or(d) != d)
    {
        // Use the existing region/rotation transform to look up source coordinates.
        m["brightness"] = json!(100);
        let coords = transform(&std::array::from_fn(|i| [i as u8, 1, 1]), &m);
        let mut lookup = [None; 132];
        for (&(_, cell), &color) in t.leds.iter().zip(colors.iter()) {
            lookup[cell as usize] = Some(color);
        }
        for (&(_, cell), dst) in t.leds.iter().zip(colors.iter_mut()) {
            let target = coords[cell as usize][0] as usize;
            if target != cell as usize {
                let source = lookup[target].unwrap_or_else(|| {
                    let near = t
                        .leds
                        .iter()
                        .map(|&(_, c)| c as usize)
                        .min_by_key(|&c| {
                            (c % 22).abs_diff(target % 22).pow(2)
                                + (c / 22).abs_diff(target / 22).pow(2)
                        })
                        .unwrap();
                    lookup[near].unwrap()
                });
                lookup[target] = Some(source);
                *dst = source;
            }
        }
    }
    if gain != 1. {
        for c in colors.as_flattened_mut() {
            *c = (*c as f64 * gain).round() as u8;
        }
    }
}
fn transform(g: &Grid, m: &Value) -> Grid {
    let val = |k: &str, default: f64| m[k].as_f64().unwrap_or(default);
    let gain = val("brightness", 100.).clamp(0., 100.) / 100.;
    let avg = if m["mode"] == "average" {
        Some(zone(g, 0, 1))
    } else {
        None
    };
    let (left, top, w, h) = (
        val("x", 0.),
        val("y", 0.),
        val("width", 1.),
        val("height", 1.),
    );
    let rot = m["rotation"].as_i64().unwrap_or(0);
    let mirror = m["mirror"] == true;
    if avg.is_none() && !mirror && rot == 0 && (left, top, w, h) == (0., 0., 1., 1.) && gain == 1. {
        return *g;
    }
    std::array::from_fn(|k| {
        let mut x = (k % 22) as f64 / 21.;
        let y = (k / 22) as f64 / 5.;
        if mirror {
            x = 1. - x
        }
        let (x, y) = match rot {
            90 => (y, 1. - x),
            180 => (1. - x, 1. - y),
            270 => (1. - y, x),
            _ => (x, y),
        };
        avg.unwrap_or_else(|| {
            sample(
                g,
                ((left + x * w).clamp(0., 1.) * 21.).round() as usize,
                ((top + y * h).clamp(0., 1.) * 5.).round() as usize,
            )
        })
        .map(|v| (v as f64 * gain).round() as u8)
    })
}
pub(super) fn pixels(g: &Grid, c: &Value, max: usize) -> Vec<Color> {
    let n = c["leds"].as_u64().unwrap_or(1).clamp(1, max as u64) as usize;
    let cols = c["columns"].as_u64().unwrap_or(n as u64).clamp(1, n as u64) as usize;
    let rows = n.div_ceil(cols);
    (0..n)
        .map(|i| {
            let row = i / cols;
            let mut col = i % cols;
            if row % 2 == 1 && c["serpentine"] == true {
                col = cols - 1 - col
            }
            let x = 1 + col * 16 / (cols - 1).max(1);
            if rows == 1 {
                let mut sum = [0u32; 3];
                for y in 0..6 {
                    for (v, b) in sum.iter_mut().zip(sample(g, x, y)) {
                        *v += b as u32
                    }
                }
                sum.map(|v| (v / 6) as u8)
            } else {
                sample(g, x, row * 5 / (rows - 1))
            }
        })
        .collect()
}
pub(super) fn refresh(enabled_ids: &Value) {
    let path = settings_path();
    let new = match std::fs::read(&path) {
        Ok(bytes) => serde_json::from_slice::<Value>(&bytes)
            .ok()
            .filter(Value::is_object),
        Err(e) if e.kind() == io::ErrorKind::NotFound => serde_json::from_str(DEFAULTS).ok(),
        _ => None,
    };
    let Some(new) = new else {
        for (id, (_, stop, _)) in RUNNING.lock().unwrap().iter() {
            if !enabled(enabled_ids, id) || state().suspended {
                stop.store(true, Ordering::Relaxed);
            }
        }
        state()
            .errors
            .insert("settings", "Invalid outputs.json".into());
        return;
    };
    state().errors.remove("settings");
    if *SETTINGS.lock().unwrap() != new {
        *SETTINGS.lock().unwrap() = new.clone();
        refresh_surfaces(&new);
    }
    let mut workers = RUNNING.lock().unwrap();
    for &id in network::IDS {
        let cfg = &new[id];
        let requested = enabled(enabled_ids, id) && !state().suspended;
        let note = network::missing(id, cfg);
        let active = requested && note.is_none();
        if let Some((old, quit, task)) = workers.get(id) {
            if old != cfg || !active {
                quit.store(true, Ordering::Relaxed)
            }
            if !task.is_finished() {
                continue;
            }
            workers.remove(id);
        }
        if !active {
            let mut s = state();
            s.errors.remove(id);
            s.output_notes.remove(id);
            if let Some(reason) = note.filter(|_| requested) {
                s.output_notes.insert(id, reason);
            }
            continue;
        }
        state().output_notes.remove(id);
        let stop = Arc::new(AtomicBool::new(false));
        let quit = stop.clone();
        let settings = cfg.clone();
        let generation = state().resumes;
        let task = thread::spawn(move || {
            while !quit.load(Ordering::Relaxed) {
                {
                    let s = state();
                    if s.suspended || s.resumes != generation {
                        break;
                    }
                }
                let result = network::stream(id, &settings, &quit, generation);
                let mut s = state();
                s.surfaces.remove(&(id, 0));
                s.diagnostics.close((id, 0), result.is_err());
                s.outputs.remove(id);
                s.output_notes.remove(id);
                if s.suspended || s.resumes != generation || result.is_ok() {
                    break;
                }
                if let Err(e) = result {
                    s.errors.insert(id, e.to_string());
                    s.failures += 1;
                }
                drop(s);
                for _ in 0..50 {
                    if quit.load(Ordering::Relaxed) {
                        break;
                    }
                    wait(100)
                }
            }
        });
        workers.insert(id, (cfg.clone(), stop, task));
    }
}
#[test]
fn canvas() {
    let g = std::array::from_fn(|k| [k as u8, 1, 2]);
    assert_eq!(transform(&g, &json!({})), g);
    assert_eq!(transform(&g, &json!({"rotation":180}))[0], g[131]);
    assert_eq!(transform(&g, &json!({"mirror":true}))[1], g[20]);
    assert_eq!(transform(&g, &json!({"brightness":0})), BLACK);
    assert_eq!(
        pixels(&g, &json!({"leds":4,"columns":2,"serpentine":true}), 4),
        [g[1], g[17], g[127], g[111]]
    );
}
