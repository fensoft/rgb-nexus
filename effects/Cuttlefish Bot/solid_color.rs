// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Cuttlefish Bot
// Git repository: https://github.com/Coral-coder/Cuttlefish
// Git commit: 961183114fd92e8449166dd5ac376cfda52f1996
// Source: https://github.com/Coral-coder/Cuttlefish/blob/961183114fd92e8449166dd5ac376cfda52f1996/effects/Solid_Color.html
// Source SHA-256: 9d49774cc94ddad106f39cfb64cd570bfbba51b77711f82da4f6737a5f62b660
// Kernel SHA-256: 1ced3216f157146579b272249e9206985e5d3301b0912593fcf4eb0790569b92  visual/solid.rs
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
    key: "9d49774cc94ddad106f39cfb64cd570bfbba51b77711f82da4f6737a5f62b660",
    title: "Solid Color",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("visual/solid.rs");

impl Snapshot for Kernel {}
