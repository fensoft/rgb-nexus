// Native Rust port of OpenRGB · Layers
// Original author: morg (Layers), Adam Honse (ColorUtils) and OpenRGB contributors
// Git repository: https://gitlab.com/OpenRGBDevelopers/OpenRGBEffectsPlugin
// Git commit: 64928a4bccd1efdd05b366de38601c96b6bd59d7
// Source: Effects/Layers/{Layers,LayerGroupEntry}.cpp, ColorUtils.{h,cpp}
// Original license: GPL-2.0-or-later
use crate::compiled::{prelude::*, Parameter};

pub const INFO: EffectInfo = EffectInfo {
    id: "openrgb:layers",
    name: "Layers",
    source: "OpenRGB",
    sha256: Some("4f7fb8cdb6894443c2b287ba5521b0868d1c2541df744ca19b3f44ab8f74252a"),
    audio: false,
    clock: false,
    parameters: CONTROLS,
    create: || Box::<Layers>::default(),
};

// One group with two independent native child effects. A fixed list gives
// stable preset IDs, excludes recursive stacks, and needs no external inputs.
const CHILDREN: [&EffectInfo; 4] = [
    &super::openrgb_radialrainbow::INFO,
    &super::openrgb_mosaic::INFO,
    &super::openrgb_sequence::INFO,
    &super::openrgb_mask::INFO,
];
const CONTROLS: &[Parameter] = &[
    Parameter::new(
        "base",
        "Base: radial / tiles / seq / mask",
        "number",
        0,
        3,
        0,
    ),
    Parameter::new("top", "Top: radial / tiles / seq / mask", "number", 0, 3, 3),
    Parameter::new("composer_fn", "Blend mode (0–9)", "number", 0, 9, 5),
    Parameter::new("brightness", "Brightness (%)", "number", 0, 100, 100),
    Parameter::new("temperature", "Temperature", "number", -255, 255, 0),
    Parameter::new("tint", "Tint", "number", -255, 255, 0),
];

fn child(index: usize) -> Box<dyn Effect> {
    let info = CHILDREN[index];
    let mut effect = (info.create)();
    if index < 2 {
        effect.configure(&Parameters {
            tempo: 100.,
            gain: 1.,
            scale: 1.,
            ..Default::default()
        });
    } else {
        let defaults: Vec<_> = info
            .parameters
            .iter()
            .map(|p| f64::from(p.default))
            .collect();
        effect.configure_pattern(&defaults, None);
    }
    effect
}

// Keep ColorUtils's integer truncation, one-sided difference, and whole
// RGB (rather than channel-wise) tests for Mask and Exclusive.
fn blend(base: Color, top: Color, mode: usize) -> Color {
    if mode == 5 {
        return if top == [0; 3] { [0; 3] } else { base };
    }
    if mode == 8 {
        return if top == [0; 3] { base } else { top };
    }
    std::array::from_fn(|i| {
        let a = i32::from(base[i]);
        let b = i32::from(top[i]);
        (match mode {
            0 => a * b / 255,                          // Multiply
            1 => 255 - (((255 - b) * (255 - a)) >> 8), // Screen
            2 if a < 128 => 2 * a * b / 255,           // Overlay
            2 => 255 - 2 * (255 - a) * (255 - b) / 255,
            3 if a == 255 => 255, // Dodge
            3 => ((b << 8) / (255 - a)).min(255),
            4 if a == 0 => 0, // Burn
            4 => (255 - (((255 - b) << 8) / a)).max(0),
            6 => a.max(b),       // Lighten
            7 => a.min(b),       // Darken
            9 => (a - b).max(0), // Difference
            _ => 0,
        }) as u8
    })
}

struct Layers {
    base: Box<dyn Effect>,
    top: Box<dyn Effect>,
    mode: usize,
    brightness: f32,
    adjustment: [f64; 3],
}

impl Default for Layers {
    fn default() -> Self {
        Self {
            base: child(0),
            top: child(3),
            mode: 5,
            brightness: 1.,
            adjustment: [1.; 3],
        }
    }
}

impl Effect for Layers {
    fn configure_pattern(&mut self, values: &[f64], _: Option<u32>) {
        self.base = child(values[0] as usize);
        self.top = child(values[1] as usize);
        self.mode = values[2] as usize;
        self.brightness = values[3] as f32 / 100.;
        self.adjustment = [
            1. + values[4] / 255.,
            1. + values[5] / 255.,
            1. - values[4] / 255.,
        ];
    }
    fn update(&mut self, ctx: &Context) {
        self.base.update(ctx);
        self.top.update(ctx);
    }
    fn render(&self, point: Point) -> Color {
        let color = blend(self.base.render(point), self.top.render(point), self.mode);
        std::array::from_fn(|i| {
            let channel = (f64::from(color[i]) * self.adjustment[i]) as u8;
            (f32::from(channel) * self.brightness) as u8
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matches_colorutils_integer_channels_and_whole_color_tests() {
        let a = [0, 128, 255];
        let b = [0, 64, 128];
        assert_eq!(blend(a, b, 0), [0, 32, 128]);
        assert_eq!(blend(a, b, 1), [1, 161, 255]);
        assert_eq!(blend(a, b, 2), [0, 65, 255]);
        assert_eq!(blend(a, b, 3), [0, 129, 255]);
        assert_eq!(blend(a, b, 4), [0, 0, 128]);
        assert_eq!(blend(a, [1, 0, 0], 5), a);
        assert_eq!(blend(a, [0; 3], 5), [0; 3]);
        assert_eq!(blend(a, b, 6), a);
        assert_eq!(blend(a, b, 7), b);
        assert_eq!(blend(a, [0; 3], 8), a);
        assert_eq!(blend(a, b, 8), b);
        assert_eq!(blend(a, b, 9), [0, 64, 127]);
        assert_eq!(blend(b, a, 9), [0; 3]);
    }

    #[test]
    fn sequence_mask_stack_keeps_the_center_and_clears_the_edges() {
        let mut layers = Layers::default();
        layers.configure_pattern(&[2., 3., 5., 100., 0., 0.], None);
        let grid = crate::compiled::grid_points();
        assert_eq!(layers.render(grid[0]), [0; 3]);
        assert_eq!(layers.render(grid[2 * 22 + 10]), [255, 0, 0]);
        layers.configure_pattern(&[2., 3., 5., 50., 0., 0.], None);
        assert_eq!(layers.render(grid[2 * 22 + 10]), [127, 0, 0]);
    }
}
