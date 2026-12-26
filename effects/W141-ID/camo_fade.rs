// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: W141-ID
// Git repository: https://github.com/W141-ID/SignalRGBCustomEffectsLib
// Git commit: de534d6f61205d2436fa8a4dbcadea25dd9b079b
// Source: https://github.com/W141-ID/SignalRGBCustomEffectsLib/blob/de534d6f61205d2436fa8a4dbcadea25dd9b079b/originaleffects/CamoFade.html
// Source SHA-256: 12f91548c16e1f8d777e135fcc1d8eaae224a2ed31b09e10a41506e47b74dc25
// Kernel SHA-256: 2ce97f234514011a9f5dd40e364baf39b7a78d859b5a049fadb3289b024e05ec  interaction/camo.rs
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
    key: "12f91548c16e1f8d777e135fcc1d8eaae224a2ed31b09e10a41506e47b74dc25",
    title: "Camo Fade",
    audio: false,
    taps: true,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("interaction/camo.rs");

impl Snapshot for Kernel {}
