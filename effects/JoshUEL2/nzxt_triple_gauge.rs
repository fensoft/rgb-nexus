// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: JoshUEL2
// Git repository: https://github.com/JoshUEL2/SignalRGB-NZXT-Triple-Gauge-Fix
// Git commit: a9f26cf17c594c5b119e87be745c6831c12c408f
// Source: https://github.com/JoshUEL2/SignalRGB-NZXT-Triple-Gauge-Fix/blob/a9f26cf17c594c5b119e87be745c6831c12c408f/NZXT%20Triple%20Gauge.html
// Source SHA-256: e7366ff578800911790eea84eeef6cc0389f6a67990f2fe0a0bcda4d6a2020af
// Kernel SHA-256: fb8d84ed306d98c592c1b1bc85ad011a518fc63f4b476fbcff7b8bfaeb3499f2  interaction/gauge.rs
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
    key: "e7366ff578800911790eea84eeef6cc0389f6a67990f2fe0a0bcda4d6a2020af",
    title: "NZXT Triple Gauge",
    audio: false,
    taps: false,
    dense: false,
    calendar: true,
    create: || Box::<Kernel>::default(),
};

light_kernel!("interaction/gauge.rs");

impl Snapshot for Kernel {}
