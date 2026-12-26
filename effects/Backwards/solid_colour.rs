// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Backwards
// Git repository: https://github.com/BackwardsUser/html-rgb-bridge
// Git commit: b88b8a2fbab497bb76e5a5af370b8a078c0b1477
// Source: https://github.com/BackwardsUser/html-rgb-bridge/blob/b88b8a2fbab497bb76e5a5af370b8a078c0b1477/effects/solid.html
// Source SHA-256: b5a0d038e3123b27cee4865cddbba73685ab04f9af600648777aa0f4f7a509b8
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
    key: "b5a0d038e3123b27cee4865cddbba73685ab04f9af600648777aa0f4f7a509b8",
    title: "Solid colour",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

#[derive(Default)]
struct Kernel {
    phase: f64,
    last: f64,
}
impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {}
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        use std::f64::consts::{PI, TAU};
        let n = |key: &str| h.num(key);
        let dt = if self.last == 0. {
            0.
        } else {
            ((h.time - self.last) / 1000.).min(0.1)
        };
        let elapsed = (h.time - self.last) / 1000.;
        self.last = h.time;

        let t = self.phase;

        c.alpha = 1.;
        c.fill_rect(0., 0., 320., 200., "black");
        if h.flag("breathe") {
            c.alpha = 0.15 + 0.85 * (0.5 + 0.5 * (h.time / 1000. * n("rate") * 0.6).sin());
        }
        c.fill_rect(0., 0., 320., 200., h.text("color"));
    }
}
impl Snapshot for Kernel {}
