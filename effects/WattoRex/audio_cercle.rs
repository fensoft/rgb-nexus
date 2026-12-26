// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: WattoRex
// Git repository: https://github.com/WattoRex/Effects_SignalRGB
// Git commit: 636be1db04d6ad1c6cb89402c01d246f190abf37
// Source: https://github.com/WattoRex/Effects_SignalRGB/blob/636be1db04d6ad1c6cb89402c01d246f190abf37/AUDIO/AudioCercle.html
// Source SHA-256: 479d49c19163bbc8d9b379c301551544b3c5802c67a69fdef44e6bafa16a97d3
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
    key: "479d49c19163bbc8d9b379c301551544b3c5802c67a69fdef44e6bafa16a97d3",
    title: "Audio - Cercle",
    audio: true,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};
const MODE: &str = "Circle";

light_kernel!("audio/pack.rs");

impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        self.render(c, h);
    }
}
impl Snapshot for Kernel {}
