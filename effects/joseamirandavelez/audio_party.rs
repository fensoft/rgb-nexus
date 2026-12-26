// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/AudioParty.html
// Source SHA-256: baa7eae21d1cec6f61e1a2b722a9a434b04099a55088ee76b354a3769d85f225
// Kernel SHA-256: e3164c96e8166a7f812cea4e114a5ea7e7513133deeebe90b32cd935def82e13  orgb/math.rs
// Kernel SHA-256: dbcda49be5bbf426deed3c595a0c4b8542464bd98f4efb9c549afb46be96c76d  eq/party.rs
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
    key: "baa7eae21d1cec6f61e1a2b722a9a434b04099a55088ee76b354a3769d85f225",
    title: "Audio Party",
    audio: true,
    taps: false,
    dense: true,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("orgb/math.rs");

light_kernel!("eq/party.rs");

impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
