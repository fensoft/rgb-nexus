// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/Clock.html
// Source SHA-256: b5c272198c4c688392fff716a96f1cb66edf2a7778752c7aed8326e5f635dadf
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
    key: "b5c272198c4c688392fff716a96f1cb66edf2a7778752c7aed8326e5f635dadf",
    title: "ORGB: Clock",
    audio: false,
    taps: false,
    dense: true,
    calendar: true,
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
        let dt = (now - self.last) / 1000.0;
        self.last = now;
        let n = |key: &str| h.num(key);
        let random = h.flag("random_colors");
        let speed = n("speed");
        {
            let (hour, period) = if h.text("clock_mode") == "12-hour" {
                (
                    if h.hour % 12.0 == 0.0 {
                        12.0
                    } else {
                        h.hour % 12.0
                    },
                    12.0,
                )
            } else {
                (h.hour, 24.0)
            };
            let s = h.second + h.ms / 1000.0;
            let m = h.minute + s / 60.0;
            let pos = [
                319.0 * (hour + m / 60.0) / period,
                319.0 * m / 60.0,
                319.0 * s / 60.0,
            ];
            let colors = ["hours_color", "minutes_color", "seconds_color"].map(|k| hex(h.text(k)));
            for &[x, y] in h.points {
                let x = x as f64;
                let mut color = [0.0_f64; 3];
                for (p, hand) in pos.into_iter().zip(colors) {
                    let t = 1.0 - (x - p).abs();
                    for i in 0..3 {
                        color[i] = color[i].max(hand[i] * t);
                    }
                }
                c.put(x, y.into(), color.map(|v| byte(v.round())));
            }
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
