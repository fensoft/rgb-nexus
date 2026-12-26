// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: WattoRex
// Git repository: https://github.com/WattoRex/Effects_SignalRGB
// Git commit: 636be1db04d6ad1c6cb89402c01d246f190abf37
// Source: https://github.com/WattoRex/Effects_SignalRGB/blob/636be1db04d6ad1c6cb89402c01d246f190abf37/STATIQUE/StatiqueVague.html
// Source SHA-256: c3356ef93f1ca5018dd191594f78a0ab08daf2af0d4d651add94562990e54905
// Kernel SHA-256: a3d58a47db919452b25b2a1d7494874218c14abaf3875e864976df5f05f38003  interaction/common.rs
// Kernel SHA-256: 61de5e7d1cfaaa230e4cc287282767a35c57a918304b4b97fbd3f4e0e7bd287c  interaction/pixels.rs
// Kernel SHA-256: f8ef8b62e023f2968d7fcd8f9d62e77064d0e3fe48a1ba0758b1a2d6ea1d3410  interaction/wave.rs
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
    key: "c3356ef93f1ca5018dd191594f78a0ab08daf2af0d4d651add94562990e54905",
    title: "Statique - Vague",
    audio: false,
    taps: false,
    dense: true,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("interaction/common.rs");
const PACK: bool = false;

light_kernel!("interaction/pixels.rs");

light_kernel!("interaction/wave.rs");
#[derive(Default, Clone)]
struct Kernel {
    prev: f64,
    wave: Wave,
}
impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let dt = (h.time - self.prev) / 1000.;
        self.prev = h.time;
        self.wave.render(c, h, dt);
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
