//! Reactive layers take anonymous pulses in the same scene space as the LEDs.
use super::{compositor::Reaction, models, Arc, Duration, LayerFrames};
use std::collections::{BTreeMap, VecDeque};
use std::sync::OnceLock;

mod waves;

const MAX_PULSES: usize = 64;

// Several outputs (especially large zone arrays) can sample the same pixel.
// Evaluate each distinct position once, then expand in the original order.
#[derive(Default)]
struct Layout {
    points: Arc<models::Points>,
    indices: Vec<u16>,
    sites: models::Points,
    tiles: BTreeMap<[u16; 2], Vec<usize>>,
}

impl Layout {
    fn new(points: &Arc<models::Points>) -> Self {
        let mut layout = Self {
            points: points.clone(),
            indices: Vec::with_capacity(points.len()),
            ..Default::default()
        };
        let mut lookup = vec![u16::MAX; 320 * 200];
        for &[x, y] in points.iter() {
            let [x, y] = [x.min(319), y.min(199)];
            let index = &mut lookup[y as usize * 320 + x as usize];
            if *index == u16::MAX {
                let i = layout.sites.len();
                *index = i as u16;
                layout.sites.push([x, y]);
                let center = [x / 16 * 16 + 8, y / 16 * 16 + 8];
                layout.tiles.entry(center).or_default().push(i);
            }
            layout.indices.push(*index);
        }
        layout
    }

    fn illuminate(&self, [x, y]: [u16; 2], radius: f32, width: f32, apply: impl FnMut(usize, f32)) {
        let offset = |[u, v]: [u16; 2]| {
            let dx = f32::from(x.abs_diff(u));
            let dy = f32::from(y.abs_diff(v));
            ((dx * dx + dy * dy).sqrt() - radius).abs()
        };
        self.stroke(width, 12.0, offset, apply);
    }

    fn stroke(
        &self,
        width: f32,
        tile_margin: f32,
        offset: impl Fn([u16; 2]) -> f32,
        mut apply: impl FnMut(usize, f32),
    ) {
        for (&center, sites) in &self.tiles {
            // Skip a whole tile when even its nearest edge is out of range.
            if offset(center) > width + tile_margin {
                continue;
            }
            for &i in sites {
                let distance = offset(self.sites[i]);
                if distance < width {
                    let t = 1.0 - distance / width;
                    apply(i, t * t * (3.0 - 2.0 * t));
                }
            }
        }
    }
}

#[derive(Default)]
pub struct Engine {
    layout: Layout,
    layers: BTreeMap<(Reaction, u16), Layer>,
    last: Duration,
}

impl Engine {
    pub fn update(
        &mut self,
        requests: &[(usize, Reaction, u16)],
        now: Duration,
        points: &Arc<models::Points>,
        pulses: &[[u16; 2]],
        frames: &mut LayerFrames,
    ) {
        let timed: Vec<_> = pulses[pulses.len().saturating_sub(MAX_PULSES)..]
            .iter()
            .map(|&p| (p, 0.))
            .collect();
        self.update_timed(requests, now, points, &timed, frames);
    }

    pub fn update_timed(
        &mut self,
        requests: &[(usize, Reaction, u16)],
        now: Duration,
        points: &Arc<models::Points>,
        pulses: &[([u16; 2], f32)],
        frames: &mut LayerFrames,
    ) {
        if requests.is_empty() {
            if !self.layers.is_empty() {
                *self = Self::default();
            }
            return;
        }
        if !Arc::ptr_eq(points, &self.layout.points) {
            let old = &self.layout.points;
            // The optional preview texture is appended after all devices.
            // Its visibility does not change physical sample indices.
            let same_devices = old.len().abs_diff(points.len())
                == crate::desktop::workspace::BACKDROP_LEN
                && (old.starts_with(points) || points.starts_with(old));
            self.layout = Layout::new(points);
            if !same_devices {
                self.layers.clear();
            }
        }
        let dt = now.saturating_sub(self.last).as_secs_f32();
        self.last = now;
        let pulses = &pulses[pulses.len().saturating_sub(MAX_PULSES)..];
        // Duplicates may use different masks and palettes, but the reaction
        // itself must advance only once, even when layers change order.
        for &(_, kind, speed) in requests {
            self.layers.entry((kind, speed)).or_default();
        }
        self.layers.retain(|&(kind, speed), layer| {
            let mut matching = requests
                .iter()
                .filter(|&&(_, k, s)| (k, s) == (kind, speed))
                .peekable();
            if matching.peek().is_none() {
                return false;
            }
            let rate = f32::from(speed.clamp(10, 300)) / 100.0;
            layer.render(&self.layout, kind, rate, dt, pulses);
            for &(slot, _, _) in matching {
                frames.colors[slot] = Some(layer.colors.clone());
            }
            true
        });
    }
}

