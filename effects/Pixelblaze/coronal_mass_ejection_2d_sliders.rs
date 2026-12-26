// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/mq6zDHQaoDd3wqf72
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: bb0d7ac67b415c27357ef488eb5ae85e5ca22b7f7432ab1ba622fb12a5d7d936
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
    id: "pixelblaze:bb0d7ac67b415c27357ef488eb5ae85e5ca22b7f7432ab1ba622fb12a5d7d936",
    name: "Coronal Mass Ejection 2D sliders",
    source: "Pixelblaze",
    sha256: Some("bfdba6797e5ec5e7c2c6c9e2042ea10b62028658c97c44dc2864b6fba4530552"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Density", "number", 0, 100, 50),
        Parameter::new("pb1", "Fractal Gain", "number", 0, 100, 50),
        Parameter::new("pb2", "Iterations", "number", 0, 100, 50),
        Parameter::new("pb3", "Cutoff", "number", 0, 100, 50),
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
    v_coreSize: f64,
    v_cutoff: f64,
    v_density: f64,
    v_densityPiConversion: f64,
    v_gain: f64,
    v_iterations: f64,
    v_livecount: f64,
    v_mirror: f64,
    v_noiseTime: f64,
    v_noiseYTime: f64,
    v_secondcolor: f64,
    v_t1: f64,
    v_timer: f64,
    v_tmp: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_c2 = f64::NAN;
        self.v_coreSize = f64::NAN;
        self.v_cutoff = f64::NAN;
        self.v_density = f64::NAN;
        self.v_densityPiConversion = f64::NAN;
        self.v_gain = f64::NAN;
        self.v_iterations = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_mirror = f64::NAN;
        self.v_noiseTime = f64::NAN;
        self.v_noiseYTime = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_tmp = f64::NAN;
        self.v_v = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_coreSize = 0.1;
        self.v_c2 = ((self.v_coreSize) / (4.0));
        let _ = ({
            self.pb.translate((-(0.5)), (-(0.5)));
            f64::NAN
        });
        let _ = ({
            self.pb.set_perlin_wrap(6.0, 256.0, 256.0);
            f64::NAN
        });
        self.v_density = 6.0;
        self.v_densityPiConversion = ((1.0) / ((3.0) * (PI)));
        self.v_gain = 0.25;
        self.v_iterations = 3.0;
        self.v_mirror = 0.0;
        self.v_cutoff = 0.675;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderDensity(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderFractalGain(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderIterations(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderCutoff(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l772_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(0.2);
        self.v_noiseTime = ((self.pb.time(10.0)) * (256.0));
        self.v_noiseYTime = ((self.pb.time(8.0)) * (256.0));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_density, 256.0, 256.0);
            self.pb.set_perlin_wrap(__arg0, __arg1, __arg2);
            f64::NAN
        });
        self.v_densityPiConversion = ((((1.0) / (PI)) * (self.v_density))
            * (if pb::truth(self.v_mirror) { 1.0 } else { 0.5 }));
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l1015_index: f64,
        mut v_l1015_x: f64,
        mut v_l1015_y: f64,
    ) -> f64 {
        self.v_tmp = hypot(v_l1015_x, v_l1015_y);
        v_l1015_x = ((atan2(v_l1015_y, v_l1015_x)) * (self.v_densityPiConversion));
        v_l1015_y = self.v_tmp;
        self.v_v = ((1.0)
            - ({
                let (__arg0, __arg1, __arg2, __arg3, __arg4, __arg5) = (
                    v_l1015_x,
                    ((v_l1015_y) - (self.v_noiseYTime)),
                    self.v_noiseTime,
                    2.0,
                    self.v_gain,
                    self.v_iterations,
                );
                self.pb
                    .perlin_turbulence(__arg0, __arg1, __arg2, __arg3, __arg4, __arg5)
            }));
        self.v_v = max(
            pb::smoothstep(self.v_cutoff, 1.0, self.v_v),
            ((1.0) - ((((v_l1015_y) * (self.v_v)) - (self.v_c2)) / (self.v_coreSize))),
        );
        self.v_v = (((self.v_v) * (self.v_v)) * (self.v_v));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ((self.v_t1) - ((0.125) * (self.v_v))),
                (((6.5) * (v_l1015_y)) - (self.v_v)),
                self.v_v,
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_showNumberDensity(&mut self) -> f64 {
        return self.v_density;
        f64::NAN
    }
    fn f_showNumberIterations(&mut self) -> f64 {
        return self.v_iterations;
        f64::NAN
    }
    fn f_sliderCutoff(&mut self, mut v_l728_v: f64) -> f64 {
        self.v_cutoff = v_l728_v;
        f64::NAN
    }
    fn f_sliderDensity(&mut self, mut v_l404_v: f64) -> f64 {
        self.v_density = ((1.0) + (f64::floor(((v_l404_v) * (10.0)))));
        f64::NAN
    }
    fn f_sliderFractalGain(&mut self, mut v_l561_v: f64) -> f64 {
        self.v_gain = v_l561_v;
        f64::NAN
    }
    fn f_sliderIterations(&mut self, mut v_l607_v: f64) -> f64 {
        self.v_iterations = ((1.0) + (f64::floor(((v_l607_v) * (5.0)))));
        f64::NAN
    }
    fn f_toggleMirror(&mut self, mut v_l518_v: f64) -> f64 {
        self.v_mirror = v_l518_v;
        f64::NAN
    }
}
