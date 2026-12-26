// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: SKIZZOO
// Git repository: https://github.com/SKIZZOO/OmniSpectrum-Pro
// Git commit: 004cfe30c44c7f16d17d7d3783a8debc5ac5c542
// Source: https://github.com/SKIZZOO/OmniSpectrum-Pro/blob/004cfe30c44c7f16d17d7d3783a8debc5ac5c542/Cosmic%20Studio.html
// Source SHA-256: 71b3fed544d1fdf3465cab546b37e079ad275e94bc4faf1fddae40a301388066
// Kernel SHA-256: 5bfa2499ecfcd4c46d96dfe7ddb1ea522c7510ec02f7a02faabc8edf58c318bc  audio/studio.rs
// Kernel SHA-256: c9a022e46c26ea89b76ce3040e57f65e93557ba5caf0212c6c0afea10db0fa3e  audio/cosmic.rs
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
    key: "71b3fed544d1fdf3465cab546b37e079ad275e94bc4faf1fddae40a301388066",
    title: "Cosmic Studio",
    audio: true,
    taps: true,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("audio/studio.rs");

light_kernel!("audio/cosmic.rs");

impl Snapshot for Kernel {}
