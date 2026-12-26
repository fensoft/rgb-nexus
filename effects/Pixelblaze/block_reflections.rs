// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/QqZqNsLmk2CAvheRR
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 2e35a42388888e1db766548466e2d48e8bab2544e300da80821a2ef5f4ff98c0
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
    id: "pixelblaze:2e35a42388888e1db766548466e2d48e8bab2544e300da80821a2ef5f4ff98c0",
    name: "block reflections",
    source: "Pixelblaze",
    sha256: Some("2e35a42388888e1db766548466e2d48e8bab2544e300da80821a2ef5f4ff98c0"),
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
    v_t1: f64,
    v_t2: f64,
    v_t3: f64,
    v_t4: f64,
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
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_t3 = f64::NAN;
        self.v_t4 = f64::NAN;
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
    fn f_beforeRender(&mut self, mut v_l1_delta: f64) -> f64 {
        self.v_t2 = ((self.pb.time(0.1)) * (TAU));
        self.v_t1 = self.pb.time(0.1);
        self.v_t3 = self.pb.time(0.5);
        self.v_t4 = ((self.pb.time(0.2)) * (TAU));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l113_index: f64) -> f64 {
        self.v_h = f64::sin(self.v_t2);
        self.v_m = ((0.3) + ((pb::triangle(self.v_t1)) * (0.2)));
        self.v_h = ((self.v_h)
            + (((((v_l113_index) - ((132.0) / (2.0))) / (132.0))
                * (((pb::triangle(self.v_t3)) * (10.0)) + ((4.0) * (f64::sin(self.v_t4)))))
                % (self.v_m)));
        self.v_s = 1.0;
        self.v_v = ((((f64::abs(self.v_h)) + (f64::abs(self.v_m))) + (self.v_t1)) % (1.0));
        self.v_v = ((self.v_v) * (self.v_v));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
