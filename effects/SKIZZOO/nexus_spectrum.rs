// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: SKIZZOO
// Git repository: https://github.com/SKIZZOO/OmniSpectrum-Pro
// Git commit: 004cfe30c44c7f16d17d7d3783a8debc5ac5c542
// Source: https://github.com/SKIZZOO/OmniSpectrum-Pro/blob/004cfe30c44c7f16d17d7d3783a8debc5ac5c542/Nexus%20Spectrum.html
// Source SHA-256: 7b9824ff7ee67fb03fd1460ab9c9215d72a968901277890bc6cc675d9d645663
// Kernel SHA-256: 2af3d376f028f5761a09af2a13206b2991340a8fffc2fc499a32a1503bc8541f  audio/nexus.rs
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
    key: "7b9824ff7ee67fb03fd1460ab9c9215d72a968901277890bc6cc675d9d645663",
    title: "Nexus Spectrum",
    audio: true,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("audio/nexus.rs");

impl Snapshot for Kernel {}
