// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Gabriele Russo
// Git repository: https://github.com/MrMoraleDev/Lightloom
// Git commit: 40a165b1b04e65cab21bc887123269e1c8b725e6
// Source: https://github.com/MrMoraleDev/Lightloom/blob/40a165b1b04e65cab21bc887123269e1c8b725e6/effects/test-pattern.html
// Source SHA-256: 6298863b5f5d3d3775bf74cf1dbc4be7d389cd4f117bb682b60018c50031af93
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
    key: "6298863b5f5d3d3775bf74cf1dbc4be7d389cd4f117bb682b60018c50031af93",
    title: "Test Pattern",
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

        for (i, col) in [
            "#ffffff", "#ffff00", "#00ffff", "#00ff00", "#ff00ff", "#ff0000", "#0000ff", "#000000",
        ]
        .iter()
        .enumerate()
        {
            c.fill_rect(i as f64 * 40., 0., 40., 100., col);
        }
        for x in 0..320 {
            let v = (x as f64 * 255. / 319.).round();
            c.fill_rect(x as f64, 100., 1., 100., &rgb(v, v, v));
        }
        if h.flag("marker") {
            c.fill_rect((h.time / 20. % 320.).floor(), 100., 2., 100., "red");
        }
    }
}
impl Snapshot for Kernel {}
