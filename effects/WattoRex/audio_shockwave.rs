// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: WattoRex
// Git repository: https://github.com/WattoRex/Effects_SignalRGB
// Git commit: 636be1db04d6ad1c6cb89402c01d246f190abf37
// Source: https://github.com/WattoRex/Effects_SignalRGB/blob/636be1db04d6ad1c6cb89402c01d246f190abf37/AUDIO/AudioShockwave.html
// Source SHA-256: 92c5b8c9709286a6826fa84c76b026483760e5d330dd4587be4dd7a36c78cd19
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
    key: "92c5b8c9709286a6826fa84c76b026483760e5d330dd4587be4dd7a36c78cd19",
    title: "Audio - Shockwave",
    audio: true,
    taps: true,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};
const MODE: &str = "Shockwave";

light_kernel!("audio/pack.rs");

impl Light for Kernel {
    fn tap(&mut self, _c: &mut Canvas, h: &Host, x: f64, y: f64) {
        if (MODE == "Shockwave" || h.text("audioMode") == "Shockwave") && h.flag("keyWaves") {
            self.ring(x, y, 45.0, 0.7);
        }
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        self.render(c, h);
    }
}
impl Snapshot for Kernel {}
