// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: W141-ID
// Git repository: https://github.com/W141-ID/SignalRGBCustomEffectsLib
// Git commit: de534d6f61205d2436fa8a4dbcadea25dd9b079b
// Source: https://github.com/W141-ID/SignalRGBCustomEffectsLib/blob/de534d6f61205d2436fa8a4dbcadea25dd9b079b/originaleffects/BombingRun.html
// Source SHA-256: 29bead209a203176ee45467131604b47988e2c60031c62f3ea98bbeecc8dc984
// Kernel SHA-256: cff1e3c47a0a18ed2fc00af6a306f9bb9370febec281a1fa0bca51163a4580ff  interaction/bombs.rs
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
    key: "29bead209a203176ee45467131604b47988e2c60031c62f3ea98bbeecc8dc984",
    title: "Bombing Run",
    audio: false,
    taps: true,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("interaction/bombs.rs");

impl Snapshot for Kernel {}
