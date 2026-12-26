// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/GradientWave.html
// Source SHA-256: 46f25b2baf99e634cacd541fe5bb18aebd0da1af270550650a139137e3f6219b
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
    key: "46f25b2baf99e634cacd541fe5bb18aebd0da1af270550650a139137e3f6219b",
    title: "ORGB: Gradient Wave",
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
    pair: Option<[[f64; 3]; 2]>,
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
            let pair = self.pair.get_or_insert_with(|| {
                ["color1", "color2"].map(|k| {
                    if random {
                        random_rgb(h)
                    } else {
                        hex(h.text(k))
                    }
                })
            });
            self.phase += 32.0 * (speed / 10.0) * dt;
            if self.phase >= 640.0 {
                self.phase %= 640.0;
                if random {
                    *pair = [random_rgb(h), random_rgb(h)];
                }
            }
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let p = (x + self.phase) % 640.0;
                let t = if p < 320.0 {
                    p / 320.0
                } else {
                    1.0 - (p - 320.0) / 320.0
                };
                c.put(x, y, mix(pair[0], pair[1], t).map(|v| byte(v.round())));
            }
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