#[derive(Default)]
struct Layer {
    energy: Vec<f32>,
    // Moving effects only keep active, anonymous positions. Flashes and
    // heat keep aggregate intensities, never an event log.
    active: VecDeque<([u16; 2], f32)>,
    colors: Arc<models::Preview>,
}

impl Layer {
    fn render(
        &mut self,
        layout: &Layout,
        kind: Reaction,
        rate: f32,
        dt: f32,
        pulses: &[([u16; 2], f32)],
    ) {
        let dt = rate * dt;
        if pulses.is_empty()
            && (self.energy.is_empty() || dt == 0.0)
            && self.colors.len() == layout.points.len()
        {
            return;
        }
        self.energy.resize(layout.sites.len(), 0.0);
        match kind {
            Reaction::Typing | Reaction::Heatmap => {
                let heat = kind == Reaction::Heatmap;
                let half_life = if heat { 5.0 } else { 0.14 };
                let decay = (-dt / half_life).exp2();
                for value in &mut self.energy {
                    *value *= decay;
                }
                for &(origin, age) in pulses {
                    let initial = (-age * rate / half_life).exp2();
                    layout.illuminate(origin, 0.0, 11.0, |i, weight| {
                        let weight = weight * initial;
                        self.energy[i] = if heat {
                            (self.energy[i] + weight * 0.25).min(1.0)
                        } else {
                            self.energy[i].max(weight)
                        };
                    });
                }
            }
            _ => {
                self.energy.fill(0.0);
                let lifetime = waves::lifetime(kind);
                for (_, age) in &mut self.active {
                    *age += dt;
                }
                self.active.retain(|&(_, age)| age < lifetime);
                for &(origin, age) in pulses {
                    let age = age * rate;
                    if age >= lifetime {
                        continue;
                    }
                    if self.active.len() == MAX_PULSES {
                        self.active.pop_front();
                    }
                    self.active.push_back((origin, age));
                }
                for &(origin, age) in &self.active {
                    waves::paint(layout, &mut self.energy, kind, origin, age, lifetime);
                }
            }
        }
        let colors = Arc::make_mut(&mut self.colors);
        colors.clear();
        colors.extend(layout.indices.iter().map(|&i| {
            let t = self.energy[i as usize];
            let peak = (t * 255.0).round() as u8;
            match kind {
                Reaction::Typing => [(180.0 * t * t) as u8, (240.0 * t) as u8, peak],
                Reaction::Ripple => [(170.0 * t * (1.0 - t)) as u8, (225.0 * t * t) as u8, peak],
                Reaction::Heatmap => [peak, (220.0 * t * t) as u8, (48.0 * t * t) as u8],
                _ => waves::color(kind, layout.sites[i as usize], t),
            }
        }));
        // Reuse a dark frame while idle, including when a layer is paused.
        if self.active.is_empty() && self.energy.iter().all(|&t| t < 0.5 / 255.0) {
            self.energy.clear();
        }
    }
}

/// Render the picker once, without starting an input session or sharing live hits.
pub fn preview(kind: Reaction) -> [[u8; 3]; 45] {
    static GRIDS: OnceLock<BTreeMap<Reaction, [[u8; 3]; 45]>> = OnceLock::new();
    GRIDS.get_or_init(|| {
        let points = (0..45)
            .map(|i| [96 + i % 9 * 16, 52 + i / 9 * 24])
            .collect();
        let layout = Layout::new(&Arc::new(points));
        Reaction::ALL
            .into_iter()
            .map(|kind| {
                use Reaction::*;
                let pulses: &[([u16; 2], f32)] = match kind {
                    Typing => &[
                        ([112, 76], 0.13),
                        ([144, 124], 0.03),
                        ([176, 76], 0.0),
                        ([208, 100], 0.19),
                    ],
                    Heatmap => &[
                        ([112, 100], 0.),
                        ([144, 76], 0.),
                        ([144, 76], 0.),
                        ([160, 100], 0.),
                        ([160, 100], 0.),
                        ([160, 100], 0.),
                        ([160, 100], 0.),
                        ([176, 124], 0.),
                        ([176, 124], 0.),
                        ([208, 76], 0.),
                    ],
                    Rain => &[([112, 52], 0.22), ([160, 52], 0.37), ([208, 52], 0.11)],
                    Comet => &[([96, 76], 0.32), ([128, 124], 0.39)],
                    Embers => &[([128, 148], 0.22), ([192, 148], 0.42)],
                    Echo => &[([160, 100], 0.31)],
                    Frost => &[([160, 100], 0.78)],
                    Lightning => &[([160, 100], 0.29)],
                    Sweep => &[([160, 100], 0.24)],
                    k if k >= Halo => &[([160, 100], 0.22)],
                    _ => &[([160, 100], 0.2)],
                };
                let mut layer = Layer::default();
                layer.render(&layout, kind, 1.0, 0.0, pulses);
                (kind, std::array::from_fn(|i| layer.colors[i]))
            })
            .collect()
    })[&kind]
}

#[cfg(test)]
mod tests;
