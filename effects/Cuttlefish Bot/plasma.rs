// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Cuttlefish Bot
// Git repository: https://github.com/Coral-coder/Cuttlefish
// Git commit: 961183114fd92e8449166dd5ac376cfda52f1996
// Source: https://github.com/Coral-coder/Cuttlefish/blob/961183114fd92e8449166dd5ac376cfda52f1996/effects/Plasma.html
// Source SHA-256: c9ae501dd59f945ca3d1a19207a116f5f5785746dec7add90d424cc5af07fe96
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
    key: "c9ae501dd59f945ca3d1a19207a116f5f5785746dec7add90d424cc5af07fe96",
    title: "Plasma",
    audio: false,
    taps: false,
    dense: true,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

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
        self.phase += h.num("speed") / 800.0;
        let t = self.phase;

        let (a, b) = (hex(h.text("colorA")), hex(h.text("colorB")));
        let s = n("scale") / 1000.;
        for &[x, y] in h.points {
            let (x, y) = (x as f64, y as f64);
            let v = ((x * s * 3. + t * 3.).sin()
                + (y * s * 4. + t * 2.).sin()
                + ((x + y) * s * 2. + t).sin()
                + ((x - 160.).hypot(y - 100.) * s * 4. - t * 4.).sin())
                / 4.;
            c.put(
                x,
                y,
                [0, 1, 2].map(|i| byte(a[i] + (b[i] - a[i]) * (0.5 + 0.5 * v))),
            );
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
