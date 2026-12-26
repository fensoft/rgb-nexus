// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Fernando Flores
// Git repository: https://github.com/fernandog555/lcd-style-project
// Git commit: 2d46642fa91bd4ed45245d88585d75ac49097886
// Source: https://github.com/fernandog555/lcd-style-project/blob/2d46642fa91bd4ed45245d88585d75ac49097886/Corsair%20LCD%20Style.html
// Source SHA-256: f6f168aff53552b180e77ee262de26dc95000e943a7ee7f9fa4d4fd0736db739
// Kernel SHA-256: aed0191b0f19b9cfc3434a286959d14ab1a7bcbe8a58642c12322893c1d3768a  interaction/corsair.rs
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
    key: "f6f168aff53552b180e77ee262de26dc95000e943a7ee7f9fa4d4fd0736db739",
    title: "Corsair LCD Style",
    audio: false,
    taps: false,
    dense: false,
    calendar: true,
    create: || Box::<Kernel>::default(),
};

light_kernel!("interaction/corsair.rs");

impl Snapshot for Kernel {}
