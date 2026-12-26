// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: 150dd4c6b1ba3e9ff4c1320f84947fbed51044b6
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/150dd4c6b1ba3e9ff4c1320f84947fbed51044b6/effects/particle_eq_bars.html
// Source SHA-256: 82e23cf32981e24dc6841c90f3cce8a7c2137502ed262dbcd024de3ce23b4dfb
// Kernel SHA-256: 817d61514e529c50d24e649d370b6e5a43c6a51fb115326ac77cfa0e18de2862  eq/particles.rs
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
    key: "82e23cf32981e24dc6841c90f3cce8a7c2137502ed262dbcd024de3ce23b4dfb",
    title: "Particle EQ Bars",
    audio: true,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("eq/particles.rs");

impl Snapshot for Kernel {}
