//! Native Rust port of OpenRGB Ambient for Studio's consent-gated primary display.
//! Original author: silas and OpenRGB contributors; ColorUtils by Adam Honse and contributors.
//! Git repository: https://gitlab.com/OpenRGBDevelopers/OpenRGBEffectsPlugin
//! Git commit: 64928a4bccd1efdd05b366de38601c96b6bd59d7
//! Source: Effects/Ambient/Ambient.cpp, Effects/Ambient/Ambient.h, ColorUtils.cpp
//! Original license: GPL-2.0-or-later
use super::{models, number, Value, HEIGHT, WIDTH};

pub(in crate::desktop) struct Ambient {
    left: usize,
    top: usize,
    width: usize,
    height: usize,
    screen_copy: bool,
    reverse: bool,
    fraction: f32,
    previous: models::Preview,
}

impl Ambient {
    pub(super) fn new(settings: Value) -> Self {
        // Crop in the host's 160×100 BGRA input. No second capture worker,
        // primary-display permissions or raw frame ownership in the effect.
        let left = (number(&settings, "left") as usize).min(WIDTH);
        let top = (number(&settings, "top") as usize).min(HEIGHT);
        Self {
            left,
            top,
            width: (number(&settings, "width") as usize).min(WIDTH - left),
            height: (number(&settings, "height") as usize).min(HEIGHT - top),
            screen_copy: settings["mode"] == "Screen copy",
            reverse: settings["reverse"] == true,
            fraction: ((100. - f64::from(number(&settings, "smoothness"))) * 0.01) as f32,
            previous: Vec::new(),
        }
    }

    fn average(&self, image: &[[u8; 4]]) -> [u8; 3] {
        // Smooth downscaling to 1×1 integrates the whole selected area.
        let mut sums = [0u32; 3];
        for y in self.top..self.top + self.height {
            let start = y * WIDTH + self.left;
            for &[b, g, r, _] in &image[start..start + self.width] {
                for (sum, byte) in sums.iter_mut().zip([r, g, b]) {
                    *sum += u32::from(byte);
                }
            }
        }
        let count = (self.width * self.height) as u32;
        sums.map(|v| (v / count) as u8)
    }

    pub(super) fn render(&mut self, image: &[[u8; 4]], points: &[[u16; 2]]) -> models::Preview {
        if self.width == 0 || self.height == 0 {
            self.previous.clear();
            return vec![[0; 3]; points.len()];
        }
        let uniform = (!self.screen_copy).then(|| self.average(image));
        self.previous.resize(points.len(), [0; 3]);
        for (&[x, y], previous) in points.iter().zip(&mut self.previous) {
            let target = uniform.unwrap_or_else(|| {
                // Screen copy uses Qt's fast (nearest-neighbor) scaling, with
                // horizontal reversal on the target matrix before sampling.
                let x = usize::from(x.min(319));
                let x = if self.reverse { 319 - x } else { x };
                let y = usize::from(y.min(199));
                let col = self.left + (2 * x + 1) * self.width / 640;
                let row = self.top + (2 * y + 1) * self.height / 400;
                let [b, g, r, _] = image[row * WIDTH + col];
                [r, g, b]
            });
            // ColorUtils::Interpolate truncates each channel each frame.
            for (old, next) in previous.iter_mut().zip(target) {
                let from = f32::from(*old);
                *old = ((f32::from(next) - from) * self.fraction + from) as u8;
            }
        }
        self.previous.clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn average_mode_smooths_the_previous_rgb_bytes_not_the_source_pixels() {
        let mut ambient = Ambient::new(
            json!({"mode":"Scaled average","smoothness":80,"left":0,"top":0,"width":160,"height":100}),
        );
        let mut image = vec![[10, 30, 240, 255]; WIDTH * HEIGHT];
        image[WIDTH * HEIGHT / 2..].fill([50, 90, 60, 255]);
        let points = [[0, 0], [319, 199]];
        assert_eq!(ambient.render(&image, &points), [[30, 12, 6]; 2]);
        assert_eq!(ambient.render(&image, &points), [[54, 21, 10]; 2]);
    }

    #[test]
    fn copy_mode_crops_reverses_and_respects_empty_regions() {
        let image: Vec<_> = (0..WIDTH * HEIGHT)
            .map(|i| [50, (i / WIDTH) as u8, (i % WIDTH) as u8, 255])
            .collect();
        let mut ambient = Ambient::new(
            json!({"mode":"Screen copy","smoothness":0,"left":20,"top":30,"width":60,"height":40,"reverse":true}),
        );
        let points = [[0, 0], [319, 199]];
        assert_eq!(
            ambient.render(&image, &points),
            [[79, 30, 50], [20, 69, 50]]
        );
        ambient.width = 0;
        assert_eq!(ambient.render(&image, &points), [[0; 3]; 2]);
    }
}
