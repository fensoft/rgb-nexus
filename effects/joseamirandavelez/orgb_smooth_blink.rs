// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/SmoothBlink.html
// Source SHA-256: 1eaf0de0402084d278c90752fce39a9e2e9375d5c3bf240d6d0bc68d97d7f743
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
    key: "1eaf0de0402084d278c90752fce39a9e2e9375d5c3bf240d6d0bc68d97d7f743",
    title: "ORGB: Smooth Blink",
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
    timer: f64,
    pair: Option<[[f64; 3]; 4]>,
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
            let interval = n("interval").max(0.1);
            let pulses = n("pulses").max(1.0);
            let duration = pulses * (n("pulse_duration").max(1.0) / 1000.0);
            let [a, b] = if random {
                let pair = self
                    .pair
                    .get_or_insert_with(|| std::array::from_fn(|_| random_rgb(h)));
                let t = self.timer / (interval * 0.5);
                [mix(pair[0], pair[1], t), mix(pair[2], pair[3], t)]
            } else {
                ["color1", "color2"].map(|k| hex(h.text(k)))
            };
            let p = self.phase % (interval + duration);
            let pulse = if p < interval {
                1.0
            } else {
                0.5 + 0.5 * (TAU * (pulses / duration) * (p - interval) - PI * 0.5).sin()
            };
            self.phase += dt;
            self.timer += dt;
            if self.timer >= interval {
                let next = [random_rgb(h), random_rgb(h)];
                if let Some(pair) = &mut self.pair {
                    *pair = [pair[1], next[0], pair[3], next[1]];
                }
                self.timer %= interval;
            }
            if h.text("rendering_mode") == "Solid" {
                c.fill_rect(0.0, 0.0, 320.0, 200.0, &css(mix(a, b, pulse)));
            } else {
                let cx = 320.0 * (n("center_x") / 100.0);
                let cy = 200.0 * (n("center_y") / 100.0);
                let strength = (100.0 - n("strength")) / 100.0;
                for &[x, y] in h.points {
                    let [x, y] = [x, y].map(f64::from);
                    let d = ((cx - x).powi(2) + (cy - y).powi(2)).sqrt() / 35600.0_f64.sqrt();
                    c.put(
                        x,
                        y,
                        mix(a, b, pulse + d * strength).map(|v| byte(v.round())),
                    );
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
