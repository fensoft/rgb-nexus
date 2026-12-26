// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/RotatingBeam.html
// Source SHA-256: 48be670e63bfb463cc67a072e2c9b8dd1d0d55e499d639fbce999dcc34f2c7ff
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
    key: "48be670e63bfb463cc67a072e2c9b8dd1d0d55e499d639fbce999dcc34f2c7ff",
    title: "ORGB: Rotating Beam",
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
                        [h.random(), 1.0, 1.0]
                    } else {
                        hue_space(h.text(k), false)
                    }
                })
            });
            self.phase += speed / 50.0 * dt * PI;
            if random {
                pair[0][0] = (pair[0][0] + 0.001 * speed * dt) % 1.0;
                pair[1][0] = (pair[1][0] + 0.001 * speed * dt * 1.3) % 1.0;
            }
            let mode = h.text("mode");
            let t = self.phase;
            let s = 0.5 * (1.0 + t.sin());
            let swing = PI / 2.0 * t.sin();
            let [x1, y1, x2, y2] = match mode {
                "Pendulum" => [0.5, 0.0, 0.5 + swing.sin() * 0.5, swing.cos()],
                "Wipers" => [0.5, 1.0, 0.5 - swing.sin() * 0.5, 1.0 - swing.cos()],
                "Swing H" => [0.0, s, 1.0, 1.0 - s],
                "Swing V" => [s, 0.0, 1.0 - s, 1.0],
                _ => {
                    let angle = if mode == "Clockwise" { t } else { -t };
                    let a = 0.5 + 0.5 * angle.cos();
                    let b = 0.5 + 0.5 * angle.sin();
                    [a, b, 1.0 - a, 1.0 - b]
                }
            };
            let (x1, y1) = (x1 * 319.0, y1 * 199.0);
            let (dx, dy) = (x2 * 319.0 - x1, y2 * 199.0 - y1);
            let len = dx * dx + dy * dy;
            let width = n("thickness") / 100.0 * 100.0;
            let falloff = 0.95_f64.powf(n("glow") / 5.0);
            let [[ha, sa, va], [hb, sb, vb]] = *pair;
            let bg = hsv_rgb(hb * 360.0, sb, vb);
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let t = if len == 0.0 {
                    0.0
                } else {
                    (((x - x1) * dx + (y - y1) * dy) / len).clamp(0.0, 1.0)
                };
                let dist = ((x - (x1 + t * dx)).powi(2) + (y - (y1 + t * dy)).powi(2)).sqrt();
                let k = if dist <= width {
                    1.0 - dist / (width + 1.0)
                } else {
                    falloff.powf(dist - width)
                };
                c.put(
                    x,
                    y,
                    mix(bg, hsv_rgb(ha * 360.0, sa, va * k), k).map(|v| byte(v.round())),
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
