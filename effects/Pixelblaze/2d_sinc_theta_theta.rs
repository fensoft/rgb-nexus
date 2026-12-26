// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/LLTDH3C9FCoGf9tM2
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: b1257b9255d14ade580a8c38fb81bd5b9b2e49e459938845da3fe4317831b191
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
    id: "pixelblaze:b1257b9255d14ade580a8c38fb81bd5b9b2e49e459938845da3fe4317831b191",
    name: "2D sinc(theta)/theta",
    source: "Pixelblaze",
    sha256: Some("b1257b9255d14ade580a8c38fb81bd5b9b2e49e459938845da3fe4317831b191"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Speed", "number", 0, 100, 50),
        Parameter::new("pb1", "Scale", "number", 0, 100, 50),
        Parameter::new("pb2", "Size B", "number", 0, 100, 50),
        Parameter::new("pb3", "Size C", "number", 0, 100, 50),
        Parameter::new("pb4", "Gamma", "number", 0, 100, 50),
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
    v_a: f64,
    v_a3: f64,
    v_a4: f64,
    v_gamma: f64,
    v_scale: f64,
    v_sizeB: f64,
    v_sizeC: f64,
    v_timebase: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_a = f64::NAN;
        self.v_a3 = f64::NAN;
        self.v_a4 = f64::NAN;
        self.v_gamma = f64::NAN;
        self.v_scale = f64::NAN;
        self.v_sizeB = f64::NAN;
        self.v_sizeC = f64::NAN;
        self.v_timebase = f64::NAN;
        self.v_timebase = 1.5;
        self.v_scale = 1.0;
        self.v_sizeB = 14.0;
        self.v_sizeC = 8.0;
        self.v_gamma = 3.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderScale(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderSizeB(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderSizeC(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[4]) / (100.0));
            self.f_sliderGamma(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l529_delta: f64) -> f64 {
        self.v_a = (((self.v_scale) * (TAU))
            * ({
                let (__arg0,) = (self.v_timebase,);
                self.pb.time(__arg0)
            }));
        self.v_a3 = (((self.v_scale) * (TAU))
            * ({
                let (__arg0,) = (((self.v_timebase) / (self.v_sizeB)),);
                self.pb.time(__arg0)
            }));
        self.v_a4 = (((self.v_scale) * (TAU))
            * ({
                let (__arg0,) = (((self.v_timebase) / (4.0)),);
                self.pb.time(__arg0)
            }));
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l689_index: f64, mut v_l689_x: f64, mut v_l689_y: f64) -> f64 {
        let mut v_l689_b: f64 = f64::NAN;
        let mut v_l689_g: f64 = f64::NAN;
        let mut v_l689_r: f64 = f64::NAN;
        let mut v_l689_rad: f64 = f64::NAN;
        v_l689_rad = hypot(
            ((v_l689_x) - (f64::cos(self.v_a3))),
            ((v_l689_y) - (f64::cos(self.v_a4))),
        );
        v_l689_r = ({
            let (__x, __y): (f64, f64) = (
                ((1.0) - ((f64::cos((((TAU) * (v_l689_rad)) - (self.v_a)))) / (v_l689_rad))),
                self.v_gamma,
            );
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        });
        v_l689_rad = hypot(
            ((v_l689_x) - (f64::cos(((self.v_a3) + ((PI) / (2.0)))))),
            ((v_l689_y) - (f64::cos(((self.v_a4) - ((PI) / (4.0)))))),
        );
        v_l689_g = ({
            let (__x, __y): (f64, f64) = (
                ((1.0)
                    - ((f64::cos(((((TAU) * (v_l689_rad)) - (self.v_a)) + ((PI) / (2.0)))))
                        / (v_l689_rad))),
                self.v_gamma,
            );
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        });
        v_l689_rad = hypot(
            ((v_l689_x) - (f64::cos(((self.v_a3) - (PI))))),
            ((v_l689_y) - (f64::cos(((self.v_a4) + ((PI) / (4.0)))))),
        );
        v_l689_b = ({
            let (__x, __y): (f64, f64) = (
                ((1.0)
                    - ((f64::cos(((((TAU) * (v_l689_rad)) - (self.v_a)) + (PI)))) / (v_l689_rad))),
                self.v_gamma,
            );
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        });
        let _ = ({
            self.pb.rgb(v_l689_r, v_l689_g, v_l689_b);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderGamma(&mut self, mut v_l472_v: f64) -> f64 {
        self.v_gamma = ((1.0) + (f64::floor(((5.0) * (v_l472_v)))));
        f64::NAN
    }
    fn f_sliderScale(&mut self, mut v_l220_v: f64) -> f64 {
        self.v_scale = ((0.25) + ((3.75) * (v_l220_v)));
        f64::NAN
    }
    fn f_sliderSizeB(&mut self, mut v_l292_v: f64) -> f64 {
        self.v_sizeB = ((1.0) + (((f64::sqrt(132.0)) - (1.0)) * ((1.0) - (v_l292_v))));
        f64::NAN
    }
    fn f_sliderSizeC(&mut self, mut v_l382_v: f64) -> f64 {
        self.v_sizeC = ((1.0) + (((f64::sqrt(132.0)) - (1.0)) * ((1.0) - (v_l382_v))));
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l144_v: f64) -> f64 {
        self.v_timebase = ((0.1) + ((1.9) * ((1.0) - (v_l144_v))));
        f64::NAN
    }
}
