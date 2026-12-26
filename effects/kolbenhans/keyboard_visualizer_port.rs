// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: kolbenhans
// Git repository: https://github.com/kolbenhans/signalrgb-effects-customAudioVisualizer
// Git commit: c9f06ae6a7b5cfd04f6cccefd262dda88595d958
// Source: https://github.com/kolbenhans/signalrgb-effects-customAudioVisualizer/blob/c9f06ae6a7b5cfd04f6cccefd262dda88595d958/CustomAudioBars.html
// Source SHA-256: 28135c72dd03f4f5f943a8bd9ed04b0a7195460aa362da80e23962b542438292
// Kernel SHA-256: 15721db6c075a0ff2a35c3d127c350d544658b827cc51f23bcaf0725149cfe52  audio/keyboard.rs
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
    key: "28135c72dd03f4f5f943a8bd9ed04b0a7195460aa362da80e23962b542438292",
    title: "Keyboard Visualizer Port",
    audio: true,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};
fn palette(name: &str) -> &'static [[f64; 3]] {
    match name {
        "Winamp" => &[
            [0., 255., 0.],
            [160., 255., 0.],
            [255., 220., 0.],
            [255., 80., 0.],
            [255., 0., 0.],
        ],
        "Purple" => &[
            [76., 0., 153.],
            [180., 0., 255.],
            [0., 0., 255.],
            [0., 255., 255.],
            [255., 255., 255.],
        ],
        "Ice" => &[
            [0., 80., 255.],
            [0., 180., 255.],
            [0., 255., 255.],
            [120., 255., 255.],
            [255., 255., 255.],
        ],
        "Fire" => &[
            [120., 0., 0.],
            [255., 0., 0.],
            [255., 80., 0.],
            [255., 180., 0.],
            [255., 255., 0.],
        ],
        "Neon" => &[
            [255., 0., 128.],
            [180., 0., 255.],
            [0., 0., 255.],
            [0., 255., 128.],
            [255., 255., 0.],
        ],
        "Ocean" => &[
            [0., 10., 60.],
            [0., 40., 160.],
            [0., 120., 255.],
            [0., 210., 255.],
            [180., 255., 255.],
        ],
        _ => &[[0.; 3]; 2],
    }
}

light_kernel!("audio/keyboard.rs");

impl Snapshot for Kernel {}
