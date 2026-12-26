// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: WattoRex
// Git repository: https://github.com/WattoRex/Effects_SignalRGB
// Git commit: 636be1db04d6ad1c6cb89402c01d246f190abf37
// Source: https://github.com/WattoRex/Effects_SignalRGB/blob/636be1db04d6ad1c6cb89402c01d246f190abf37/AUDIO/AudioSpectre.html
// Source SHA-256: b20e548fb08019522dbead4898d90aa71820ceb2597c977dba0a6409b3b21212
// Kernel SHA-256: 01623e4de8ce08c1b3449915eac59abee507e2cd147625d61525b16f8f6c69d0  audio/pack.rs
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
    key: "b20e548fb08019522dbead4898d90aa71820ceb2597c977dba0a6409b3b21212",
    title: "Audio - Spectre",
    audio: true,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};
const MODE: &str = "Spectrum";

light_kernel!("audio/pack.rs");

impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        self.render(c, h);
    }
}
impl Snapshot for Kernel {}
