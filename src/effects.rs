use super::{Frame, CELLS};
use std::f32::consts::TAU;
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
pub static EFFECTS: &[Effect] = &[
    Effect {
        id: "rainbow",
        pixel: |Point { x, t, .. }| hsv(x - t / 8., 1.),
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
];
