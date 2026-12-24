//! Native output contract. The legacy image is for game/zone adapters, never a
//! lookup table for an individually addressed frame.
use crate::{Frame, CELLS};
use serde::{Deserialize, Serialize};
mod custom;
mod strip;
pub use custom::Custom;
mod zones;
use std::io::{self, ErrorKind, Read, Write};
pub use strip::Strip;
pub use zones::Zones;
pub const MAX_DEVICES: usize = 32;
pub const MAX_LEDS: usize = 512;
pub const CANVAS_ID: u64 = 1 << 63;
pub const MAX_PIXELS: usize = 4096;
fn limit(device: u64) -> usize {
    if device & CANVAS_ID != 0 {
        MAX_PIXELS
    } else {
        MAX_LEDS
    }
}

/// Thousandths of the shared canvas, independent of screen size and DPI.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Placement {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
    pub rotation: i32,
    pub mirror: bool,
}
impl Default for Placement {
    fn default() -> Self {
        Self {
            x: 0,
            y: 0,
            w: 1000,
            h: 1000,
            rotation: 0,
            mirror: false,
        }
    }
}
impl Placement {
    pub fn valid(self) -> bool {
        (1..=1000).contains(&self.w)
            && (1..=1000).contains(&self.h)
            && (0..=1000 - self.w).contains(&self.x)
            && (0..=1000 - self.h).contains(&self.y)
            && (0..360).contains(&self.rotation)
    }
    pub fn constrain(&mut self) {
        self.w = self.w.clamp(1, 1000);
        self.h = self.h.clamp(1, 1000);
        self.x = self.x.clamp(0, 1000 - self.w);
        self.y = self.y.clamp(0, 1000 - self.h);
    }
    pub fn project(self, u: f32, v: f32) -> [u16; 2] {
        self.pixel(self.local(u, v, self.dimensions()))
    }
    // Physical dimensions of an existing placement, in thousandths of a
    // pixel on the reference canvas. Quarter turns used to swap the axes.
    fn dimensions(self) -> [u32; 2] {
        let mut size = [(self.w * 835) as u32, (self.h * 392) as u32];
        if matches!(self.rotation, 90 | 270) {
            size.swap(0, 1);
        }
        size
    }
    fn local(self, u: f32, v: f32, size: [u32; 2]) -> [f32; 2] {
        let u = if self.mirror { 1. - u } else { u };
        match self.rotation {
            0 => [u, v],
            90 => [v, 1. - u],
            180 => [1. - u, 1. - v],
            270 => [1. - v, u],
            angle => {
                let [w, h] = size.map(|n| n.max(1) as f32);
                let (s, c) = (angle as f32).to_radians().sin_cos();
                let (x, y) = ((u - 0.5) * w, (v - 0.5) * h);
                // Fit the rotated corners, not a rotated unit square. Positive
                // angles have the same direction as legacy quarter turns.
                [
                    0.5 + (c * x + s * y) / (c.abs() * w + s.abs() * h),
                    0.5 + (c * y - s * x) / (s.abs() * w + c.abs() * h),
                ]
                .map(|f| f.clamp(0., 1.))
            }
        }
    }
    /// Convert already-transformed local coordinates to the effect canvas.
    pub fn pixel(self, [u, v]: [f32; 2]) -> [u16; 2] {
        let px = |origin: i32, size: i32, f: f32, max: u16| {
            (((origin as f32 + f * size as f32) * max as f32 / 1000.).round() as u16).min(max - 1)
        };
        [px(self.x, self.w, u, 320), px(self.y, self.h, v, 200)]
    }
    pub fn from_mapping(m: &serde_json::Value) -> Self {
        let unit =
            |k: &str, d: f64| (m[k].as_f64().unwrap_or(d).clamp(0., 1.) * 1000.).round() as i32;
        let mut r = Self {
            x: unit("x", 0.),
            y: unit("y", 0.),
            w: unit("width", 1.),
            h: unit("height", 1.),
            rotation: match m["rotation"].as_i64() {
                Some(n @ 0..=359) => n as i32,
                _ => 0,
            },
            mirror: m["mirror"] == true,
        };
        r.constrain();
        r
    }
}
pub fn site(i: usize, count: usize, columns: usize, serpentine: bool) -> (f32, f32) {
    let columns = columns.clamp(1, count.max(1));
    let row = i / columns;
    let mut col = i % columns;
    if serpentine && row % 2 == 1 {
        col = columns - 1 - col;
    }
    let unit = |k: usize, n: usize| {
        if n <= 1 {
            0.5
        } else {
            k as f32 / (n - 1) as f32
        }
    };
    (unit(col, columns), unit(row, count.div_ceil(columns)))
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Shape {
    Keys,
    Point,
    Line,
    Grid,
    Zone,
}

/// One live worker. No network addresses, credentials or raw USB paths.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Surface {
    pub device: u64,
    pub revision: u64,
    pub keyboard: Option<u64>,
    pub family: String,
    pub binding: String,
    pub count: usize,
    pub columns: usize,
    pub serpentine: bool,
    pub shape: Shape,
    pub region: Placement,
    pub gain: u8,
}
impl Surface {
    pub fn valid(&self) -> bool {
        self.device & CANVAS_ID != 0
            && (1..=MAX_PIXELS).contains(&self.count)
            && (1..=self.count).contains(&self.columns)
            && self.region.valid()
            && self.gain <= 100
            && !self.family.is_empty()
            && self.family.len() <= 32
            && self.binding.len() <= 96
    }
    pub fn accepts(&self, d: &DeviceFrame) -> bool {
        self.device == d.device
            && self.revision == d.revision
            && self.count == d.colors.len()
            && (d.probe.is_none() || self.keyboard.is_some())
            && d.valid()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub custom: Option<Custom>,
    #[serde(default)]
    pub strip: Strip,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default = "full_level")]
    pub brightness: u8,
    #[serde(default)]
    pub locked: bool,
    #[serde(default)]
    pub group: u32,
    #[serde(default)]
    pub bend: i32,
    #[serde(default)]
    pub corner: bool,
    /// Original axes in thousandths of a reference pixel. A diagonal bounding
    /// box alone cannot recover the source proportions (notably at 45°).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unrotated: Option<[u32; 2]>,
    /// Reference proportions in screen units. Older scenes capture these
    /// on the first resize, not on load. Never derive them from rounded steps.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aspect: Option<[u32; 2]>,
    #[serde(default)]
    pub custom_shape: bool,
    pub family: String,
    pub rect: Placement,
    pub shape: Shape,
    pub count: usize,
    pub columns: usize,
    #[serde(default)]
    pub binding: String,
}
impl Item {
    /// Physical unrotated size in thousandths of a reference pixel.
    pub fn dimensions(&self) -> [u32; 2] {
        self.unrotated.unwrap_or_else(|| self.rect.dimensions())
    }
    pub fn local(&self, u: f32, v: f32) -> [f32; 2] {
        self.rect.local(u, v, self.dimensions())
    }
    /// Path parameter is distance travelled, not horizontal position.
    pub fn line_point(&self, t: f32) -> [f32; 2] {
        self.strip
            .point(self, t)
            .unwrap_or_else(|| self.bent_point(t))
    }
    pub fn bent_point(&self, t: f32) -> [f32; 2] {
        let t = t.clamp(0., 1.);
        let rise = self.bend.clamp(-100, 100) as f32 / 200.;
        let fraction = 2. * t - 1.;
        if self.corner || rise == 0. {
            return self.local(t, 0.5 + rise * (1. - fraction.abs()));
        }
        // y = 0.5 + rise * (1 - z²), z = 2u - 1. Invert arc length
        // on one symmetric half using its analytic integral and derivative.
        let [w, h] = self.dimensions().map(|n| n.max(1) as f32);
        let k = 4. * rise.abs() * h / w;
        let speed = |z: f32| (1. + (k * z).powi(2)).sqrt();
        let length = |z: f32| 0.5 * (z * speed(z) + (k * z).asinh() / k);
        let target = fraction.abs() * length(1.);
        let mut z = fraction.abs().sqrt();
        for _ in 0..4 {
            z -= (length(z) - target) / speed(z);
        }
        self.local(0.5 + z.copysign(fraction) * 0.5, 0.5 + rise * (1. - z * z))
    }
}

