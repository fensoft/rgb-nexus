// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/ZigZag.html
// Source SHA-256: 4f7e9878dff71d06d4ad2147b34386a7b3866912573914938131246ab419b3bd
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
    key: "4f7e9878dff71d06d4ad2147b34386a7b3866912573914938131246ab419b3bd",
    title: "ORGB: ZigZag",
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
            self.phase = (self.phase + 0.01 * speed * dt * 2.0) % 2.0;
            let head = self.phase.min(2.0 - self.phase);
            let [hue, s, v] = hue_space(h.text("user_color"), false);
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let p = (x * 200.0 + if x % 2.0 == 0.0 { y } else { 199.0 - y }) / 63999.0;
                let l = (1.0 - (head - p)).powi(3) * 0.5;
                let col = if p >= head {
                    [0.0; 3]
                } else if random {
                    angle_rgb((p * 360.0 - self.phase * 100.0) % 360.0 / 360.0, 1.0, l)
                } else {
                    angle_rgb(hue, s, v * l)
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
