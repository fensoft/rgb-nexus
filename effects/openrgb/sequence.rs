// Native Rust port of OpenRGB · Sequence
// Original author: morg (Sequence), Adam Honse (ColorUtils) and OpenRGB contributors
// Git repository: https://gitlab.com/OpenRGBDevelopers/OpenRGBEffectsPlugin
// Git commit: 64928a4bccd1efdd05b366de38601c96b6bd59d7
// Source: Effects/Sequence/Sequence.cpp, ColorUtils.cpp
// Original license: GPL-2.0-or-later
use crate::compiled::{prelude::*, Parameter};

pub const INFO: EffectInfo = EffectInfo {
    id: "openrgb:sequence",
    name: "Sequence",
    source: "OpenRGB",
    sha256: Some("fdd48b8eb90e88865ac5f725f5e4de5d52837b958f800fb24194c4222b1d944a"),
    audio: false,
    clock: false,
    parameters: CONTROLS,
    create: || Box::<Sequence>::default(),
};

// The native picker supplies three individually editable RGB colors.
const CONTROLS: &[Parameter] = &[
    Parameter::new("speed", "Speed", "number", 1, 20, 10),
    Parameter::new("fade", "Fade time", "number", 1, 100, 1),
    Parameter::new("r1", "First · red", "number", 0, 255, 255),
    Parameter::new("g1", "First · green", "number", 0, 255, 0),
    Parameter::new("b1", "First · blue", "number", 0, 255, 0),
    Parameter::new("r2", "Second · red", "number", 0, 255, 0),
    Parameter::new("g2", "Second · green", "number", 0, 255, 255),
    Parameter::new("b2", "Second · blue", "number", 0, 255, 0),
    Parameter::new("r3", "Third · red", "number", 0, 255, 0),
    Parameter::new("g3", "Third · green", "number", 0, 255, 0),
    Parameter::new("b3", "Third · blue", "number", 0, 255, 255),
];

#[derive(Default)]
struct Sequence {
    colors: [Color; 3],
    speed: f64,
    fade: f32,
    progress: f64,
    previous_ms: Option<f64>,
}

impl Sequence {
    fn advance(&mut self, now: f64) {
        let Some(previous) = self.previous_ms.replace(now) else {
            return;
        };
        if now < previous {
            self.progress = 0.;
            return;
        }
        // Integrate the previous frame's StepEffect increment using the
        // host frame interval in place of the plugin's 1/FPS.
        let multiplier = if (self.progress as f32).fract() >= 0.8 {
            self.fade.recip()
        } else {
            1.
        };
        self.progress += f64::from(multiplier) * 0.1 * self.speed * ((now - previous) / 1000.);
    }

    fn color(&self) -> Color {
        // The use of ceil (including at integral boundaries) is intentional.
        let i = self.progress.ceil() as usize % self.colors.len();
        // std::modf(progress, &whole) picks the float overload because whole is float.
        let frac = (self.progress as f32).fract();
        let a = self.colors[i];
        if frac < 0.8 {
            return a;
        }
        let b = self.colors[(i + 1) % self.colors.len()];
        let amount = ((f64::from(frac) - 0.8) * 5.) as f32;
        std::array::from_fn(|c| {
            let from = f32::from(a[c]);
            ((f32::from(b[c]) - from) * amount + from) as u8
        })
    }
}

impl Effect for Sequence {
    fn configure_pattern(&mut self, values: &[f64], _: Option<u32>) {
        self.speed = values[0];
        self.fade = values[1] as f32;
        self.colors = std::array::from_fn(|i| std::array::from_fn(|c| values[2 + i * 3 + c] as u8));
    }
    fn update(&mut self, ctx: &Context) {
        self.advance(ctx.now_ms);
    }
    fn render(&self, _: Point) -> Color {
        self.color()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn upstream_ceil_index_hold_and_fractional_fade() {
        let mut effect = Sequence::default();
        effect.configure_pattern(&[10., 2., 255., 0., 0., 0., 255., 0., 0., 0., 255.], None);
        effect.advance(100.);
        assert_eq!(effect.color(), [255, 0, 0]);
        effect.advance(600.);
        assert_eq!(effect.color(), [0, 255, 0]);
        effect.advance(900.);
        // C++ promotes 0.8f to 0.800000011921 before subtracting 0.8.
        assert_eq!(effect.color(), [0, 254, 0]);
        effect.advance(1100.);
        assert_eq!(effect.color(), [0, 127, 127]);
        effect.progress = 1.9;
        assert_eq!(effect.color(), [127, 0, 127]);
        effect.progress = 1.999999999;
        assert_eq!(effect.color(), [0, 0, 255]);
    }
}
