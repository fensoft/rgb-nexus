// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Derek4aty1
// Git repository: https://github.com/Derek4aty1/signalrgb-extras
// Git commit: 55fbe9ccdac40a7461147ccd2e6a174843a1b72e
// Source: https://github.com/Derek4aty1/signalrgb-extras/blob/55fbe9ccdac40a7461147ccd2e6a174843a1b72e/Effects/Custom%20Color%20Cycle/CustomColorCycle.html
// Source SHA-256: b745446be6ac5d34b8babf13ae43b41a48e4dba62fe041051a07208e2dafb99c
// Kernel SHA-256: 18d164dbe9f166eba1c43d8b799492a58867e1b061cca47176bb18d31f2766fe  visual/cycle.rs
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
    key: "b745446be6ac5d34b8babf13ae43b41a48e4dba62fe041051a07208e2dafb99c",
    title: "Custom Color Cycle",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};
const MILLISECONDS: &[f64] = &[
    10000.0, 9000.0, 8000.0, 7000.0, 6000.0, 5000.0, 4000.0, 3000.0, 2500.0, 2000.0, 1500.0,
    1000.0, 750.0, 500.0, 250.0,
];

light_kernel!("visual/cycle.rs");

impl Snapshot for Kernel {}
