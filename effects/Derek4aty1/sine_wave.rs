// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Derek4aty1
// Git repository: https://github.com/Derek4aty1/signalrgb-extras
// Git commit: 8d17366cd2a8aa2cb77f9bd86385de6b91c8cb5a
// Source: https://github.com/Derek4aty1/signalrgb-extras/blob/8d17366cd2a8aa2cb77f9bd86385de6b91c8cb5a/Effects/Sine%20Wave/SineWave.html
// Source SHA-256: da775870a4cc88be3f52d61feb87bd517111ed79814ae8bf91dc78e1dc6ee109
// Kernel SHA-256: ff536775574ff5d0db44a3075ed34b6147bd7ab0c557065a573885c9a0a342c5  rotating/channels.rs
// Kernel SHA-256: 9d1a2db9df8826dea7d0d627c1ac753dabe3cd9023c4ec34985a8d3d54243805  rotating/sine.rs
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
    key: "da775870a4cc88be3f52d61feb87bd517111ed79814ae8bf91dc78e1dc6ee109",
    title: "Sine Wave",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("rotating/channels.rs");

light_kernel!("rotating/sine.rs");

impl Snapshot for Kernel {}
