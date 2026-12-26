// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/Sunrise.html
// Source SHA-256: 10366cdcfa70fd2f7f3bb957668774060d4d07763622229933b2ed6f67fe351a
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
    key: "10366cdcfa70fd2f7f3bb957668774060d4d07763622229933b2ed6f67fe351a",
    title: "ORGB: Sunrise",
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
            let once = h.flag("run_once");
            self.phase += speed / 10.0 * dt;
            let p = if once {
                self.phase.min(1.0)
            } else {
                0.5 * (1.0 + self.phase.sin())
            };
            let a = (n("intensity") / 100.0 * p.powf(0.1 * n("intensity_speed"))).min(1.0);
            let b = (a + (1.0 - a) * 0.5).min(1.0);
            let ramp = sample_ramp(&[
                (0.0, h.text("color1")),
                (a, h.text("color2")),
                (b, h.text("color3")),
                (1.0, h.text("color4")),
            ]);
            let r = (n("radius") / 100.0 * 320.0 * p.powf(n("grow_speed") / 10.0)).max(1.0);
            let offset = if h.flag("motion") && !once {
                100.0 * self.phase.sin()
            } else {
                0.0
            };
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let t = ((x - 160.0).powi(2) + (y - 100.0 - offset).powi(2)).sqrt() / r;
                c.put(x, y, ramp[((t * 256.0) as usize).min(255)]);
            }
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
