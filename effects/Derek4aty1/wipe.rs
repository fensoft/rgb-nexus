// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Derek4aty1
// Git repository: https://github.com/Derek4aty1/signalrgb-extras
// Git commit: 8d17366cd2a8aa2cb77f9bd86385de6b91c8cb5a
// Source: https://github.com/Derek4aty1/signalrgb-extras/blob/8d17366cd2a8aa2cb77f9bd86385de6b91c8cb5a/Effects/Wipe/Wipe.html
// Source SHA-256: c2b811412a331ffc738280994b1319584c0d7fcf61c52fb7d1075a924f550491
// Kernel SHA-256: ec590c9d895da30aa9a1bb00b018bdab24af28633691d155f6da56b4fc2df3d0  grid/clock.rs
// Kernel SHA-256: db7455aeaeec3436a7c8b179f134717a140374ad7ce783ed116f82624d5b7e93  grid/mix.rs
// Kernel SHA-256: 3276eadabe38887c126a5aae5afadb94c4332de8577a6de05fcd9168bca1329e  grid/wipe.rs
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
    key: "c2b811412a331ffc738280994b1319584c0d7fcf61c52fb7d1075a924f550491",
    title: "Wipe",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("grid/clock.rs");

light_kernel!("grid/mix.rs");

light_kernel!("grid/wipe.rs");

impl Snapshot for Kernel {}
