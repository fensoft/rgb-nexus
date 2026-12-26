// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Cuttlefish Bot
// Git repository: https://github.com/Coral-coder/Cuttlefish
// Git commit: 961183114fd92e8449166dd5ac376cfda52f1996
// Source: https://github.com/Coral-coder/Cuttlefish/blob/961183114fd92e8449166dd5ac376cfda52f1996/effects/Color_Spiral.html
// Source SHA-256: 81ba44816b2b1e741f091fa096b5c986ae59da8b3b4d7a65ef926e3054e4ff7c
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
    key: "81ba44816b2b1e741f091fa096b5c986ae59da8b3b4d7a65ef926e3054e4ff7c",
    title: "Color Spiral",
    audio: false,
    taps: false,
    dense: true,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

fn wheel(hue: f64, sat: f64) -> [u8; 3] {
    [0., 8., 4.].map(|n| {
        let k = (n + hue / 30.) % 12.;
        byte((0.5 - sat * 0.5 * (k - 3.).min(9. - k).clamp(-1., 1.)) * 255.)
    })
}
const DENSE: bool = true;

#[derive(Default, Clone)]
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
        self.phase += h.num("speed") / 30.0;
        let t = self.phase;

        for &[x, y] in h.points {
            let (u, v) = (x as f64 - n("cx"), y as f64 - n("cy"));
            let angle = v.atan2(u) * 180. / PI;
            let hue = ((angle + u.hypot(v) * n("twist") / 20. + t) % 360. + 360.) % 360.;
            c.put(x.into(), y.into(), wheel(hue, 1.));
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
