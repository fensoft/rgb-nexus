// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: L30k
// Git repository: https://github.com/L30k/signalrgb-dual-fade
// Git commit: 88f12fbbff78a30d15558ddf3c1649ccc1b8c875
// Source: https://github.com/L30k/signalrgb-dual-fade/blob/88f12fbbff78a30d15558ddf3c1649ccc1b8c875/effects/DualFadeCounterflow.html
// Source SHA-256: 9799bd80399169e0b8724f8dcbbcbf778685fd85a893a23f856924cdad10ef9e
// Kernel SHA-256: 41a21bdb5fd68ae8725e303e6fe2bb38ff7c674e060e34eaf424b5d9e7c21648  rotating/counterflow.rs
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
    key: "9799bd80399169e0b8724f8dcbbcbf778685fd85a893a23f856924cdad10ef9e",
    title: "Dual Fade Counterflow",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("rotating/counterflow.rs");

impl Snapshot for Kernel {}
