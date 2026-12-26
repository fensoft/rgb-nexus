// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/RetroWave.html
// Source SHA-256: 35a49302ef69e49316e84cfce9d87377786f82a31a759921bf00eef8f1f5faa1
// Kernel SHA-256: 584b071182f59bed006846371879a7c33b4395544f5a5974710e58a76f348b57  audio/retro.rs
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
    key: "35a49302ef69e49316e84cfce9d87377786f82a31a759921bf00eef8f1f5faa1",
    title: "Retro Wave",
    audio: true,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};
fn palette(name: &str) -> &'static [[f64; 3]] {
    match name {
        "Miami Vice" => &[
            [255., 0., 127.],
            [247., 181., 228.],
            [0., 191., 255.],
            [255., 255., 255.],
        ],
        "Arcade Fire" => &[
            [255., 0., 0.],
            [255., 255., 0.],
            [0., 255., 255.],
            [255., 0., 255.],
        ],
        "Trapper Keeper" => &[
            [127., 0., 255.],
            [255., 0., 255.],
            [0., 255., 0.],
            [0., 255., 255.],
        ],
        _ => &[[0.; 3]; 2],
    }
}

light_kernel!("audio/retro.rs");

impl Snapshot for Kernel {}
