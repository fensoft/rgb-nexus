// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Derek4aty1
// Git repository: https://github.com/Derek4aty1/signalrgb-extras
// Git commit: 8d17366cd2a8aa2cb77f9bd86385de6b91c8cb5a
// Source: https://github.com/Derek4aty1/signalrgb-extras/blob/8d17366cd2a8aa2cb77f9bd86385de6b91c8cb5a/Effects/Gradient%20Visualizer/GradientVisualizer.html
// Source SHA-256: 0dea2ee29441c3678792594e8c9ad4985fbc43466d8890258654a69ab2b72582
// Kernel SHA-256: e07f0875112544f3c65d758daa7c1cba3054553764ff4fe21ee4d1953520fdc8  audio/gradient.rs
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
    key: "0dea2ee29441c3678792594e8c9ad4985fbc43466d8890258654a69ab2b72582",
    title: "Gradient Visualizer",
    audio: true,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("audio/gradient.rs");

impl Snapshot for Kernel {}
