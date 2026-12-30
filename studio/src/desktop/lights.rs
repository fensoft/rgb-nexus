//! Typed Canvas kernels. A missing or changed revision always falls back to
//! the normal QuickJS path; no script is evaluated by this backend.
#![allow(dead_code)] // A clean checkout has no locally generated kernels.
use super::{canvas, models, native, Value};
use sha2::{Digest, Sha256};
use std::{
    cell::Cell,
    hash::{BuildHasher, RandomState},
    time::{SystemTime, UNIX_EPOCH},
};
mod consoles;
mod drawing;
mod palette_knife;
mod pixel_fill;
mod random_pack;
mod reactor;
mod scenes;
mod shader_waves;
mod spectrum;
mod weather;
use drawing::*;
#[cfg(test)]
pub(super) mod tests;

pub(super) struct Info {
    pub key: &'static str,
    title: &'static str,
    pub audio: bool,
    pub taps: bool,
    pub dense: bool,
    calendar: bool,
    create: fn() -> Box<dyn Light>,
}
// Paths are anchored at the workspace even in the candidate test registry.
#[allow(unused_macros)]
macro_rules! light_kernel {
    ($path:literal) => {
        include!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../effects/kernels/",
            $path
        ));
    };
}
include!(concat!(env!("OUT_DIR"), "/lights.rs"));
// Handwritten LED adaptations are not generator products. The gallery exporter
// renders their own previews, including effects that need WebGL in a browser.
pub(super) const ADAPTATIONS: &[&Info] = &[
    &consoles::INFO,
    &palette_knife::INFO,
    &pixel_fill::ORIGINAL,
    &pixel_fill::MIRROR,
    &random_pack::INFO,
    &reactor::INFO,
    &scenes::NATURE,
    &scenes::SYNTH,
    &shader_waves::INFO,
    &weather::INFO,
];
pub(super) fn registered() -> impl Iterator<Item = &'static Info> {
    REGISTRY.iter().chain(ADAPTATIONS).copied()
}
pub(super) fn for_key(key: &str) -> Option<&'static Info> {
    registered().find(|i| i.key == key)
}

