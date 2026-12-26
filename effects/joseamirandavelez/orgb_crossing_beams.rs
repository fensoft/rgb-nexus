// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/CrossingBeams.html
// Source SHA-256: 367d7fe9a751db2ac5dbe553d55481e3213ee6c3a1f5412593629fea633f3470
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
    key: "367d7fe9a751db2ac5dbe553d55481e3213ee6c3a1f5412593629fea633f3470",
    title: "ORGB: Crossing Beams",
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
    hues: Option<[[f64; 3]; 2]>,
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
            self.phase += speed * dt;
            let pair = self.hues.get_or_insert_with(|| {
                if random {
                    [[0.0, 1.0, 1.0], [240.0, 1.0, 1.0]]
                } else {
                    ["color1", "color2"].map(|k| hue_space(h.text(k), false))
                }
            });
            if random {
                for i in 0..2 {
                    pair[i][0] = (pair[i][0] + speed / 5.0 * 50.0 * dt * [1.0, 1.3][i]) % 360.0;
                }
            }
            let decay = 0.999 - n("glow") / 100.0 * 0.04;
            let width = n("thickness") / 100.0;
            let cx = 160.0 * (1.0 + (0.01 * n("h_speed") * self.phase).sin());
            let cy = 100.0 * (1.0 + (0.01 * n("v_speed") * self.phase).sin());
            let beam = |dist: f64, size: f64, [hue, s, v]: [f64; 3]| {
                let core = (width * size).max(1.0);
                let glow = if dist <= core {
                    1.0 - dist / (core + 1.0)
                } else {
                    decay.powf(dist - core)
                };
                hsv_rgb(
                    if random { hue / 360.0 } else { hue },
                    s,
                    v * glow.clamp(0.0, 1.0),
                )
            };
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let a = beam((cx - x).abs(), 160.0, pair[0]);
                let b = beam((cy - y).abs(), 100.0, pair[1]);
                c.put(x, y, normalized_screen(a, b).map(|v| byte(v.round())));
            }
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
