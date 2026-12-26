// Native Rust port of OpenRGB · Shaders
// Original author: morg and OpenRGB contributors
// Git repository: https://gitlab.com/OpenRGBDevelopers/OpenRGBEffectsPlugin
// Git commit: 64928a4bccd1efdd05b366de38601c96b6bd59d7
// Source: Effects/Shaders/{Shaders,ShaderPass}.cpp, shaders/*.fs (individual paths below)
// Original license: GPL-2.0-or-later
use crate::compiled::{prelude::*, Parameter};

pub const INFO: EffectInfo = EffectInfo {
    id: "openrgb:shaders",
    name: "Shaders",
    source: "OpenRGB",
    sha256: Some("ed9d3ad3704cf8b21650c34131fd2973ed8486b8999b282898349cfbd6bde0c1"),
    audio: false,
    clock: false,
    parameters: CONTROLS,
    create: || Box::<Shaders>::default(),
};

// CPU ports of ten bundled, single-pass, non-audio programs. No GLSL
// interpreter, external files, or GPU are required at runtime.
const CONTROLS: &[Parameter] = &[
    Parameter::new("preset", "Built-in shader (0–9)", "number", 0, 9, 0),
    Parameter::new("speed", "Speed", "number", 1, 2000, 1000),
    Parameter::new("width", "Render width", "number", 1, 512, 128),
    Parameter::new("height", "Render height", "number", 1, 512, 128),
    Parameter::new("invert_time", "Invert time", "boolean", 0, 1, 0),
];

#[derive(Default)]
struct Shaders {
    preset: usize,
    speed: f64,
    width: f32,
    height: f32,
    time: f32,
    beams: Vec<[f32; 2]>,
}

impl Shaders {
    fn set_time(&mut self, now_ms: f64) {
        self.time = (now_ms * 0.000001 * self.speed) as f32;
        // beams.fs: the 100 trigonometric offsets are uniform across a frame.
        if self.preset == 9 {
            self.beams.clear();
            self.beams.extend((0..100).map(|i| {
                let phase = i as f32 * std::f32::consts::PI;
                [
                    (self.time + phase / 5.).cos() * 0.8 + 0.05,
                    (self.time + phase / 4.).sin() * 0.8 + 0.05,
                ]
            }));
        }
    }

    // Retain the distinct literal approximations used by the original programs.
    #[allow(clippy::approx_constant)]
    fn fragment(&self, u: f32, v: f32) -> [f32; 3] {
        let t = self.time;
        let x = u - 0.5;
        let y = v - 0.5;
        let magenta = [1., 0., 1.];
        let cyan = [0., 1., 1.];
        match self.preset {
            0 => {
                // shaders/rainbow.fs
                [t + u, t + v + 2., t + u + 4.].map(|phase| 0.5 + 0.5 * phase.cos())
            }
            1 => {
                // shaders/rotating-spiral.fs
                let angle = y.atan2(x) - 2. * t - 2. * x.hypot(y);
                if angle.cos() > 0. {
                    magenta.map(|c| c * angle.cos())
                } else {
                    cyan.map(|c| c * (angle + 3.14).cos())
                }
            }
            2 => {
                // shaders/pulses.fs
                let limit = 300. / ((self.width + self.height) * 0.5) * 2. * 0.8;
                let distance = x.hypot(y);
                let highlight = ((t - distance) * 10.).sin() * (1. - (distance / limit).min(1.));
                [highlight, 0., highlight + 0.5]
            }
            3 => {
                // shaders/rotating-colors.fs
                if (-t).cos() * x + (-t).sin() * y < 0. {
                    magenta
                } else {
                    cyan
                }
            }
            4 => {
                // shaders/moving-ball.fs
                let mix = (u + (2. * t).sin() - 0.5).hypot(y) / 0.7;
                [1. - mix, 0., mix]
            }
            5 => {
                // shaders/fill-and-drain.fs
                let drain = t.rem_euclid(2.) >= 1.;
                if (u < t.rem_euclid(1.)) != drain {
                    magenta
                } else {
                    [0.; 3]
                }
            }
            6 => {
                // shaders/moving-bands.fs
                let band = |phase: f32| {
                    let distance = u - phase.rem_euclid(1.);
                    if distance > 0. && distance < 0.1 {
                        1.
                    } else {
                        0.
                    }
                };
                let a = band(t);
                let b = band(0.5 * t + 0.2);
                let c = band(0.7 * t + 0.7);
                [b + c, a + b, a + c]
            }
            7 => {
                // shaders/rotating-triangle.fs
                let (s, c) = (1.7 * t).sin_cos();
                let turn = 2. * 3.14159;
                let angle = (c * x + s * y).atan2(c * y - s * x).rem_euclid(turn);
                if angle < turn / 3. {
                    magenta
                } else if angle < 2. * turn / 3. {
                    cyan
                } else {
                    [1., 0.5, 0.]
                }
            }
            8 => {
                // shaders/circle-pulse.fs
                let mix = 4. * (x * x + y * y) + (1.5 * t).sin();
                [1. - mix, mix, 1.]
            }
            9 => {
                // shaders/beams.fs
                let scale = self.width.min(self.height);
                let px = x * self.width / scale;
                let py = y * self.height / scale;
                let mut f = 0.;
                for &[c, s] in &self.beams {
                    f += 0.001 / ((px + c).abs() * (py + s).abs());
                }
                [0., f * f * 0.3, f * f * 0.5]
            }
            _ => unreachable!("validated shader preset"),
        }
    }
}

