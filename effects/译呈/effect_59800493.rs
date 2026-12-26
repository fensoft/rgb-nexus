// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: 译呈
// Git repository: https://github.com/669A/signalrgb-lightscripts
// Git commit: 232e57b0cef2e454aa61128d77bb23cf3b6578be
// Source: https://github.com/669A/signalrgb-lightscripts/blob/232e57b0cef2e454aa61128d77bb23cf3b6578be/%E6%B7%B1%E6%B5%B7%E6%BD%AE%E6%B1%90.html
// Source SHA-256: 5980049311a1dee560791328c146a15752b7e26e9ba697f7b52319d58ecbcadb
// Kernel SHA-256: d01825f1213000c9787830680303bc866b9988bc35061595d455230030c8472f  visual/tide.rs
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
    key: "5980049311a1dee560791328c146a15752b7e26e9ba697f7b52319d58ecbcadb",
    title: "深海潮汐",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};
const RIBBONS: [[f64; 4]; 7] = [
    [-29.0, 0.72, 0.8, 0.3],
    [-18.0, 0.89, 1.0, 0.43],
    [-8.0, 1.1, 1.2, 0.62],
    [0.0, 1.0, 1.8, 0.92],
    [9.0, 0.9, 1.1, 0.58],
    [21.0, 0.81, 0.9, 0.39],
    [34.0, 0.78, 0.8, 0.28],
];

light_kernel!("visual/tide.rs");

impl Snapshot for Kernel {}
