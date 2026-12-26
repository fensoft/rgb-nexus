// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Cuttlefish Bot
// Git repository: https://github.com/Coral-coder/Cuttlefish
// Git commit: 961183114fd92e8449166dd5ac376cfda52f1996
// Source: https://github.com/Coral-coder/Cuttlefish/blob/961183114fd92e8449166dd5ac376cfda52f1996/effects/Audio_Spectrum.html
// Source SHA-256: 684458b3029efd231525a4abce5d04b5e27f8c2f13944f114094563b4310a44a
// Kernel SHA-256: aa774be6bf035406cc87daa3a7f740f4848092aeb5c2d4d62c40a477ef4b1190  audio/spectrum.rs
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
    key: "684458b3029efd231525a4abce5d04b5e27f8c2f13944f114094563b4310a44a",
    title: "Audio Spectrum",
    audio: true,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("audio/spectrum.rs");

impl Snapshot for Kernel {}
