// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Cuttlefish Bot
// Git repository: https://github.com/Coral-coder/Cuttlefish
// Git commit: 961183114fd92e8449166dd5ac376cfda52f1996
// Source: https://github.com/Coral-coder/Cuttlefish/blob/961183114fd92e8449166dd5ac376cfda52f1996/effects/Breathing.html
// Source SHA-256: b09688e8287f109f6462458f17cf37b8a915b2485b871fb35f0d6775b1b2ec05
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
    key: "b09688e8287f109f6462458f17cf37b8a915b2485b871fb35f0d6775b1b2ec05",
    title: "Breathing",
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
    fn init(&mut self, c: &mut Canvas, h: &Host) {
        self.draw(c, h);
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
        self.phase += h.num("speed") / 2000.0;
        let t = self.phase;

        let min = n("minimum") / 100.;
        c.fill_rect(0., 0., 320., 200., "black");
        c.alpha = min + (1. - min) * (0.5 - 0.5 * (t * PI * 2.).cos());
        let color = if h.flag("cycle") {
            hsl(t * 60. % 360., 100., 50.)
        } else {
            h.text("color").into()
        };
        c.fill_rect(0., 0., 320., 200., &color);
        c.alpha = 1.;
    }
}
impl Snapshot for Kernel {}
