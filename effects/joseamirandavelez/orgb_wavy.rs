// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/Wavy.html
// Source SHA-256: 4c102e2b89d7a56a7d31ee7573883e8c055545b9d4ba9afa74ea8f90c1f49e25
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
    key: "4c102e2b89d7a56a7d31ee7573883e8c055545b9d4ba9afa74ea8f90c1f49e25",
    title: "ORGB: Wavy",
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
    falling: bool,
    sine: f64,
    hue: Option<f64>,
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
            let delta = 0.01 * n("oscillation_speed") * dt * 60.0;
            self.sine += if self.falling { -delta } else { delta };
            if self.sine.abs() >= 1.0 {
                self.sine = self.sine.signum();
                self.falling = !self.falling;
            }
            self.phase = (self.phase + 0.05 * n("wave_speed") * dt * 60.0) % 320.0;
            let [a, b] = if random {
                let hue = self.hue.get_or_insert_with(|| h.random());
                *hue = (*hue + 0.1 * (n("color_change_speed") / 10.0) * dt) % 1.0;
                [*hue, (*hue + 0.5) % 1.0].map(|t| hsv_rgb(t, 1.0, 1.0).map(f64::round))
            } else {
                ["color1", "color2"].map(|k| hex(h.text(k)))
            };
            let k = n("wave_frequency") * PI * 2.0 / 320.0;
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let t = 0.5 + self.sine / 2.0 + ((x + self.phase) * k).sin() / 2.0;
                c.put(x, y, mix(a, b, t).map(|v| byte(v.round())));
            }
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
