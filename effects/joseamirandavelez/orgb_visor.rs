// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/Visor.html
// Source SHA-256: b94cb26c958b86ffa3ca62b4c7c995ad1f7071235ce1a17e8a5965a53992d6ca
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
    key: "b94cb26c958b86ffa3ca62b4c7c995ad1f7071235ce1a17e8a5965a53992d6ca",
    title: "ORGB: Visor",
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
            let pair = self.pair.get_or_insert_with(|| {
                ["color1", "color2"].map(|k| {
                    if random {
                        random_rgb(h)
                    } else {
                        hex(h.text(k))
                    }
                })
            });
            let prev = self.phase.floor();
            self.phase += 0.1 * speed * dt;
            let forward = self.phase.floor() % 2.0 == 0.0;
            if prev != self.phase.floor() && random {
                pair[forward as usize] = random_rgb(h);
            }
            let pos = if forward {
                self.phase.fract()
            } else {
                1.0 - self.phase.fract()
            };
            let [a, b] = pair.map(|col| col.map(|v| byte(v.round())));
            for &[x, y] in h.points {
                let x = x as f64;
                c.put(x, y.into(), if x / 320.0 <= pos { a } else { b });
            }
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
