// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: ANEESH J K
// Git repository: https://github.com/PREDAT0R-X/SignalRGB
// Git commit: a46b331dadb118fdb91d399f889f6aecaceb5529
// Source: https://github.com/PREDAT0R-X/SignalRGB/blob/a46b331dadb118fdb91d399f889f6aecaceb5529/GradientLine_CoolermasterHalo.html
// Source SHA-256: 7af8816e8c7b34e728c195e5c95246f8a21916f05049a8e0652ce93c360a447f
// Kernel SHA-256: ff536775574ff5d0db44a3075ed34b6147bd7ab0c557065a573885c9a0a342c5  rotating/channels.rs
// Kernel SHA-256: adefc5fe2f38f022fc31fd6214019622bdf8bfe51763ee83f07a8f06258d19ff  rotating/gradient.rs
// Kernel SHA-256: f62ba80e6c655a33e0461f0aa2b4438eaec52991153fcf9781ba952d9e72dff6  rotating/line.rs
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
    key: "7af8816e8c7b34e728c195e5c95246f8a21916f05049a8e0652ce93c360a447f",
    title: "Gradient Rotating Line for Coolermaster Halo",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("rotating/channels.rs");

light_kernel!("rotating/gradient.rs");

const CONTINUOUS: bool = false;
const THROTTLED: bool = true;
const ACCUMULATE: bool = !CONTINUOUS && !THROTTLED;

light_kernel!("rotating/line.rs");

impl Snapshot for Kernel {}
