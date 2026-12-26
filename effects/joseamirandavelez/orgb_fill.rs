// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/Fill.html
// Source SHA-256: 4dfa86828c166aee3d81b1a574737e9ee3980bf9298937900ec72d6e56b36f1b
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
    key: "4dfa86828c166aee3d81b1a574737e9ee3980bf9298937900ec72d6e56b36f1b",
    title: "ORGB: Fill",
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
    color: Option<[f64; 3]>,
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
            let select = || {
                if random {
                    random_rgb(h)
                } else {
                    hex(h.text("user_color"))
                }
            };
            let active = self.color.get_or_insert_with(select);
            let old = self.phase;
            self.phase = (self.phase + speed / 10.0 * dt * 2.0) % 2.0;
            if self.phase < old {
                *active = select();
            }
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let t = if self.phase < 1.0 {
                    (self.phase * 320.0 - x).clamp(0.0, 1.0)
                } else {
                    1.0 - self.phase.fract()
                };
                c.put(x, y, active.map(|v| byte((v * t).round())));
            }
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
