// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/BubbleCollision.html
// Source SHA-256: 8cf3e1cac3094e85beb916cd8bf2f389f327d6cc1c7af90d8012e246040d050c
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
    key: "8cf3e1cac3094e85beb916cd8bf2f389f327d6cc1c7af90d8012e246040d050c",
    title: "ORGB: Bubble Collision",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("orgb/math.rs");

#[derive(Default)]
struct Kernel {
    last: f64,
    phase: f64,
    bubbles: Vec<([f64; 2], [f64; 2], f64, [f64; 3])>,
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
            self.phase += dt;
            if (self.bubbles.len() as f64) < n("max_bubbles")
                && self.phase > 1.0 / (n("spawn_rate") / 100.0)
            {
                let palette: &[&str] = match h.text("palette") {
                    "Vaporwave" => &["#ff71ce", "#b967ff", "#01cdfe", "#05ffa1", "#fffb96"],
                    "Ocean" => &["#00007f", "#0000ff", "#00ffff", "#00aaff"],
                    "Sunset" => &[
                        "#ff2100", "#ab006d", "#c01c52", "#d53737", "#ea531b", "#ff6e00",
                    ],
                    "Forest" => &["#113c16", "#2d7f39", "#56a661", "#80d08a", "#aad8b1"],
                    "Fire" => &["#ff0000", "#ff6a00", "#ffd700", "#ffff00", "#ff8c00"],
                    _ => &[
                        "#ff0000", "#ff7f00", "#ffff00", "#00ff00", "#0000ff", "#4b0082", "#9400d3",
                    ],
                };
                let color = if random {
                    random_rgb(h)
                } else {
                    hex(palette[(h.random() * palette.len() as f64) as usize])
                };
                let size = n("bubble_size");
                let r = size * (0.5 + h.random() * 0.75);
                let angle = h.random() * PI * 2.0;
                let rate = (speed / 5.0) / (r / size).max(0.1);
                let _id = h.random();
                self.bubbles.push((
                    [h.random() * 320.0, h.random() * 200.0],
                    [angle.cos() * rate, angle.sin() * rate],
                    r,
                    color,
                ));
                self.phase = 0.0;
            }
            for (p, v, r, _) in &mut self.bubbles {
                for (i, bound) in [320.0, 200.0].into_iter().enumerate() {
                    p[i] += v[i] * dt;
                    if p[i] - *r < 0.0 {
                        p[i] = *r;
                        v[i] = v[i].abs();
                    } else if p[i] + *r > bound {
                        p[i] = bound - *r;
                        v[i] = -v[i].abs();
                    }
                }
            }
            for i in 0..self.bubbles.len() {
                let (left, right) = self.bubbles.split_at_mut(i + 1);
                let (p, v, r, _) = &mut left[i];
                for (q, u, s, _) in right {
                    let d = [p[0] - q[0], p[1] - q[1]];
                    let d2 = d[0] * d[0] + d[1] * d[1];
                    let radii = *r + *s;
                    if d2 >= radii * radii || d2 == 0.0 {
                        continue;
                    }
                    let distance = d2.sqrt();
                    let normal = d.map(|v| v / distance);
                    let impulse = (v[0] - u[0]) * normal[0] + (v[1] - u[1]) * normal[1];
                    for j in 0..2 {
                        let move_by = normal[j] * (radii - distance) * 0.5;
                        p[j] += move_by;
                        q[j] -= move_by;
                        v[j] -= impulse * normal[j];
                        u[j] += impulse * normal[j];
                    }
                }
            }
            c.fill_rect(0.0, 0.0, 320.0, 200.0, h.text("background_color"));
            for &([x, y], _, r, color) in &self.bubbles {
                c.begin();
                c.arc(x, y, r, 0.0, TAU);
                c.fill(&css(color));
            }
        }
    }
}
impl Snapshot for Kernel {}
