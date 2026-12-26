// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/AudioStar.html
// Source SHA-256: eefbf7887ae7877f3f635cc45218544a3d79e368fcf0ba42d2ba75c0594e17c7
// Kernel SHA-256: dd6ee25a374ad4bbb9cbb6db5798471759ce240345af9e3d81b0c5b352b3383b  audio/hsv.rs
// Kernel SHA-256: 9d1ce0268f8f986c2b725151c1702dff126b9eed8ce5bd9ced973fa9f715662c  audio/star.rs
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
    key: "eefbf7887ae7877f3f635cc45218544a3d79e368fcf0ba42d2ba75c0594e17c7",
    title: "Audio Star",
    audio: true,
    taps: false,
    dense: true,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("audio/hsv.rs");

light_kernel!("audio/star.rs");

impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
