// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Derek4aty1
// Git repository: https://github.com/Derek4aty1/signalrgb-extras
// Git commit: 8d17366cd2a8aa2cb77f9bd86385de6b91c8cb5a
// Source: https://github.com/Derek4aty1/signalrgb-extras/blob/8d17366cd2a8aa2cb77f9bd86385de6b91c8cb5a/Effects/DNA/DNA.html
// Source SHA-256: 2be9633602a8cb36ee7f02fa4ed6a2e4b372fd27d34cd1025ee1c46030743736
// Kernel SHA-256: 034f3faee265d05ff8f114c34de95be3907782da4f9e854b16ae6a69c9c9bb76  rotating/dna.rs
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
    key: "2be9633602a8cb36ee7f02fa4ed6a2e4b372fd27d34cd1025ee1c46030743736",
    title: "DNA",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("rotating/dna.rs");

impl Snapshot for Kernel {}
