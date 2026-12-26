// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/Lightning.html
// Source SHA-256: 63fcb947f96c6301b83532b38acc6c3e72dc6d29c2fe4b39a024413552bfbc86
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
    key: "63fcb947f96c6301b83532b38acc6c3e72dc6d29c2fe4b39a024413552bfbc86",
    title: "ORGB: Lightning",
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
    strikes: Vec<[f64; 3]>,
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
            let whole = h.text("lightning_mode") == "Whole Zone";
            let count = h.points.len();
            if self.strikes.len() != 64000 {
                self.strikes.clear();
                self.strikes.resize(count, [0.0; 3]);
            }
            let [hue, sat, _] = hue_space(h.text("user_color"), true);
            let chance = speed / 100.0 * dt * 10.0 * if whole { 1.0 } else { 0.1 };
            let fade = 0.5_f64.powf(dt * (n("decay") / 2.0));
            for state in self.strikes.iter_mut().take(if whole { 1 } else { count }) {
                if state[2] <= 1.0 && h.random() < chance {
                    *state = if random {
                        [h.random(), 1.0, 100.0]
                    } else {
                        [hue, sat, 100.0]
                    };
                } else {
                    state[2] *= fade;
                }
            }
            for &[x, y] in h.points {
                let i = if whole {
                    0
                } else {
                    y as usize * 320 + x as usize
                };
                let [hue, s, l] = self.strikes.get(i).copied().unwrap_or_default();
                c.put(x.into(), y.into(), angle_rgb(hue, s, l / 100.0).map(byte));
            }
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
