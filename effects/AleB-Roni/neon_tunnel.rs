// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: AleB-Roni
// Git repository: https://github.com/AleB-Roni/AleRGB
// Git commit: 6ef34d20f64077f530b84c136801b6303f43061b
// Source: https://github.com/AleB-Roni/AleRGB/blob/6ef34d20f64077f530b84c136801b6303f43061b/assets/effects/neon-tunnel.html
// Source SHA-256: dbeb074e34d523b057998e9535d7508da59a9452c56e6289eb3b5d640dd1b476
// Kernel SHA-256: 9f212fe4c6340ee389aaaa0075aebac22ab1e83052b3d03b937600237b489803  audio/neon_tunnel.rs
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
    key: "dbeb074e34d523b057998e9535d7508da59a9452c56e6289eb3b5d640dd1b476",
    title: "Neon-Tunnel",
    audio: true,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("audio/neon_tunnel.rs");

impl Snapshot for Kernel {}
