// Native Rust port of OpenRGB · Mask
// Original author: morg and OpenRGB contributors
// Git repository: https://gitlab.com/OpenRGBDevelopers/OpenRGBEffectsPlugin
// Git commit: 64928a4bccd1efdd05b366de38601c96b6bd59d7
// Source: Effects/Mask/Mask.cpp, Effects/Mask/Mask.h
// Original license: GPL-2.0-or-later
use crate::compiled::{prelude::*, Parameter};

pub const INFO: EffectInfo = EffectInfo {
    id: "openrgb:mask",
    name: "Mask",
    source: "OpenRGB",
    sha256: Some("e067ecb6a2d815674caddcdbfa7650f6fbb9760c2d4238f13e45128735a6300f"),
    audio: false,
    clock: false,
    parameters: CONTROLS,
    create: || Box::<Mask>::default(),
};

// The plugin's two UserColors are exposed as RGB channels. Start with a
// central white window on black so the mask is visible before customization.
const CONTROLS: &[Parameter] = &[
    Parameter::new("x", "Left (%)", "number", 0, 100, 25),
    Parameter::new("y", "Top (%)", "number", 0, 100, 20),
    Parameter::new("w", "Width (%)", "number", 0, 100, 50),
    Parameter::new("h", "Height (%)", "number", 0, 100, 60),
    Parameter::new("invert_colors", "Invert colors", "boolean", 0, 1, 0),
    Parameter::new("r1", "Inside · red", "number", 0, 255, 255),
    Parameter::new("g1", "Inside · green", "number", 0, 255, 255),
    Parameter::new("b1", "Inside · blue", "number", 0, 255, 255),
    Parameter::new("r2", "Outside · red", "number", 0, 255, 0),
    Parameter::new("g2", "Outside · green", "number", 0, 255, 0),
    Parameter::new("b2", "Outside · blue", "number", 0, 255, 0),
];

#[derive(Default)]
struct Mask {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    inverted: bool,
    colors: [Color; 2],
}

impl Mask {
    fn color(&self, col: f64, row: f64) -> Color {
        // StepEffect passes cols-1 and rows-1. GetColor divides as float
        // before QRectF::contains compares with the double-precision edges.
        let x = f64::from(col as f32 / 21.);
        let y = f64::from(row as f32 / 5.);
        let inside = self.w > 0.
            && self.h > 0.
            && (self.x..=self.x + self.w).contains(&x)
            && (self.y..=self.y + self.h).contains(&y);
        self.colors[usize::from(inside == self.inverted)]
    }
}

impl Effect for Mask {
    fn configure_pattern(&mut self, values: &[f64], _: Option<u32>) {
        self.x = values[0] / 100.;
        self.y = values[1] / 100.;
        self.w = values[2] / 100.;
        self.h = values[3] / 100.;
        self.inverted = values[4] != 0.;
        self.colors = std::array::from_fn(|i| std::array::from_fn(|c| values[5 + i * 3 + c] as u8));
    }
    fn update(&mut self, _: &Context) {}
    fn render(&self, point: Point) -> Color {
        self.color(point.col, point.row)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uses_normalized_endpoints_inclusive_bounds_and_whole_color_inversion() {
        let mut mask = Mask::default();
        mask.configure_pattern(&[0., 0., 100., 100., 0., 1., 2., 3., 4., 5., 6.], None);
        assert_eq!(mask.color(21., 5.), [1, 2, 3]);
        assert_eq!(mask.color(0., 0.), [1, 2, 3]);
        mask.configure_pattern(&[20., 25., 60., 50., 1., 1., 2., 3., 4., 5., 6.], None);
        assert_eq!(mask.color(4., 2.), [1, 2, 3]);
        assert_eq!(mask.color(5., 2.), [4, 5, 6]);
        assert_eq!(mask.color(16., 3.), [4, 5, 6]);
        assert_eq!(mask.color(16., 4.), [1, 2, 3]);
        mask.w = 0.;
        assert_eq!(mask.color(5., 2.), [1, 2, 3]);
    }
}
