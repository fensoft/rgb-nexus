// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: db09aa64decfe3e066abf504d51f7c2c174e63b3
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/db09aa64decfe3e066abf504d51f7c2c174e63b3/effects/concertLasers.html
// Source SHA-256: 4ca051f80502a90f7c843e12dc85bba472e6455f771c22c6551ffc6638b32410
// Kernel SHA-256: 5e6429d089d56c02e0347ea6b1ab44715c70a3ef23a6fc0596918f86128fda26  audio/palette.rs
// Kernel SHA-256: 29633060084726280eb4c57864a1ad52b3323372df995332c44b69b16ef4eeb0  audio/lasers.rs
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
    key: "4ca051f80502a90f7c843e12dc85bba472e6455f771c22c6551ffc6638b32410",
    title: "Concert Lasers",
    audio: true,
    taps: false,
    dense: false,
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
        "Party" => &[
            [255., 0., 0.],
            [0., 255., 0.],
            [0., 0., 255.],
            [255., 255., 0.],
            [255., 0., 255.],
            [0., 255., 255.],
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
            [255., 105., 180.],
            [138., 43., 226.],
            [75., 0., 130.],
        ],
        "Aurora" => &[
            [0., 255., 0.],
            [0., 255., 255.],
            [138., 43., 226.],
            [0., 0., 139.],
        ],
        "Vaporwave" => &[
            [255., 113., 206.],
            [1., 205., 254.],
            [5., 255., 161.],
            [255., 251., 150.],
            [255., 113., 206.],
        ],
        _ => &[[0.; 3]; 2],
    }
}

light_kernel!("audio/palette.rs");

light_kernel!("audio/lasers.rs");

impl Snapshot for Kernel {}
