//! Native interpretation of Palette Knife, iAmChumby/canvas-rgb (Apache-2.0),
//! bfa309026763e75d04f0bdc1ed4ffd5fd0525506, stock-effects/palette-knife.html.
//! Evaluate the complete painting at LED coordinates instead of stitching
//! eight successive low-resolution slices into the corner of the canvas.
use super::*;
use std::f64::consts::TAU;
use std::sync::Arc;

pub(super) static INFO: Info = Info {
    key: "5d8173f3a139ca14b2fb15b638f58ab2c7477ecc631e5ba29b23fdaf09fb6bb6",
    title: "Palette Knife",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Knife>::default(),
};

fn rng(mut seed: u32) -> impl FnMut() -> f64 {
    move || {
        seed = seed.wrapping_add(0x6d2b79f5);
        let mut v = (seed ^ (seed >> 15)).wrapping_mul(seed | 1);
        v ^= v.wrapping_add((v ^ (v >> 7)).wrapping_mul(v | 61));
        f64::from(v ^ (v >> 14)) / 4294967296.
    }
}

fn smooth(t: f64) -> f64 {
    let v = t.clamp(0., 1.);
    v * v * (3. - 2. * v)
}

#[derive(Clone, Copy)]
struct Slab {
    x: f64,
    y: f64,
    color: [f64; 3],
    texture: f64,
    phase: f64,
    delay: f64,
}

struct Painting {
    sin: f64,
    cos: f64,
    stretch: f64,
    slabs: Vec<Slab>,
}

impl Painting {
    fn new(seed: u32, count: usize, palette: [[f64; 3]; 4]) -> Self {
        let mut r = rng(seed);
        let angle = (r() - 0.5) * 1.1 + if r() < 0.3 { 1.2 } else { 0. };
        let (sin, cos) = angle.sin_cos();
        let stretch = 1.8 + r() * 1.2;
        let mut order = [0, 1, 2, 3];
        for i in (1..4).rev() {
            order.swap(i, (r() * (i + 1) as f64) as usize);
        }
        let mut slabs: Vec<Slab> = Vec::with_capacity(count);
        let mut last = None;
        for _ in 0..count {
            let mut best = (-1., 0., 0.);
            for _ in 0..8 {
                let (x, y) = (340. * r() - 10., 220. * r() - 10.);
                let d = slabs
                    .iter()
                    .map(|s| (x - s.x).powi(2) + (y - s.y).powi(2))
                    .fold(1e9, f64::min);
                if d > best.0 {
                    best = (d, x, y);
                }
            }
            let u = r();
            let mut i = order[[0.4, 0.67, 0.87].partition_point(|p| *p <= u)];
            if last == Some(i) && r() < 0.7 {
                i = (i + 1 + (3. * r()) as usize) % 4;
            }
            last = Some(i);
            slabs.push(Slab {
                x: best.1,
                y: best.2,
                color: palette[i],
                texture: r() * 100.,
                phase: r() * 6.28,
                delay: r() * 1.5,
            });
        }
        Self {
            sin,
            cos,
            stretch,
            slabs,
        }
    }

    fn animate(&self, phase: f64) -> Vec<Slab> {
        self.slabs
            .iter()
            .map(|s| {
                let (sin, cos) = (phase + s.phase).sin_cos();
                let light = 1. + (phase * 2. + s.phase).sin() * 0.035;
                Slab {
                    x: s.x + 9. * sin,
                    y: s.y - 7. * cos,
                    color: s.color.map(|v| v * light),
                    ..*s
                }
            })
            .collect()
    }

    fn sample(&self, slabs: &[Slab], noise: &[f32; 256], x: f64, y: f64) -> ([f64; 3], f64, f64) {
        let (mut closest, mut second) = (f64::INFINITY, f64::INFINITY);
        let mut winner = &slabs[0];
        for s in slabs {
            let (dx, dy) = (x - s.x, y - s.y);
            let d = ((dx * self.cos + dy * self.sin) / self.stretch).powi(2)
                + (dy * self.cos - dx * self.sin).powi(2);
            if d < closest {
                second = closest;
                closest = d;
                winner = s;
            } else {
                second = second.min(d);
            }
        }
        let edge = second.sqrt() - closest.sqrt();
        let ridge = 1. + 0.22 * smooth((7. - edge) / 5.5) - 0.2 * smooth(1. - edge / 1.6);
        let grain = |v: f64| {
            let i = v.floor() as i32;
            let at = |j: i32| f64::from(noise[(j & 255) as usize]);
            at(i) + (at(i + 1) - at(i)) * smooth(v - v.floor()) - 0.5
        };
        let axis = y * self.cos - x * self.sin;
        let tone = 1.
            + 0.26 * grain(axis * 0.16 + winner.texture)
            + 0.08 * grain(axis * 0.5 + winner.texture * 2.);
        (
            winner.color.map(|v| v * ridge * tone),
            closest.sqrt(),
            winner.delay,
        )
    }
}

struct Paintings {
    pictures: [Painting; 3],
    noise: [f32; 256],
}
#[derive(Default, Clone)]
struct Knife(Option<Arc<Paintings>>);
impl Snapshot for Knife {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
impl Light for Knife {
    fn init(&mut self, _: &mut Canvas, h: &Host) {
        let seed = h.num("seed") as u32;
        let count = h.num("slabs").clamp(3., 12.) as usize;
        let palette = ["colour1", "colour2", "colour3", "colour4"].map(|k| hex(h.text(k)));
        let mut r = rng(seed * 7919 + 13);
        // The source seeds a shared 2D lattice before the 1D grain table.
        for _ in 0..4096 {
            r();
        }
        self.0 = Some(Arc::new(Paintings {
            pictures: std::array::from_fn(|i| {
                Painting::new(seed * 1259 + i as u32 * 71 + 5, count, palette)
            }),
            noise: std::array::from_fn(|_| r() as f32),
        }));
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let state = self.0.as_ref().unwrap();
        let speed = h.num("speed");
        let t = if speed == 0. {
            0.
        } else {
            (h.time / 1000. * (0.25 + speed / 40.)).rem_euclid(24.)
        };
        let phase = t * TAU / 24.;
        let k = (t / 8.) as usize;
        let cur = &state.pictures[k];
        let next = &state.pictures[(k + 1) % 3];
        let now = cur.animate(phase);
        let transition = t % 8. - 4.8;
        let incoming = (transition > 0.).then(|| next.animate(phase));
        for &[x, y] in h.points {
            let (u, v) = ((x / 4 * 4 + 2) as f64, (y / 4 * 4 + 2) as f64);
            let (mut color, _, _) = cur.sample(&now, &state.noise, u, v);
            if let Some(other) = &incoming {
                let (target, d, delay) = next.sample(other, &state.noise, u, v);
                let progress = ((transition - delay) / 1.6).clamp(0., 1.);
                let reach = (1. - (1. - progress).powf(2.2)) * 260.;
                let cover = smooth((reach - d) / 6.);
                let lip = if progress > 0. && progress < 1. {
                    0.22 * smooth(1. - (d - reach).abs() / 7.)
                } else {
                    0.
                };
                for i in 0..3 {
                    color[i] = (color[i] + cover * (target[i] - color[i])) * (1. + lip);
                }
            }
            c.put(x.into(), y.into(), color.map(byte));
        }
    }
}
