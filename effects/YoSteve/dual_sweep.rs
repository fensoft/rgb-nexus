// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: YoSteve
// Git repository: https://github.com/YoSteveGitHub/dual-sweep
// Git commit: 5093bc0f123529998b31eb0fb14833d68c48b0d8
// Source: https://github.com/YoSteveGitHub/dual-sweep/blob/5093bc0f123529998b31eb0fb14833d68c48b0d8/Dual%20Sweep.html
// Source SHA-256: a7be698236434e4fafa179081f0eeff85c2545d4eac430276948b6045f917e6d
// Kernel SHA-256: a8e034432c20dd2dbc8e18cdae53da6fefc2b2af008b0f7935013bb2a5aef6bd  rotating/sweep.rs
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
    key: "a7be698236434e4fafa179081f0eeff85c2545d4eac430276948b6045f917e6d",
    title: "Dual Sweep",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("rotating/sweep.rs");

impl Snapshot for Kernel {}
