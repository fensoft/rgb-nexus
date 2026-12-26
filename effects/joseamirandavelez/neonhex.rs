// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/NeonHex.html
// Source SHA-256: 8bd0a5c3758577326174460e5e4812dd0bef7c8918373eb554331627bd37aa5e
// Kernel SHA-256: 320856482dfb75f8c7edad4f4477ca440c767bcad35d1048b41137d58e8c8c66  audio/neon_hex.rs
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
    key: "8bd0a5c3758577326174460e5e4812dd0bef7c8918373eb554331627bd37aa5e",
    title: "NeonHex",
    audio: true,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};
fn palette(name: &str) -> &'static [[f64; 2]] {
    match name {
        "Vaporwave" => &[[328., 100.], [278., 100.], [193., 99.], [156., 100.]],
        "Synthwave" => &[[300., 100.], [180., 100.], [320., 100.]],
        "Fire and Ice" => &[[0., 100.], [30., 100.], [200., 100.], [240., 100.]],
        "Ocean" => &[[240., 100.], [210., 100.], [180., 100.], [195., 100.]],
        "Lava" => &[[0., 100.], [15., 100.], [30., 100.], [55., 100.]],
        "Forest" => &[[120., 100.], [130., 80.], [90., 60.], [45., 50.]],
        "Cloud" => &[[240., 20.], [220., 30.], [200., 40.], [0., 0.]],
        "Party" => &[
            [0., 100.],
            [120., 100.],
            [240., 100.],
            [60., 100.],
            [300., 100.],
            [180., 100.],
        ],
        "Pastel" => &[[35., 100.], [0., 100.], [25., 100.], [350., 100.]],
        "America" => &[[0., 100.], [225., 100.], [0., 0.]],
        "Bumblebee" => &[[55., 100.]],
        "Sakura" => &[[350., 100.], [345., 100.], [330., 100.], [0., 0.]],
        "C9" => &[
            [0., 100.],
            [120., 100.],
            [240., 100.],
            [39., 100.],
            [0., 0.],
        ],
        _ => &[[0.; 2]; 2],
    }
}

light_kernel!("audio/neon_hex.rs");

impl Snapshot for Kernel {}
