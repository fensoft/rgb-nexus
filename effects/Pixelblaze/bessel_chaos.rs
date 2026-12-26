// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/SFawM7bofPWtYy8jy
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 925e0a3a02ff9adf0b1b0d73e5d3918326d9d69f725a3fce369f3daa3ee8dec6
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
    id: "pixelblaze:925e0a3a02ff9adf0b1b0d73e5d3918326d9d69f725a3fce369f3daa3ee8dec6",
    name: "Bessel Chaos",
    source: "Pixelblaze",
    sha256: Some("925e0a3a02ff9adf0b1b0d73e5d3918326d9d69f725a3fce369f3daa3ee8dec6"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Transition Speed", "number", 0, 100, 50),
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
    v_P: f64,
    v_colorDepth: f64,
    v_pan: f64,
    v_t2: f64,
    v_tSpeed: f64,
    v_v: f64,
    v_w1: f64,
    v_w2: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_P = f64::NAN;
        self.v_colorDepth = f64::NAN;
        self.v_pan = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_tSpeed = f64::NAN;
        self.v_v = f64::NAN;
        self.v_w1 = f64::NAN;
        self.v_w2 = f64::NAN;
        self.v_tSpeed = 0.84;
        0.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderTransitionSpeed(arg_0)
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
            self.f_render(arg_0)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l294_delta: f64) -> f64 {
        let mut v_l294_x: f64 = f64::NAN;
        self.v_P = (((2.0) * (wave((((self.pb.time(0.1)) / (2.0)) - (0.25))))) * (TAU));
        self.v_t2 = self.pb.time(0.009);
        v_l294_x = wave(self.pb.time(0.23));
        self.v_colorDepth = ((2.0) + ((4.0) * (wave(self.pb.time(0.3)))));
        self.v_pan = ({
            let arg_0: f64 = v_l294_x;
            let arg_1: f64 = self.v_tSpeed;
            self.f_easeInOut(arg_0, arg_1)
        });
        f64::NAN
    }
    fn f_easeInOut(&mut self, mut v_l830_x: f64, mut v_l830_s: f64) -> f64 {
        let mut v_l830_p: f64 = f64::NAN;
        v_l830_p = ((1.0) + ((((40.0) * (v_l830_s)) * (v_l830_s)) * (v_l830_s)));
        if pb::truth((if (v_l830_x) < (0.5) { 1.0 } else { 0.0 })) {
            v_l830_x = ((1.0) - (v_l830_x));
            return ((1.0)
                - ({
                    let arg_0: f64 = v_l830_x;
                    let arg_1: f64 = v_l830_p;
                    self.f_eioexp(arg_0, arg_1)
                }));
        } else {
            return ({
                let arg_0: f64 = v_l830_x;
                let arg_1: f64 = v_l830_p;
                self.f_eioexp(arg_0, arg_1)
            });
        }
        f64::NAN
    }
    fn f_eioexp(&mut self, mut v_l787_x: f64, mut v_l787_p: f64) -> f64 {
        ((({
            let (__x, __y): (f64, f64) = ((((2.0) * (v_l787_x)) - (1.0)), ((1.0) / (v_l787_p)));
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        }) + (1.0))
            / (2.0))
    }
    fn f_render(&mut self, mut v_l485_index: f64) -> f64 {
        let mut v_l485_pct: f64 = f64::NAN;
        let mut v_l485_pctSqueeze: f64 = f64::NAN;
        v_l485_pct = ((3.0) * ((((v_l485_index) / (132.0)) - (0.5)) - (self.v_pan)));
        v_l485_pctSqueeze = ((((10.0) * (v_l485_pct)) * (v_l485_pct)) * (v_l485_pct));
        self.v_w1 = f64::sin((((v_l485_pctSqueeze) * (v_l485_pct)) + ((2.0) * (self.v_P))));
        self.v_w2 = f64::sin(((v_l485_pctSqueeze) - (self.v_P)));
        self.v_v = (((self.v_w1) + (self.v_w2)) / (2.0));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ((0.5) + ((self.v_w2) / (self.v_colorDepth))),
                1.0,
                (((self.v_v) * (self.v_v)) * (self.v_v)),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderTransitionSpeed(&mut self, mut v_l215__v: f64) -> f64 {
        self.v_tSpeed = v_l215__v;
        f64::NAN
    }
}
