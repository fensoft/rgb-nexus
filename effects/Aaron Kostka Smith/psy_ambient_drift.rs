// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Aaron Kostka Smith
// Git repository: https://github.com/akostkasmith/signalrgb-effects
// Git commit: f5cc245066cb659df0f8dc64062c629d5d9939a2
// Source: https://github.com/akostkasmith/signalrgb-effects/blob/f5cc245066cb659df0f8dc64062c629d5d9939a2/effects/PsyAmbientDrift.html
// Source SHA-256: 4a67f8690509b1bc7af4fe0039c0c46f4a8ddd057f9cc21ff949c2c4f51e7667
// Kernel SHA-256: c01c0ce1e7bf2ae0d8f564826e4242375d549f4e9bcd727a41eb29d6e7920e4f  audio/drift.rs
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
    key: "4a67f8690509b1bc7af4fe0039c0c46f4a8ddd057f9cc21ff949c2c4f51e7667",
    title: "Psy Ambient Drift",
    audio: true,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("audio/drift.rs");

impl Snapshot for Kernel {}
