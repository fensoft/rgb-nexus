// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Derek4aty1
// Git repository: https://github.com/Derek4aty1/signalrgb-extras
// Git commit: 8d17366cd2a8aa2cb77f9bd86385de6b91c8cb5a
// Source: https://github.com/Derek4aty1/signalrgb-extras/blob/8d17366cd2a8aa2cb77f9bd86385de6b91c8cb5a/Effects/WLED%20Black%20Hole/WLEDBlackHole.html
// Source SHA-256: 8967b5da189523e4e3d219f013e84cf2487031a7193c03f11cd884abfd2360a3
// Kernel SHA-256: 78bdb6aec8784134adc0cd9368b40cb88435859f051e524b9a512d79eb8ce009  visual/black_hole.rs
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
    key: "8967b5da189523e4e3d219f013e84cf2487031a7193c03f11cd884abfd2360a3",
    title: "WLED Black Hole",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("visual/black_hole.rs");

impl Snapshot for Kernel {}
