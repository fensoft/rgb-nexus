// Rust port of https://github.com/FastLED/FastLED at aa69975f6f463b1c1287cdb22e643710f03c5714.
// Copyright (c) 2013 FastLED. MIT; see LICENSE.upstream.
// examples/Animartrix/Animartrix.ino, src/fl/fx/2d/animartrix_detail/{engine_core.h,
// core_types.h, perlin_float.h, viz/{rgb_blobs[2-5],rgb_blobs,polar_waves}.cpp.hpp}.
// Stefan Petrick, Netmindz (C++), Zach Vorhies (FastLED). Float visualizers 0–5;
// RGB framebuffer before hardware output brightness and power limiting.
use crate::compiled::{prelude::*, Parameter};

pub const INFO: EffectInfo = EffectInfo {
    id: "fastled:animartrix",
    name: "Animartrix",
    source: "FastLED",
    sha256: Some("6be5e1f38a05fb8ee90a48f31b38e3d885e234f3a0c5959875747f3332604a83"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new(
            "visualizer",
            "0–4 RGB Blobs 5–1 · 5 Polar Waves",
            "number",
            0,
            5,
            5,
        ),
        Parameter::new("timeSpeed", "Time speed (×0.1)", "number", -100, 100, 10),
    ],
    create: || Box::<Animartrix>::default(),
};

// Ken Perlin's improved noise. Upstream C port by Malcolm Kesson, Arduino
// port by Peter Chiochetti. The engine requires this permutation, not seeded noise.
const PERM: [u8; 256] = [
    151, 160, 137, 91, 90, 15, 131, 13, 201, 95, 96, 53, 194, 233, 7, 225, 140, 36, 103, 30, 69,
    142, 8, 99, 37, 240, 21, 10, 23, 190, 6, 148, 247, 120, 234, 75, 0, 26, 197, 62, 94, 252, 219,
    203, 117, 35, 11, 32, 57, 177, 33, 88, 237, 149, 56, 87, 174, 20, 125, 136, 171, 168, 68, 175,
    74, 165, 71, 134, 139, 48, 27, 166, 77, 146, 158, 231, 83, 111, 229, 122, 60, 211, 133, 230,
    220, 105, 92, 41, 55, 46, 245, 40, 244, 102, 143, 54, 65, 25, 63, 161, 1, 216, 80, 73, 209, 76,
    132, 187, 208, 89, 18, 169, 200, 196, 135, 130, 116, 188, 159, 86, 164, 100, 109, 198, 173,
    186, 3, 64, 52, 217, 226, 250, 124, 123, 5, 202, 38, 147, 118, 126, 255, 82, 85, 212, 207, 206,
    59, 227, 47, 16, 58, 17, 182, 189, 28, 42, 223, 183, 170, 213, 119, 248, 152, 2, 44, 154, 163,
    70, 221, 153, 101, 155, 167, 43, 172, 9, 129, 22, 39, 253, 19, 98, 108, 110, 79, 113, 224, 232,
    178, 185, 112, 104, 218, 246, 97, 228, 251, 34, 242, 193, 238, 210, 144, 12, 191, 179, 162,
    241, 81, 51, 145, 235, 249, 14, 239, 107, 49, 192, 214, 31, 181, 199, 106, 157, 184, 84, 204,
    176, 115, 121, 50, 45, 127, 4, 150, 254, 138, 236, 205, 93, 222, 114, 67, 29, 24, 72, 243, 141,
    128, 195, 78, 66, 215, 61, 156, 180,
];

fn perlin(x: f32, y: f32, z: f32) -> f32 {
    fn fade(t: f32) -> f32 {
        t * t * t * (t * (t * 6. - 15.) + 10.)
    }
    fn mix(a: f32, b: f32, t: f32) -> f32 {
        a + t * (b - a)
    }
    let perm = |n: i32| PERM[(n & 255) as usize] as i32;
    let [a, b, c] = [x, y, z].map(|v| v.floor() as i32);
    let [u, v, w] = [x, y, z].map(|v| v - v.floor());
    let corner = |i: i32, j: i32, k: i32| {
        let hash = perm(perm(perm(a + i) + b + j) + c + k) & 15;
        let (x, y, z) = (u - i as f32, v - j as f32, w - k as f32);
        let s = if hash < 8 { x } else { y };
        let t = match hash {
            0..=3 => y,
            12 | 14 => x,
            _ => z,
        };
        (if hash & 1 == 0 { s } else { -s }) + (if hash & 2 == 0 { t } else { -t })
    };
    let row = |j, k| mix(corner(0, j, k), corner(1, j, k), fade(u));
    let plane = |k| mix(row(0, k), row(1, k), fade(v));
    mix(plane(0), plane(1), fade(w))
}

