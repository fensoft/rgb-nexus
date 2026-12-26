// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: pydn
// Git repository: https://github.com/pydn/signalrgb-effects
// Git commit: 7d54949c63d195d955c99e240a0c68ae5ac5d5c5
// Source: https://github.com/pydn/signalrgb-effects/blob/7d54949c63d195d955c99e240a0c68ae5ac5d5c5/OrreryAudio.html
// Source SHA-256: 4bbbb6e34ead03349c81ed6b6bfd47c567091a86875492bfe1c0bfea9a06c98b
// Kernel SHA-256: 5033cfe0b0dbefe699ce85e2741fbbfce6dd871626d0060cffc60c1a9e9b91e1  audio/orrery.rs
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
    key: "4bbbb6e34ead03349c81ed6b6bfd47c567091a86875492bfe1c0bfea9a06c98b",
    title: "Celestial Orrery (Audio Visualizer)",
    audio: true,
    taps: true,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("audio/orrery.rs");

impl Snapshot for Kernel {}
