// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Bruno Martins
// Git repository: https://github.com/bruno-b-martins/signal_rgb_color_fill_cycle_effect
// Git commit: e4b49cf4cb702378ee33534e158566e8874d4212
// Source: https://github.com/bruno-b-martins/signal_rgb_color_fill_cycle_effect/blob/e4b49cf4cb702378ee33534e158566e8874d4212/color_fill_cycle.html
// Source SHA-256: dca65a479b668161b76fcabd1f2c60ba3eaf795e1458a3cea9c34b3dcb524330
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
    key: "dca65a479b668161b76fcabd1f2c60ba3eaf795e1458a3cea9c34b3dcb524330",
    title: "Color Fill Cycle",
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
    hue: f64,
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

        self.phase += n("speed");
        if self.phase > 320. {
            self.phase %= 320.;
            self.hue = (self.hue + n("hue_step")) % 360.;
        }
        c.fill_rect(self.phase, 0., 320., 200., &hsl(self.hue, 100., 50.));
        c.fill_rect(
            0.,
            0.,
            self.phase,
            200.,
            &hsl((self.hue + n("hue_step")) % 360., 100., 50.),
        );
    }
}
impl Snapshot for Kernel {}
