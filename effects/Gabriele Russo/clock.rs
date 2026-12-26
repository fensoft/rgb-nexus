// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Gabriele Russo
// Git repository: https://github.com/MrMoraleDev/Lightloom
// Git commit: 930c8383b108cefc958db838359ce4898ff5509b
// Source: https://github.com/MrMoraleDev/Lightloom/blob/930c8383b108cefc958db838359ce4898ff5509b/faces/clock.html
// Source SHA-256: c10ef7605f5d51da6611e7eb3b72442b509a50b76b138a128c0862d2b9f0b386
// Kernel SHA-256: 73e45be05aa43e28cf934ead67fc6aabbd99d35abdcf30eb446be3398b6feda4  specials/clock.rs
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
    key: "c10ef7605f5d51da6611e7eb3b72442b509a50b76b138a128c0862d2b9f0b386",
    title: "Clock",
    audio: false,
    taps: false,
    dense: false,
    calendar: true,
    create: || Box::<Kernel>::default(),
};

light_kernel!("specials/clock.rs");

impl Snapshot for Kernel {}