// Keep the full schema for saved profiles and source fallback, but don't
// offer controls that would require an uninstalled script or a remote image.
pub(super) fn filter_controls(info: &Info, fields: &mut Vec<Value>) {
    if info.key == weather::INFO.key {
        fields.retain(|f| f["property"] != "usePicture" && f["property"] != "audioSource");
    } else if info.key == reactor::INFO.key {
        fields.retain_mut(|f| {
            let Some((_, name)) = f["property"].as_str().and_then(|s| s.split_once('_')) else {
                return true;
            };
            let options = match name {
                "shape" => "rectangle,circle,polygon,star",
                "gradType" => "solid,linear,radial,rainbow,rainbow-radial,none",
                "audioTarget" => "Flash,Rotation,Size,none",
                // Loop is only meaningful for linear gradients in this renderer.
                "animationMode" => return false,
                "strokeColor_1" | "strokeWidth" | "strokeCycleColors" | "strokeCycleSpeed" => {
                    return true
                }
                "audioSmoothing"
                | "numberOfColumns"
                | "numberOfRows"
                | "phaseOffset"
                | "enableSensorReactivity"
                | "userSensor" => return false,
                k if k.starts_with("sensor")
                    || k.starts_with("timePlot")
                    || k.starts_with("stroke") =>
                {
                    return false
                }
                _ => return true,
            };
            f["values"] = Value::from(options);
            true
        });
    }
}
pub(super) fn for_source(src: &str) -> Option<&'static Info> {
    let hash = format!("{:x}", Sha256::digest(src));
    // This local script has no Marketplace card. Keep normal installation
    // checks and only accelerate its exact verified revision.
    if hash == spectrum::INFO.key {
        return Some(&spectrum::INFO);
    }
    for_key(&hash)
}
trait Snapshot {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        None
    }
}
trait Light: Snapshot {
    fn supports(&self, _: &Value) -> bool {
        true
    }
    fn init(&mut self, _: &mut Canvas, _: &Host) {}
    fn tap(&mut self, _: &mut Canvas, _: &Host, _: f64, _: f64) {}
    fn draw(&mut self, c: &mut Canvas, h: &Host);
}
struct Host<'a> {
    values: &'a Value,
    points: &'a [[u16; 2]],
    seed: &'a Cell<u32>,
    time: f64,
    now: f64,
    hour: f64,
    minute: f64,
    second: f64,
    ms: f64,
    signal: Signal,
    read: &'a Cell<bool>,
}
#[derive(Clone)]
struct Signal {
    level: f64,
    density: f64,
    freq: [f64; 200],
}
impl Host<'_> {
    // Like the QuickJS getter, a dormant branch never opens system audio.
    fn audio(&self) -> &Signal {
        self.read.set(true);
        &self.signal
    }
    fn num(&self, k: &str) -> f64 {
        let v = &self.values[k];
        v.as_f64()
            .or_else(|| v.as_str()?.parse().ok())
            .unwrap_or_else(|| f64::from(v == true))
    }
    fn text(&self, k: &str) -> &str {
        self.values[k].as_str().unwrap_or("")
    }
    fn flag(&self, k: &str) -> bool {
        self.values[k]
            .as_bool()
            .unwrap_or_else(|| self.num(k) != 0.)
    }
    fn random(&self) -> f64 {
        let n = self
            .seed
            .get()
            .wrapping_mul(1664525)
            .wrapping_add(1013904223);
        self.seed.set(n);
        f64::from(n) / 4294967296.
    }
}
/// One pre-draw simulation state for sparse remaps, not a series of images.
/// Only sparse kernels need it: a fully painted surface can be sampled directly.
struct Frozen {
    kernel: Box<dyn Light>,
    seed: u32,
    time: f64,
    now: f64,
    minute: f64,
    signal: Signal,
}
pub(super) struct Instance {
    pub info: &'static Info,
    kernel: Box<dyn Light>,
    canvas: Canvas,
    values: Value,
    seed: Cell<u32>,
    initialized: bool,
    epoch: Option<(f64, f64)>,
    audio_read: Cell<bool>,
    frozen: Option<Box<Frozen>>,
    sites: models::Points,
    unique: models::Points,
}
impl Instance {
    pub fn new(src: &str, values: &Value) -> Option<Self> {
        let info = for_source(src)?;
        let (fields, _, _) = native::metadata(src, &Value::Null);
        Self::from_fields(info, &fields, values)
    }
    pub fn from_fields(info: &'static Info, fields: &[Value], params: &Value) -> Option<Self> {
        let mut values = serde_json::json!({});
        for field in fields {
            let key = field["property"].as_str()?;
            values[key] = params.get(key).unwrap_or(&field["initial"]).clone();
        }
        // Do not feed malformed or out-of-range controls to bounded native loops.
        for f in fields {
            let v = &values[f["property"].as_str()?];
            let d = &f["initial"];
            if d.is_number() {
                let n = v.as_f64()?;
                let bound = |k: &str| f[k].as_str()?.parse::<f64>().ok();
                if v != d && (n < bound("min").unwrap_or(-1e5) || n > bound("max").unwrap_or(1e5)) {
                    return None;
                }
                // Studio's slider defaults to step 1. Do not silently truncate
                // fractional array lengths from old or hand-edited profiles.
                if v != d
                    && n.fract() != 0.
                    && bound("min").is_some_and(|x| x.fract() == 0.)
                    && bound("max").is_some_and(|x| x.fract() == 0.)
                    && bound("step").unwrap_or(1.).fract() == 0.
                    && d.as_f64()?.fract() == 0.
                {
                    return None;
                }
            } else if d.is_boolean() != v.is_boolean() || d.is_string() != v.is_string() {
                return None;
            } else if matches!(
                f["type"]
                    .as_str()
                    .unwrap_or("")
                    .to_ascii_lowercase()
                    .as_str(),
                "list" | "combobox"
            ) && !f["values"]
                .as_str()
                .unwrap_or("")
                .split(',')
                .any(|entry| v == entry.trim())
            {
                return None;
            }
        }
        let kernel = (info.create)();
        if !kernel.supports(&values) {
            return None;
        }
        Some(Self {
            info,
            kernel,
            canvas: Canvas::default(),
            values,
            seed: Cell::new(RandomState::new().hash_one(info.key) as u32),
            initialized: false,
            epoch: None,
            audio_read: Cell::new(false),
            frozen: None,
            sites: vec![],
            unique: vec![],
        })
    }
    pub fn needs_audio(&self) -> bool {
        self.info.audio && self.audio_read.get()
    }
    fn resample(&self, points: &models::Points) -> models::Preview {
        let mut frame = canvas::sample(&self.canvas.surface, points);
        let Some(frozen) = self.frozen.as_ref() else {
            return frame;
        };
        let covered = |&[x, y]: &[u16; 2]| {
            self.unique
                .binary_search_by_key(&(y, x), |&[x, y]| (y, x))
                .is_ok()
        };
        if self.sites == *points || points.iter().all(covered) {
            return frame;
        }
        let mut unique = points.clone();
        unique.sort_unstable_by_key(|&[x, y]| (y, x));
        unique.dedup();
        let host = Host {
            values: &self.values,
            points: &unique,
            seed: &Cell::new(frozen.seed),
            time: frozen.time,
            now: frozen.now,
            hour: (frozen.minute / 60.).floor(),
            minute: frozen.minute % 60.,
            second: (frozen.now / 1000.).floor() % 60.,
            ms: frozen.now % 1000.,
            signal: frozen.signal.clone(),
            read: &Cell::new(false),
        };
        // Never mutate live simulation state or consume the next random number
        // just because a paused keyboard moved.
        let mut scratch = Canvas::default();
        let mut kernel = frozen.kernel.snapshot().expect("sparse snapshot");
        kernel.draw(&mut scratch, &host);
        let moved = canvas::sample(&scratch.surface, points);
        for (i, p) in points.iter().enumerate() {
            if !covered(p) {
                frame[i] = moved[i];
            }
        }
        frame
    }
    pub fn frame(
        &mut self,
        t: f64,
        audio: &Value,
        tap: Option<[u16; 2]>,
        points: &models::Points,
        paused: bool,
    ) -> models::Preview {
        if paused && self.initialized && tap.is_none() {
            return self.resample(points);
        }
        let wall = || {
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as f64
        };
        let now = if self.info.calendar {
            wall()
        } else {
            // Date.now animations advance on the scaled, pausable layer clock.
            let (origin, start) = *self.epoch.get_or_insert_with(|| (wall(), t));
            origin + (t - start).floor()
        };
        let minute = if self.info.calendar {
            crate::platform::local_minute() as f64
        } else {
            0.
        };
        self.tick(t, audio, tap, points, now, minute)
    }
    fn tick(
        &mut self,
        t: f64,
        audio: &Value,
        tap: Option<[u16; 2]>,
        points: &models::Points,
        now: f64,
        minute: f64,
    ) -> models::Preview {
        if self.sites != *points {
            self.sites.clone_from(points);
            self.unique.clone_from(points);
            self.unique.sort_unstable_by_key(|&[x, y]| (y, x));
            self.unique.dedup();
        }
        let mut h = Host {
            values: &self.values,
            points: &self.unique,
            seed: &self.seed,
            time: 0.,
            now,
            hour: (minute / 60.).floor(),
            minute: minute % 60.,
            second: (now / 1000.).floor() % 60.,
            ms: now % 1000.,
            read: &self.audio_read,
            signal: Signal {
                level: -100.,
                density: 0.,
                freq: [0.; 200],
            },
        };
        if !self.initialized {
            self.kernel.init(&mut self.canvas, &h);
            self.initialized = true;
        }
        h.time = t;
        if let Some(bins) = audio["freq"].as_array() {
            for (dest, v) in h.signal.freq.iter_mut().zip(bins) {
                *dest = v.as_f64().unwrap_or(0.);
            }
        }
        h.signal.level = audio["level"].as_f64().unwrap_or(-100.);
        h.signal.density = audio["density"].as_f64().unwrap_or(0.);
        if let Some([x, y]) = tap {
            self.kernel.tap(&mut self.canvas, &h, x.into(), y.into());
        }
        self.frozen = self.kernel.snapshot().map(|kernel| {
            Box::new(Frozen {
                kernel,
                seed: self.seed.get(),
                time: t,
                now,
                minute,
                signal: h.signal.clone(),
            })
        });
        self.kernel.draw(&mut self.canvas, &h);
        canvas::sample(&self.canvas.surface, points)
    }
}
