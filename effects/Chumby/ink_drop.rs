// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Chumby
// Git repository: https://github.com/iAmChumby/canvas-rgb
// Git commit: e0b36b8569866c4253160d1192678cb7579aada5
// Source: https://github.com/iAmChumby/canvas-rgb/blob/e0b36b8569866c4253160d1192678cb7579aada5/crates/canvas-daemon/stock-effects/ink-drop.html
// Source SHA-256: 40f6bc09c87475edd8392d6e0d1fa4e56d57f65056484360ec7a2720ca5ce696
// Kernel SHA-256: 64312feaf9c057bbfa01fd91cc9100b0af9ca323bd2b03735a8a819abecb57b9  organic/pigment.rs
// Kernel SHA-256: a45bccef89d9233549dfc774bfff1e24e6539fe6f8c6057cf5fe2c2e261a4dde  organic/ink.rs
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
    key: "40f6bc09c87475edd8392d6e0d1fa4e56d57f65056484360ec7a2720ca5ce696",
    title: "Ink Drop",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("organic/pigment.rs");

light_kernel!("organic/ink.rs");

impl Snapshot for Kernel {}
