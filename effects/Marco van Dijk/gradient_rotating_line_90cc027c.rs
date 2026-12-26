// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Marco van Dijk
// Git repository: https://github.com/stronk-dev/SignalRGB_Effects
// Git commit: 03ffcfbd283cb3bb71452991af82722413ca6863
// Source: https://github.com/stronk-dev/SignalRGB_Effects/blob/03ffcfbd283cb3bb71452991af82722413ca6863/gradientLine.html
// Source SHA-256: 90cc027c64b390e593c538ce0c4445f6709d75d3146f8f253b155f076f599302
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
    key: "90cc027c64b390e593c538ce0c4445f6709d75d3146f8f253b155f076f599302",
    title: "Gradient Rotating Line",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("rotating/channels.rs");

light_kernel!("rotating/gradient.rs");

const CONTINUOUS: bool = true;
const THROTTLED: bool = false;
const ACCUMULATE: bool = !CONTINUOUS && !THROTTLED;

light_kernel!("rotating/line.rs");

impl Snapshot for Kernel {}
