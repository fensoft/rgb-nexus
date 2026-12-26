// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Derek4aty1
// Git repository: https://github.com/Derek4aty1/signalrgb-extras
// Git commit: 8d17366cd2a8aa2cb77f9bd86385de6b91c8cb5a
// Source: https://github.com/Derek4aty1/signalrgb-extras/blob/8d17366cd2a8aa2cb77f9bd86385de6b91c8cb5a/Effects/Floating%20Bubbles/FloatingBubbles.html
// Source SHA-256: e2f8fddbabdc877bc3f97a2ad6521ea781b2f6ce73010edcf69ef02edf4eebb8
// Kernel SHA-256: 154341b061af387cb1559b8cbd43369f58e55bef9858969780f79c518143ecfb  visual/bubbles.rs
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
    key: "e2f8fddbabdc877bc3f97a2ad6521ea781b2f6ce73010edcf69ef02edf4eebb8",
    title: "Floating Bubbles",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("visual/bubbles.rs");

impl Snapshot for Kernel {}