fn default_on() -> bool {
    true
}
fn full_level() -> u8 {
    100
}

/// One scale for all objects. A desk whose ratio differs from the reference
/// canvas is fitted inside it, never stretched independently along each axis.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Desk {
    pub width_mm: u32,
    pub height_mm: u32,
    pub show_desk: bool,
    pub show_monitor: bool,
    pub monitor: Placement,
    pub image: String,
}
impl Default for Desk {
    fn default() -> Self {
        Self {
            width_mm: 1670,
            height_mm: 784,
            show_desk: false,
            show_monitor: false,
            monitor: Placement {
                x: 317,
                y: 32,
                w: 366,
                h: 436,
                ..Default::default()
            },
            image: String::new(),
        }
    }
}
impl Desk {
    pub fn valid(&self) -> bool {
        (100..=10000).contains(&self.width_mm)
            && (100..=10000).contains(&self.height_mm)
            && self.monitor.valid()
            && (self.image.is_empty()
                || self.image.len() == 64 && self.image.bytes().all(|c| c.is_ascii_hexdigit()))
    }
    pub fn scale(&self) -> f64 {
        (self.width_mm as f64 / 835.).max(self.height_mm as f64 / 392.)
    }
    pub fn mm(&self, rect: Placement) -> (i32, i32) {
        (
            (rect.w as f64 * 0.835 * self.scale()).round() as i32,
            (rect.h as f64 * 0.392 * self.scale()).round() as i32,
        )
    }
    pub fn bounds(&self) -> Placement {
        let w = (self.width_mm as f64 / self.scale() / 0.835).round() as i32;
        let h = (self.height_mm as f64 / self.scale() / 0.392).round() as i32;
        Placement {
            x: (1000 - w) / 2,
            y: (1000 - h) / 2,
            w,
            h,
            ..Default::default()
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Scene {
    #[serde(default)]
    pub desk: Desk,
    #[serde(default)]
    pub zones: Zones,
    pub enabled: bool,
    #[serde(default = "default_on")]
    pub glow: bool,
    #[serde(default)]
    pub background: bool,
    #[serde(default = "default_on")]
    pub snap: bool,
    pub items: Vec<Item>,
}
impl Default for Scene {
    fn default() -> Self {
        Self {
            desk: Desk::default(),
            zones: Zones::default(),
            enabled: false,
            glow: true,
            background: false,
            snap: true,
            items: Vec::new(),
        }
    }
}
impl Scene {
    pub fn valid(&self) -> bool {
        self.desk.valid()
            && self.zones.valid_for(self.items.len())
            && self.items.len() <= MAX_DEVICES
            && self.items.iter().all(|i| {
                i.rect.valid()
                    && i.name.chars().count() <= 48
                    && !i.name.chars().any(char::is_control)
                    && i.brightness <= 100
                    && i.strip.valid()
                    && (-100..=100).contains(&i.bend)
                    && i.unrotated
                        .is_none_or(|a| a.iter().all(|n| (1..=1_000_000).contains(n)))
                    && i.aspect
                        .is_none_or(|a| a.iter().all(|n| (1..=1_000_000).contains(n)))
                    && (1..=MAX_PIXELS).contains(&i.count)
                    && (1..=i.count).contains(&i.columns)
                    && i.binding.len() <= 96
                    && match &i.custom {
                        Some(model) => {
                            i.family == "virtual"
                                && i.binding.is_empty()
                                && i.shape == Shape::Grid
                                && i.count == model.points.len()
                                && model.valid()
                        }
                        None => crate::keyboards::FAMILIES.iter().any(|f| f.id == i.family),
                    }
            })
    }
}
pub const PAD: [usize; 17] = [
    40, 41, 42, 43, 62, 63, 64, 65, 84, 85, 86, 106, 107, 108, 109, 128, 130,
];
pub const PAD_HID: [u8; 17] = [
    83, 84, 85, 86, 95, 96, 97, 87, 92, 93, 94, 89, 90, 91, 88, 98, 99,
];

pub fn key_at(cell: usize) -> Option<usize> {
    CELLS
        .iter()
        .chain(&PAD)
        .chain(&[90])
        .position(|&n| n == cell)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn legacy() -> Scene {
        serde_json::from_value(serde_json::json!({
            "enabled": true, "items": [{
                "family": "wled", "shape": "Line", "count": 3, "columns": 3,
                "rect": {"x":0,"y":0,"w":1000,"h":1000,"rotation":90,"mirror":true},
                "aspect": [50000, 100000]
            }]
        }))
        .unwrap()
    }

    #[test]
    fn old_scene_retains_quarter_turn_and_default_editor_options() {
        let scene = legacy();
        assert!(scene.valid() && scene.glow && scene.snap && !scene.background);
        let item = &scene.items[0];
        assert!(!item.locked && !item.corner && item.unrotated.is_none());
        assert_eq!((item.group, item.bend), (0, 0));
        assert_eq!(item.local(0.25, 0.75), [0.75, 0.25]);
        assert_eq!(item.line_point(0.), [0.5, 0.]);
        assert_eq!(item.line_point(1.), [0.5, 1.]);
    }

    #[test]
    fn diagonal_uses_physical_aspect_and_mirrors_before_rotating() {
        let mut scene = legacy();
        let item = &mut scene.items[0];
        item.rect.rotation = 45;
        item.unrotated = Some([100000, 50000]);
        let [x, y] = item.local(0., 0.);
        assert!((x - 2. / 3.).abs() < 0.0001 && y.abs() < 0.0001);
        item.rect.mirror = false;
        let [x, y] = item.local(0., 0.);
        assert!(x.abs() < 0.0001 && (y - 2. / 3.).abs() < 0.0001);
        for angle in 0..360 {
            item.rect.rotation = angle;
            assert!(item.rect.valid());
            for u in [0., 1.] {
                for v in [0., 1.] {
                    assert!(item.local(u, v).iter().all(|n| (0.0..=1.0).contains(n)));
                }
            }
        }
        assert!(scene.valid());
        scene.items[0].rect.rotation = 360;
        assert!(!scene.valid());
        scene.items[0].rect.rotation = 45;
        scene.items[0].bend = -101;
        assert!(!scene.valid());
        scene.items[0].bend = 100;
        scene.items[0].unrotated = Some([0, 10]);
        assert!(!scene.valid());
    }

    #[test]
    fn strips_space_leds_by_physical_distance_along_the_bend() {
        let mut scene = legacy();
        let item = &mut scene.items[0];
        item.rect = Placement::default();
        item.unrotated = Some([100000, 100000]);
        item.bend = 100;
        assert_eq!(item.line_point(0.), [0., 0.5]);
        assert_eq!(item.line_point(0.5), [0.5, 1.]);
        assert_eq!(item.line_point(1.), [1., 0.5]);
        let mut prev = item.line_point(0.);
        for i in 1..=32 {
            let p = item.line_point(i as f32 / 32.);
            let step = (p[0] - prev[0]).hypot(p[1] - prev[1]);
            assert!((0.0459..0.0464).contains(&step), "{step}");
            prev = p;
        }
        item.corner = true;
        item.bend = -100;
        assert_eq!(item.line_point(0.25), [0.25, 0.25]);
        assert_eq!(item.line_point(0.5), [0.5, 0.]);
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Topology {
    /// Fresh per attachment, unlike the optional persistent hardware fingerprint.
    pub device: u64,
    pub revision: u64,
    pub stable: Option<String>,
    pub name: String,
    pub model: Option<String>,
    /// (driver address, placement hint on the 22x6 reference keyboard).
    /// A shared placement never collapses two addresses.
    pub leds: Vec<(u16, u8)>,
    pub zones: usize,
}
impl Topology {
    pub fn valid(&self) -> bool {
        self.device != 0
            && self.name.len() <= 160
            && self.stable.as_ref().is_none_or(|s| s.len() <= 64)
            && ((self.leds.is_empty() && (1..=16).contains(&self.zones))
                || (self.zones == 0
                    && (1..=MAX_LEDS).contains(&self.leds.len())
                    && self.leds.iter().all(|&(_, c)| c < 132)))
    }
    pub fn accepts(&self, frame: &DeviceFrame) -> bool {
        self.device == frame.device
            && self.revision == frame.revision
            && frame.colors.len() == self.leds.len()
            && frame.valid()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeviceFrame {
    pub device: u64,
    pub revision: u64,
    pub colors: Vec<[u8; 3]>,
    /// Index in the validated address list, never a raw USB command.
    pub probe: Option<usize>,
}
impl DeviceFrame {
    fn valid(&self) -> bool {
        self.device != 0
            && (1..=limit(self.device)).contains(&self.colors.len())
            && self.probe.is_none_or(|i| i < self.colors.len())
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Batch {
    pub legacy: Frame,
    pub devices: Vec<DeviceFrame>,
}
fn invalid() -> io::Error {
    ErrorKind::InvalidData.into()
}
fn read<const N: usize>(r: &mut impl Read) -> io::Result<[u8; N]> {
    let mut bytes = [0; N];
    r.read_exact(&mut bytes)?;
    Ok(bytes)
}
impl Batch {
    pub fn valid(&self) -> bool {
        self.devices.len() <= MAX_DEVICES
            && self.devices.iter().filter(|v| v.probe.is_some()).count() <= 1
            && self
                .devices
                .iter()
                .enumerate()
                .all(|(i, f)| f.valid() && !self.devices[..i].iter().any(|a| a.device == f.device))
    }
    pub fn write_to(&self, w: &mut impl Write) -> io::Result<()> {
        if !self.valid() {
            return Err(invalid());
        }
        let mut bytes = Vec::with_capacity(
            266 + self
                .devices
                .iter()
                .map(|d| 20 + d.colors.len() * 3)
                .sum::<usize>(),
        );
        bytes.extend(b"RGB2");
        bytes.push(self.devices.len() as u8);
        bytes.extend(self.legacy.as_flattened());
        for d in &self.devices {
            bytes.extend(d.device.to_le_bytes());
            bytes.extend(d.revision.to_le_bytes());
            bytes.extend((d.colors.len() as u16).to_le_bytes());
            bytes.extend(d.probe.map_or(u16::MAX, |p| p as u16).to_le_bytes());
            bytes.extend(d.colors.as_flattened());
        }
        w.write_all(&bytes)
    }
    pub fn read_from(r: &mut impl Read) -> io::Result<Self> {
        let header = read::<5>(r)?;
        if &header[..4] != b"RGB2" || header[4] as usize > MAX_DEVICES {
            return Err(invalid());
        }
        let mut batch = Self {
            legacy: [[0; 3]; 87],
            devices: Vec::with_capacity(header[4] as usize),
        };
        r.read_exact(batch.legacy.as_flattened_mut())?;
        for _ in 0..header[4] {
            let device = u64::from_le_bytes(read(r)?);
            let revision = u64::from_le_bytes(read(r)?);
            let n = u16::from_le_bytes(read(r)?) as usize;
            let probe = u16::from_le_bytes(read(r)?);
            if !(1..=limit(device)).contains(&n) {
                return Err(invalid());
            }
            let mut colors = vec![[0; 3]; n];
            r.read_exact(colors.as_flattened_mut())?;
            batch.devices.push(DeviceFrame {
                device,
                revision,
                colors,
                probe: (probe != u16::MAX).then_some(probe as usize),
            });
        }
        if !batch.valid() {
            return Err(invalid());
        }
        Ok(batch)
    }
}
