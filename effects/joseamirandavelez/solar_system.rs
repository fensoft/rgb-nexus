// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/joseamirandavelez/SolarSystem
// Git commit: 57eab83827564509655f25aacb7df15de83d541d
// Source: https://github.com/joseamirandavelez/SolarSystem/blob/57eab83827564509655f25aacb7df15de83d541d/SolarSystem.html
// Source SHA-256: 59b160cc3e860f7a1dbdbfd3390c2fc3acd6553d70a5a3f2eaac382d3105708d
// Kernel SHA-256: c189f81a9141bd4ae9c63c34ef1bb6ca586c4aa55b60f1777bc8b1e5982c1645  grid/solar.rs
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
    key: "59b160cc3e860f7a1dbdbfd3390c2fc3acd6553d70a5a3f2eaac382d3105708d",
    title: "Solar System",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("grid/solar.rs");

impl Snapshot for Kernel {}
