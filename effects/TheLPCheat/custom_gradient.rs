// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: TheLPCheat
// Git repository: https://github.com/unlegitGurke/SignalRGB
// Git commit: 09fee802f74c78e9b8b2c8ad9287d28df1a96d78
// Source: https://github.com/unlegitGurke/SignalRGB/blob/09fee802f74c78e9b8b2c8ad9287d28df1a96d78/effect.html
// Source SHA-256: 4b94bf620b9e7537b798c672d9196acd8214bca5c349e1e7817f67d13b585151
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
    key: "4b94bf620b9e7537b798c672d9196acd8214bca5c349e1e7817f67d13b585151",
    title: "Custom Gradient",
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
    next: f64,
}
impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {
        self.next = 10.;
    }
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

        if h.time < self.next {
            return;
        }
        self.next = h.time + 10.;
        let (x, y, r) = (n("X"), n("Y"), n("rot"));
        let g = linear(
            x,
            r + y,
            360. + x,
            360. - r + y,
            &[
                (0., h.text("color1")),
                (0.25, h.text("color2")),
                (0.5, h.text("color3")),
                (0.75, h.text("color4")),
                (1., h.text("color5")),
            ],
        );
        c.fill_rect(0., 0., 360., 360., "black");
        c.fill_rect(0., 0., 360., 360., &g);
    }
}
impl Snapshot for Kernel {}
