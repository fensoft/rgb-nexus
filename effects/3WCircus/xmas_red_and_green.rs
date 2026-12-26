// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: 3WCircus
// Git repository: https://github.com/3wcircus/signalrgb-effects
// Git commit: a1ffd33403db1dffc971d1684af924e100ae24d2
// Source: https://github.com/3wcircus/signalrgb-effects/blob/a1ffd33403db1dffc971d1684af924e100ae24d2/effects/Xmas%20Red%20Green.html
// Source SHA-256: 24b3ee37e29e45b6e19bd521fe61cdbe9ed14fbc11dda71577a1befab6b4f9a8
// Kernel SHA-256: f854763c5cd1005671c265f53e34ec771af62baac5870c593df17e36ffee45cc  specials/xmas.rs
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
    key: "24b3ee37e29e45b6e19bd521fe61cdbe9ed14fbc11dda71577a1befab6b4f9a8",
    title: "Xmas Red and Green",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("specials/xmas.rs");

impl Snapshot for Kernel {}
