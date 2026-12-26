// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Backwards
// Git repository: https://github.com/BackwardsUser/html-rgb-bridge
// Git commit: b88b8a2fbab497bb76e5a5af370b8a078c0b1477
// Source: https://github.com/BackwardsUser/html-rgb-bridge/blob/b88b8a2fbab497bb76e5a5af370b8a078c0b1477/effects/tidepool.html
// Source SHA-256: a080e623a694f131739d949f032e4c6e193bd41c652ade7be9af401dfc3d4f09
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
    key: "a080e623a694f131739d949f032e4c6e193bd41c652ade7be9af401dfc3d4f09",
    title: "Tidepool",
    audio: false,
    taps: false,
    dense: true,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

fn palette(key: &str) -> [[u8; 3]; 3] {
    match key {
        "Ember" => [[40, 0, 0], [255, 60, 0], [255, 210, 90]],
        "Moss" => [[4, 28, 10], [50, 160, 40], [220, 255, 120]],
        "Neon" => [[70, 0, 160], [255, 0, 140], [0, 255, 220]],
        _ => [[3, 18, 60], [0, 130, 200], [120, 255, 230]],
    }
}
const DENSE: bool = true;

#[derive(Default, Clone)]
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

        self.phase += elapsed * n("speed") * 0.15 * if h.flag("reverse") { -1. } else { 1. };
        let t = self.phase;
        let pal = palette(h.text("palette"));
        let s = 11. - n("scale");
        for &[x, y] in h.points {
            if x >= 80 || y >= 50 {
                continue;
            }
            let (u, v) = (x as f64 / 80. * s, y as f64 / 50. * s);
            let w =
                (u * 1.3 + t).sin() + (v * 1.7 - t * 0.8).sin() + ((u + v) * 0.9 + t * 1.3).sin();
            let p = ((w + 3.) / 6.).clamp(0., 1.) * 2.;
            let i = usize::from(p >= 1.);
            c.put(
                x.into(),
                y.into(),
                [0, 1, 2].map(|k| {
                    let a = pal[i][k] as f64;
                    byte(a + (pal[i + 1][k] as f64 - a) * (p - i as f64))
                }),
            );
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
