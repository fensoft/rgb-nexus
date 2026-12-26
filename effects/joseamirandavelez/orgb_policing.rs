// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/Policing.html
// Source SHA-256: 0866ea400dfc9c3a146a9a2b8781bb41ee2242b7cb791996b7163ab55fb06e65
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
    key: "0866ea400dfc9c3a146a9a2b8781bb41ee2242b7cb791996b7163ab55fb06e65",
    title: "ORGB: Policing",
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
        let now = h.now;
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
            let forward = self.phase < 0.5;
            self.phase = (self.phase + speed / 50.0 * dt) % 1.0;
            let flash = forward != (self.phase < 0.5);
            let choose = || {
                if random {
                    random_rgb(h)
                } else {
                    hex(h.text("user_color"))
                }
            };
            let color = self.color.get_or_insert_with(choose);
            if flash {
                *color = choose();
                c.fill_rect(0.0, 0.0, 320.0, 200.0, &css(*color));
            } else {
                let center = self.phase.min(1.0 - self.phase) * 2.0 * 319.0;
                let half = (n("width") / 100.0 * 320.0).max(1.0) / 2.0;
                for &[x, y] in h.points {
                    let x = x as f64;
                    let k = (1.0 - (x - center).abs() / half).max(0.0);
                    c.put(x, y.into(), color.map(|v| byte((v * (k * k)).round())));
                }
            }
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
