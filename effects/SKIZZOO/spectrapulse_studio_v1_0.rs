// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: SKIZZOO
// Git repository: https://github.com/SKIZZOO/OmniSpectrum-Pro
// Git commit: ac7de2c8f1b0c7060187ca38fb382c864fb24949
// Source: https://github.com/SKIZZOO/OmniSpectrum-Pro/blob/ac7de2c8f1b0c7060187ca38fb382c864fb24949/SpectraPulse%20Studio%20v1.0.html
// Source SHA-256: 18e2660a302967c7ba2b2291f28b65819b823a59f1c42514fa358cb601ebb99d
// Kernel SHA-256: ddc14740498ca05da1d036451d4d16a72fd87d4ce8cc254469c63d64a80b339d  eq/omni.rs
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
    key: "18e2660a302967c7ba2b2291f28b65819b823a59f1c42514fa358cb601ebb99d",
    title: "SpectraPulse Studio v1.0",
    audio: true,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};
const MODERN: bool = false;

light_kernel!("eq/omni.rs");

impl Snapshot for Kernel {}
