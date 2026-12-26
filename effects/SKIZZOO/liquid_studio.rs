// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: SKIZZOO
// Git repository: https://github.com/SKIZZOO/OmniSpectrum-Pro
// Git commit: 004cfe30c44c7f16d17d7d3783a8debc5ac5c542
// Source: https://github.com/SKIZZOO/OmniSpectrum-Pro/blob/004cfe30c44c7f16d17d7d3783a8debc5ac5c542/Liquid%20Studio.html
// Source SHA-256: 00fa7fa69a8279e14423d74b83d12aad6f9d15674c471dae6932d047582ffcc7
// Kernel SHA-256: 5bfa2499ecfcd4c46d96dfe7ddb1ea522c7510ec02f7a02faabc8edf58c318bc  audio/studio.rs
// Kernel SHA-256: 95ed8a6f0bc1102f162a5638622e60d3528acdbf6e078a870dc07970848362c8  audio/liquid.rs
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
    key: "00fa7fa69a8279e14423d74b83d12aad6f9d15674c471dae6932d047582ffcc7",
    title: "Liquid Studio",
    audio: true,
    taps: true,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("audio/studio.rs");

light_kernel!("audio/liquid.rs");

impl Snapshot for Kernel {}
