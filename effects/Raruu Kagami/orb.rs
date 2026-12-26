// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Raruu Kagami
// Git repository: https://github.com/Raruu/SignalRGB_LightScripts
// Git commit: 3fe160c96a7ac1075eabf02d92c4522e656086a5
// Source: https://github.com/Raruu/SignalRGB_LightScripts/blob/3fe160c96a7ac1075eabf02d92c4522e656086a5/Orb.html
// Source SHA-256: 82e9f9034a8de88a77e03cfd8c91b0e3fc54ff5cda4b54cde53cae95af556bd5
// Kernel SHA-256: 22b141482dd4ba199d2858b7630fff56b48d8defb419025595d5be6eebb108c7  rotating/orb.rs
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
    key: "82e9f9034a8de88a77e03cfd8c91b0e3fc54ff5cda4b54cde53cae95af556bd5",
    title: "Orb",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("rotating/orb.rs");

impl Snapshot for Kernel {}
