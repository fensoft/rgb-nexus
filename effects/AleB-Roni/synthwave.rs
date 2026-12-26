// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: AleB-Roni
// Git repository: https://github.com/AleB-Roni/AleRGB
// Git commit: 6ef34d20f64077f530b84c136801b6303f43061b
// Source: https://github.com/AleB-Roni/AleRGB/blob/6ef34d20f64077f530b84c136801b6303f43061b/assets/effects/synthwave.html
// Source SHA-256: a98581be679182d27c165db9b771f4809e6e5bacc3bdc2901f5a56efebd7d0dd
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
    key: "a98581be679182d27c165db9b771f4809e6e5bacc3bdc2901f5a56efebd7d0dd",
    title: "Synthwave",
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
        self.phase += h.num("speed") / 400.0;
        let t = self.phase;

        let sky = linear(
            0.,
            0.,
            0.,
            110.,
            &[(0., h.text("skyTop")), (1., h.text("skyBottom"))],
        );
        c.fill_rect(0., 0., 320., 110., &sky);
        if h.flag("sun") {
            c.begin();
            c.arc(160., 110., 55., PI, 0.);
            c.fill(&linear(
                0.,
                30.,
                0.,
                110.,
                &[(0., "#ffe600"), (1., "#ff0080")],
            ));
            for i in 0..5 {
                c.fill_rect(
                    100.,
                    102. - i as f64 * 9.,
                    120.,
                    2. + i as f64 * 0.6,
                    h.text("skyBottom"),
                );
            }
        }
        c.fill_rect(0., 110., 320., 90., "#07001a");
        c.width = 1.5;
        for i in -12..=12 {
            c.begin();
            c.move_to(160. + i as f64 * 6., 110.);
            c.line_to(160. + i as f64 * 60., 200.);
            c.stroke(h.text("gridColor"));
        }
        for i in 0..10 {
            let y = 110. + ((i as f64 + t % 1.) / 10.).powf(2.2) * 90.;
            c.begin();
            c.move_to(0., y);
            c.line_to(320., y);
            c.stroke(h.text("gridColor"));
        }
    }
}
impl Snapshot for Kernel {}
