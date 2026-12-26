// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Gabriele Russo
// Git repository: https://github.com/MrMoraleDev/Lightloom
// Git commit: dc315ec5aa5aa6604a19438ab458bc6f1d0cbfd1
// Source: https://github.com/MrMoraleDev/Lightloom/blob/dc315ec5aa5aa6604a19438ab458bc6f1d0cbfd1/effects/audio-bars.html
// Source SHA-256: 4d3ae7ba6c7fb4530a2a1b9099d2d279767033444b1d53ad0ba33a25f4fd1817
// Kernel SHA-256: 1d83377aa2d5b706bb89dcc7053c39004cd3431d823bea4a9ba0912eaa75c7e2  audio/bars.rs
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
    key: "4d3ae7ba6c7fb4530a2a1b9099d2d279767033444b1d53ad0ba33a25f4fd1817",
    title: "Audio Bars",
    audio: true,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("audio/bars.rs");

impl Snapshot for Kernel {}
