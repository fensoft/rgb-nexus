// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/gmGKD4SeqvNqWg3nT
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 5a0b11c5f38f3a6218c5d40074c2b909392465a82c5a70dec9cec3f83b31717d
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
    id: "pixelblaze:5a0b11c5f38f3a6218c5d40074c2b909392465a82c5a70dec9cec3f83b31717d",
    name: "firework nova",
    source: "Pixelblaze",
    sha256: Some("5a0b11c5f38f3a6218c5d40074c2b909392465a82c5a70dec9cec3f83b31717d"),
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
    v_h: f64,
    v_r: f64,
    v_scale: f64,
    v_spark: f64,
    v_t1: f64,
    v_t2: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_h = f64::NAN;
        self.v_r = f64::NAN;
        self.v_scale = f64::NAN;
        self.v_spark = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_scale = 0.5;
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
            let arg_3: f64 = z;
            self.f_render3D(arg_0, arg_1, arg_2, arg_3)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l11_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(0.02);
        self.v_t2 = self.pb.time(0.1);
        f64::NAN
    }
    fn f_render3D(
        &mut self,
        mut v_l78_index: f64,
        mut v_l78_x: f64,
        mut v_l78_y: f64,
        mut v_l78_z: f64,
    ) -> f64 {
        v_l78_x = ((v_l78_x) - (0.5));
        v_l78_y = ((v_l78_y) - (0.5));
        v_l78_z = ((v_l78_z) - (0.5));
        self.v_r = ((f64::sqrt(
            ((((v_l78_x) * (v_l78_x)) + ((v_l78_y) * (v_l78_y))) + ((v_l78_z) * (v_l78_z))),
        )) * (self.v_scale));
        self.v_h = (((((v_l78_x) + (v_l78_y)) + (v_l78_z)) / (3.0)) + (self.v_t2));
        self.v_v = ((pb::triangle(((self.v_r) - (self.v_t1)))) - (0.75));
        self.v_spark = (if ((pb::triangle((((self.v_r) - (self.v_t1)) + (0.2)))) - (0.75))
            > (self.pb.random(2.0))
        {
            1.0
        } else {
            0.0
        });
        if pb::truth(self.v_spark) {
            let _ = ({
                self.pb.rgb(1.0, 1.0, 1.0);
                f64::NAN
            });
        } else {
            self.v_v = ((self.v_v) * (4.0));
            self.v_v = (((self.v_v) * (self.v_v)) * (self.v_v));
            let _ = ({
                let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, self.v_v);
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        }
        f64::NAN
    }
}
