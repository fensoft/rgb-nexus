// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/Bloom.html
// Source SHA-256: ed3aeab2dc7f29690bfebe0fcf1f313d49cd44ed676159d0d7b84d306ff092d7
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
    key: "ed3aeab2dc7f29690bfebe0fcf1f313d49cd44ed676159d0d7b84d306ff092d7",
    title: "ORGB: Bloom",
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
    flowers: Vec<(f64, f64)>,
    started: bool,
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
            let count = h.points.len();
            let spawn = || (h.random() * 360.0, h.random() + 1.0);
            if !self.started {
                self.flowers.resize_with(count, spawn);
                self.started = true;
            }
            if self.flowers.len() != 64000 {
                self.flowers.clear();
                self.flowers.resize_with(count, spawn);
            }
            let change = speed / 10.0 * dt;
            let sat = n("saturation") / 2.55;
            for (hue, rate) in &mut self.flowers {
                *hue = (*hue + change * *rate) % 360.0;
            }
            for &[x, y] in h.points {
                let i = y as usize * 320 + x as usize;
                let rgb = self
                    .flowers
                    .get(i)
                    .map_or([0; 3], |&(angle, _)| hsl_digits(angle, sat, 50.0));
                c.put(x.into(), y.into(), rgb);
            }
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
