// Generated locally by RGB Nexus from a verified Lightscript revision.
// Git author: joseamirandavelez
// Git repository: https://github.com/qiangqiang101/effectbuilder.github.io
// Git commit: e0563d5fc7393fb204ddea44f0482616bae55d6e
// Source: https://github.com/qiangqiang101/effectbuilder.github.io/blob/e0563d5fc7393fb204ddea44f0482616bae55d6e/effects/PRFlag.html
// Source SHA-256: cf90a7b5afe1653d519bf99e22f0cba8058f5fde074ff59aa9c05fef1b660ee1
// Kernel SHA-256: 5a5124ff43c9cadedc99af7977177e08b9918eb45ac9403ed32b5581554c9661  specials/world.rs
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
    key: "cf90a7b5afe1653d519bf99e22f0cba8058f5fde074ff59aa9c05fef1b660ee1",
    title: "Flags of the World",
    audio: true,
    taps: false,
    dense: true,
    calendar: false,
    create: || Box::<Kernel>::default(),
};
const RECT_FLAGS: &[&str] = &[
    "Austria",
    "Belgium",
    "France",
    "Germany",
    "Indonesia",
    "Italy",
    "Netherlands",
    "Norway",
    "Poland",
    "Romania",
    "Russia",
    "Sweden",
    "Switzerland",
    "Thailand",
    "United Arab Emirates",
    "Ukraine",
];
fn rectangles(c: &mut Canvas, flag: &str) -> f64 {
    match flag {
        "Austria" => {
            c.fill_rect(0.0, 0.0, 320.0, 71.11111111111111, "#c8102e");
            c.fill_rect(0.0, 142.22222222222223, 320.0, 71.11111111111111, "#c8102e");
            c.fill_rect(0.0, 71.11111111111111, 320.0, 71.11111111111111, "#fff");
            213.33333333333334
        }
        "Belgium" => {
            c.fill_rect(0.0, 0.0, 106.66666666666667, 278.26086956521743, "#000");
            c.fill_rect(
                106.66666666666667,
                0.0,
                106.66666666666667,
                278.26086956521743,
                "#ffc107",
            );
            c.fill_rect(
                213.33333333333334,
                0.0,
                106.66666666666667,
                278.26086956521743,
                "#c8102e",
            );
            278.26086956521743
        }
        "France" => {
            c.fill_rect(0.0, 0.0, 106.66666666666667, 213.33333333333334, "#002395");
            c.fill_rect(
                106.66666666666667,
                0.0,
                106.66666666666667,
                213.33333333333334,
                "#fff",
            );
            c.fill_rect(
                213.33333333333334,
                0.0,
                106.66666666666667,
                213.33333333333334,
                "#ed2939",
            );
            213.33333333333334
        }
        "Germany" => {
            c.fill_rect(0.0, 0.0, 320.0, 63.87225548902196, "#000");
            c.fill_rect(0.0, 63.87225548902196, 320.0, 63.87225548902196, "#d00");
            c.fill_rect(0.0, 127.74451097804392, 320.0, 63.87225548902196, "#ffce00");
            191.61676646706587
        }
        "Indonesia" => {
            c.fill_rect(0.0, 0.0, 320.0, 106.66666666666667, "#ff0000");
            c.fill_rect(0.0, 106.66666666666667, 320.0, 106.66666666666667, "#fff");
            213.33333333333334
        }
        "Italy" => {
            c.fill_rect(0.0, 0.0, 106.66666666666667, 213.33333333333334, "#008C45");
            c.fill_rect(
                106.66666666666667,
                0.0,
                106.66666666666667,
                213.33333333333334,
                "#F4F9FF",
            );
            c.fill_rect(
                213.33333333333334,
                0.0,
                106.66666666666667,
                213.33333333333334,
                "#CD212A",
            );
            213.33333333333334
        }
        "Netherlands" => {
            c.fill_rect(0.0, 0.0, 320.0, 71.11111111111111, "#AE1C28");
            c.fill_rect(0.0, 71.11111111111111, 320.0, 71.11111111111111, "#FFFFFF");
            c.fill_rect(0.0, 142.22222222222223, 320.0, 71.11111111111111, "#21468b");
            213.33333333333334
        }
        "Norway" => {
            c.fill_rect(0.0, 0.0, 320.0, 200.0, "#FF0000");
            c.fill_rect(87.27272727272727, 0.0, 58.18181818181818, 200.0, "#fff");
            c.fill_rect(0.0, 75.0, 320.0, 50.0, "#fff");
            c.fill_rect(101.81818181818181, 0.0, 29.09090909090909, 200.0, "#002868");
            c.fill_rect(0.0, 87.5, 320.0, 25.0, "#002868");
            200.0
        }
        "Poland" => {
            c.fill_rect(0.0, 0.0, 320.0, 100.0, "#fff");
            c.fill_rect(0.0, 100.0, 320.0, 100.0, "#dc143c");
            200.0
        }
        "Romania" => {
            c.fill_rect(0.0, 0.0, 106.66666666666667, 213.33333333333334, "#002b7f");
            c.fill_rect(
                106.66666666666667,
                0.0,
                106.66666666666667,
                213.33333333333334,
                "#fcd116",
            );
            c.fill_rect(
                213.33333333333334,
                0.0,
                106.66666666666667,
                213.33333333333334,
                "#ce1126",
            );
            213.33333333333334
        }
        "Russia" => {
            c.fill_rect(0.0, 0.0, 320.0, 71.11111111111111, "#fff");
            c.fill_rect(0.0, 71.11111111111111, 320.0, 71.11111111111111, "#0036A7");
            c.fill_rect(0.0, 142.22222222222223, 320.0, 71.11111111111111, "#D62718");
            213.33333333333334
        }
        "Sweden" => {
            c.fill_rect(0.0, 0.0, 320.0, 200.0, "#006AA7");
            c.fill_rect(100.0, 0.0, 40.0, 200.0, "#FECC02");
            c.fill_rect(0.0, 80.0, 320.0, 40.0, "#FECC02");
            200.0
        }
        "Switzerland" => {
            c.fill_rect(0.0, 0.0, 320.0, 200.0, "#DA291C");
            c.fill_rect(140.0, 40.0, 40.0, 120.0, "#FFFFFF");
            c.fill_rect(100.0, 80.0, 120.0, 40.0, "#FFFFFF");
            200.0
        }
        "Thailand" => {
            c.fill_rect(0.0, 0.0, 320.0, 35.55555555555556, "#a51931");
            c.fill_rect(0.0, 177.77777777777777, 320.0, 35.55555555555556, "#a51931");
            c.fill_rect(0.0, 35.55555555555556, 320.0, 35.55555555555556, "#fff");
            c.fill_rect(0.0, 142.22222222222223, 320.0, 35.55555555555556, "#fff");
            c.fill_rect(0.0, 71.11111111111111, 320.0, 71.11111111111111, "#2d2a4a");
            213.33333333333334
        }
        "United Arab Emirates" => {
            c.fill_rect(0.0, 0.0, 80.0, 160.0, "#ef302f");
            c.fill_rect(80.0, 0.0, 240.0, 53.333333333333336, "#00732f");
            c.fill_rect(80.0, 53.333333333333336, 240.0, 53.333333333333336, "#fff");
            c.fill_rect(80.0, 106.66666666666667, 240.0, 53.333333333333336, "#000");
            160.0
        }
        "Ukraine" => {
            c.fill_rect(0.0, 0.0, 320.0, 100.0, "#0057B7");
            c.fill_rect(0.0, 100.0, 320.0, 100.0, "#FFDD00");
            200.0
        }
        _ => unreachable!(),
    }
}

light_kernel!("specials/world.rs");

impl Snapshot for Kernel {
    fn snapshot(&self) -> Option<Box<dyn Light>> {
        Some(Box::new(self.clone()))
    }
}
