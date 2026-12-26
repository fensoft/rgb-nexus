// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Gabriele Russo
// Git repository: https://github.com/MrMoraleDev/Lightloom
// Git commit: 0566c8b6f79d5449b2d5fe86c3c26a618d685c16
// Source: https://github.com/MrMoraleDev/Lightloom/blob/0566c8b6f79d5449b2d5fe86c3c26a618d685c16/tools/device-probe/coords.html
// Source SHA-256: 18d21acbf77f5153f2841a0dc6773bb965ae6ef6e99d8bb08f7c26d2545d52b3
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
    key: "18d21acbf77f5153f2841a0dc6773bb965ae6ef6e99d8bb08f7c26d2545d52b3",
    title: "Coordinate probe",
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

        let b = [64, 128, 192][(h.time / 4000.).floor() as usize % 3];
        for &[x, y] in h.points {
            let (x, y) = (x as f64, y as f64);
            c.put(
                x,
                y,
                [
                    (x * 255. / 319.).round() as u8,
                    (y * 255. / 199.).round() as u8,
                    b,
                ],
            );
        }
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
