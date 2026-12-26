// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Derek4aty1
// Git repository: https://github.com/Derek4aty1/signalrgb-extras
// Git commit: 8d17366cd2a8aa2cb77f9bd86385de6b91c8cb5a
// Source: https://github.com/Derek4aty1/signalrgb-extras/blob/8d17366cd2a8aa2cb77f9bd86385de6b91c8cb5a/Effects/WLED%20Drift/WLEDDrift.html
// Source SHA-256: 3c0814e33a1a5d5d745c373dc8ebd5e5e470b682cd6d6137b58f3b2dc871312f
// Kernel SHA-256: f3a0617a81041633be461dfaa90c32fd31b8724bc2b4813b2f0e9ed06743af25  visual/drift.rs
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
    key: "3c0814e33a1a5d5d745c373dc8ebd5e5e470b682cd6d6137b58f3b2dc871312f",
    title: "WLED Drift",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("visual/drift.rs");

impl Snapshot for Kernel {}
