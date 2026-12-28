pub mod compiled;
mod math;
use super::{Frame, CELLS};
use std::f32::consts::TAU;
#[cfg(test)]
mod tests;

pub struct Point {
    pub x: f32,
    pub y: f32,
    pub t: f32,
    pub s: f32,
    pub n: f32,
    pub col: f32,
    pub a: f32,
    pub r: f32,
    pub u: f32,
    pub v: f32,
    pub d: f32,
}
pub struct Effect {
    pub id: &'static str,
    pub pixel: fn(Point) -> [u8; 3],
}
impl Effect {
    pub fn render(&self, t: f32) -> Frame {
        self.render_layout(t, &[(0, 0); 87])
    }
    pub fn render_layout(&self, t: f32, offsets: &[(i32, i32); 87]) -> Frame {
        std::array::from_fn(|i| {
            let col = (CELLS[i] % 22) as f32 + offsets[i].0 as f32 / 45.;
            let x = (col - 1.) / 16.;
            let y = ((CELLS[i] / 22) as f32 + offsets[i].1 as f32 / 40.) / 5.;
            self.at(t, i, x, y)
        })
    }
    pub fn at(&self, t: f32, i: usize, x: f32, y: f32) -> [u8; 3] {
        let col = x * 16. + 1.;
        let u = x * 2. - 1.;
        let v = y - 0.5;
        (self.pixel)(Point {
            x,
            y,
            t,
            s: i as f32 / 87.,
            n: hash(i as f32),
            col,
            a: v.atan2(u) / TAU,
            r: u.hypot(v),
            u,
            v,
            d: u.abs() + v.abs(),
        })
    }
}
fn wrap(x: f32) -> f32 {
    x.rem_euclid(1.)
}
fn w(x: f32) -> f32 {
    0.5 + 0.5 * (TAU * x).sin()
}
fn pulse(x: f32, p: f32) -> f32 {
    w(x + 0.25).powf(p)
}
fn glow(x: f32, k: f32) -> f32 {
    (-x.abs() * k).exp()
}
fn tail(x: f32, k: f32) -> f32 {
    glow(wrap(x), k)
}
fn hash(x: f32) -> f32 {
    wrap(((x + 1.) * 12.9898).sin() * 43758.54)
}
fn hsv(h: f32, b: f32) -> [u8; 3] {
    [0., 4., 2.].map(|offset| {
        let c = ((wrap(h) * 6. + offset).rem_euclid(6.) - 3.).abs() - 1.;
        (255. * b.clamp(0., 1.) * (0.045 + 0.955 * c.clamp(0., 1.))).round() as u8
    })
}
fn mix(a: [u8; 3], b: [u8; 3], weight: f32) -> [u8; 3] {
    let f = weight.clamp(0., 1.);
    std::array::from_fn(|i| (a[i] as f32 * (1. - f) + b[i] as f32 * f).round() as u8)
}

// Soft shoulders keep narrow shapes visible between widely spaced keys.
fn beam(distance: f32, width: f32) -> f32 {
    1. / (1. + (distance / width).powi(2))
}

fn stripes(phase: f32, width: f32) -> f32 {
    beam(phase - phase.round(), width)
}

/// Native presets introduced together, in persisted catalog order.
pub const NEW_EFFECTS: std::ops::Range<usize> = 72..102;

