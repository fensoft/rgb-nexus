// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/FractalMotion.html
// Source SHA-256: 51b9d202642c898f98bcbc3494ad9d4e1bcd64ba00524c2ef960fcd8b7a39e32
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
    key: "51b9d202642c898f98bcbc3494ad9d4e1bcd64ba00524c2ef960fcd8b7a39e32",
    title: "ORGB: Fractal Motion",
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
    blend: f64,
    pair: Option<[[f64; 3]; 2]>,
}
impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        use std::f64::consts::{PI, TAU};
        let now = h.time;
        let dt = (now - self.last) / 1000.0;
        self.last = now;
        let n = |key: &str| h.num(key);
        let random = h.flag("random_colors");
        let speed = n("speed");
        {
            let delta = speed / 50.0 * dt;
            self.phase += 0.1 * delta;
            let bg = hex(h.text("background_color"));
            let fg = if random {
                let pair = self
                    .pair
                    .get_or_insert_with(|| [random_rgb(h), random_rgb(h)]);
                self.blend += 0.005 * delta;
                if self.blend >= 1.0 {
                    *pair = [pair[1], random_rgb(h)];
                    self.blend %= 1.0;
                }
                mix(pair[0], pair[1], self.blend)
            } else {
                hex(h.text("user_color"))
            };
            let m = [
                "m1", "m2", "m3", "m4", "m5", "m6", "m7", "m8", "m9", "m10", "m11", "m12",
            ]
            .map(|k| n(k) * 0.01);
            let t = -self.phase * (speed / 100.0);
            let amp = 0.1 * (n("amplitude") * 0.01) * m[11];
            let f = n("frequency") / 10000.0;
            let thickness = n("thickness").max(1.0);
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let a = x * f;
                let mut wave = a.sin() + (a * m[0] + t).sin() * m[1];
                for i in [2, 5, 8] {
                    wave += (a * m[i] + t * m[i + 1]).sin() * m[i + 2];
                }
                let dist = ((1.0 + wave * amp) * 100.0 - y).abs();
                c.put(
                    x,
                    y,
                    mix(bg, fg, 1.0 - dist / thickness).map(|v| byte(v.round())),
                );
            }
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
