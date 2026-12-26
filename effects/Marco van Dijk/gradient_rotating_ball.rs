// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Marco van Dijk
// Git repository: https://github.com/stronk-dev/SignalRGB_Effects
// Git commit: 8125089e7d538dbc9a46e9d5bbfd4964bf40bad0
// Source: https://github.com/stronk-dev/SignalRGB_Effects/blob/8125089e7d538dbc9a46e9d5bbfd4964bf40bad0/gradientBall.html
// Source SHA-256: 205ce8e411f824d15175d775d627abf007ab85a3ca7b9625712ba568df1badbb
// Kernel SHA-256: ff536775574ff5d0db44a3075ed34b6147bd7ab0c557065a573885c9a0a342c5  rotating/channels.rs
// Kernel SHA-256: adefc5fe2f38f022fc31fd6214019622bdf8bfe51763ee83f07a8f06258d19ff  rotating/gradient.rs
// Kernel SHA-256: 3553ab0298e4a370708b2c4e6ae2a1d04a3514c85f9410f49f2d3b4b617ce2d3  rotating/ball.rs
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
    key: "205ce8e411f824d15175d775d627abf007ab85a3ca7b9625712ba568df1badbb",
    title: "Gradient Rotating Ball",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("rotating/channels.rs");

light_kernel!("rotating/gradient.rs");

light_kernel!("rotating/ball.rs");

impl Snapshot for Kernel {}
