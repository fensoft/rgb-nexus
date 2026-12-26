// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/7XT2JNLkLaXc3erFX
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 1792c7f117d7fa71208c7797f68b5bac2cd5f1473e4624cbabc691630735aa32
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
    id: "pixelblaze:1792c7f117d7fa71208c7797f68b5bac2cd5f1473e4624cbabc691630735aa32",
    name: "slow color shift",
    source: "Pixelblaze",
    sha256: Some("1792c7f117d7fa71208c7797f68b5bac2cd5f1473e4624cbabc691630735aa32"),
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
    v_a: f64,
    v_b: f64,
    v_l4: f64,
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
        self.v_a = f64::NAN;
        self.v_b = f64::NAN;
        self.v_l4 = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_l4 = ((132.0) * (4.0));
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
    fn f_beforeRender(&mut self, mut v_l19_delta: f64) -> f64 {
        self.v_t1 = ((self.pb.time(0.15)) * (TAU));
        self.v_t2 = self.pb.time(0.1);
        f64::NAN
    }
    fn f_render(&mut self, mut v_l90_index: f64) -> f64 {
        self.v_a = (((1.0)
            + (f64::sin((((v_l90_index) / (2.0)) + ((5.0) * (f64::sin(self.v_t1)))))))
            / (2.0));
        self.v_b = ((((self.v_t2) + (1.0))
            + ((f64::sin((((v_l90_index) / (2.0)) + ((5.0) * (f64::sin(self.v_t1)))))) / (5.0)))
            + ((v_l90_index) / (self.v_l4)));
        self.v_v = ((((self.v_a) * (self.v_a)) * (self.v_a)) * (self.v_a));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_b, 1.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
