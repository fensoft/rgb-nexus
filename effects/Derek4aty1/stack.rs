// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Derek4aty1
// Git repository: https://github.com/Derek4aty1/signalrgb-extras
// Git commit: 8d17366cd2a8aa2cb77f9bd86385de6b91c8cb5a
// Source: https://github.com/Derek4aty1/signalrgb-extras/blob/8d17366cd2a8aa2cb77f9bd86385de6b91c8cb5a/Effects/Stack/Stack.html
// Source SHA-256: 69228e034978c894afa3b9d6e4c446f129183a08b3e4c2c6d026f72af07a3aa0
// Kernel SHA-256: 41f06f7d5f5216473b1de096b6e0ee18b023c8adf6d26325fdd4201b36180502  visual/stack.rs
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
    key: "69228e034978c894afa3b9d6e4c446f129183a08b3e4c2c6d026f72af07a3aa0",
    title: "Stack",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("visual/stack.rs");

impl Snapshot for Kernel {}
