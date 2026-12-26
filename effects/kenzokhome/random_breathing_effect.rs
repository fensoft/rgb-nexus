// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: kenzokhome
// Git repository: https://github.com/kenzokhome/signalRGB-random-breathing
// Git commit: 91786dbbcecc1d66748b50a7f8477683817f5492
// Source: https://github.com/kenzokhome/signalRGB-random-breathing/blob/91786dbbcecc1d66748b50a7f8477683817f5492/random_breathing.html
// Source SHA-256: 806b0450a44ee39b844aacb054b56e2b733846715ba6c738857691ee28060efd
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
    key: "806b0450a44ee39b844aacb054b56e2b733846715ba6c738857691ee28060efd",
    title: "Random Breathing Effect",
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
    hue: f64,
    falling: bool,
    hold: f64,
}
impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {
        self.hue = h.random() * 360.;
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

        if !self.falling {
            self.phase += n("speed") * 0.001;
            if self.phase >= 1. {
                self.falling = true;
                self.phase = 1.;
                self.hold = n("holdDuration");
            }
        } else if self.hold > 0. {
            self.hold -= 1.;
        } else {
            self.phase -= n("speed") * 0.001;
            if self.phase <= 0. {
                self.falling = false;
                self.hue = h.random() * 360.;
            }
        }
        c.fill_rect(0., 0., 320., 200., &hsl(self.hue, 100., 50. * self.phase));
    }
}
impl Snapshot for Kernel {}
