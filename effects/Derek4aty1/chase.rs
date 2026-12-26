// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Derek4aty1
// Git repository: https://github.com/Derek4aty1/signalrgb-extras
// Git commit: 4fbe79b43ab842ee42da8a966e20ae35d2c48784
// Source: https://github.com/Derek4aty1/signalrgb-extras/blob/4fbe79b43ab842ee42da8a966e20ae35d2c48784/Effects/Chase/Chase.html
// Source SHA-256: a45a92ed01873a396019903e0e5ef3e5c9b28419ea4a6aaeef165a84e9a30ac1
// Kernel SHA-256: ec590c9d895da30aa9a1bb00b018bdab24af28633691d155f6da56b4fc2df3d0  grid/clock.rs
// Kernel SHA-256: 3855f5c2a079a2ff71a1d54e2751da75750430db89e295e95f8b521f04be4ccd  grid/chase.rs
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
    key: "a45a92ed01873a396019903e0e5ef3e5c9b28419ea4a6aaeef165a84e9a30ac1",
    title: "Chase",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("grid/clock.rs");

light_kernel!("grid/chase.rs");

impl Snapshot for Kernel {}
