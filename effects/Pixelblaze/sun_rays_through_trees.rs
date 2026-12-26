// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/4ioyjcWvw3Mtvi6km
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 3d968bf3d0181b20887f8f2580b6cb37879c08d0005311edbe60d496b0a49b68
#![allow(
    unused_imports,
    unused_parens,
    non_snake_case,
    unused_mut,
    unused_assignments,
    unused_variables,
    dead_code,
    unreachable_code
)]
use crate::compiled::{
    patterns::{self, Buffer, Grid, Pattern, Program, Tensor, Volume},
    pixel as pb,
    prelude::*,
    Parameter,
};
pub const INFO: EffectInfo = EffectInfo {
    id: "pixelblaze:3d968bf3d0181b20887f8f2580b6cb37879c08d0005311edbe60d496b0a49b68",
    name: "Sun rays through trees",
    source: "Pixelblaze",
    sha256: Some("078cc4b15ec378188d5e6e127f5f6b76bb9a8dba36d5ebe6783742d3bfed95eb"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Ray Strength", "number", 0, 100, 50),
        Parameter::new("pb1", "Ray Multiple1", "number", 0, 100, 50),
        Parameter::new("pb2", "Ray Multiple2", "number", 0, 100, 50),
        Parameter::new("pb3", "Color Variation", "number", 0, 100, 50),
    ],
    create: || Box::new(Pattern::<Kernel>::new(false)),
};

#[derive(Default)]
struct Kernel {
    pb: pb::Runtime,
    palette: Option<Buffer>,
    clock: [f64; 4],
    fuel: u32,
    depth: u8,
    v_c2: f64,
    v_colorVariation: f64,
    v_coreSize: f64,
    v_h: f64,
    v_hue: f64,
    v_livecount: f64,
    v_noiseTime: f64,
    v_noiseYTime: f64,
    v_rayMultiple1: f64,
    v_rayMultiple2: f64,
    v_rayStrength: f64,
    v_sat: f64,
    v_secondcolor: f64,
    v_timer: f64,
    v_tmp: f64,
    v_v: f64,
    v_val: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_c2 = f64::NAN;
        self.v_colorVariation = f64::NAN;
        self.v_coreSize = f64::NAN;
        self.v_h = f64::NAN;
        self.v_hue = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_noiseTime = f64::NAN;
        self.v_noiseYTime = f64::NAN;
        self.v_rayMultiple1 = f64::NAN;
        self.v_rayMultiple2 = f64::NAN;
        self.v_rayStrength = f64::NAN;
        self.v_sat = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_tmp = f64::NAN;
        self.v_v = f64::NAN;
        self.v_val = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_rayStrength = 0.8;
        self.v_rayMultiple1 = 5.0;
        self.v_rayMultiple2 = 3.0;
        self.v_hue = 0.07;
        self.v_sat = 1.0;
        self.v_val = 1.0;
        self.v_colorVariation = 0.2125;
        self.v_coreSize = 1.0;
        self.v_c2 = ((self.v_coreSize) / (4.0));
        let _ = ({
            self.pb.reset_transform();
            f64::NAN
        });
        let _ = ({
            self.pb.translate((-(0.5)), 0.2);
            f64::NAN
        });
        let _ = ({
            self.pb.set_perlin_wrap(6.0, 256.0, 256.0);
            f64::NAN
        });
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderRayStrength(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderRayMultiple1(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderRayMultiple2(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderColorVariation(arg_0)
        });
    }
    fn advance(&mut self, dt: f64, ctx: &Context, clock: [f64; 4]) {
        self.fuel = 1000000;
        self.clock = clock;
        ({
            let arg_0: f64 = dt;
            self.f_beforeRender(arg_0)
        });
        if let Some(p) = &self.palette {
            p.palette(&self.pb);
        }
    }
    fn draw(&mut self, index: f64, x: f64, y: f64, z: f64) {
        ({
            let arg_0: f64 = index;
            let arg_1: f64 = x;
            let arg_2: f64 = y;
            self.f_render2D(arg_0, arg_1, arg_2)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l812_delta: f64) -> f64 {
        self.v_noiseTime = ((self.pb.time(100.0)) * (256.0));
        self.v_noiseYTime = ((self.pb.time(30.0)) * (256.0));
        f64::NAN
    }
    fn f_hsvPickerBaseColor(
        &mut self,
        mut v_l491_h: f64,
        mut v_l491_s: f64,
        mut v_l491_v: f64,
    ) -> f64 {
        self.v_hue = v_l491_h;
        self.v_sat = v_l491_s;
        self.v_val = v_l491_v;
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l940_index: f64, mut v_l940_x: f64, mut v_l940_y: f64) -> f64 {
        self.v_tmp = hypot(v_l940_x, v_l940_y);
        v_l940_x = atan2(v_l940_y, v_l940_x);
        v_l940_y = self.v_tmp;
        self.v_v = ((1.0)
            - ({
                let (__arg0, __arg1, __arg2, __arg3, __arg4, __arg5) = (
                    v_l940_x,
                    ((v_l940_y) - (self.v_noiseYTime)),
                    self.v_noiseTime,
                    1.5,
                    0.25,
                    3.0,
                );
                self.pb
                    .perlin_turbulence(__arg0, __arg1, __arg2, __arg3, __arg4, __arg5)
            }));
        self.v_v = max(
            pb::smoothstep(0.6, 1.0, self.v_v),
            ((1.0) - ((((v_l940_y) * (self.v_v)) - (self.v_c2)) / (self.v_coreSize))),
        );
        self.v_h = self.v_v;
        self.v_v = pb::mix(
            self.v_v,
            ((self.v_v)
                * (wave(
                    (((v_l940_x) * (self.v_rayMultiple1))
                        + ((wave(((v_l940_x) * (self.v_rayMultiple2)))) * (0.3))),
                ))),
            self.v_rayStrength,
        );
        self.v_v = ((self.v_v) * (self.v_v));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ((self.v_hue) + ((self.v_colorVariation) * ((self.v_h) - (0.8)))),
                ((self.v_sat) * (((6.5) * (v_l940_y)) - (self.v_v))),
                ((self.v_v) * (self.v_val)),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderColorVariation(&mut self, mut v_l587_v: f64) -> f64 {
        self.v_colorVariation = v_l587_v;
        f64::NAN
    }
    fn f_sliderRayMultiple1(&mut self, mut v_l324_v: f64) -> f64 {
        self.v_rayMultiple1 = ((f64::floor(((v_l324_v) * (8.0)))) + (1.0));
        f64::NAN
    }
    fn f_sliderRayMultiple2(&mut self, mut v_l391_v: f64) -> f64 {
        self.v_rayMultiple2 = ((f64::floor(((v_l391_v) * (8.0)))) + (1.0));
        f64::NAN
    }
    fn f_sliderRayStrength(&mut self, mut v_l232_v: f64) -> f64 {
        self.v_rayStrength = v_l232_v;
        f64::NAN
    }
}
