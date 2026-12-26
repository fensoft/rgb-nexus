// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/c4r72Djj8BfndgpBo
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 4cf445c15b6517c562b2ed3218b22e023b1df2bee8a3b0bd8e0e59342d816401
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
    id: "pixelblaze:4cf445c15b6517c562b2ed3218b22e023b1df2bee8a3b0bd8e0e59342d816401",
    name: "Red-Green XY 2D Sweep",
    source: "Pixelblaze",
    sha256: Some("4cf445c15b6517c562b2ed3218b22e023b1df2bee8a3b0bd8e0e59342d816401"),
    audio: false,
    clock: false,
    parameters: &[Parameter::new(
        "hubTempo",
        "Tempo (%)",
        "number",
        1,
        300,
        100,
    )],
    create: || Box::new(Pattern::<Kernel>::new(false)),
};

#[derive(Default)]
struct Kernel {
    pb: pb::Runtime,
    palette: Option<Buffer>,
    clock: [f64; 4],
    fuel: u32,
    depth: u8,
    v_axis: f64,
    v_h: f64,
    v_t1: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_axis = f64::NAN;
        self.v_h = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_v = f64::NAN;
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
    fn f_beforeRender(&mut self, mut v_l168_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(0.1);
        self.v_axis = (if (self.v_t1) > (0.5) { 1.0 } else { 0.0 });
        self.v_t1 = ((self.v_t1) * (2.0));
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l245_index: f64, mut v_l245_x: f64, mut v_l245_y: f64) -> f64 {
        self.v_h = ((self.v_axis) / (3.0));
        self.v_v = wave(
            ((((if pb::truth(self.v_axis) {
                v_l245_y
            } else {
                v_l245_x
            }) / (2.0))
                - (self.v_t1))
                + (0.5)),
        );
        self.v_v = ({
            let (__x, __y): (f64, f64) = (self.v_v, 20.0);
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
