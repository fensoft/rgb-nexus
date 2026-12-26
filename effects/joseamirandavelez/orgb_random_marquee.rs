// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/RandomMarquee.html
// Source SHA-256: feb0f6e9087d6a35e055ba6c8ecccc1fc59b93f7a75369640ea57c0b8da44d87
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
    key: "feb0f6e9087d6a35e055ba6c8ecccc1fc59b93f7a75369640ea57c0b8da44d87",
    title: "ORGB: Random Marquee",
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
    params: Option<(f64, f64, f64, [u8; 3])>,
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
            let choose = || {
                let speed = h.random() + 0.5;
                let rate = h.random() + 0.5;
                let signed = if h.random() < 0.5 { -speed } else { speed };
                let period = 2.0 * (1.0 + (h.random() * 3.0).floor());
                let color = if random {
                    random_rgb(h)
                } else {
                    hex(h.text("user_color"))
                };
                (signed, rate, period, color.map(|v| byte(v.round())))
            };
            let params = self.params.get_or_insert_with(choose);
            let old = self.phase.floor();
            self.phase += 0.05 * (speed / 10.0) * params.1 * dt * 60.0;
            if old != self.phase.floor() {
                *params = choose();
            }
            let offset = (20.0 * self.phase * params.0).floor();
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                c.put(
                    x,
                    y,
                    if (x + offset) % params.2 == 0.0 {
                        params.3
                    } else {
                        [0; 3]
                    },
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
