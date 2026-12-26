//! Native effects registered by source revision, separate from the persisted
//! indices of the legacy preset array. Instances never share mutable state.
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::sync::LazyLock;

pub mod pixel;
mod pixel_raster;
pub use pixel_raster::sample as pixel_sample;
mod ascii;
mod buffers;
pub mod patterns;
mod text;
mod upstream_wled;
pub mod prelude {
    pub use super::super::math::*;
    pub use super::{
        Color, Context, Effect, EffectInfo, Parameters, Point, State, PACK_PARAMETERS,
    };
}
use super::math::{atan2, hypot, rand, wave, TAU};
include!(concat!(env!("OUT_DIR"), "/effects.rs"));

pub type Color = [u8; 3];

pub struct EffectInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub source: &'static str,
    pub sha256: Option<&'static str>,
    pub audio: bool,
    pub clock: bool,
    pub parameters: &'static [Parameter],
    pub create: fn() -> Box<dyn Effect>,
}

pub fn for_source(html: &str) -> Option<&'static EffectInfo> {
    let digest = format!("{:x}", Sha256::digest(html.as_bytes()));
    REGISTRY
        .iter()
        .copied()
        .find(|info| info.sha256 == Some(digest.as_str()))
}

pub trait Effect {
    fn tap(&mut self, _now_ms: f64) {}
    fn set_text(&mut self, _text: &str) {}
    fn configure_pattern(&mut self, _values: &[f64], _seed: Option<u32>) {}
    fn set_calendar(&mut self, _hour: u8, _weekday: u8) {}
    fn configure(&mut self, _params: &Parameters) {}
    fn update(&mut self, ctx: &Context);
    fn render(&self, point: Point) -> Color;
}

#[derive(PartialEq, Eq)]
pub struct Parameter {
    pub key: &'static str,
    pub label: &'static str,
    pub kind: &'static str,
    pub min: i32,
    pub max: i32,
    pub default: i32,
}
impl Parameter {
    pub const fn new(
        key: &'static str,
        label: &'static str,
        kind: &'static str,
        min: i32,
        max: i32,
        default: i32,
    ) -> Self {
        Self {
            key,
            label,
            kind,
            min,
            max,
            default,
        }
    }
}
pub const PACK_PARAMETERS: &[Parameter] = &[
    Parameter::new("tempo", "Tempo (%)", "number", 1, 300, 100),
    Parameter::new("hueFx", "Hue", "hue", 0, 360, 0),
    Parameter::new("gain", "Gain (%)", "number", 0, 200, 100),
    Parameter::new("scaleFx", "Scale (%)", "number", 10, 300, 100),
    Parameter::new("reverseFx", "Reverse", "boolean", 0, 1, 0),
];

#[derive(Default, Clone, Copy)]
pub struct Parameters {
    pub tempo: f64,
    pub hue: f64,
    pub gain: f64,
    pub scale: f64,
    pub reverse: bool,
}
impl Parameters {
    fn parse(values: &Value) -> Option<Self> {
        let number = |i: usize| {
            let p = &PACK_PARAMETERS[i];
            let v = match values.get(p.key) {
                None => p.default as f64,
                Some(v) => v.as_f64()?,
            };
            (v >= p.min as f64 && v <= p.max as f64).then_some(v)
        };
        let reverse = match values.get("reverseFx") {
            None => false,
            Some(Value::Bool(b)) => *b,
            Some(_) => number(4)? != 0.,
        };
        Some(Self {
            tempo: number(0)?,
            hue: number(1)? / 360.,
            gain: number(2)? / 100.,
            scale: number(3)? / 100.,
            reverse,
        })
    }
}

#[derive(Clone, Copy)]
pub struct Point {
    pub i: f64,
    pub col: f64,
    pub row: f64,
    pub x: f64,
    pub y: f64,
    pub u: f64,
    pub v: f64,
    pub a: f64,
    pub r: f64,
    pub seed: f64,
}
static GRID: LazyLock<[Point; 132]> = LazyLock::new(|| {
    std::array::from_fn(|index| {
        let i = index as f64;
        let col = (index % 22) as f64;
        let row = (index / 22) as f64;
        let x = (col + 0.5) / 22.;
        let y = (row + 0.5) / 6.;
        let u = x - 0.5;
        let v = y - 0.5;
        Point {
            i,
            col,
            row,
            x,
            y,
            u,
            v,
            a: atan2(v, u) / TAU + 0.5,
            r: hypot(u, v),
            seed: rand(i),
        }
    })
});

pub fn grid_points() -> &'static [Point; 132] {
    &GRID
}

pub struct Context<'a> {
    pub now_ms: f64,
    pub audio: &'a Value,
    pub clock: [u8; 2],
}

