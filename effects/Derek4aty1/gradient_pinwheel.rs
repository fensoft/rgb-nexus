// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Derek4aty1
// Git repository: https://github.com/Derek4aty1/signalrgb-extras
// Git commit: 8d17366cd2a8aa2cb77f9bd86385de6b91c8cb5a
// Source: https://github.com/Derek4aty1/signalrgb-extras/blob/8d17366cd2a8aa2cb77f9bd86385de6b91c8cb5a/Effects/Gradient%20Pinwheel/GradientPinwheel.html
// Source SHA-256: b0f4d9916570665c0cba21d824cc5be0e0f286cddef964437e4555f1e8eddf4b
// Kernel SHA-256: 75f0e6d07020ffd4d526374361a843e129b1d15aac5e8dca24ee4f0e330276ad  rotating/pinwheel.rs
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
    key: "b0f4d9916570665c0cba21d824cc5be0e0f286cddef964437e4555f1e8eddf4b",
    title: "Gradient Pinwheel",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("rotating/pinwheel.rs");

impl Snapshot for Kernel {}
