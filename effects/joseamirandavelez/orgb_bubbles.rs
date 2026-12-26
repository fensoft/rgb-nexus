// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/Bubbles.html
// Source SHA-256: 48f9c0134d2d86b4ea42e7d9aa8a991a658948bb9309af7e78f1d368f5cb985b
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
    key: "48f9c0134d2d86b4ea42e7d9aa8a991a658948bb9309af7e78f1d368f5cb985b",
    title: "ORGB: Bubbles",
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
    rings: Vec<(f64, f64, [f64; 3], f64, f64)>,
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
            for (r, rate, _, _, _) in &mut self.rings {
                *r += 0.2 * (speed / 10.0) * *rate * dt * 60.0;
            }
            if h.random() < 1.0 / n("rarity") && (self.rings.len() as f64) < n("max_bubbles") {
                let mut palette = colors(h, 5);
                palette.retain(|v| *v != [0.0; 3]);
                let color = if random {
                    random_rgb(h)
                } else if palette.is_empty() {
                    [255.0; 3]
                } else {
                    palette[(h.random() * palette.len() as f64) as usize]
                };
                self.rings.push((
                    0.0,
                    1.0 + h.random() * 10.0,
                    color,
                    h.random() * 320.0,
                    h.random() * 200.0,
                ));
            }
            let limit = n("max_expansion");
            self.rings.retain(|ring| ring.0 < limit);
            let width = 0.1 * n("bubbles_thickness");
            let bg = hex(h.text("background_color"));
            for &[x, y] in h.points {
                let [x, y] = [x, y].map(f64::from);
                let mut best = 0.0;
                let mut out = bg;
                for &(r, _, col, cx, cy) in &self.rings {
                    let dist = ((cx - x).powi(2) + (cy - y).powi(2)).sqrt();
                    let t = (255.0 * (1.0 / ((dist - r).abs() / width).powi(2))).min(255.0);
                    if t > best {
                        best = t;
                        out = normalized_screen(bg, col.map(|v| v * (t / 255.0)));
                    }
                }
                c.put(x, y, out.map(|v| byte(v.round())));
            }
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
