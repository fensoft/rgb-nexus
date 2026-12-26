// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/RandomSpin.html
// Source SHA-256: a55878361b3c5acb993cd24995349e1b717f3e346913d48590b02ad72e09a7ec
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
    key: "a55878361b3c5acb993cd24995349e1b717f3e346913d48590b02ad72e09a7ec",
    title: "ORGB: Random Spin",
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
    ramp: Vec<[u8; 3]>,
    spinning: bool,
    next: f64,
    offset: f64,
    rate: f64,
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
            if self.ramp.is_empty() {
                let (a, b) = (h.text("color1"), h.text("color2"));
                self.ramp = sample_ramp(&[
                    (0.0, a),
                    (0.15, a),
                    (0.25, b),
                    (0.35, a),
                    (0.5, a),
                    (0.65, a),
                    (0.75, b),
                    (0.85, a),
                    (1.0, a),
                ]);
            }
            self.phase += 0.01 * speed * dt;
            if self.next < self.phase {
                self.spinning = !self.spinning;
                self.next = self.phase + (1.0 + h.random() * if self.spinning { 2.5 } else { 0.5 });
                self.rate = (h.random() * 4.0 + 1.0) * if h.random() < 0.5 { -1.0 } else { 1.0 };
            }
            if self.spinning {
                self.offset += self.rate * 0.01 * speed * dt;
            }
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let t = ((x / 320.0 + self.offset) % 1.0 + 1.0) % 1.0;
                c.put(x, y, self.ramp[(t * 256.0) as usize]);
            }
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
