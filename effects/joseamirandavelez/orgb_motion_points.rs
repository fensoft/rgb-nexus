// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/MotionPoints.html
// Source SHA-256: 2eb1348da2fb359b5a085f7015ea30204296a14db82e8f74e4e5a296fdfc7d1f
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
    key: "2eb1348da2fb359b5a085f7015ea30204296a14db82e8f74e4e5a296fdfc7d1f",
    title: "ORGB: Motion Points",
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
    dots: Vec<([f64; 2], usize, f64, [f64; 3])>,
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
            let palette = colors(h, 2);
            let spawn = || {
                let rate = h.random() * 0.5 + 0.75;
                let color = if random {
                    random_rgb(h)
                } else {
                    palette[(h.random() * palette.len() as f64) as usize]
                };
                let dir = (h.random() * 4.0) as usize;
                let mut pos = [h.random(); 2];
                pos[dir / 2] = if dir % 2 == 0 { 1.05 } else { -0.05 };
                (pos, dir, rate, color)
            };
            self.dots
                .resize_with(n("number_of_points").ceil() as usize, spawn);
            let step = 0.005 * (speed / 10.0) * dt * 60.0;
            let r = n("point_size").max(1.0);
            c.fill_rect(0.0, 0.0, 320.0, 200.0, "black");
            for dot in &mut self.dots {
                dot.0[dot.1 / 2] += step * dot.2 * if dot.1 % 2 == 0 { -1.0 } else { 1.0 };
                if dot.0.iter().any(|v| !(-0.1..=1.1).contains(v)) {
                    *dot = spawn();
                }
                let (cx, cy) = (dot.0[0] * 320.0, dot.0[1] * 200.0);
                for y in (cy - r).floor().max(0.0) as i32..(cy + r).ceil().min(200.0) as i32 {
                    for x in (cx - r).floor().max(0.0) as i32..(cx + r).ceil().min(320.0) as i32 {
                        let [x, y] = [x, y].map(f64::from);
                        let d = ((cx - (x + 0.5)).powi(2) + (cy - (y + 0.5)).powi(2)).sqrt();
                        if d <= r {
                            let t = (1.0 - d / r).powi(2);
                            let old = c.get(x, y);
                            c.put(
                                x,
                                y,
                                std::array::from_fn(|i| {
                                    old[i].saturating_add(byte((dot.3[i] * t).round()))
                                }),
                            );
                        }
                    }
                }
            }
        }
    }
}
impl Snapshot for Kernel {}
