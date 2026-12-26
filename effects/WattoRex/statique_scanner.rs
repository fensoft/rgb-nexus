// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: WattoRex
// Git repository: https://github.com/WattoRex/Effects_SignalRGB
// Git commit: 636be1db04d6ad1c6cb89402c01d246f190abf37
// Source: https://github.com/WattoRex/Effects_SignalRGB/blob/636be1db04d6ad1c6cb89402c01d246f190abf37/STATIQUE/StatiqueScanner.html
// Source SHA-256: 86b2fa76e49f212898676e80997e491cb1aedd8f6dae1067e9836a4a1fd50780
// Kernel SHA-256: a3d58a47db919452b25b2a1d7494874218c14abaf3875e864976df5f05f38003  interaction/common.rs
// Kernel SHA-256: ae9304d890efa5180de05af7d48b3c0ab86fdf4669b77e643a46c741556ee854  interaction/scanner.rs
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
    key: "86b2fa76e49f212898676e80997e491cb1aedd8f6dae1067e9836a4a1fd50780",
    title: "Statique - Scanner",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("interaction/common.rs");
const PACK: bool = false;

light_kernel!("interaction/scanner.rs");
#[derive(Default)]
struct Kernel {
    prev: f64,
    scanner: Scanner,
}
impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let dt = (h.time - self.prev) / 1000.;
        self.prev = h.time;
        self.scanner.render(c, h, dt);
    }
}
impl Snapshot for Kernel {}
