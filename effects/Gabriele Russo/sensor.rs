// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Gabriele Russo
// Git repository: https://github.com/MrMoraleDev/Lightloom
// Git commit: 930c8383b108cefc958db838359ce4898ff5509b
// Source: https://github.com/MrMoraleDev/Lightloom/blob/930c8383b108cefc958db838359ce4898ff5509b/faces/sensor.html
// Source SHA-256: b2ba8a514088d205fc0fda1681c7f02240fb28a98a98e1f37a80913421f34554
// Kernel SHA-256: fcd9fba1a6e45522145aaf9e951383513c095a202e8e2ae2fe73f51e2c2fd21d  interaction/sensor.rs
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
    key: "b2ba8a514088d205fc0fda1681c7f02240fb28a98a98e1f37a80913421f34554",
    title: "Sensor",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("interaction/sensor.rs");

impl Snapshot for Kernel {}