#[derive(Default)]
struct Animartrix {
    mode: usize,
    speed: f32,
    linear: [f32; 6],
    radial: [f32; 6],
    noise_angle: [f32; 6],
}

impl Effect for Animartrix {
    fn configure_pattern(&mut self, p: &[f64], _: Option<u32>) {
        self.mode = p[0] as usize;
        self.speed = p[1] as f32 / 10.;
    }
    fn update(&mut self, ctx: &Context) {
        let master = [0.02, 0.02, 0.12, 0.12, 0.2, 0.5][self.mode];
        let time = (ctx.now_ms as f32 * self.speed).trunc() * master;
        self.linear = [0.0025, 0.0027, 0.0031, 0.0033, 0.0036, 0.0039].map(|r| time * r);
        self.radial = self.linear.map(|v| v % std::f32::consts::TAU);
        self.noise_angle = self
            .linear
            .map(|v| (std::f64::consts::PI * f64::from(1. + perlin(v, 0., 0.))) as f32);
    }
    fn render(&self, p: Point) -> Color {
        let (x, y) = (p.col as f32, p.row as f32);
        let (dx, dy) = (x - 10.5, y - 2.5);
        let r = dx.hypot(dy);
        let theta = dy.atan2(dx);
        let dist = if self.mode <= 2 {
            r + self.noise_angle[4]
        } else {
            r
        };
        let scale = match self.mode {
            0 => 0.05,
            5 => 0.15,
            _ => 0.1,
        };
        let phases = [0, 1, 2].map(|i| {
            let linear = self.linear[i];
            let (angle, offset_x, z) = if self.mode == 5 {
                (
                    (theta as f64 - r as f64 * 0.1 + self.radial[i] as f64) as f32,
                    linear,
                    dist * 1.5 - 10. * linear,
                )
            } else {
                let mut angle =
                    theta + self.radial[i] + self.noise_angle[i] + self.noise_angle[i + 3];
                if self.mode != 4 {
                    angle += self.noise_angle[i + 1];
                }
                let z = dist.sqrt() + if self.mode <= 1 { 3. } else { 0. };
                let offset = if self.mode <= 1 { 50. } else { 10. + i as f32 };
                (angle, offset * linear, [10., 100., 300.][i] + z)
            };
            // render_parameters uses integer 999/2 - 0.5 as the noise-space origin.
            let nx = (offset_x + 498.5 - angle.cos() * dist) * scale;
            let ny = (498.5 - angle.sin() * dist) * scale;
            perlin(nx, ny, z * 0.1).clamp(0., 1.) * 255.
        });
        let radius = if self.mode <= 1 { 23. } else { 6. * 0.65 };
        let radial = (radius - r) / r;
        let [a, b, c] = phases;
        let rgb = match self.mode {
            0..=2 => [
                radial * (a + c) * 0.5 * dist / 5.,
                radial * (b + a) * 0.5 * y / 15.,
                radial * (c + b) * 0.5 * x / 15.,
            ],
            3 => [a - c, b - a, c - b].map(|v| radial * v),
            _ => phases.map(|v| radial * v),
        };
        rgb.map(|v| v as u8)
    }
}

#[test]
fn six_visualizers_match_fastled_float_draw_at_1234_ms() {
    // Vectors from the upstream C++ draw methods on a 22x6 XYMap, RGB order.
    use crate::compiled::grid_points;
    let frames = [
        [[0, 0, 0], [0, 0, 0], [0, 2, 25]],
        [[255, 242, 254], [255, 93, 112], [0, 0, 0]],
        [[68, 9, 0], [0, 0, 0], [0, 0, 0]],
        [[114, 0, 0], [117, 0, 0], [0, 0, 0]],
        [[0, 0, 0], [0, 0, 51], [0, 0, 0]],
        [[145, 183, 135], [255, 255, 255], [113, 115, 62]],
    ];
    for (mode, expected) in frames.into_iter().enumerate() {
        let mut fx = Animartrix::default();
        fx.configure_pattern(&[mode as f64, 10.], None);
        fx.update(&Context {
            now_ms: 1234.,
            audio: &serde_json::Value::Null,
            clock: [0; 2],
        });
        let actual = [53, 77, 34].map(|i| fx.render(grid_points()[i]));
        assert_eq!(actual, expected, "visualizer {mode}");
    }
}
