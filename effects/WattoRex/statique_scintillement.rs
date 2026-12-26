// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: WattoRex
// Git repository: https://github.com/WattoRex/Effects_SignalRGB
// Git commit: 636be1db04d6ad1c6cb89402c01d246f190abf37
// Source: https://github.com/WattoRex/Effects_SignalRGB/blob/636be1db04d6ad1c6cb89402c01d246f190abf37/STATIQUE/StatiqueScintillement.html
// Source SHA-256: 3833e335eaabe39fb50b14d4e1ea185efcf5f821ed4a6acbe05af3d88c35323d
// Kernel SHA-256: a3d58a47db919452b25b2a1d7494874218c14abaf3875e864976df5f05f38003  interaction/common.rs
// Kernel SHA-256: 63d785e2d9b6a378767da2f690ea2cba60ea11668dcda515accf512dbe7ee35d  interaction/twinkle.rs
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
    key: "3833e335eaabe39fb50b14d4e1ea185efcf5f821ed4a6acbe05af3d88c35323d",
    title: "Statique - Scintillement",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("interaction/common.rs");
const PACK: bool = false;

light_kernel!("interaction/twinkle.rs");
#[derive(Default)]
struct Kernel {
    prev: f64,
    twinkle: Twinkle,
}
impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let dt = (h.time - self.prev) / 1000.;
        self.prev = h.time;
        let dt = dt.min(0.05);
        self.twinkle.render(c, h, dt);
    }
}
impl Snapshot for Kernel {}
