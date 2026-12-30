//! Profile-owned layer stack and its renderer, before global brightness.
use crate::{scene::Zones, EFFECTS};
use serde::{Deserialize, Serialize};
use std::time::Duration;

pub const MAX_LAYERS: usize = 16;
pub const MAX_PALETTES: usize = 32;
pub const MAX_STOPS: usize = 16;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mix {
    pub layers: Vec<Layer>,
    pub palettes: Vec<Palette>,
    pub fade_ms: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Layer {
    pub source: Source,
    pub zone: Option<String>,
    pub opacity: u8,
    pub blend: Blend,
    pub visible: bool,
    pub speed: u16,
    pub palette: Option<Palette>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Source {
    Base,
    Solid([u8; 3]),
    Native(String),
    Reactive(Reaction),
    Screen(Screen),
    /// Only a local library identifier and this layer's controls travel with
    /// a profile. No path, URL, source code or shared script runtime.
    Script {
        id: String,
        params: serde_json::Value,
        instance: u64,
    },
    Gradient,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Reaction {
    Typing,
    Ripple,
    Heatmap,
    Echo,
    Cross,
    Comet,
    Rain,
    Nova,
    Frost,
    Embers,
    Prism,
    Diamond,
    Orbit,
    Sweep,
    Lightning,
    Halo,
    Sonar,
    Tidal,
    Shockwave,
    Hourglass,
    Spiral,
    Whirlpool,
    Portal,
    Radar,
    Vortex,
    Square,
    Hexagon,
    Triangle,
    Starburst,
    Pinwheel,
    Petals,
    Snowflake,
    Heart,
    Butterfly,
    Infinity,
    TwinJets,
    Boomerang,
    Corkscrew,
    Zigzag,
    Laser,
    Railgun,
    Slingshot,
    Ricochet,
    Zipper,
    Pendulum,
    Fireflies,
    Volcano,
    Fountain,
    Waterfall,
    Snowfall,
    Aurora,
    Blossom,
    SolarFlare,
    Wind,
    MeteorShower,
    Pixels,
    Checker,
    Barcode,
    Glitch,
    Matrix,
    Binary,
    Circuit,
    Equalizer,
    Scanline,
    Synthwave,
}

impl Reaction {
    pub const ALL: [Self; 65] = [
        Self::Typing,
        Self::Ripple,
        Self::Heatmap,
        Self::Echo,
        Self::Cross,
        Self::Comet,
        Self::Rain,
        Self::Nova,
        Self::Frost,
        Self::Embers,
        Self::Prism,
        Self::Diamond,
        Self::Orbit,
        Self::Sweep,
        Self::Lightning,
        Self::Halo,
        Self::Sonar,
        Self::Tidal,
        Self::Shockwave,
        Self::Hourglass,
        Self::Spiral,
        Self::Whirlpool,
        Self::Portal,
        Self::Radar,
        Self::Vortex,
        Self::Square,
        Self::Hexagon,
        Self::Triangle,
        Self::Starburst,
        Self::Pinwheel,
        Self::Petals,
        Self::Snowflake,
        Self::Heart,
        Self::Butterfly,
        Self::Infinity,
        Self::TwinJets,
        Self::Boomerang,
        Self::Corkscrew,
        Self::Zigzag,
        Self::Laser,
        Self::Railgun,
        Self::Slingshot,
        Self::Ricochet,
        Self::Zipper,
        Self::Pendulum,
        Self::Fireflies,
        Self::Volcano,
        Self::Fountain,
        Self::Waterfall,
        Self::Snowfall,
        Self::Aurora,
        Self::Blossom,
        Self::SolarFlare,
        Self::Wind,
        Self::MeteorShower,
        Self::Pixels,
        Self::Checker,
        Self::Barcode,
        Self::Glitch,
        Self::Matrix,
        Self::Binary,
        Self::Circuit,
        Self::Equalizer,
        Self::Scanline,
        Self::Synthwave,
    ];
}

/// Geometry is in percent of one monitor. This is configuration, never
/// permission to read that monitor, and contains no captured pixels.
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Screen {
    pub display: String,
    pub region: [u8; 4],
    pub edges: bool,
    pub fps: u8,
    pub smoothing: u8,
}

impl Default for Screen {
    fn default() -> Self {
        Self {
            display: String::new(),
            region: [0, 0, 100, 100],
            edges: false,
            fps: 24,
            smoothing: 40,
        }
    }
}
impl Screen {
    pub fn valid(&self) -> bool {
        let [x, y, w, h] = self.region;
        (self.display.is_empty()
            || self.display.len() == 64
                && self
                    .display
                    .bytes()
                    .all(|c| matches!(c,b'0'..=b'9'|b'a'..=b'f')))
            && w > 0
            && h > 0
            && u16::from(x) + u16::from(w) <= 100
            && u16::from(y) + u16::from(h) <= 100
            && (1..=60).contains(&self.fps)
            && self.smoothing <= 100
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Blend {
    Normal,
    Add,
    Multiply,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Palette {
    pub name: String,
    pub stops: Vec<Stop>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stop {
    pub at: u16,
    pub color: [u8; 3],
}

impl Default for Layer {
    fn default() -> Self {
        Self {
            source: Source::Base,
            zone: None,
            opacity: 100,
            blend: Blend::Normal,
            visible: true,
            speed: 100,
            palette: None,
        }
    }
}

impl Default for Mix {
    fn default() -> Self {
        Self {
            layers: vec![Layer::default()],
            palettes: vec![],
            fade_ms: 0,
        }
    }
}

impl Default for Palette {
    fn default() -> Self {
        Self {
            name: "Aurora".into(),
            stops: vec![
                Stop {
                    at: 0,
                    color: [0, 240, 200],
                },
                Stop {
                    at: 1000,
                    color: [140, 50, 255],
                },
            ],
        }
    }
}

impl Mix {
    pub fn next_instance(&self) -> u64 {
        (1..)
            .find(|n| {
                !self
                    .layers
                    .iter()
                    .any(|l| matches!(&l.source, Source::Script{instance,..} if instance==n))
            })
            .unwrap()
    }

    pub fn valid(&self) -> bool {
        let mut instances = std::collections::BTreeSet::new();
        (1..=MAX_LAYERS).contains(&self.layers.len())
            && self.fade_ms <= 5000
            && self.palettes.len() <= MAX_PALETTES
            && self.palettes.iter().all(Palette::valid)
            && self.layers.iter().all(|l| {
                l.opacity <= 100
                    && (10..=300).contains(&l.speed)
                    && l.zone.as_ref().is_none_or(|name| valid_name(name, 128))
                    && l.palette.as_ref().is_none_or(Palette::valid)
                    && match &l.source {
                        Source::Native(id) => EFFECTS.iter().any(|e| e.id == id),
                        Source::Screen(config) => config.valid(),
                        Source::Script {
                            id,
                            params,
                            instance,
                        } => {
                            *instance != 0
                                && instances.insert(*instance)
                                && script_id(id)
                                && valid_params(params)
                        }
                        _ => true,
                    }
            })
    }
}

pub fn valid_params(params: &serde_json::Value) -> bool {
    params.as_object().is_some_and(|values| {
        values.len() <= 512
            && values.iter().all(|(k, v)| {
                valid_name(k, 256)
                    && !matches!(k.as_str(), "constructor" | "prototype" | "__proto__")
                    && (v.is_boolean()
                        || v.is_number()
                        || v.as_str().is_some_and(|s| s.len() <= 4096))
            })
    })
}

pub fn script_params(params: &serde_json::Value) -> serde_json::Value {
    if valid_params(params) {
        params.clone()
    } else {
        serde_json::json!({})
    }
}

pub fn script_id(id: &str) -> bool {
    if let Some(key) = id
        .strip_prefix("market:")
        .or_else(|| id.strip_prefix("wasm:"))
        .or_else(|| id.strip_prefix("user:"))
    {
        return key.len() == 64
            && key
                .bytes()
                .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase());
    }
    // The Studio store additionally requires a catalog entry and matching digest.
    valid_name(id, 256) && id.ends_with(".html") && !id.contains(['/', '\\', ':'])
}

fn valid_name(name: &str, max: usize) -> bool {
    !name.trim().is_empty() && name.chars().count() <= max && !name.chars().any(char::is_control)
}

impl Palette {
    fn valid(&self) -> bool {
        valid_name(&self.name, 40)
            && (2..=MAX_STOPS).contains(&self.stops.len())
            && self.stops.is_sorted_by_key(|s| s.at)
            && self.stops.iter().all(|s| s.at <= 1000)
    }

    /// Stops are in thousandths. At a hard edge the first color is approached
    /// from the left; the last color at that position wins from there on.
    pub fn at(&self, pos: u16) -> [u8; 3] {
        let i = self.stops.partition_point(|s| s.at <= pos);
        if i == 0 {
            return self.stops.first().map_or([0; 3], |s| s.color);
        }
        let left = self.stops[i - 1];
        let Some(right) = self.stops.get(i) else {
            return left.color;
        };
        interpolate(
            left.color,
            right.color,
            (pos - left.at) as u32,
            (right.at - left.at) as u32,
        )
    }

    fn table(&self, last: u32) -> Vec<[u8; 3]> {
        (0..=last)
            .map(|i| self.at(((i * 1000 + last / 2) / last) as u16))
            .collect()
    }
}

fn interpolate(a: [u8; 3], b: [u8; 3], n: u32, total: u32) -> [u8; 3] {
    std::array::from_fn(|i| {
        ((a[i] as u32 * (total - n) + b[i] as u32 * n + total / 2) / total) as u8
    })
}

impl Blend {
    fn over(self, dst: [u8; 3], src: [u8; 3], opacity: u32) -> [u8; 3] {
        match self {
            Self::Normal if opacity == 100 => src,
            Self::Normal => interpolate(dst, src, opacity, 100),
            Self::Add => std::array::from_fn(|i| {
                dst[i].saturating_add(((src[i] as u32 * opacity + 50) / 100) as u8)
            }),
            Self::Multiply => std::array::from_fn(|i| {
                let factor = 255 * (100 - opacity) + src[i] as u32 * opacity;
                ((dst[i] as u32 * factor + 12750) / 25500) as u8
            }),
        }
    }
}

/// Effect identifiers and color ramps are resolved once, never per LED.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Program(Vec<Pass>);

#[derive(Clone, Debug, PartialEq, Eq)]
struct Pass {
    source: Input,
    zone: Option<String>,
    opacity: u32,
    blend: Blend,
    colors: Vec<[u8; 3]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Input {
    Base,
    Solid([u8; 3]),
    Native(usize, u16),
    Sample(usize),
    Reactive(usize),
    Gradient,
}

impl Program {
    pub fn new(mix: &Mix) -> Self {
        Self(
            mix.layers
                .iter()
                .take(MAX_LAYERS)
                .enumerate()
                .filter(|(_, l)| l.visible && l.opacity > 0)
                .filter_map(|(slot, l)| {
                    let source = match &l.source {
                        Source::Base => Input::Base,
                        Source::Solid(color) => Input::Solid(*color),
                        Source::Script { .. } | Source::Screen(_) => Input::Sample(slot),
                        Source::Reactive(_) => Input::Reactive(slot),
                        Source::Native(id) => {
                            Input::Native(EFFECTS.iter().position(|e| e.id == id)?, l.speed)
                        }
                        Source::Gradient => Input::Gradient,
                    };
                    let colors = match source {
                        Input::Gradient => {
                            l.palette.as_ref().unwrap_or(&Palette::default()).table(319)
                        }
                        Input::Solid(_) => Vec::new(),
                        _ => l.palette.as_ref().map_or_else(Vec::new, |p| p.table(255)),
                    };
                    Some(Pass {
                        source,
                        zone: l.zone.clone(),
                        opacity: l.opacity.min(100) as u32,
                        blend: l.blend,
                        colors,
                    })
                })
                .collect(),
        )
    }

    /// Cache per address until either the program or zone membership changes.
    pub fn mask(&self, zones: &Zones, address: Option<(usize, usize)>) -> u16 {
        let mut mask = 0;
        for (i, pass) in self.0.iter().enumerate() {
            if pass.zone.as_ref().is_none_or(|name| {
                address
                    .is_some_and(|key| zones.named.get(name).is_some_and(|set| set.contains(&key)))
            }) {
                mask |= 1 << i;
            }
        }
        mask
    }

    pub fn pixel(
        &self,
        mask: u16,
        base: [u8; 3],
        clock: f32,
        index: usize,
        point: [u16; 2],
    ) -> [u8; 3] {
        self.pixel_with(mask, base, clock, index, point, |_| None)
    }

    pub fn pixel_with(
        &self,
        mask: u16,
        base: [u8; 3],
        clock: f32,
        index: usize,
        [x, y]: [u16; 2],
        sample: impl Fn(usize) -> Option<[u8; 3]>,
    ) -> [u8; 3] {
        let mut dst = [0; 3];
        for (i, pass) in self.0.iter().enumerate() {
            if mask & (1 << i) == 0 {
                continue;
            }
            let map = |rgb: [u8; 3]| {
                let [r, g, b] = rgb;
                pass.colors
                    .get(r.max(g).max(b) as usize)
                    .copied()
                    .unwrap_or(rgb)
            };
            let src = match pass.source {
                Input::Base => map(base),
                Input::Reactive(slot) => {
                    let Some(rgb) = sample(slot) else { continue };
                    let energy = *rgb.iter().max().unwrap();
                    if energy == 0 {
                        continue;
                    }
                    if pass.colors.is_empty() {
                        rgb
                    } else {
                        map(rgb).map(|v| ((v as u16 * energy as u16 + 127) / 255) as u8)
                    }
                }
                Input::Sample(slot) => match sample(slot) {
                    Some(rgb) => map(rgb),
                    None => continue, // Unavailable is transparent, not black.
                },
                Input::Solid(rgb) => rgb,
                Input::Gradient => pass.colors[x.min(319) as usize],
                Input::Native(id, speed) => map(EFFECTS[id].at(
                    clock * (speed as f32 / 100.),
                    index,
                    x as f32 / 320.,
                    y as f32 / 200.,
                )),
            };
            dst = pass.blend.over(dst, src, pass.opacity);
        }
        dst
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Transition {
    visible: Vec<[u8; 3]>,
    from: Vec<[u8; 3]>,
    start: Option<(Duration, u32)>,
}
impl Transition {
    /// The incoming frame is the live destination, not a frozen snapshot.
    /// Re-triggering snapshots the last *displayed* image, including a partial fade.
    pub fn apply(&mut self, now: Duration, duration_ms: u32, changed: bool, frame: &mut [[u8; 3]]) {
        if duration_ms == 0 || frame.is_empty() || frame.len() != self.visible.len() {
            self.start = None;
        } else if changed {
            std::mem::swap(&mut self.from, &mut self.visible);
            self.start = Some((now, duration_ms.min(5000)));
        }
        if let Some((start, total)) = self.start {
            let elapsed = now.saturating_sub(start).as_millis();
            if elapsed >= total as u128 {
                self.start = None;
            } else {
                for (color, &from) in frame.iter_mut().zip(&self.from) {
                    *color = interpolate(from, *color, elapsed as u32, total);
                }
            }
        }
        frame.clone_into(&mut self.visible);
    }

    pub fn active(&self) -> bool {
        self.start.is_some()
    }
}

#[cfg(test)]
mod tests;
