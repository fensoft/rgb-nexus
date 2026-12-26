// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/DoubleRotatingRainbow.html
// Source SHA-256: 7aac100e3c0ccdec34e38d0137d4496cff18581eebdcce81d7d9d3a215173dd3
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
    key: "7aac100e3c0ccdec34e38d0137d4496cff18581eebdcce81d7d9d3a215173dd3",
    title: "ORGB: Double Rotating Rainbow",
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
    started: bool,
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
            if !self.started {
                self.phase = 1000.0;
                self.started = true;
            }
            self.phase += 0.1 * speed * dt;
            let (sin, cos) = self.phase.sin_cos();
            let offset = self.phase * n("color_speed");
            let f = n("frequency");
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let hue = offset
                    + 360.0
                        * (f * (y - 100.0) * cos + (320.0 * 0.22 - (x - 160.0).abs()) * f * sin)
                        / 128.0;
                c.put(
                    x,
                    y,
                    angle_rgb((hue % 360.0 + 360.0) % 360.0 / 360.0, 1.0, 0.5).map(byte),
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
