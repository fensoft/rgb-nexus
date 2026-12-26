// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Cuttlefish Bot
// Git repository: https://github.com/Coral-coder/Cuttlefish
// Git commit: 961183114fd92e8449166dd5ac376cfda52f1996
// Source: https://github.com/Coral-coder/Cuttlefish/blob/961183114fd92e8449166dd5ac376cfda52f1996/effects/Gradient.html
// Source SHA-256: 4b40f9454d3317949942f0cfda85e43982e5953f6cbc221144111fc3d66e14f3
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
    key: "4b40f9454d3317949942f0cfda85e43982e5953f6cbc221144111fc3d66e14f3",
    title: "Gradient",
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
        self.phase += h.num("drift") / 3000.0;
        let t = self.phase;

        let a = n("angle") * PI / 180.;
        let (x, y) = (a.cos() * 200., a.sin() * 200.);
        let (first, last) = (h.text("colorA"), h.text("colorB"));
        let stops = if n("drift") > 0. {
            vec![
                (0., first),
                (
                    (0.5 + 0.4 * (t % 1. * PI * 2.).sin()).clamp(0.01, 0.99),
                    last,
                ),
                (1., first),
            ]
        } else {
            vec![(0., first), (1., last)]
        };
        c.fill_rect(
            0.,
            0.,
            320.,
            200.,
            &linear(160. - x, 100. - y, 160. + x, 100. + y, &stops),
        );
    }
}
impl Snapshot for Kernel {}
