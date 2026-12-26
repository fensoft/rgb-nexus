// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/BouncingBall.html
// Source SHA-256: ab182a1038c38880cdf3a0e83df5d0c54034bb48282aed56c42cd579b5749f81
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
    key: "ab182a1038c38880cdf3a0e83df5d0c54034bb48282aed56c42cd579b5749f81",
    title: "ORGB: Bouncing Ball",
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
    started: bool,
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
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
            let g = n("gravity");
            let gravity = if g <= 10.0 {
                g
            } else {
                10.0 + 1.07_f64.powf(g)
            } * 20.0;
            let drop = n("drop_height_percent") / 100.0 * 199.0;
            if !self.started {
                self.started = true;
                for _ in 0..2 {
                    if self.vx == 0.0 {
                        self.vx =
                            n("horizontal_velocity") * if h.random() > 0.5 { 1.0 } else { -1.0 };
                    }
                    self.x = h.random() * 319.0;
                }
                self.y = 199.0 - drop;
            }
            let step = dt * 20.0;
            self.x += self.vx * step;
            if !(0.0..319.0).contains(&self.x) {
                self.x = self.x.clamp(0.0, 319.0);
                self.vx *= -1.0;
            }
            self.vy += gravity * step;
            self.y += self.vy * step;
            if self.y >= 199.0 {
                self.y = 199.0;
                self.vy = -(2.0 * gravity * drop).sqrt();
            }
            self.phase = (self.phase + n("spectrum_velocity") * dt * 20.0) % 360.0;
            let r = n("ball_radius");
            c.fill_rect(0.0, 0.0, 320.0, 200.0, "black");
            for y in (self.y - r).floor().max(0.0) as i32..(self.y + r).ceil().min(200.0) as i32 {
                for x in (self.x - r).floor().max(0.0) as i32..(self.x + r).ceil().min(320.0) as i32
                {
                    let [x, y] = [x, y].map(f64::from);
                    let d = ((x - self.x).powi(2) + (y - self.y).powi(2)).sqrt();
                    if d <= r {
                        c.put(
                            x,
                            y,
                            angle_rgb(self.phase / 360.0, 1.0, (1.0 - d / r) * 0.5).map(byte),
                        );
                    }
                }
            }
        }
    }
}
impl Snapshot for Kernel {}
