// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Derek4aty1
// Git repository: https://github.com/Derek4aty1/signalrgb-extras
// Git commit: 5d78e12dc1ee67c9e1dd21156fa6e894adba7c84
// Source: https://github.com/Derek4aty1/signalrgb-extras/blob/5d78e12dc1ee67c9e1dd21156fa6e894adba7c84/Effects/Orbital/Orbital.html
// Source SHA-256: 6a9716b091c1e36ec592ce2e4a7a1b2f3cfeea094702cb292e146d8ecfb17e35
// Kernel SHA-256: ff536775574ff5d0db44a3075ed34b6147bd7ab0c557065a573885c9a0a342c5  rotating/channels.rs
// Kernel SHA-256: 260db907ca86217642ad25ba6e09114b342a048e950bdee819328c7035ac09df  rotating/orbital.rs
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
    key: "6a9716b091c1e36ec592ce2e4a7a1b2f3cfeea094702cb292e146d8ecfb17e35",
    title: "Orbital",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("rotating/channels.rs");

light_kernel!("rotating/orbital.rs");

impl Snapshot for Kernel {}