pub static EFFECTS: &[Effect] = &[
    Effect {
        id: compiled::native_rainbow::INFO.id,
        pixel: compiled::native_rainbow::legacy,
    },
    Effect {
        id: "breath",
        pixel: |Point { t, .. }| hsv(t / 25., 0.08 + 0.92 * w(t / 4.)),
    },
    Effect {
        id: "wipe",
        pixel: |Point { x, t, .. }| hsv(0.52 + (x - t / 4.).floor() * 0.3, 0.85),
    },
    Effect {
        id: "chase",
        pixel: |Point { t, s, .. }| hsv(s, pulse(s * 8. - t, 6.)),
    },
    Effect {
        id: "scanner",
        pixel: |Point { x, t, .. }| hsv(0.98, glow(x - w(t / 3.), 12.)),
    },
    Effect {
        id: "dual-scan",
        pixel: |Point { x, t, .. }| hsv(x * 0.6, glow((x - 0.5).abs() - 0.5 * w(t / 3.), 16.)),
    },
    Effect {
        id: "meteor",
        pixel: |Point { t, s, .. }| hsv(0.55 + 0.1 * s, tail(t / 3. - s, 9.)),
    },
    Effect {
        id: "theater",
        pixel: |Point { t, s, .. }| hsv((s * 87. / 3.).floor() / 9., pulse(s * 29. - t, 4.)),
    },
    Effect {
        id: "heartbeat",
        pixel: |Point { t, .. }| {
            hsv(
                0.97,
                0.05 + 0.9 * pulse(t - 0.25, 16.) + 0.55 * pulse(t - 0.47, 25.),
            )
        },
    },
    Effect {
        id: "twinkle",
        pixel: |Point { t, n, .. }| hsv(n, pulse(n + t * (0.15 + 0.3 * n), 12.)),
    },
    Effect {
        id: "sparkle",
        pixel: |Point { t, n, .. }| hsv(0.48, 0.08 + 0.92 * pulse(n * 7. + t * 0.9, 60.)),
    },
    Effect {
        id: "running",
        pixel: |Point { x, t, s, .. }| hsv(0.05 + 0.1 * x, w(s * 6. - t)),
    },
    Effect {
        id: "bouncer",
        pixel: |Point { x, y, t, .. }| {
            hsv(
                0.11,
                glow(y - (1. - (2. * wrap(t * 0.7 + x * 0.2) - 1.).powi(2)), 7.),
            )
        },
    },
    Effect {
        id: "fire",
        pixel: |Point { y, t, n, .. }| {
            hsv(0.02 + 0.1 * y * n, y * 0.85 + 0.35 * w(3. * t + n) - 0.12)
        },
    },
    Effect {
        id: "candle",
        pixel: |Point { t, n, .. }| {
            hsv(
                0.065 + 0.025 * w(t * 2.),
                0.6 + 0.25 * w(t * 1.7) + 0.13 * w(t * 4.9 + n * 0.1),
            )
        },
    },
    Effect {
        id: "confetti",
        pixel: |Point { t, n, .. }| hsv(n + (t + n).floor() * 0.37, tail(t + n, 5.)),
    },
    Effect {
        id: "traffic",
        pixel: |Point { x, t, .. }| {
            hsv(
                if wrap(t / 6. + x) < 0.5 { 0.33 } else { 0.01 },
                pulse(x + t / 6., 2.) + pulse(x + t / 6. + 0.5, 2.),
            )
        },
    },
    Effect {
        id: "saw",
        pixel: |Point { x, y, t, .. }| hsv(0.7 + 0.3 * y, wrap(4. * x - t)),
    },
    Effect {
        id: "ripple",
        pixel: |Point { t, r, .. }| hsv(r - t / 3., pulse(2. * r - t, 4.)),
    },
    Effect {
        id: "rain",
        pixel: |Point { y, t, col, .. }| {
            hsv(
                0.56 + 0.08 * y,
                tail(t * (0.4 + hash(col) * 0.5) - y * 0.74 + hash(col), 6.),
            )
        },
    },
    Effect {
        id: "aurora",
        pixel: |Point { x, y, t, .. }| {
            hsv(
                0.44 + 0.32 * x + 0.06 * w(y + t / 5.),
                0.13 + 0.87 * glow(y - 0.2 - 0.6 * w(x + t / 6.), 3.),
            )
        },
    },
    Effect {
        id: "plasma",
        pixel: |Point { x, y, t, r, .. }| hsv(w(x + t / 5.) + w(y - t / 7.) + w(r - t / 4.), 0.8),
    },
    Effect {
        id: "vortex",
        pixel: |Point { t, a, r, .. }| hsv(a + r - t / 5., pulse(3. * a + 2. * r - t / 2., 2.)),
    },
    Effect {
        id: "radar",
        pixel: |Point { t, a, r, .. }| hsv(0.33, tail(t / 3. - a, 5.) * (1. - r * 0.5)),
    },
    Effect {
        id: "iris",
        pixel: |Point { t, a, r, .. }| hsv(a, glow(r - 0.8 * w(t / 5.), 9.)),
    },
    Effect {
        id: "petals",
        pixel: |Point { t, a, r, .. }| {
            hsv(
                0.83 + 0.14 * w(5. * a),
                glow(r - 0.2 - 0.6 * w(5. * a - t / 3.), 6.),
            )
        },
    },
    Effect {
        id: "sunburst",
        pixel: |Point { t, a, r, .. }| hsv(0.03 + 0.12 * r, w(9. * a + t / 5.) * (1. - r * 0.8)),
    },
    Effect {
        id: "tunnel",
        pixel: |Point { t, a, r, .. }| hsv(0.62 + 0.2 * a, pulse(0.6 / (r + 0.15) + t / 2., 3.)),
    },
    Effect {
        id: "eclipse",
        pixel: |Point { x, y, t, .. }| {
            hsv(
                0.07,
                glow(((x - w(t / 6.)) * 2.).hypot(y - 0.5) - 0.38, 12.),
            )
        },
    },
    Effect {
        id: "compass",
        pixel: |Point { t, a, r, .. }| hsv(a + t / 6., pulse(4. * a - t / 2., 5.) * r),
    },
    Effect {
        id: "diamond",
        pixel: |Point { t, d, .. }| hsv(0.52 + d * 0.2, pulse(d * 2. - t / 2., 5.)),
    },
    Effect {
        id: "boxes",
        pixel: |Point { x, t, u, v, .. }| hsv(0.9 - x * 0.3, w(3. * u.abs().max(v.abs()) + t / 2.)),
    },
    Effect {
        id: "hourglass",
        pixel: |Point { y, t, u, v, .. }| {
            hsv(0.09, glow(u.abs() - v.abs(), 7.) * tail(t / 2. - y, 2.))
        },
    },
    Effect {
        id: "pinwheel",
        pixel: |Point { t, a, r, .. }| {
            hsv(wrap(6. * a + t / 2.).round() * 0.4 + t / 12., 0.3 + 0.7 * r)
        },
    },
    Effect {
        id: "spiral-stairs",
        pixel: |Point { t, a, r, .. }| {
            hsv(
                (a * 8.).floor() / 8.,
                tail(r * 2. - (a * 8.).floor() / 8. - t / 2., 3.),
            )
        },
    },
    Effect {
        id: "sonar",
        pixel: |Point { t, r, .. }| {
            hsv(
                0.45,
                pulse(r - t / 4., 15.) + pulse(r - t / 4. + 0.2, 20.) * 0.4,
            )
        },
    },
    Effect {
        id: "orbit",
        pixel: |Point { x, y, t, .. }| {
            hsv(
                t / 6.,
                glow((x - w(t / 5.)).hypot(y - w(t / 5. + 0.25)), 4.),
            )
        },
    },
    Effect {
        id: "binary-stars",
        pixel: |Point { x, t, r, u, v, .. }| {
            hsv(
                0.13 + 0.5 * x,
                glow((u * w(t / 5.) - v).abs(), 6.) * glow(r - 0.6, 4.),
            )
        },
    },
    Effect {
        id: "kaleidoscope",
        pixel: |Point { t, a, r, .. }| hsv(w(6. * a) * r + t / 9., w(4. * r + w(6. * a + t / 5.))),
    },
    Effect {
        id: "shockwave",
        pixel: |Point { t, r, .. }| {
            hsv(
                0.95 + 0.2 * r,
                glow(r - wrap(t / 2.) * 1.3, 6.) * (1. - wrap(t / 2.)),
            )
        },
    },
    Effect {
        id: "matrix",
        pixel: |Point { y, t, n, col, .. }| {
            hsv(
                0.32 + 0.06 * n,
                tail(t / 2. + hash(col) - y / 2., 9.) * (0.3 + 0.7 * n),
            )
        },
    },
    Effect {
        id: "snow",
        pixel: |Point { y, t, n, col, .. }| {
            hsv(
                0.55 + 0.11 * n,
                pulse(y * 0.7 - t * 0.22 + hash(col + (t * 0.4).floor()), 18.),
            )
        },
    },
    Effect {
        id: "embers",
        pixel: |Point { y, t, n, col, .. }| {
            hsv(
                0.12 * (1. - y),
                tail(y * 0.8 + t * 0.35 + hash(col), 7.) * n,
            )
        },
    },
    Effect {
        id: "lava",
        pixel: |Point { x, y, t, .. }| {
            hsv(
                0.98 + 0.15 * w(x * 2. + t / 6. + y),
                w(y + x + w(x - t / 8.) + t / 7.),
            )
        },
    },
    Effect {
        id: "ocean",
        pixel: |Point { x, y, t, .. }| {
            hsv(
                0.49 + 0.14 * y,
                0.2 + 0.8 * w(y * 2. + w(x - t / 4.) * 0.5 + t / 6.),
            )
        },
    },
    Effect {
        id: "lightning",
        pixel: |Point { x, y, t, .. }| {
            hsv(
                0.61,
                glow(x - hash(t.floor()) - 0.14 * w(y + t.floor()), 13.) * tail(t, 7.),
            )
        },
    },
    Effect {
        id: "dunes",
        pixel: |Point { x, y, t, .. }| {
            hsv(
                0.04 + 0.09 * y,
                0.1 + 0.9 * w(2. * y + 0.35 * w(x + t / 9.) + x),
            )
        },
    },
    Effect {
        id: "forest",
        pixel: |Point { y, t, col, .. }| {
            hsv(
                0.22 + 0.16 * hash(col),
                0.15 + 0.85 * w(t / 6. + hash(col) * 0.3 + y * 0.25) * y,
            )
        },
    },
    Effect {
        id: "fireflies",
        pixel: |Point { t, n, .. }| {
            hsv(
                0.17 + 0.09 * n,
                pulse(n * 3. + t * 0.27, 8.) * w(n + t / 2.),
            )
        },
    },
    Effect {
        id: "waterfall",
        pixel: |Point { x, y, t, .. }| hsv(0.51 + 0.06 * w(x), wrap(y - t * 0.7 + w(3. * x) * 0.2)),
    },
    Effect {
        id: "tide",
        pixel: |Point { y, t, .. }| {
            hsv(
                0.58 - 0.12 * y,
                (0.5 + 4. * (y - w(t / 6.) * 0.8 - 0.1)).clamp(0., 1.),
            )
        },
    },
    Effect {
        id: "sunrise",
        pixel: |Point { y, t, .. }| {
            hsv(
                0.98 + 0.18 * y + 0.16 * w(t / 12.),
                glow(y - w(t / 12.), 2.),
            )
        },
    },
    Effect {
        id: "nebula",
        pixel: |Point { x, y, t, n, r, .. }| {
            hsv(
                0.7 + 0.27 * w(x + y + t / 9.),
                0.15 + 0.65 * w(r + w(x - t / 6.) + y) + 0.2 * n,
            )
        },
    },
    Effect {
        id: "whirlpool",
        pixel: |Point { t, a, r, .. }| hsv(0.52 + 0.08 * r, w(2. * a + 3. * r * r + t / 2.)),
    },
    Effect {
        id: "bamboo",
        pixel: |Point { x, y, t, col, .. }| {
            hsv(
                0.24,
                glow(x * 5. - (x * 5.).round(), 5.) * w(y + t / 4. + hash(col)),
            )
        },
    },
    Effect {
        id: "prism",
        pixel: |Point { x, y, t, .. }| hsv(x + y * 0.3, pulse(x + y * 0.3 - t / 3., 3.)),
    },
    Effect {
        id: "braid",
        pixel: |Point { x, y, t, v, .. }| {
            hsv(
                if y > 0.5 { 0.9 } else { 0.5 },
                glow(v.abs() - (w(2. * x - t / 2.) - 0.5).abs(), 8.),
            )
        },
    },
    Effect {
        id: "weave",
        pixel: |Point { x, y, t, .. }| {
            hsv(
                0.55 + 0.32 * w(y * 2.),
                w(3. * x + t / 3.) * w(2. * y - t / 4.),
            )
        },
    },
    Effect {
        id: "checker",
        pixel: |Point { y, t, col, .. }| {
            hsv(
                0.1 + 0.5 * wrap(t / 6.),
                w((col.floor() + (y * 5.).round()) * 0.5 + t / 3.),
            )
        },
    },
    Effect {
        id: "barcode",
        pixel: |Point { t, col, .. }| hsv(hash(col), w(hash(col) * t / 2. + hash(col))),
    },
    Effect {
        id: "zipper",
        pixel: |Point { x, y, t, v, .. }| {
            hsv(0.85 + 0.2 * y, glow(x - wrap(t / 3.) - v.abs() * 0.25, 9.))
        },
    },
    Effect {
        id: "pendulum",
        pixel: |Point { y, t, u, .. }| hsv(0.08, glow(u - (y + 0.1) * (2. * w(t / 3.) - 1.), 10.)),
    },
    Effect {
        id: "equalizer",
        pixel: |Point { y, t, col, .. }| {
            hsv(
                0.34 * y,
                (0.5 + 5. * (y - w(hash(col) + t * 0.7) * 0.8 - 0.1)).clamp(0., 1.),
            )
        },
    },
    Effect {
        id: "lissajous",
        pixel: |Point { x, y, t, .. }| hsv(t / 7., glow((x - w(t / 3.)).hypot(y - w(t / 2.)), 5.)),
    },
    Effect {
        id: "helix",
        pixel: |Point { x, y, t, .. }| {
            hsv(
                0.5 + 0.45 * w(x + t / 2.),
                glow(y - w(x + t / 2.), 8.) + glow(y - w(x + t / 2. + 0.5), 8.),
            )
        },
    },
    Effect {
        id: "moire",
        pixel: |Point { x, t, r, u, v, .. }| {
            hsv(
                0.58 + 0.22 * w(x + t / 4.),
                w(4. * r) * w(4. * (u + w(t / 5.)).hypot(v)),
            )
        },
    },
    Effect {
        id: "circuit",
        pixel: |Point { x, y, t, s, .. }| {
            hsv(
                0.47,
                pulse(s * 5. - t / 3., 9.) + pulse(y + x - t / 5., 8.) * 0.5,
            )
        },
    },
    Effect {
        id: "typewriter",
        pixel: |Point { t, s, .. }| hsv(s, glow(s - wrap(t / 5.), 60.)),
    },
    Effect {
        id: "curtain",
        pixel: |Point { x, y, t, u, .. }| {
            hsv(0.78 + 0.12 * x, glow(u.abs() - w(t / 5.) - y * 0.18, 6.))
        },
    },
    Effect {
        id: "split",
        pixel: |Point { t, u, .. }| {
            hsv(if u > 0. { 0.56 } else { 0.99 }, tail(t / 2. - u.abs(), 4.))
        },
    },
    Effect {
        id: "hour-wheel",
        pixel: |Point { t, a, .. }| {
            hsv(
                (a * 12.).floor() / 12.,
                tail(t / 12. - (a * 12.).floor() / 12., 3.),
            )
        },
    },
    Effect {
        id: "origami",
        pixel: |Point { t, u, v, d, .. }| hsv(w(d + t / 8.), w(u * v * 4. + t / 4.)),
    },
    // Natural light and water
    Effect {
        id: "koi",
        pixel: |Point { t, u, v, .. }| {
            let fish = |phase| {
                let dx = u - 1.5 * (w(phase) - 0.5);
                let dy = v - 0.5 * (w(phase + 0.25 + 0.15 * dx) - 0.5);
                beam((dx * 0.55).hypot(dy), 0.15)
            };
            let pond = hsv(0.52, 0.12 + 0.16 * w(u + v + t / 5.));
            let red = mix(pond, [255, 58, 9], fish(t / 7.));
            mix(red, [255, 215, 136], fish(t / 7. + 0.5))
        },
    },
    Effect {
        id: "stained-glass",
        pixel: |Point { x, y, t, .. }| {
            let a = 5. * x + 1.6 * y + 0.3;
            let b = 4. * x - 2. * y + 0.2;
            let tile = hash(a.floor() + b.floor() * 17.);
            let seam = stripes(a, 0.06).max(stripes(b, 0.06));
            hsv(tile, (1. - 0.9 * seam) * (0.32 + 0.68 * w(tile + t / 5.)))
        },
    },
    Effect {
        id: "polar-night",
        pixel: |Point { x, y, t, n, .. }| {
            let fold = w(1.6 * x + 0.22 * w(x - t / 7.) + t / 10.);
            let veil = beam(y - 0.22 - 0.52 * fold, 0.2) * (0.65 + 0.35 * w(6. * x - t / 4.));
            let sky = mix([16, 5, 65], [26, 255, 169], veil);
            mix(sky, [182, 198, 255], n.powi(9) * w(n * 7. + t / 3.))
        },
    },
    Effect {
        id: "firestorm",
        pixel: |Point { x, y, t, .. }| {
            let wind = x - 0.35 * y + 0.12 * w(1.7 * y + t / 3.);
            let heat = 0.46 * y + 0.54 * w(3. * wind - t / 2.) + 0.24 * w(7. * wind + y + t / 4.);
            mix(hsv(0.005, heat), [255, 218, 27], 2.8 * (heat - 0.62))
        },
    },
    Effect {
        id: "blue-hour",
        pixel: |Point { u, v, t, .. }| {
            let lake = v.max(0.);
            let ripples = lake * (w(4. * v - t / 2. + u) - 0.5);
            let dx = u + ripples - 0.62 * (w(t / 9.) * 2. - 1.);
            let dusk = mix([8, 8, 68], [88, 55, 181], beam(v, 0.18));
            mix(
                dusk,
                [255, 147, 78],
                beam(dx.hypot(v.min(0.) + 0.06), 0.24) * (1. - lake),
            )
        },
    },
    Effect {
        id: "lily-pond",
        pixel: |Point { u, v, t, .. }| {
            let l = (u + 0.56).hypot(v - 0.18);
            let r = (u - 0.45).hypot(v + 0.15);
            let waves = stripes(1.65 * l - t / 3., 0.14).max(stripes(2. * r - t / 4., 0.12));
            let leaves = hsv(0.38 + v * 0.08, 0.09 + 0.75 * waves);
            mix(leaves, [255, 153, 217], beam(l.min(r), 0.14))
        },
    },
    Effect {
        id: "sunbeams",
        pixel: |Point { u, y, t, .. }| {
            let angle = (u - 0.85 * w(t / 10.) + 0.4) / (y + 0.85);
            let rays = w(2.2 * angle + t / 9.) * 0.7 + w(5. * angle - t / 7.) * 0.3;
            mix([83, 21, 6], [255, 238, 120], rays * (1.15 - 0.38 * y))
        },
    },
    Effect {
        id: "frost",
        pixel: |Point { u, v, t, .. }| {
            let crack = (u + 0.4 * v).abs() - v.abs() * 0.7;
            let ice = stripes(2.4 * crack, 0.085).max(stripes(3. * (v + 0.32 * u.abs()), 0.08));
            let front = (0.5 + 3. * (1.2 * w(t / 7.) - u.abs())).clamp(0., 1.);
            mix(
                [4, 17, 61],
                [190, 248, 255],
                ice * (0.18 + 0.82 * front) + 0.15 * front,
            )
        },
    },
    Effect {
        id: "jellyfish",
        pixel: |Point { u, y, t, .. }| {
            let height = y - 0.28 - 0.2 * w(t / 3.);
            let dx = u + 0.52 * (2. * w(t / 8.) - 1.);
            let bell = beam(dx.hypot(1.5 * height.min(0.)) - 0.38, 0.11) + 0.45 * beam(dx, 0.35);
            let arms = stripes(dx * 3. + 0.3 * w(height - t / 3.), 0.17) * beam(dx, 0.42);
            mix(
                [16, 4, 63],
                [252, 94, 242],
                bell * beam(height.max(0.), 0.14) + arms * y,
            )
        },
    },
    Effect {
        id: "heat-haze",
        pixel: |Point { x, y, t, .. }| {
            let shimmer = w(4. * x + 0.4 * w(y + t / 5.) - t / 4.);
            let air = w(2. * y + 0.56 * shimmer + t / 6.);
            mix([83, 11, 64], [255, 131, 41], air * (0.6 + 0.4 * shimmer))
        },
    },
    // Tracks and geometric patterns
    Effect {
        id: "light-rail",
        pixel: |Point { x, y, t, .. }| {
            let row = (5. * y).round();
            let outbound = row.rem_euclid(2.) == 0.;
            let phase = if outbound { x } else { -x } - t / 3. + row * 0.18;
            let cars = stripes(phase, 0.06) + 0.65 * stripes(phase + 0.15, 0.06);
            hsv(if outbound { 0.53 } else { 0.95 }, 0.08 + cars)
        },
    },
    Effect {
        id: "chevrons",
        pixel: |Point { x, v, t, .. }| {
            let phase = 2. * x + 0.92 * v.abs() - t / 2.2;
            let arrow = stripes(phase, 0.11);
            mix(
                [8, 36, 34],
                [180, 255, 22],
                arrow + 0.45 * stripes(phase + 0.23, 0.08),
            )
        },
    },
    Effect {
        id: "crossfade",
        pixel: |Point { u, v, t, .. }| {
            let border = u + 0.58 * (w(t / 6.) * 2. - 1.) + v * (w(t / 4.) - 0.5);
            let color = mix([255, 34, 111], [30, 197, 255], 0.5 + 2. * border);
            mix(color, [20, 6, 42], beam(border, 0.34))
        },
    },
    Effect {
        id: "marquee",
        pixel: |Point { col, y, t, .. }| {
            let bulb = col.round() + (5. * y).round();
            let stage = w(bulb / 4. - t / 3.);
            mix([69, 5, 12], [255, 210, 105], stage.powi(2))
        },
    },
    Effect {
        id: "slalom",
        pixel: |Point { u, y, t, .. }| {
            let gate = u + 0.22 * (2. * w(y + t / 4.) - 1.);
            let lane = stripes(1.55 * gate, 0.13);
            hsv(0.5 + 0.24 * y, 0.08 + lane * (0.55 + 0.45 * w(y - t / 2.)))
        },
    },
    Effect {
        id: "crossfire",
        pixel: |Point { x, y, t, .. }| {
            let red = stripes(x + 0.43 * y - t / 3., 0.08);
            let blue = stripes(x - 0.6 * y + t / 4., 0.09);
            let sparks = mix(hsv(0.025, red + 0.06), [36, 131, 255], blue);
            mix(sparks, [255, 242, 192], red * blue)
        },
    },
    Effect {
        id: "neon-grid",
        pixel: |Point { u, y, t, .. }| {
            let depth = 1. / (0.48 + y);
            let road = stripes(2.6 * (u + 0.2 * w(t / 7.)) * depth, 0.1);
            let bars = stripes(depth * 2. + t / 2., 0.1);
            mix(hsv(0.82, 0.13 + 0.8 * road), [27, 207, 255], bars)
        },
    },
    Effect {
        id: "steps",
        pixel: |Point { x, y, t, .. }| {
            let step = (x * 9.).floor();
            let rise = stripes(0.72 * y + step / 7. - t / 4., 0.14);
            hsv(0.02 + 0.046 * step + t / 16., 0.09 + 0.9 * rise)
        },
    },
    Effect {
        id: "light-leak",
        pixel: |Point { u, v, t, .. }| {
            let edge = (u + 0.14 * v + 0.35 * (w(t / 6.) - 0.5)).abs();
            let exposure = beam(edge - 0.95, 0.14 + 0.3 * w(t / 5.));
            let film = mix([40, 4, 32], [255, 62, 18], exposure);
            mix(
                film,
                [255, 238, 170],
                stripes(edge * 1.4 - t / 10., 0.11) * exposure,
            )
        },
    },
    Effect {
        id: "pinball",
        pixel: |Point { u, v, t, .. }| {
            let bounce = |p: f32| (wrap(p) * 2. - 1.).abs() - 0.5;
            let ball = |time| (u - 1.85 * bounce(time / 4.)).hypot(v - 0.88 * bounce(time / 2.3));
            let trail = mix([4, 20, 42], [31, 228, 163], beam(ball(t - 0.28), 0.25));
            mix(trail, [251, 255, 128], beam(ball(t), 0.22))
        },
    },
    // Celestial and optical effects
    Effect {
        id: "quasar",
        pixel: |Point { r, u, v, t, .. }| {
            let jet = beam(v + 0.42 * u * (w(t / 5.) * 2. - 1.), 0.09 + 0.1 * u.abs());
            let plasma = hsv(
                0.69 + 0.18 * jet,
                0.09 + jet * (0.3 + 0.65 * w(1.8 * r - t / 2.)),
            );
            mix(plasma, [255, 223, 251], beam(r, 0.24))
        },
    },
    Effect {
        id: "star-trails",
        pixel: |Point { a, r, t, .. }| {
            let ring = (r * 4.).round();
            let arc = w(2. * a + hash(ring) - t / (3. + ring));
            let streak = stripes(r * 4., 0.21) * (0.2 + 0.8 * arc);
            mix([15, 10, 52], [135, 217, 255], streak)
        },
    },
    Effect {
        id: "supernova",
        pixel: |Point { a, r, t, .. }| {
            let age = wrap(t / 3.6);
            let radius = r * (0.92 + 0.2 * w(7. * a + age));
            let shell = beam(radius - 1.42 * age, 0.12 + 0.12 * age);
            let fire = mix([61, 4, 21], [255, 79, 12], shell);
            let core = mix([38, 4, 32], [255, 137, 74], beam(r, 0.26));
            mix(
                core,
                mix(fire, [255, 234, 151], shell.powi(3)),
                4. * age * (1. - age),
            )
        },
    },
    Effect {
        id: "gravity",
        pixel: |Point { u, v, t, .. }| {
            let x = 0.13 + 0.64 * w(t / 6.);
            let y = 0.34 * (w(t / 4.) - 0.5);
            let field = beam((u - x).hypot(v - y), 0.32) + beam((u + x).hypot(v + y), 0.32);
            mix([8, 6, 47], [152, 64, 255], (field - 0.26) * 1.55)
        },
    },
    Effect {
        id: "eclipse-path",
        pixel: |Point { u, v, t, .. }| {
            let moon = (u + 1.8 * w(t / 8.) - 0.9).hypot(v + 0.16 * u) - 0.36;
            let sky = mix([5, 3, 21], [160, 35, 18], 3. * moon);
            mix(sky, [255, 180, 83], beam(moon, 0.1))
        },
    },
    Effect {
        id: "polar-clock",
        pixel: |Point { a, r, t, .. }| {
            let hand = if r < 0.53 {
                2. * a - t / 3.
            } else {
                3. * a + t / 5.
            };
            let tick = w(hand + 0.28 * r).powi(2);
            hsv(if r < 0.53 { 0.88 } else { 0.48 }, 0.12 + 0.86 * tick)
        },
    },
    Effect {
        id: "interference",
        pixel: |Point { u, v, t, .. }| {
            let wave = w(1.7 * u + 0.8 * v - t / 4.) - w(1.25 * u - 1.3 * v + t / 3.);
            let fringe = mix([229, 31, 157], [35, 224, 242], 0.5 + wave);
            mix([8, 3, 35], fringe, wave.abs())
        },
    },
    Effect {
        id: "silk",
        pixel: |Point { u, v, t, .. }| {
            let fold = u + 0.26 * w(v * 0.7 + u * 0.4 + t / 7.) + 0.35 * v * v;
            let shine = w(1.7 * fold - t / 6.);
            let fabric = mix([48, 3, 35], [222, 42, 114], shine);
            mix(fabric, [255, 190, 178], shine.powi(6) * w(fold + t / 5.))
        },
    },
    Effect {
        id: "kaleido-bloom",
        pixel: |Point { a, r, t, .. }| {
            let mirror = (wrap(3. * a - t / 9.) - 0.5).abs();
            let bud = w(1.4 * r + mirror * 1.4 - t / 4.);
            hsv(0.61 + 0.43 * bud + 0.35 * mirror, 0.11 + 0.89 * bud.powi(2))
        },
    },
    Effect {
        id: "honeycomb",
        pixel: |Point { u, v, t, .. }| {
            // Two offset rectangular lattices form a grid of hexagon centers.
            let hex = |offset| {
                let dx = (wrap(3. * u + offset) - 0.5).abs();
                let dy = (wrap(1.732 * v + offset) - 0.5).abs();
                dx.max(0.5 * dx + 1.5 * dy)
            };
            let edge = hex(0.).min(hex(0.5));
            let honey = w(0.75 * u + v + t / 4.);
            mix(
                [57, 14, 1],
                [255, 171, 7],
                (0.3 + 0.7 * honey) * beam(edge - 0.48, 0.14),
            )
        },
    },
    Effect {
        id: "rainbow-radial",
        pixel: |Point { r, t, .. }| hsv(r - t / 8., 1.),
    },
    Effect {
        id: "rainbow-vertical",
        pixel: |Point { y, t, .. }| hsv(y - t / 8., 1.),
    },
];
