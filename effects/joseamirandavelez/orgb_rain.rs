// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/Rain.html
// Source SHA-256: 7762133f66fc740588088db3ce2305602ac09223ad3f5f3e2fd749aee13ca687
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
    key: "7762133f66fc740588088db3ce2305602ac09223ad3f5f3e2fd749aee13ca687",
    title: "ORGB: Rain",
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
    drops: Vec<(f64, f64, f64, [f64; 3])>,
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
            let count = n("number_of_drops");
            let length = n("drop_length").max(1.0);
            let width = n("drop_width").max(1.0);
            for (p, _, rate, _) in &mut self.drops {
                *p += 0.5 * *rate * (speed / 10.0) * dt * 60.0;
            }
            self.drops.retain(|d| d.0 - length <= 200.0);
            let existing = self.drops.len() as f64;
            if existing < count && h.random() < 0.1 + 0.4 * (1.0 - existing / count) {
                let palette = colors(h, 5);
                let col = if random {
                    random_rgb(h)
                } else {
                    palette[(h.random() * palette.len() as f64) as usize]
                };
                self.drops.push((
                    0.0,
                    (h.random() * (321.0 - width)).floor(),
                    h.random() * 3.0 + 1.0,
                    col,
                ));
            }
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let mut out = [0; 3];
                for &(p, left, rate, col) in self.drops.iter().rev() {
                    let d = p - y;
                    let trail = (rate - 1.0) / 3.0 * length * 2.0;
                    if x >= left && x < left + width && d >= 0.0 && d <= length + trail {
                        let t = if d < 1.0 {
                            d
                        } else if d <= length {
                            1.0
                        } else {
                            (1.0 - (d - length) / trail).powi(2)
                        };
                        out = col.map(|v| byte((v * t).round()));
                        break;
                    }
                }
                c.put(x, y, out);
            }
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
