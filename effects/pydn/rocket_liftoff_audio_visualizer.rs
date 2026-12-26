// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: pydn
// Git repository: https://github.com/pydn/signalrgb-effects
// Git commit: e3a91a3ee22319f27cef2b392048d8fd70b2fbe8
// Source: https://github.com/pydn/signalrgb-effects/blob/e3a91a3ee22319f27cef2b392048d8fd70b2fbe8/RocketLiftOff.html
// Source SHA-256: e233fe23681eef8db1fccb154727c783c047bd3d421bffc50d7a7ce11108a1b4
// Kernel SHA-256: 59a735a175a675ec4ad89f802d6ce215fb8b5eb663abbd18be2f700394d1b1c9  audio/rocket.rs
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
    key: "e233fe23681eef8db1fccb154727c783c047bd3d421bffc50d7a7ce11108a1b4",
    title: "Rocket Liftoff (Audio Visualizer)",
    audio: true,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("audio/rocket.rs");

impl Snapshot for Kernel {}
