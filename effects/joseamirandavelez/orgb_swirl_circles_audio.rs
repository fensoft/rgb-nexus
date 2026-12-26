// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/SwirlCirclesAudio.html
// Source SHA-256: 5a2df030ef6536ab38c5b5f1fbdc6819864395854a1cc6784e8e0ee1644f9aa2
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
    key: "5a2df030ef6536ab38c5b5f1fbdc6819864395854a1cc6784e8e0ee1644f9aa2",
    title: "ORGB: Swirl Circles Audio",
    audio: true,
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
                        [h.random(), 1.0, 1.0]
                    } else {
                        hue_space(h.text(k), false)
                    }
                })
            });
            let level = (h.audio().freq.iter().copied().map(signed_amp).sum::<f64>() / 200.0
                * 20.0)
                .clamp(0.1, 5.0);
            self.phase = (self.phase + speed / 50.0 * dt * PI) % TAU;
            if random {
                pair[0][0] = (pair[0][0] + 0.001 * speed * dt) % 1.0;
                pair[1][0] = (pair[1][0] + 0.001 * speed * dt * 1.3) % 1.0;
            }
            let r = 100.0 * (n("radius") / 100.0);
            let (dx, dy) = (r * self.phase.cos(), r * self.phase.sin());
            let power = 1.0 / (n("glow") / 10.0 + 1.0) * level;
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let circle = |sign: f64, [hue, s, v]: [f64; 3]| {
                    let dist = ((160.0 + sign * dx - x).powi(2) + (100.0 + sign * dy - y).powi(2))
                        .sqrt()
                        / 35600.0_f64.sqrt();
                    hsv_rgb(hue, s, (v * (1.0 - dist.powf(power))).max(0.0)).map(f64::round)
                };
                c.put(
                    x,
                    y,
                    screen(circle(1.0, pair[0]), circle(-1.0, pair[1])).map(|v| byte(v.round())),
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
