// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/AudioSine.html
// Source SHA-256: 1c882da5b02ab29eaa5e8e0599d780c814c15e49f1d828067a3b1746e4d0b025
// Kernel SHA-256: dd6ee25a374ad4bbb9cbb6db5798471759ce240345af9e3d81b0c5b352b3383b  audio/hsv.rs
// Kernel SHA-256: b016587036ba09253dd702a398ccd4c7b9eb7977df1e7252c67719f9c3037fee  audio/sine.rs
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
    key: "1c882da5b02ab29eaa5e8e0599d780c814c15e49f1d828067a3b1746e4d0b025",
    title: "Audio Sine",
    audio: true,
    taps: false,
    dense: true,
    calendar: false,
    create: || Box::<Kernel>::default(),
};

light_kernel!("audio/hsv.rs");

light_kernel!("audio/sine.rs");

impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
