// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/NoiseMap.html
// Source SHA-256: 30b980465f46acec0e36869515d3acfb64127787c3a27ffda8dec43ecbad8123
// Kernel SHA-256: e3164c96e8166a7f812cea4e114a5ea7e7513133deeebe90b32cd935def82e13  orgb/math.rs
#![allow(
    dead_code,
    unused_imports,
    unused_variables,
    unused_mut,
    unused_parens,
    non_snake_case
)]
use super::*;
pub(super) const INFO: Info = Info {
    key: "30b980465f46acec0e36869515d3acfb64127787c3a27ffda8dec43ecbad8123",
    title: "ORGB: Noise Map",
    audio: false,
    taps: false,
    dense: true,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

const DENSE: bool = true;

light_kernel!("orgb/math.rs");

#[derive(Default, Clone)]
struct Kernel {
    last: f64,
    phase: f64,
    permutation: Vec<usize>,
    ramp: Vec<[u8; 3]>,
}
impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        use std::f64::consts::{PI, TAU};
        let now = h.time;
        let dt = if self.last == 0.0 {
            0.016
        } else {
            (now - self.last) / 1000.0
        };
        self.last = now;
        if dt <= 0.0 {
            return;
        }
        let n = |key: &str| h.num(key);
        let random = h.flag("random_colors");
        let speed = n("speed");
        {
            let mode = h.text("colors_mode");
            if self.permutation.is_empty() {
                self.permutation = (0..256).collect();
                for i in (1..256).rev() {
                    self.permutation
                        .swap(i, (h.random() * (i + 1) as f64) as usize);
                }
                if mode == "Custom Gradient" {
                    let [a, b, c, d] = ["color1", "color2", "color3", "color4"].map(|k| h.text(k));
                    self.ramp = sample_ramp(&[(0.0, a), (1.0 / 3.0, b), (2.0 / 3.0, c), (1.0, d)]);
                }
            }
            self.phase += speed / 50.0 * dt;
            let motion = n("motion_speed") / 10.0 * self.phase;
            let (dx, dy) = match h.text("motion") {
                "Up" => (0.0, motion),
                "Down" => (0.0, -motion),
                "Left" => (motion, 0.0),
                "Right" => (-motion, 0.0),
                _ => (0.0, 0.0),
            };
            let [freq, amp, lac, persistence] =
                ["frequency", "amplitude", "lacunarity", "persistence"].map(|k| n(k) / 10000.0);
            let octaves = n("octaves").max(1.0).ceil() as usize;
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let coord = [x / 50.0 + dx, y / 50.0 + dy, self.phase];
                let (mut value, mut f, mut a) = (0.0, freq, amp);
                for _ in 0..octaves {
                    value += simplex(&self.permutation, coord.map(|v| v * f)) * a;
                    f *= lac;
                    a *= persistence;
                }
                let t = ((1.0 + value) * 0.5).clamp(0.0, 1.0);
                let col = match mode {
                    "Custom Gradient" => self.ramp[((t * 256.0) as usize).min(255)],
                    "Rainbow" => angle_rgb(360.0 * t / 360.0, 1.0, 0.5).map(byte),
                    "Inverse Rainbow" => angle_rgb((360.0 - 360.0 * t) / 360.0, 1.0, 0.5).map(byte),
                    _ => [0; 3],
                };
                c.put(x, y, col);
            }
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
