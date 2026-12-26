// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: W141-ID
// Git repository: https://github.com/W141-ID/SignalRGBCustomEffectsLib
// Git commit: de534d6f61205d2436fa8a4dbcadea25dd9b079b
// Source: https://github.com/W141-ID/SignalRGBCustomEffectsLib/blob/de534d6f61205d2436fa8a4dbcadea25dd9b079b/originaleffects/Multizone.html
// Source SHA-256: 2ce3d7280904a514919b8cd7f8d9897059439d718611c56bcd24b2f25c5751bc
// Kernel SHA-256: db7455aeaeec3436a7c8b179f134717a140374ad7ce783ed116f82624d5b7e93  grid/mix.rs
// Kernel SHA-256: 365c4e5e67909b9ee862d87b6aa6ee7e250a913adcb0d9c7e132606a95fa636f  grid/zones.rs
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
    key: "2ce3d7280904a514919b8cd7f8d9897059439d718611c56bcd24b2f25c5751bc",
    title: "Multizone",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("grid/mix.rs");

light_kernel!("grid/zones.rs");

impl Snapshot for Kernel {}
