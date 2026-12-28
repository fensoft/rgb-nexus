// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Gabriele Russo
// Git repository: https://github.com/MrMoraleDev/Lightloom
// Git commit: dc315ec5aa5aa6604a19438ab458bc6f1d0cbfd1
// Source: https://github.com/MrMoraleDev/Lightloom/blob/dc315ec5aa5aa6604a19438ab458bc6f1d0cbfd1/effects/starfield.html
// Source SHA-256: bd3b544fa2d67c50e7f3fa883f1e0720854dcc1405b6d47c7851fb59f3259fa2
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
    key: "bd3b544fa2d67c50e7f3fa883f1e0720854dcc1405b6d47c7851fb59f3259fa2",
    title: "Starfield",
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
    stars: Vec<[f64; 3]>,
}
impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {
        h.seed.set(7);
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

        let t = self.phase;

        let spawn = || {
            [
                (h.random() - 0.5) * 320.,
                (h.random() - 0.5) * 200.,
                0.2 + h.random() * 0.8,
            ]
        };
        self.stars
            .resize_with(n("stars").clamp(20., 400.).round() as usize, spawn);
        c.fill_rect(0., 0., 320., 200., "rgba(0,0,0,0.35)");
        let step = n("speed") / 100. * dt;
        let stars = self.stars.iter_mut().filter_map(|s| {
            s[2] -= step;
            if s[2] <= 0.02 {
                *s = spawn();
            }
            let (x, y) = (160. + s[0] / s[2], 100. + s[1] / s[2]);
            if !(0. ..320.).contains(&x) || !(0. ..200.).contains(&y) {
                *s = spawn();
                return None;
            }
            Some((x, y, ((1. - s[2]) * 3.).max(0.6)))
        });
        c.star_discs(h.text("starColor"), stars);
    }
}
impl Snapshot for Kernel {}
