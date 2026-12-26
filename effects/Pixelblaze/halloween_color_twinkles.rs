// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/u4KXyCHxo3Rga9Ns5
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 45ae79a408fb7a8bb4744365c61f7d091dd6bd936e8133245e8c1be9e8dbc9cf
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
    id: "pixelblaze:45ae79a408fb7a8bb4744365c61f7d091dd6bd936e8133245e8c1be9e8dbc9cf",
    name: "Halloween color twinkles",
    source: "Pixelblaze",
    sha256: Some("45ae79a408fb7a8bb4744365c61f7d091dd6bd936e8133245e8c1be9e8dbc9cf"),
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
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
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
            self.f_render(arg_0)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l477_delta: f64) -> f64 {
        self.v_t1 = ((self.pb.time(1.5)) * (TAU));
        self.v_t2 = ((self.pb.time(0.35)) * (TAU));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l588_index: f64) -> f64 {
        self.v_h = f64::sin(
            (((v_l588_index) / (3.0))
                + ((TAU) * (f64::sin((((v_l588_index) / (2.0)) + (self.v_t1)))))),
        );
        self.v_v = wave(
            ((((v_l588_index) / (3.0)) / (TAU))
                + (f64::sin((((v_l588_index) / (2.0)) + (self.v_t2))))),
        );
        self.v_v = ((((self.v_v) * (self.v_v)) * (self.v_v)) * (self.v_v));
        self.v_v = (if pb::truth((if (self.v_v) > (0.1) { 1.0 } else { 0.0 })) {
            self.v_v
        } else {
            0.0
        });
        if pb::truth((if (self.v_h) > (0.0) { 1.0 } else { 0.0 })) {
            self.v_h = (((pb::triangle(self.v_h)) * (0.1)) + (0.7));
        } else {
            self.v_h = (((pb::triangle(self.v_h)) * (0.05)) + (0.02));
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
