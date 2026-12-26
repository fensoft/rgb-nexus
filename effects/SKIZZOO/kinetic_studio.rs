// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: SKIZZOO
// Git repository: https://github.com/SKIZZOO/OmniSpectrum-Pro
// Git commit: 004cfe30c44c7f16d17d7d3783a8debc5ac5c542
// Source: https://github.com/SKIZZOO/OmniSpectrum-Pro/blob/004cfe30c44c7f16d17d7d3783a8debc5ac5c542/Kinetic%20Studio.html
// Source SHA-256: 70a7c11ea6d4588b62b045d501eb166da4af1742d4047e0eb8f1a31941b82cf5
// Kernel SHA-256: 5bfa2499ecfcd4c46d96dfe7ddb1ea522c7510ec02f7a02faabc8edf58c318bc  audio/studio.rs
// Kernel SHA-256: bfc53f290f3af156195bf9238c8da10acc2bbd96a68ceda5067dfe3a5f7876fe  audio/kinetic.rs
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
    key: "70a7c11ea6d4588b62b045d501eb166da4af1742d4047e0eb8f1a31941b82cf5",
    title: "Kinetic Studio",
    audio: true,
    taps: true,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("audio/studio.rs");

light_kernel!("audio/kinetic.rs");

impl Snapshot for Kernel {}
