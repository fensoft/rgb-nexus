// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/Comet.html
// Source SHA-256: e8c8d16e5b8c83c18f16d0f588416db1c1094285fe3da6c2447f0c179ebaed80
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
    key: "e8c8d16e5b8c83c18f16d0f588416db1c1094285fe3da6c2447f0c179ebaed80",
    title: "ORGB: Comet",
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
            self.phase += 5.0 * speed * dt;
            let size = (n("comet_size") / 100.0 * 320.0).max(1.0);
            let head = self.phase * 1.5 % (320.0 + size);
            let [hue, s, v] = hue_space(h.text("user_color"), false);
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let f = 1.0 - (head - x) / size;
                let col = if x < head - size || x > head {
                    [0.0; 3]
                } else if random {
                    angle_rgb(
                        (self.phase * 50.0 + f * 180.0) % 360.0 / 360.0,
                        f.powf(0.2),
                        f.powi(3) * 0.5,
                    )
                } else {
                    angle_rgb(hue, f.powf(0.2) * s, f.powi(3) * v * 0.5)
                };
                c.put(x, y, col.map(byte));
            }
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
