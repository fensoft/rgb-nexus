// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: WattoRex
// Git repository: https://github.com/WattoRex/Effects_SignalRGB
// Git commit: 636be1db04d6ad1c6cb89402c01d246f190abf37
// Source: https://github.com/WattoRex/Effects_SignalRGB/blob/636be1db04d6ad1c6cb89402c01d246f190abf37/STATIQUE/StatiqueRespiration.html
// Source SHA-256: caacc570eaeb47a6bda111da47bddf774ef6508cc910c57fb56f4635ea8ca54a
// Kernel SHA-256: a3d58a47db919452b25b2a1d7494874218c14abaf3875e864976df5f05f38003  interaction/common.rs
// Kernel SHA-256: 131aa0a58d7811117c1b5d10e65e8e84914e3e9bc3cb2f8bc6c46030420fc50d  interaction/breathing.rs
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
    key: "caacc570eaeb47a6bda111da47bddf774ef6508cc910c57fb56f4635ea8ca54a",
    title: "Statique - Respiration",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("interaction/common.rs");
const PACK: bool = false;

light_kernel!("interaction/breathing.rs");
#[derive(Default)]
struct Kernel {
    prev: f64,
    breathing: Breathing,
}
impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let dt = (h.time - self.prev) / 1000.;
        self.prev = h.time;
        self.breathing.render(c, h, dt);
    }
}
impl Snapshot for Kernel {}
