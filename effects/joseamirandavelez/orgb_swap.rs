// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/Swap.html
// Source SHA-256: 9713d3e724541f4efc9cab201b08264b75f25968d0d68f83052883be3b418e0b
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
    key: "9713d3e724541f4efc9cab201b08264b75f25968d0d68f83052883be3b418e0b",
    title: "ORGB: Swap",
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
    pair: Option<[[f64; 3]; 4]>,
    forward: bool,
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
            self.phase += speed / 10.0 * dt;
            let forward = self.phase.floor() % 2.0 == 0.0;
            let p = self.phase.fract();
            let mut pair = if random {
                let colors = self
                    .pair
                    .get_or_insert_with(|| std::array::from_fn(|_| random_rgb(h)));
                if self.forward != forward {
                    *colors = [colors[1], random_rgb(h), colors[3], random_rgb(h)];
                }
                [mix(colors[0], colors[1], p), mix(colors[2], colors[3], p)]
            } else {
                ["color1", "color2"].map(|k| hex(h.text(k)))
            };
            self.forward = forward;
            if !forward {
                pair.swap(0, 1);
            }
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                c.put(
                    x,
                    y,
                    mix(pair[0], pair[1], (x / 319.0 - p + 0.02) / 0.04).map(|v| byte(v.round())),
                );
            }
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
