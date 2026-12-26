// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Cuttlefish Bot
// Git repository: https://github.com/Coral-coder/Cuttlefish
// Git commit: 961183114fd92e8449166dd5ac376cfda52f1996
// Source: https://github.com/Coral-coder/Cuttlefish/blob/961183114fd92e8449166dd5ac376cfda52f1996/effects/Audio_Pulse.html
// Source SHA-256: 412a2ef964c3ffa00f7d9ed4a2098e99499c308187673a431598fa6d70f6f1d3
// Kernel SHA-256: 7476fb97e93f2b837dbab303c9e487a66bc0d7b7364fde07dedcb478bd9b17bc  audio/pulse.rs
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
    key: "412a2ef964c3ffa00f7d9ed4a2098e99499c308187673a431598fa6d70f6f1d3",
    title: "Audio Pulse",
    audio: true,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("audio/pulse.rs");

impl Snapshot for Kernel {}
