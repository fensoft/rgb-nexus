// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Cuttlefish Bot
// Git repository: https://github.com/Coral-coder/Cuttlefish
// Git commit: 4dbc9f12bf7afe4d6144cd1fba13adc7e25aa177
// Source: https://github.com/Coral-coder/Cuttlefish/blob/4dbc9f12bf7afe4d6144cd1fba13adc7e25aa177/effects/Hardware_Monitor.html
// Source SHA-256: 2874c3d9578aeb1136c152277012cffbc0679cfceba9ce97e33e1756e23185ed
// Kernel SHA-256: 5fa7a05d937939b871007a196f6a34b0002ecca44033a19695d896a1b95cfbfa  interaction/monitor.rs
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
    key: "2874c3d9578aeb1136c152277012cffbc0679cfceba9ce97e33e1756e23185ed",
    title: "Hardware Monitor",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("interaction/monitor.rs");

impl Snapshot for Kernel {}
