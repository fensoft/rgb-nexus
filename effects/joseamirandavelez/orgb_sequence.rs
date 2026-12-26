// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/Sequence.html
// Source SHA-256: 4359c65fef91110727a36b1d681b6102fce51c4e5460eff593c86c7a3814e535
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
    key: "4359c65fef91110727a36b1d681b6102fce51c4e5460eff593c86c7a3814e535",
    title: "ORGB: Sequence",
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
            let mut list = colors(h, 8);
            list.retain(|a| *a != [0.0; 3]);
            if list.is_empty() {
                list.push([0.0; 3]);
            }
            self.phase = (self.phase + speed / 10.0 * dt) % list.len() as f64;
            let i = self.phase as usize;
            let fade = n("fade_time").clamp(1.0, 100.0) / 100.0;
            let t = if fade < 1.0 {
                (self.phase.fract() - (1.0 - fade)) / fade
            } else {
                0.0
            };
            c.fill_rect(
                0.0,
                0.0,
                320.0,
                200.0,
                &css(mix(list[i], list[(i + 1) % list.len()], t)),
            );
        }
    }
}
impl Snapshot for Kernel {}
