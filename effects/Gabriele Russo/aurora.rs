// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Gabriele Russo
// Git repository: https://github.com/MrMoraleDev/Lightloom
// Git commit: dc315ec5aa5aa6604a19438ab458bc6f1d0cbfd1
// Source: https://github.com/MrMoraleDev/Lightloom/blob/dc315ec5aa5aa6604a19438ab458bc6f1d0cbfd1/effects/aurora.html
// Source SHA-256: 500b8c101b0122e5cefe02bdfd9fdb40a2cf402c8760c8214c4031d3333ada48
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
    key: "500b8c101b0122e5cefe02bdfd9fdb40a2cf402c8760c8214c4031d3333ada48",
    title: "Aurora",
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

        self.phase += dt * n("speed") / 20.;
        c.op = "source-over".into();
        c.fill_rect(0., 0., 320., 200., "#02030a");
        c.op = "lighter".into();
        for i in 0..n("curtains").clamp(1., 6.).round() as usize {
            let i = i as f64;
            let hue = (n("hue") + i * 35.) % 360.;
            let g = linear(
                0.,
                0.,
                0.,
                200.,
                &[
                    (0., &format!("hsla({hue},100%,60%,0)")),
                    (0.45, &format!("hsla({hue},100%,55%,0.55)")),
                    (1., &format!("hsla({},100%,40%,0)", (hue + 40.) % 360.)),
                ],
            );
            c.begin();
            c.move_to(0., 200.);
            for x in (0..=320).step_by(8) {
                let x = x as f64;
                c.line_to(
                    x,
                    70. + (x * 0.02 + self.phase * (1. + i * 0.3) + i).sin() * 30.
                        + (x * 0.051 - self.phase * 0.7).sin() * 14.,
                );
            }
            c.line_to(320., 200.);
            c.close();
            c.fill(&g);
        }
    }
}
impl Snapshot for Kernel {}
