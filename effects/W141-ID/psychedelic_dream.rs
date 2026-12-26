// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: W141-ID
// Git repository: https://github.com/W141-ID/SignalRGBCustomEffectsLib
// Git commit: de534d6f61205d2436fa8a4dbcadea25dd9b079b
// Source: https://github.com/W141-ID/SignalRGBCustomEffectsLib/blob/de534d6f61205d2436fa8a4dbcadea25dd9b079b/originaleffects/PsychedelicDream.html
// Source SHA-256: 48fae2de500cec27bf60ab4bbae3229af26d6323d8964eae0993bfb45c74319b
// Kernel SHA-256: a585d08ba5b744c16062321575f08cc791822e3d8d902e53ff73302aaffb6f91  rotating/spiral.rs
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
    key: "48fae2de500cec27bf60ab4bbae3229af26d6323d8964eae0993bfb45c74319b",
    title: "Psychedelic Dream",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("rotating/spiral.rs");

impl Snapshot for Kernel {}
