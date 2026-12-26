// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/AudioBubbles.html
// Source SHA-256: 6104829ad77657c9a80a48e7e6735b2eaff755b8b5c716d91983c5ecf806a3f8
// Kernel SHA-256: 7589932270886871daea0911970fd23629c1f702374ab52bccabc93aa5f7a9c8  audio/bubbles.rs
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
    key: "6104829ad77657c9a80a48e7e6735b2eaff755b8b5c716d91983c5ecf806a3f8",
    title: "Audio Bubbles",
    audio: true,
    taps: false,
    dense: true,
    calendar: false,
    create: || Box::<Kernel>::default(),
};
fn palette(name: &str) -> &'static [[f64; 3]] {
    match name {
        "Unicorn Vomit" => &[
            [255., 0., 0.],
            [255., 0., 230.],
            [0., 0., 255.],
            [0., 179., 255.],
            [0., 255., 81.],
            [234., 255., 0.],
            [255., 179., 0.],
            [255., 0., 0.],
        ],
        "Borealis" => &[
            [20., 232., 30.],
            [0., 234., 141.],
            [1., 126., 213.],
            [181., 61., 255.],
            [141., 0., 196.],
            [20., 232., 30.],
        ],
        "Ocean" => &[
            [0., 0., 127.],
            [0., 0., 255.],
            [0., 255., 255.],
            [0., 170., 255.],
            [0., 0., 127.],
        ],
        "Pink/Blue" => &[
            [254., 0., 197.],
            [0., 197., 255.],
            [0., 197., 255.],
            [254., 0., 197.],
        ],
        "Pink/Gold" => &[
            [254., 224., 0.],
            [254., 0., 254.],
            [254., 0., 254.],
            [254., 224., 0.],
        ],
        "Pulse" => &[
            [255., 85., 0.],
            [0., 0., 0.],
            [0., 0., 0.],
            [0., 0., 0.],
            [255., 85., 0.],
        ],
        "Purple/Orange" => &[
            [255., 33., 0.],
            [170., 0., 255.],
            [170., 0., 255.],
            [255., 33., 0.],
            [255., 33., 0.],
            [255., 33., 0.],
        ],
        "LightBlue/Purple" => &[
            [3., 255., 250.],
            [85., 0., 127.],
            [85., 0., 127.],
            [3., 255., 250.],
        ],
        "Police Beacon" => &[
            [255., 0., 0.],
            [0., 0., 255.],
            [0., 0., 255.],
            [255., 0., 0.],
            [255., 0., 0.],
        ],
        "Seabed" => &[
            [0., 255., 0.],
            [0., 50., 255.],
            [0., 50., 255.],
            [0., 255., 0.],
            [0., 255., 0.],
        ],
        "Sunset" => &[
            [255., 33., 0.],
            [171., 0., 109.],
            [192., 28., 82.],
            [213., 55., 55.],
            [234., 83., 27.],
            [255., 110., 0.],
            [255., 0., 0.],
            [255., 33., 0.],
        ],
        "Vaporwave" => &[
            [255., 113., 206.],
            [185., 103., 255.],
            [1., 205., 254.],
            [5., 255., 161.],
            [255., 251., 150.],
            [255., 113., 206.],
        ],
        _ => &[[0.; 3]; 2],
    }
}

light_kernel!("audio/bubbles.rs");

impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
