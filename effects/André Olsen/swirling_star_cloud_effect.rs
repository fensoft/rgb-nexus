// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: André Olsen
// Git repository: https://github.com/AndreOlsen/signalrgb-lightscript
// Git commit: 934020b7568a281d4eb81912d8a63439f49e2b6e
// Source: https://github.com/AndreOlsen/signalrgb-lightscript/blob/934020b7568a281d4eb81912d8a63439f49e2b6e/lightscript.html
// Source SHA-256: 2d634867bc9f13166b123f228bf4af860eab17c1ffe97be630c0830962f25d8e
// Kernel SHA-256: 51a4b734bf6ffdafae9d8d5b290e2816ca616fe6914db2689fd80271f755fb5f  rotating/cloud.rs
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
    key: "2d634867bc9f13166b123f228bf4af860eab17c1ffe97be630c0830962f25d8e",
    title: "Swirling Star Cloud Effect",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("rotating/cloud.rs");

impl Snapshot for Kernel {}
