// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Gabriele Russo
// Git repository: https://github.com/MrMoraleDev/Lightloom
// Git commit: 40a165b1b04e65cab21bc887123269e1c8b725e6
// Source: https://github.com/MrMoraleDev/Lightloom/blob/40a165b1b04e65cab21bc887123269e1c8b725e6/effects/solid-color.html
// Source SHA-256: 094c9e02aafc720eba8ece7bd9e55ef3549aa3e9913cbc241ed3d5d4b599baf4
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
    key: "094c9e02aafc720eba8ece7bd9e55ef3549aa3e9913cbc241ed3d5d4b599baf4",
    title: "Solid Color",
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

        let period = n("period").max(1.) * 1000.;
        let level = if h.flag("breathe") {
            0.5 - 0.5 * ((h.time % period) / period * 2. * PI).cos()
        } else {
            1.
        };
        let [r, g, b] = hex(h.text("color")).map(|v| (v * level).round());
        c.fill_rect(0., 0., 320., 200., &rgb(r, g, b));
    }
}
impl Snapshot for Kernel {}
