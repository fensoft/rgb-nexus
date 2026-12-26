// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Cuttlefish Bot
// Git repository: https://github.com/Coral-coder/Cuttlefish
// Git commit: 961183114fd92e8449166dd5ac376cfda52f1996
// Source: https://github.com/Coral-coder/Cuttlefish/blob/961183114fd92e8449166dd5ac376cfda52f1996/effects/Fire.html
// Source SHA-256: 63af365d23dc61760efedc598ecd3462af4e309c7ebb4e6bd22b9bf099ab9629
// Kernel SHA-256: d9378dd8116a8a2e874bd01e7b17d3132c2884f3df9a9a01f7a5ed68bf9fc123  visual/fire.rs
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
    key: "63af365d23dc61760efedc598ecd3462af4e309c7ebb4e6bd22b9bf099ab9629",
    title: "Fire",
    audio: false,
    taps: false,
    dense: true,
    calendar: false,
    create: || Box::<Kernel>::default(),
};
fn palette(key: &str) -> [[u8; 3]; 5] {
    match key {
        "Ice" => [
            [0, 0, 0],
            [0, 30, 120],
            [0, 120, 255],
            [120, 220, 255],
            [240, 255, 255],
        ],
        "Toxic" => [
            [0, 0, 0],
            [10, 80, 0],
            [60, 200, 0],
            [180, 255, 40],
            [240, 255, 200],
        ],
        "Plasma" => [
            [0, 0, 0],
            [80, 0, 120],
            [200, 0, 200],
            [255, 80, 200],
            [255, 220, 255],
        ],
        _ => [
            [0, 0, 0],
            [160, 10, 0],
            [255, 80, 0],
            [255, 200, 40],
            [255, 255, 220],
        ],
    }
}
light_kernel!("visual/fire.rs");

impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
