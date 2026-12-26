// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/ColorWheel.html
// Source SHA-256: 5f7cf3d67fc41580e964de818cc76b6b9f2143fff1b151ee8af3bd42a5d44cc1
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
    key: "5f7cf3d67fc41580e964de818cc76b6b9f2143fff1b151ee8af3bd42a5d44cc1",
    title: "ORGB: Color Wheel",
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
            self.phase = (self.phase + speed * dt) % 360.0;
            let sign = if h.text("direction") == "Clockwise" {
                1.0
            } else {
                -1.0
            };
            let cx = 320.0 * (n("x_position") / 100.0);
            let cy = 200.0 * (n("y_position") / 100.0);
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let angle = (y - cy).atan2(x - cx) * 180.0 / PI + 180.0;
                let hue = self.phase + sign * angle;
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
