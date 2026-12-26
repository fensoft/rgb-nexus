// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/t92mezvhbR55x8Xvj
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Pattern author: Christopher Masto
// Source SHA-256: 9a64b1d7e8c21c03ffbceb579c2f69c1f8519786a6c8c92023ce75ca380cea84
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
    id: "pixelblaze:9a64b1d7e8c21c03ffbceb579c2f69c1f8519786a6c8c92023ce75ca380cea84",
    name: "sinus",
    source: "Pixelblaze",
    sha256: Some("9a64b1d7e8c21c03ffbceb579c2f69c1f8519786a6c8c92023ce75ca380cea84"),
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
    v_s: f64,
    v_t1: f64,
    v_t2: f64,
    v_v: f64,
    v_w: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_h = f64::NAN;
        self.v_s = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_w = f64::NAN;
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
    fn f_beforeRender(&mut self, mut v_l48_delta: f64) -> f64 {
        self.v_t1 = ((wave(((self.pb.time(15.0)) * (20.0)))) * (3.0));
        self.v_t2 = self.pb.time(0.22);
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l126_index: f64, mut v_l126_x: f64, mut v_l126_y: f64) -> f64 {
        self.v_s = 1.0;
        v_l126_y = ((((v_l126_y) - (0.5)) * (1.4)) + (0.5));
        self.v_w = wave((((v_l126_x) + (self.v_t1)) * (3.0)));
        self.v_v = pb::clamp(
            ((1.0) - ((f64::abs(((self.v_w) - (v_l126_y)))) * (2.0))),
            0.0,
            1.0,
        );
        self.v_h = ((pb::clamp(
            ((1.0) - ((f64::abs(((self.v_w) - (v_l126_y)))) / (2.0))),
            0.0,
            1.0,
        )) + (self.v_t2));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
