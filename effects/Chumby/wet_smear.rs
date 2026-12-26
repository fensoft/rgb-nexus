// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Chumby
// Git repository: https://github.com/iAmChumby/canvas-rgb
// Git commit: bfa309026763e75d04f0bdc1ed4ffd5fd0525506
// Source: https://github.com/iAmChumby/canvas-rgb/blob/bfa309026763e75d04f0bdc1ed4ffd5fd0525506/crates/canvas-daemon/stock-effects/wet-smear.html
// Source SHA-256: 786e518266d61e7b64af51da5d81bdbfaeeedea3256dd8cc7b92ed5b32d25f5d
// Kernel SHA-256: 64312feaf9c057bbfa01fd91cc9100b0af9ca323bd2b03735a8a819abecb57b9  organic/pigment.rs
// Kernel SHA-256: 38122470d1770d00d1804bd92cf52a7b7ce2b1756e4026bfe0ef377a99a410c1  organic/smear.rs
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
    key: "786e518266d61e7b64af51da5d81bdbfaeeedea3256dd8cc7b92ed5b32d25f5d",
    title: "Wet Smear",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("organic/pigment.rs");

light_kernel!("organic/smear.rs");

impl Snapshot for Kernel {}
