// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: SKIZZOO
// Git repository: https://github.com/SKIZZOO/OmniSpectrum-Pro
// Git commit: 004cfe30c44c7f16d17d7d3783a8debc5ac5c542
// Source: https://github.com/SKIZZOO/OmniSpectrum-Pro/blob/004cfe30c44c7f16d17d7d3783a8debc5ac5c542/SpectraPulse%20Studio.html
// Source SHA-256: 0ed6d2d4c6c1921add5768cce360975653c06a5de3a2d031df3dacb0c84d38c5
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
    key: "0ed6d2d4c6c1921add5768cce360975653c06a5de3a2d031df3dacb0c84d38c5",
    title: "SpectraPulse Studio",
    audio: true,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};
const MODERN: bool = true;

light_kernel!("eq/omni.rs");

impl Snapshot for Kernel {}
