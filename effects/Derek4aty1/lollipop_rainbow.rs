// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Derek4aty1
// Git repository: https://github.com/Derek4aty1/signalrgb-extras
// Git commit: 8d17366cd2a8aa2cb77f9bd86385de6b91c8cb5a
// Source: https://github.com/Derek4aty1/signalrgb-extras/blob/8d17366cd2a8aa2cb77f9bd86385de6b91c8cb5a/Effects/Lollipop%20Rainbow/LollipopRainbow.html
// Source SHA-256: 260884ff85b703ddd853df7f6cd70f9d614aea2a54edc4bfa6f104693ce3e9d6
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
    key: "260884ff85b703ddd853df7f6cd70f9d614aea2a54edc4bfa6f104693ce3e9d6",
    title: "Lollipop Rainbow",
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

        let count = n("spiralCount");
        c.width = -0.0412 * count + 7.12;
        let velocity = PI * 0.00625 * n("speed");
        self.phase += if h.flag("reverse") {
            -velocity
        } else {
            velocity
        };
        let sign = if h.flag("mirror") { 1. } else { -1. };
        for i in 0..count.ceil() as usize {
            self.phase += sign * (TAU / count);
            c.begin();
            for j in 0..100 {
                let radius = j as f64 * 2.;
                c.line_to(
                    160. + radius * self.phase.cos(),
                    100. + radius * self.phase.sin(),
                );
                self.phase += sign * (TAU / 100. * (4. - n("zoom")));
            }
            c.stroke(&hsl(i as f64 * (360. / count), 100., 50.));
        }
    }
}
impl Snapshot for Kernel {}
