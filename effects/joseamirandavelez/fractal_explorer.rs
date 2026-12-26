// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/ceb2d2fb6cb46f9dfdecaa29a628fa5a6f1c0962/effects/fractal_explorer.html
// Source SHA-256: 423603e30cf7ed18bd7a605f7a486eaa6597440ef19d809c397f79939f18c9d2
// Kernel SHA-256: 5e6429d089d56c02e0347ea6b1ab44715c70a3ef23a6fc0596918f86128fda26  audio/palette.rs
// Kernel SHA-256: 6efc819d9598bf2c1862773f62b4cb325f813662b9a5d2bced569f876b103ce6  audio/fractal.rs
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
    key: "423603e30cf7ed18bd7a605f7a486eaa6597440ef19d809c397f79939f18c9d2",
    title: "Fractal Explorer",
    audio: true,
    taps: false,
    dense: true,
    calendar: false,
    create: || Box::<Kernel>::default(),
};
fn palette(name: &str) -> &'static [[f64; 3]] {
    match name {
        "Rainbow" => &[
            [255., 0., 0.],
            [255., 255., 0.],
            [0., 255., 0.],
            [0., 255., 255.],
            [0., 0., 255.],
            [255., 0., 255.],
            [255., 0., 0.],
        ],
        "Cloud" => &[
            [255., 255., 255.],
            [208., 208., 224.],
            [160., 160., 192.],
            [112., 112., 160.],
            [64., 64., 128.],
            [16., 16., 96.],
            [0., 0., 64.],
        ],
        "Lava" => &[
            [255., 0., 0.],
            [255., 69., 0.],
            [255., 215., 0.],
            [0., 0., 0.],
            [255., 215., 0.],
            [255., 69., 0.],
            [255., 0., 0.],
        ],
        "Ocean" => &[
            [0., 0., 139.],
            [0., 0., 205.],
            [0., 191., 255.],
            [255., 255., 255.],
            [0., 191., 255.],
            [0., 0., 205.],
            [0., 0., 139.],
        ],
        "Forest" => &[
            [0., 100., 0.],
            [34., 139., 34.],
            [0., 128., 0.],
            [85., 107., 47.],
            [107., 142., 35.],
            [128., 128., 0.],
            [0., 100., 0.],
        ],
        "Sunset" => &[
            [255., 69., 0.],
            [255., 165., 0.],
            [255., 215., 0.],
            [255., 255., 0.],
            [255., 105., 180.],
            [138., 43., 226.],
            [75., 0., 130.],
        ],
        "Heat" => &[
            [0., 0., 0.],
            [255., 0., 0.],
            [255., 255., 0.],
            [255., 255., 255.],
        ],
        "Party" => &[
            [255., 0., 0.],
            [0., 255., 0.],
            [0., 0., 255.],
            [255., 255., 0.],
            [255., 0., 255.],
            [0., 255., 255.],
        ],
        "Technicolor" => &[
            [255., 0., 0.],
            [0., 255., 0.],
            [0., 0., 255.],
            [255., 255., 255.],
            [0., 0., 0.],
        ],
        "Sakura" => &[
            [255., 192., 203.],
            [255., 182., 193.],
            [219., 112., 147.],
            [255., 255., 255.],
            [255., 20., 147.],
        ],
        _ => &[[0.; 3]; 2],
    }
}

light_kernel!("audio/palette.rs");

light_kernel!("audio/fractal.rs");

impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
