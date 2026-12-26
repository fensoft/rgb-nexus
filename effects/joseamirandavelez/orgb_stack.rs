// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/Stack.html
// Source SHA-256: 86d723b8f0f49be7f3e05ae6d221bcd9c3a43e9ec9fb494d676d9b7ed08b770e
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
    key: "86d723b8f0f49be7f3e05ae6d221bcd9c3a43e9ec9fb494d676d9b7ed08b770e",
    title: "ORGB: Stack",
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
    wall: f64,
    color: Option<[f64; 3]>,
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
            let horizontal = h.text("direction") == "Horizontal";
            let size = if horizontal { 320.0 } else { 200.0 };
            let choose = || {
                if random {
                    random_rgb(h)
                } else {
                    hex(h.text("user_color"))
                }
            };
            if self.color.is_none() {
                self.wall = size;
            }
            let col = self.color.get_or_insert_with(choose);
            self.phase += speed / 50.0 * dt;
            if self.phase >= 1.0 {
                self.wall -= self.phase.floor();
                self.phase %= 1.0;
                if self.wall <= 0.0 {
                    self.wall = size;
                    self.phase = 0.0;
                }
                if random {
                    *col = choose();
                }
            }
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let i = if horizontal { x } else { y };
                let d = self.wall - self.phase - i;
                let f = if i >= self.wall {
                    1.0
                } else if d.abs() >= 1.0 {
                    0.0
                } else if d > 0.0 {
                    d
                } else {
                    1.0 + d
                };
                c.put(x, y, col.map(|v| byte((v * f).round())));
            }
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
