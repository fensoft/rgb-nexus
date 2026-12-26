// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Gabriele Russo
// Git repository: https://github.com/MrMoraleDev/Lightloom
// Git commit: 40a165b1b04e65cab21bc887123269e1c8b725e6
// Source: https://github.com/MrMoraleDev/Lightloom/blob/40a165b1b04e65cab21bc887123269e1c8b725e6/effects/rainbow-wave.html
// Source SHA-256: 62cecd0528c22adf51a8540f4a6ff0dbc07da3025b190eb948203a4117ceb02a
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
    key: "62cecd0528c22adf51a8540f4a6ff0dbc07da3025b190eb948203a4117ceb02a",
    title: "Rainbow Wave",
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

        self.phase = (self.phase + dt * n("speed") * 3.6) % 360.;
        let dir = h.text("direction");
        let horizontal = matches!(dir, "Right" | "Left");
        let len = if horizontal { 320 } else { 200 };
        let span = len as f64 * n("spread").max(10.) / 100.;
        for i in 0..len {
            let offset = if matches!(dir, "Right" | "Down") {
                i
            } else {
                len - 1 - i
            };
            let hue = ((offset as f64 / span * 360. - self.phase) % 360. + 360.) % 360.;
            // JS toFixed(1) rounds exact ties upward, unlike Rust formatting.
            let scaled = hue * 10.;
            let hue = if scaled.fract() == 0.5 && hue.mul_add(10., -scaled) >= 0. {
                scaled.ceil() / 10.
            } else {
                hue
            };
            let col = format!("hsl({hue:.1},{}%,50%)", n("saturation").clamp(0., 100.));
            if horizontal {
                c.fill_rect(i as f64, 0., 1., 200., &col);
            } else {
                c.fill_rect(0., i as f64, 320., 1., &col);
            }
        }
    }
}
impl Snapshot for Kernel {}
