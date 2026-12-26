// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Derek4aty1
// Git repository: https://github.com/Derek4aty1/signalrgb-extras
// Git commit: 4fbe79b43ab842ee42da8a966e20ae35d2c48784
// Source: https://github.com/Derek4aty1/signalrgb-extras/blob/4fbe79b43ab842ee42da8a966e20ae35d2c48784/Effects/Lollipop/Lollipop.html
// Source SHA-256: ec0904aab363058d0d0bfbc2c7e381f0108f59b4ebc996fc9a43ca7ba3d06622
// Kernel SHA-256: bcf4821dd12a99b13d35560f14eca9f0f3ef3f1ec7464612cc312e6a8fbbd797  visual/lollipop.rs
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
    key: "ec0904aab363058d0d0bfbc2c7e381f0108f59b4ebc996fc9a43ca7ba3d06622",
    title: "Lollipop",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("visual/lollipop.rs");

impl Snapshot for Kernel {}
