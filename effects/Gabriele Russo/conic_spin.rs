// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Gabriele Russo
// Git repository: https://github.com/MrMoraleDev/Lightloom
// Git commit: dc315ec5aa5aa6604a19438ab458bc6f1d0cbfd1
// Source: https://github.com/MrMoraleDev/Lightloom/blob/dc315ec5aa5aa6604a19438ab458bc6f1d0cbfd1/effects/conic-spin.html
// Source SHA-256: 2b0f01243f42efc060fbcf249c49d583bf96a7b36d01a5e71f2ad90080779078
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
    key: "2b0f01243f42efc060fbcf249c49d583bf96a7b36d01a5e71f2ad90080779078",
    title: "Conic Spin",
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

        self.phase += dt * n("speed") * 0.06 * if h.flag("reverse") { -1. } else { 1. };
        let colors: Vec<_> = (0..=6)
            .map(|i| hsl(i as f64 * 60., n("saturation").clamp(0., 100.), 50.))
            .collect();
        let stops: Vec<_> = colors
            .iter()
            .enumerate()
            .map(|(i, s)| (i as f64 / 6., s.as_str()))
            .collect();
        // The shim maps three-argument gradients to linear ones with a zero fourth argument.
        c.fill_rect(
            0.,
            0.,
            320.,
            200.,
            &linear(self.phase, 160., 100., 0., &stops),
        );
    }
}
impl Snapshot for Kernel {}
