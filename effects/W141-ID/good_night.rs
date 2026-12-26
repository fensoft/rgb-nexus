// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: W141-ID
// Git repository: https://github.com/W141-ID/SignalRGBCustomEffectsLib
// Git commit: de534d6f61205d2436fa8a4dbcadea25dd9b079b
// Source: https://github.com/W141-ID/SignalRGBCustomEffectsLib/blob/de534d6f61205d2436fa8a4dbcadea25dd9b079b/originaleffects/GoodNight.html
// Source SHA-256: af3f18766fc4420e451e44fd293eb77d2af541086755182633f609c492d4a039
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
    key: "af3f18766fc4420e451e44fd293eb77d2af541086755182633f609c492d4a039",
    title: "Good Night!",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("visual/solid.rs");

impl Snapshot for Kernel {}
