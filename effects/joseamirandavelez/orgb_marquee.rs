// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/Marquee.html
// Source SHA-256: 4aa8581aa3e1416e49083c8fa35b34cb825c756510ffcf4c750207a92ab81fd1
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
    key: "4aa8581aa3e1416e49083c8fa35b34cb825c756510ffcf4c750207a92ab81fd1",
    title: "ORGB: Marquee",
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
    hue: f64,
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
            self.phase += speed * dt;
            let spacing = n("spacing").max(1.0);
            let on = if random {
                self.hue = (self.hue + speed * dt * 2.0) % 360.0;
                hex(&hsl(self.hue, 100.0, 50.0)).map(byte)
            } else {
                hex(h.text("user_color")).map(byte)
            };
            for &[x, y] in h.points {
                let x = x as f64;
                let lit = (x + self.phase.floor()).rem_euclid(spacing) == 0.0;
                c.put(x, y.into(), if lit { on } else { [0; 3] });
            }
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
