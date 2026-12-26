// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/H8DJAngXe4TA9k4p6
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: f5a7e2012b0f6dde1f518c44c6112f15e9443f191f6e98089d7ead59bde38bc1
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
    id: "pixelblaze:f5a7e2012b0f6dde1f518c44c6112f15e9443f191f6e98089d7ead59bde38bc1",
    name: "Gradient blue  purple pink",
    source: "Pixelblaze",
    sha256: Some("f5a7e2012b0f6dde1f518c44c6112f15e9443f191f6e98089d7ead59bde38bc1"),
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
    v_s: f64,
    v_v: f64,
    v_x: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_s = f64::NAN;
        self.v_v = f64::NAN;
        self.v_x = f64::NAN;
    }
    fn advance(&mut self, dt: f64, ctx: &Context, clock: [f64; 4]) {
        self.fuel = 1000000;
        self.clock = clock;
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
    fn f_render(&mut self, mut v_l1_index: f64) -> f64 {
        self.v_x = wave(((self.pb.time(0.06)) + ((v_l1_index) / (132.0))));
        self.v_v = 1.0;
        self.v_s = wave(((self.pb.time(0.2)) + ((v_l1_index) / (132.0))));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                (((((self.v_x) / (2.0)) + (0.53)) + (0.71)) / (2.0)),
                ((((self.v_s) + (0.5)) + (0.95)) / (2.0)),
                ((self.v_v) * (self.v_v)),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
