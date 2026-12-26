// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/Hypnotoad.html
// Source SHA-256: a16bd610f5ac2b0211a656ef3bacb86e3bff2fe415fb7f7067c9a78c4c6db2a2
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
    key: "a16bd610f5ac2b0211a656ef3bacb86e3bff2fe415fb7f7067c9a78c4c6db2a2",
    title: "ORGB: Hypnotoad",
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
            let rate = n("animation_speed");
            self.phase += 0.1 * (rate / 10.0) * dt * 60.0;
            let cx = 320.0 * (n("center_x") / 100.0);
            let cy = 200.0 * (n("center_y") / 100.0);
            let wave = 0.1
                * rate
                * if h.text("animation_direction") == "To the Inside" {
                    1.0
                } else {
                    -1.0
                };
            let dir = if h.text("color_rotation_direction") == "Clockwise" {
                -1.0
            } else {
                1.0
            };
            let rot = 0.1 * n("color_rotation_speed") * dir;
            let fade = (11.0 - n("thickness")).max(1.0);
            let spacing = n("spacing").max(1.0);
            let rainbow = h.text("color_mode") == "Rainbow";
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let (dx, dy) = (x - cx, y - cy);
                let r = (dx * dx + dy * dy).sqrt();
                let brightness = (((wave * r / spacing + self.phase).cos() + 1.0) * 0.5).powf(fade);
                let col = if rainbow && brightness > 0.001 {
                    let hue =
                        (dy.atan2(dx) * 180.0 / PI * dir + r * 0.5 + self.phase * rot) % 360.0;
                    angle_rgb(
                        (hue + 360.0) % 360.0 / 360.0,
                        1.0,
                        brightness * 50.0 / 100.0,
                    )
                    .map(byte)
                } else {
                    [0; 3]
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
