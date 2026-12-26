// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/CustomBlink.html
// Source SHA-256: 783ec13f7cc3418ce2335c94844f41fe73caf8bfde4f504165fb53c7d56cdfa8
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
    key: "783ec13f7cc3418ce2335c94844f41fe73caf8bfde4f504165fb53c7d56cdfa8",
    title: "ORGB: Custom Blink",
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
    step: Option<usize>,
    palette: [[f64; 3]; 4],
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
            self.phase += 0.1 * speed * dt;
            let t = self.phase;
            let seq: Vec<_> = (1..=8)
                .map(|i| h.text(&format!("pattern_step_{i}")))
                .filter(|s| !s.is_empty() && *s != "Off")
                .collect();
            if seq.is_empty() {
                c.fill_rect(0.0, 0.0, 320.0, 200.0, "black");
                return;
            }
            let step = ((t.floor() / n("interval")).floor() as usize) % seq.len();
            if self.step != Some(step) {
                self.step = Some(step);
                self.palette = ["color1", "color2", "color3", "color4"].map(|k| {
                    if random {
                        random_rgb(h)
                    } else {
                        hex(h.text(k))
                    }
                });
            }
            let (pattern, variant) = seq[step].rsplit_once(' ').unwrap_or(("Off", "0"));
            let v = variant.parse::<usize>().unwrap_or(0);
            let even = t.floor() % 2.0 == 0.0;
            let offset = match (pattern, v) {
                ("Breath", 2) => t,
                ("Breath", 4) => -t,
                ("Marquee" | "Moving Band", 1) => t,
                ("Marquee" | "Moving Band", 2) => -t,
                ("Marquee" | "Moving Band", 3) => 2.0 * t,
                ("Marquee" | "Moving Band", 4) => -2.0 * t,
                _ => 0.0,
            };
            let second = if pattern == "Breath" {
                v > 2
            } else {
                v % 2 == 0
            };
            let pair = if second { 2 } else { 0 };
            let pulse = |scale: f64| 0.5 + 0.5 * (t * scale).sin();
            let palette = self.palette;
            for &[x, y] in h.points {
                let x = x as f64;
                let p = x + offset;
                let odd = p.floor() % 2.0 != 0.0;
                let first = (p + 1.0).floor() % 4.0 == 0.0;
                let col = match pattern {
                    "Moving Band" => palette[(p.floor() % 4.0).abs() as usize],
                    "Alternate" => palette[pair + ((x >= 160.0) != even) as usize],
                    "Flash" if pulse(2.0_f64.powi(v as i32)) > 0.5 => palette[x as usize % 4],
                    "Blink" | "Marquee" if odd => palette[pair + (first != even) as usize],
                    "Breath" if v == 5 => palette[x as usize % 4]
                        .map(|c| c * if odd { 1.0 - pulse(1.0) } else { pulse(1.0) }),
                    "Breath" if odd => palette[pair + (!first) as usize]
                        .map(|c| c * pulse(if first { 1.0 } else { 2.0 })),
                    _ => [0.0; 3],
                };
                c.put(x, y.into(), col.map(|v| byte(v.round())));
            }
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
