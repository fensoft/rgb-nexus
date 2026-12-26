// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/s9BZe6XgizFXt2EfE
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 518aa4ecf7209682320b4e85836b6fa698b901ef072da1106f6d189de9fd6af1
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
    id: "pixelblaze:518aa4ecf7209682320b4e85836b6fa698b901ef072da1106f6d189de9fd6af1",
    name: "millipede 1d/2d controls",
    source: "Pixelblaze",
    sha256: Some("518aa4ecf7209682320b4e85836b6fa698b901ef072da1106f6d189de9fd6af1"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Legs", "number", 0, 100, 50),
        Parameter::new("pb1", "Speed", "number", 0, 100, 50),
        Parameter::new("pb2", "Position X", "number", 0, 100, 50),
        Parameter::new("pb3", "Position Y", "number", 0, 100, 50),
        Parameter::new("pb4", "Tiers", "number", 0, 100, 50),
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
    v_cx: f64,
    v_cy: f64,
    v_h: f64,
    v_legs: f64,
    v_r: f64,
    v_speed: f64,
    v_t: f64,
    v_t1: f64,
    v_t2: f64,
    v_tiers: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_cx = f64::NAN;
        self.v_cy = f64::NAN;
        self.v_h = f64::NAN;
        self.v_legs = f64::NAN;
        self.v_r = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_t = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_tiers = f64::NAN;
        self.v_v = f64::NAN;
        self.v_speed = 20.0;
        self.v_legs = 10.0;
        self.v_tiers = 1.0;
        self.v_cx = 0.5;
        self.v_cy = 0.5;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderLegs(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderPositionX(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderPositionY(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[4]) / (100.0));
            self.f_sliderTiers(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l656_delta: f64) -> f64 {
        self.v_t1 = ({
            let (__arg0,) = (((1.0) / (self.v_speed)),);
            self.pb.time(__arg0)
        });
        self.v_t2 = ({
            let (__arg0,) = (((2.0) / (self.v_speed)),);
            self.pb.time(__arg0)
        });
        f64::NAN
    }
    fn f_render(&mut self, mut v_l736_index: f64) -> f64 {
        self.v_h = ((v_l736_index) / (132.0));
        self.v_h = ((self.v_h)
            + ((((((v_l736_index) / (132.0)) + (self.v_t2)) * (self.v_legs)) / (2.0)) % (0.5)));
        self.v_v = wave(((self.v_h) + (self.v_t2)));
        self.v_v = ((self.v_v) * (self.v_v));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l905_index: f64, mut v_l905_x: f64, mut v_l905_y: f64) -> f64 {
        v_l905_x = ((v_l905_x) - (self.v_cx));
        v_l905_y = ((v_l905_y) - (self.v_cy));
        self.v_r = f64::sqrt((((v_l905_x) * (v_l905_x)) + ((v_l905_y) * (v_l905_y))));
        self.v_t = ((f64::floor(((self.v_r) * (self.v_tiers)))) / (self.v_tiers));
        self.v_h = (((((atan2(v_l905_x, v_l905_y)) + (1.0)) / (TAU)) + (1.0)) * (0.5));
        self.v_h = ((self.v_h) + (((((self.v_h) + (self.v_t2)) * (self.v_legs)) / (2.0)) % (0.5)));
        self.v_v = wave((((self.v_h) + (self.v_t2)) + (self.v_t)));
        self.v_v = ((self.v_v) * (self.v_v));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderLegs(&mut self, mut v_l404_v: f64) -> f64 {
        self.v_legs = ((1.0) + (f64::floor(((v_l404_v) * (20.0)))));
        f64::NAN
    }
    fn f_sliderPositionX(&mut self, mut v_l512_v: f64) -> f64 {
        self.v_cx = v_l512_v;
        f64::NAN
    }
    fn f_sliderPositionY(&mut self, mut v_l554_v: f64) -> f64 {
        self.v_cy = v_l554_v;
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l457_v: f64) -> f64 {
        self.v_speed = ((1.0) + (f64::floor(((v_l457_v) * (65.0)))));
        f64::NAN
    }
    fn f_sliderTiers(&mut self, mut v_l596_v: f64) -> f64 {
        self.v_tiers = ((1.0) + (f64::floor(((v_l596_v) * (4.99)))));
        f64::NAN
    }
}
