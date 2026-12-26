// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/LR4KPE7qNStxaFMaA
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: fdf42bc1beddb1545879e4535e1a2448b8687bcb3c33e01e96f9cdb221bb1bf5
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
    id: "pixelblaze:fdf42bc1beddb1545879e4535e1a2448b8687bcb3c33e01e96f9cdb221bb1bf5",
    name: "glitch bands",
    source: "Pixelblaze",
    sha256: Some("fdf42bc1beddb1545879e4535e1a2448b8687bcb3c33e01e96f9cdb221bb1bf5"),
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
    v_m: f64,
    v_s: f64,
    v_s1: f64,
    v_s2: f64,
    v_t1: f64,
    v_t2: f64,
    v_t3: f64,
    v_t4: f64,
    v_t5: f64,
    v_t6: f64,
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
        self.v_m = f64::NAN;
        self.v_s = f64::NAN;
        self.v_s1 = f64::NAN;
        self.v_s2 = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_t3 = f64::NAN;
        self.v_t4 = f64::NAN;
        self.v_t5 = f64::NAN;
        self.v_t6 = f64::NAN;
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
    fn f_beforeRender(&mut self, mut v_l0_delta: f64) -> f64 {
        self.v_t1 = ((self.pb.time(0.1)) * (TAU));
        self.v_t2 = self.pb.time(0.1);
        self.v_t3 = self.pb.time(0.5);
        self.v_t4 = ((self.pb.time(0.2)) * (TAU));
        self.v_t5 = self.pb.time(0.05);
        self.v_t6 = self.pb.time(0.02);
        f64::NAN
    }
    fn f_render(&mut self, mut v_l148_index: f64) -> f64 {
        self.v_h = f64::sin(self.v_t1);
        self.v_m = ((0.3) + ((pb::triangle(self.v_t2)) * (0.2)));
        self.v_h = ((self.v_h)
            + (((((v_l148_index) - ((132.0) / (2.0))) / (132.0))
                * (((pb::triangle(self.v_t3)) * (10.0)) + ((4.0) * (f64::sin(self.v_t4)))))
                % (self.v_m)));
        self.v_s1 = pb::triangle((((self.v_t5) + (((v_l148_index) / (132.0)) * (5.0))) % (1.0)));
        self.v_s1 = ((self.v_s1) * (self.v_s1));
        self.v_s2 = pb::triangle((((self.v_t6) - (((v_l148_index) - (132.0)) / (132.0))) % (1.0)));
        self.v_s2 = ((((self.v_s2) * (self.v_s2)) * (self.v_s2)) * (self.v_s2));
        self.v_s = ((1.0) - (pb::triangle(((self.v_s1) * (self.v_s2)))));
        self.v_v = ((if (self.v_s1) > (self.v_s2) { 1.0 } else { 0.0 }) + (0.5));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
