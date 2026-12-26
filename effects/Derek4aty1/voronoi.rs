// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: Derek4aty1
// Git repository: https://github.com/Derek4aty1/signalrgb-extras
// Git commit: e623735857d25611b0116fbaf62e65b33f50feb3
// Source: https://github.com/Derek4aty1/signalrgb-extras/blob/e623735857d25611b0116fbaf62e65b33f50feb3/Effects/Voronoi/Voronoi.html
// Source SHA-256: d08970eaed85351e67c2c6740bfa486e7b35b55a9c62c23aa3717cd073ea4b67
// Kernel SHA-256: a57c0ebf80b425397e81de0da856d96034274694fede65f122130b716d706682  organic/voronoi.rs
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
    key: "d08970eaed85351e67c2c6740bfa486e7b35b55a9c62c23aa3717cd073ea4b67",
    title: "Voronoi",
    audio: false,
    taps: false,
    dense: false,
    calendar: false,
    create: || Box::<Kernel>::default(),
};
fn scheme(mode: &str) -> [[u16; 3]; 6] {
    match mode {
        "Beach" => [
            [203, 68, 84],
            [186, 94, 44],
            [180, 81, 73],
            [45, 47, 44],
            [28, 67, 85],
            [151, 94, 75],
        ],
        "Contemporary" => [
            [210, 76, 23],
            [43, 100, 50],
            [195, 57, 53],
            [9, 82, 57],
            [22, 81, 78],
            [178, 45, 53],
        ],
        "Cottagecore" => [
            [276, 16, 37],
            [35, 54, 56],
            [61, 35, 37],
            [105, 11, 37],
            [28, 40, 49],
            [40, 92, 85],
        ],
        "Dark Carnival" => [
            [355, 75, 19],
            [343, 81, 23],
            [355, 100, 53],
            [206, 27, 15],
            [186, 23, 18],
            [172, 39, 26],
        ],
        "Kawaii" => [
            [183, 100, 87],
            [171, 100, 94],
            [316, 100, 93],
            [203, 100, 85],
            [274, 100, 89],
            [0, 100, 100],
        ],
        "Mondrian" => [
            [60, 100, 50],
            [60, 100, 50],
            [270, 100, 100],
            [220, 100, 50],
            [0, 100, 50],
            [35, 100, 100],
        ],
        "Neon" => [
            [186, 82, 42],
            [331, 66, 45],
            [38, 72, 62],
            [216, 64, 44],
            [228, 38, 60],
            [166, 37, 41],
        ],
        "Ocean" => [
            [193, 44, 17],
            [195, 31, 52],
            [194, 42, 30],
            [197, 45, 45],
            [193, 40, 70],
            [190, 50, 90],
        ],
        "Outrun" => [
            [286, 46, 22],
            [340, 67, 59],
            [49, 78, 62],
            [30, 78, 56],
            [227, 51, 56],
            [224, 77, 70],
        ],
        "Retro" => [
            [349, 100, 46],
            [41, 100, 55],
            [58, 100, 30],
            [199, 36, 46],
            [221, 100, 19],
            [3, 100, 36],
        ],
        "Space" => [
            [293, 84, 90],
            [271, 71, 36],
            [280, 81, 18],
            [269, 70, 26],
            [230, 42, 41],
            [218, 100, 47],
        ],
        "Summer" => [
            [280, 16, 25],
            [10, 79, 64],
            [19, 84, 75],
            [60, 75, 68],
            [350, 38, 64],
            [265, 19, 44],
        ],
        "Vaporwave" => [
            [271, 89, 64],
            [242, 80, 75],
            [185, 41, 57],
            [298, 100, 71],
            [299, 93, 78],
            [49, 85, 65],
        ],
        _ => [[0; 3]; 6],
    }
}

light_kernel!("organic/voronoi.rs");

impl Snapshot for Kernel {}