impl Effect for Shaders {
    fn configure_pattern(&mut self, values: &[f64], _: Option<u32>) {
        self.preset = values[0] as usize;
        self.speed = if values[4] != 0. {
            -values[1]
        } else {
            values[1]
        };
        self.width = values[2].trunc() as f32;
        self.height = values[3].trunc() as f32;
    }
    fn update(&mut self, ctx: &Context) {
        self.set_time(ctx.now_ms);
    }
    fn render(&self, point: Point) -> Color {
        // Evaluate just the fragment centers selected by the nearest-neighbor
        // downscale. QOpenGLFramebufferObject::toImage flips the vertical axis.
        let u = ((point.x as f32 * self.width).floor() + 0.5) / self.width;
        let v = 1. - ((point.y as f32 * self.height).floor() + 0.5) / self.height;
        self.fragment(u, v)
            .map(|channel| (channel.clamp(0., 1.) * 255.).round() as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_fragments_match_the_original_glsl_framebuffer() {
        // RGB8 readback from each original .fs program, compiled with the
        // plugin's mainImage wrapper in a 128×128 macOS OpenGL framebuffer.
        // Samples: (col 7,row 0,t=0), (10,2,0.375), (21,5,-0.75).
        let expected = [
            [[248, 3, 81], [211, 2, 146], [252, 158, 68]],
            [[129, 0, 129], [161, 0, 161], [225, 0, 225]],
            [[218, 0, 255], [58, 0, 186], [0, 0, 0]],
            [[255, 0, 255], [255, 0, 255], [0, 255, 255]],
            [[92, 0, 163], [12, 0, 243], [13, 0, 242]],
            [[0, 0, 0], [0, 0, 0], [255, 0, 255]],
            [[0, 0, 0], [255, 255, 0], [0, 0, 0]],
            [[255, 128, 0], [255, 0, 255], [255, 0, 255]],
            [[51, 204, 255], [112, 143, 255], [71, 184, 255]],
            [[0, 65, 108], [0, 255, 255], [0, 73, 121]],
        ];
        for (index, samples) in expected.iter().enumerate() {
            let mut effect = Shaders::default();
            for ((site, time), want) in [(7, 0.), (54, 375.), (131, -750.)].into_iter().zip(samples)
            {
                effect.configure_pattern(
                    &[index as f64, 1000., 128., 128., f64::from(time < 0.)],
                    None,
                );
                effect.set_time(f64::abs(time));
                let got = effect.render(crate::compiled::grid_points()[site]);
                assert_eq!(&got, want, "preset {index} at {time} ms");
            }
        }
    }
}
