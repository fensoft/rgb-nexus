// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: WattoRex
// Git repository: https://github.com/WattoRex/Effects_SignalRGB
// Git commit: 636be1db04d6ad1c6cb89402c01d246f190abf37
// Source: https://github.com/WattoRex/Effects_SignalRGB/blob/636be1db04d6ad1c6cb89402c01d246f190abf37/STATIQUE/StatiqueDegrade.html
// Source SHA-256: aab559e8faa30e30d1eb1e427ef7049d80b1dd6c8f88156827ce2be3eaf88592
// Kernel SHA-256: a3d58a47db919452b25b2a1d7494874218c14abaf3875e864976df5f05f38003  interaction/common.rs
// Kernel SHA-256: 61de5e7d1cfaaa230e4cc287282767a35c57a918304b4b97fbd3f4e0e7bd287c  interaction/pixels.rs
// Kernel SHA-256: 9d1e1e7664fff3b9abe231f100604344eb6ad5853ee6bf4b1cad7c799b11d065  interaction/gradient.rs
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
    key: "aab559e8faa30e30d1eb1e427ef7049d80b1dd6c8f88156827ce2be3eaf88592",
    title: "Statique - Degrade",
    audio: false,
    taps: false,
    dense: true,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("interaction/common.rs");
const PACK: bool = false;

light_kernel!("interaction/pixels.rs");

light_kernel!("interaction/gradient.rs");
#[derive(Default, Clone)]
struct Kernel {
    prev: f64,
    gradient: Gradient,
}
impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let dt = (h.time - self.prev) / 1000.;
        self.prev = h.time;
        self.gradient.render(c, h, dt);
    }
}
impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
