// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: SKIZZOO
// Git repository: https://github.com/SKIZZOO/OmniSpectrum-Pro
// Git commit: 004cfe30c44c7f16d17d7d3783a8debc5ac5c542
// Source: https://github.com/SKIZZOO/OmniSpectrum-Pro/blob/004cfe30c44c7f16d17d7d3783a8debc5ac5c542/Sine%20Wave%20Studio.html
// Source SHA-256: 32d8c37aae609910b57d65ea52d41e15d959882a583ea88afc3385facaed87b3
// Kernel SHA-256: 9dfee6bc4602fe9341856685f277d1bd8511189154b464684c816fc72f21d4ba  audio/sine_studio.rs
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
    key: "32d8c37aae609910b57d65ea52d41e15d959882a583ea88afc3385facaed87b3",
    title: "Sine Wave Studio",
    audio: true,
    taps: true,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("audio/sine_studio.rs");

impl Snapshot for Kernel {}
