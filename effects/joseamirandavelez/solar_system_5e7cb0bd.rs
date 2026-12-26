// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: e0563d5fc7393fb204ddea44f0482616bae55d6e
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/e0563d5fc7393fb204ddea44f0482616bae55d6e/effects/SolarSystem.html
// Source SHA-256: 5e7cb0bd1c726343876e69fca5d705588d70ab0371a681ce97ee3174c5c9871b
// Kernel SHA-256: c189f81a9141bd4ae9c63c34ef1bb6ca586c4aa55b60f1777bc8b1e5982c1645  grid/solar.rs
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
    key: "5e7cb0bd1c726343876e69fca5d705588d70ab0371a681ce97ee3174c5c9871b",
    title: "Solar System",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("grid/solar.rs");

impl Snapshot for Kernel {}
