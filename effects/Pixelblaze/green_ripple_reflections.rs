// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/Ktjben4j36Wqxnk8N
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 51f33514d53149cf3d8ab20f1022a14a4a7142b29710a65814b0fa399437b15b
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
    id: "pixelblaze:51f33514d53149cf3d8ab20f1022a14a4a7142b29710a65814b0fa399437b15b",
    name: "green ripple reflections",
    source: "Pixelblaze",
    sha256: Some("51f33514d53149cf3d8ab20f1022a14a4a7142b29710a65814b0fa399437b15b"),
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
    v_PI10: f64,
    v_PI6: f64,
    v_a: f64,
    v_b: f64,
    v_c: f64,
    v_t1: f64,
    v_t2: f64,
    v_t3: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_PI10 = f64::NAN;
        self.v_PI6 = f64::NAN;
        self.v_a = f64::NAN;
        self.v_b = f64::NAN;
        self.v_c = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_t3 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_PI10 = ((TAU) * (5.0));
        self.v_PI6 = ((TAU) * (3.0));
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
    fn f_beforeRender(&mut self, mut v_l26_delta: f64) -> f64 {
        self.v_t1 = ((self.pb.time(0.03)) * (TAU));
        self.v_t2 = ((self.pb.time(0.05)) * (TAU));
        self.v_t3 = ((self.pb.time(0.04)) * (TAU));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l123_index: f64) -> f64 {
        self.v_a = f64::sin(((((v_l123_index) * (self.v_PI10)) / (132.0)) + (self.v_t1)));
        self.v_a = ((self.v_a) * (self.v_a));
        self.v_b = f64::sin(((((v_l123_index) * (self.v_PI6)) / (132.0)) - (self.v_t2)));
        self.v_c = pb::triangle(
            (((((((v_l123_index) * (3.0)) / (132.0)) + (1.0)) + (f64::sin(self.v_t3))) / (2.0))
                % (1.0)),
        );
        self.v_v = ((((self.v_a) + (self.v_b)) + (self.v_c)) / (3.0));
        self.v_v = ((self.v_v) * (self.v_v));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (0.3, self.v_a, ((self.v_v) / (2.0)));
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