pub struct State {
    pub params: Parameters,
    pub t: f64,
    pub beat: f64,
    pub tick: f64,
    pub sec: f64,
    pub minute: f64,
    pub bass: f64,
    pub mid: f64,
    pub high: f64,
    pub level: f64,
    pub hist: [f64; 22],
    last: f64,
    freq: [f64; 200],
}
impl Default for State {
    fn default() -> Self {
        Self {
            params: Parameters::default(),
            t: 0.,
            beat: 0.,
            tick: 0.,
            sec: 0.,
            minute: 0.,
            bass: 0.,
            mid: 0.,
            high: 0.,
            level: 0.,
            hist: [0.; 22],
            last: 0.,
            freq: [0.; 200],
        }
    }
}
impl State {
    pub fn update(&mut self, ctx: &Context, audio: bool) {
        self.t = ctx.now_ms * 0.0004 * self.params.tempo / 100.;
        self.beat = wave(self.t * 3.);
        self.tick = (self.t * 8.).floor() * 133.;
        self.sec = f64::from(ctx.clock[0]) / 60.;
        self.minute = f64::from(ctx.clock[1]) / 60.;
        if audio {
            let bins = ctx.audio["freq"].as_array().map_or(&[][..], Vec::as_slice);
            self.freq.fill(0.);
            for (dst, sample) in self.freq.iter_mut().zip(bins) {
                *dst = sample.as_f64().unwrap_or_default();
            }
            let avg = |bins: &[f64]| bins.iter().sum::<f64>() / (bins.len() as f64 * 255.);
            self.bass = avg(&self.freq[..12]);
            self.mid = avg(&self.freq[12..75]);
            self.high = avg(&self.freq[75..]);
            self.level = (self.bass + self.mid + self.high) / 3.;
            if ctx.now_ms - self.last > 65. {
                self.last = ctx.now_ms;
                self.hist.rotate_right(1);
                self.hist[0] = self.level;
            }
        }
    }
    pub fn band(&self, n: f64) -> f64 {
        self.freq[((n / 199.).clamp(0., 1.) * 199.) as usize] / 255.
    }
    pub fn z(&self, x: f64) -> f64 {
        if self.params.reverse {
            1. - x
        } else {
            x
        }
    }
}

pub struct Instance {
    pub info: &'static EffectInfo,
    effect: Box<dyn Effect>,
}
impl Instance {
    pub fn new(info: &'static EffectInfo, values: &Value) -> Option<Self> {
        Self::create(info, values, None)
    }
    pub fn new_seeded(info: &'static EffectInfo, values: &Value, seed: u32) -> Option<Self> {
        Self::create(info, values, Some(seed))
    }
    pub fn tap(&mut self, now_ms: f64) {
        self.effect.tap(now_ms);
    }
    pub fn set_calendar(&mut self, hour: u8, weekday: u8) {
        self.effect.set_calendar(hour, weekday);
    }
    fn create(info: &'static EffectInfo, values: &Value, seed: Option<u32>) -> Option<Self> {
        let mut effect = (info.create)();
        if info.parameters != PACK_PARAMETERS {
            if let Some(value) = values
                .get("text")
                .filter(|_| info.parameters.iter().any(|p| p.kind == "text"))
            {
                let text = value.as_str()?;
                if text.chars().count() > 256 {
                    return None;
                }
                effect.set_text(text);
            }
            let controls = info
                .parameters
                .iter()
                .filter(|p| p.kind != "text")
                .map(|p| {
                    let v = match values.get(p.key) {
                        None => f64::from(p.default),
                        Some(Value::Bool(v)) if p.kind == "boolean" => f64::from(*v),
                        Some(v) => v.as_f64()?,
                    };
                    (v >= f64::from(p.min) && v <= f64::from(p.max)).then_some(v)
                })
                .collect::<Option<Vec<_>>>()?;
            effect.configure_pattern(&controls, seed);
        } else {
            effect.configure(&Parameters::parse(values)?);
        }
        Some(Self { info, effect })
    }
    pub fn frame(
        &mut self,
        now_ms: f64,
        audio: &Value,
        clock: [u8; 2],
        points: &[[u16; 2]],
    ) -> Vec<Color> {
        self.effect.update(&Context {
            now_ms,
            audio,
            clock,
        });
        self.sample(points)
    }

    pub fn sample(&self, points: &[[u16; 2]]) -> Vec<Color> {
        if self.info.source == "Pixelblaze" {
            let colors = std::array::from_fn(|i| self.effect.render(GRID[i]));
            return points
                .iter()
                .map(|&point| pixel_raster::sample(&colors, point))
                .collect();
        }
        // adapt.js draws opaque, overlapping rectangles in row-major order.
        // Invert the floored rectangle origins; the last covering cell wins.
        let mut cells = [None; 132];
        points
            .iter()
            .map(|&[x, y]| {
                let col = ((usize::from(x) + 1) * 22 - 1) / 320;
                let row = ((usize::from(y) + 1) * 6 - 1) / 200;
                let index = row.min(5) * 22 + col.min(21);
                *cells[index].get_or_insert_with(|| self.effect.render(GRID[index]))
            })
            .collect()
    }
}
