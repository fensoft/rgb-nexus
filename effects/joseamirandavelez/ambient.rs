// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/Ambient.html
// Source SHA-256: fefe37ca98eb813f7411e62e800dc95b63562bdb4cddc15c098353ec3a0ca9b0
// Kernel SHA-256: d1071aa5f55cb67255ba74fbc249b6dfa585c84239cd92dc6156d281c6fdf61d  interaction/ambient.rs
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
    key: "fefe37ca98eb813f7411e62e800dc95b63562bdb4cddc15c098353ec3a0ca9b0",
    title: "Ambient",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("interaction/ambient.rs");

impl Snapshot for Kernel {}
