// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/BreathingCircle.html
// Source SHA-256: 2aa7cd8f52b1c1e965c94b8c58ceb8f07db5cd0d030395639947f33239e93587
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
    key: "2aa7cd8f52b1c1e965c94b8c58ceb8f07db5cd0d030395639947f33239e93587",
    title: "ORGB: Breathing Circle",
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
    falling: bool,
    previous: f64,
    color: Option<[f64; 3]>,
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
            self.phase += speed / 100.0 * dt * 5.0;
            let p = 0.35 * (1.0 + self.phase.sin());
            let growing = p > self.previous;
            if self.color.is_none() || growing && self.falling {
                self.color = Some(if random {
                    random_rgb(h)
                } else {
                    hex(h.text("user_color"))
                });
            }
            self.falling = !growing;
            self.previous = p;
            c.fill_rect(0.0, 0.0, 320.0, 200.0, "black");
            c.width = (n("thickness") / 10.0 * 10.0).max(1.0);
            c.begin();
            c.arc(
                160.0,
                100.0,
                (p * 100.0 * 1.4 - c.width / 2.0).max(0.0),
                0.0,
                TAU,
            );
            c.stroke(&css(self.color.unwrap()));
        }
    }
}
impl Snapshot for Kernel {}
