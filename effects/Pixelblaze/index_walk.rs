// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/5yKXqHANJYmuhpgXb
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 2a57128f0b7fc4d709fe75b9e71915b028b27ae5279e35a183ad6d58b9de53a5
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
    id: "pixelblaze:2a57128f0b7fc4d709fe75b9e71915b028b27ae5279e35a183ad6d58b9de53a5",
    name: "index walk",
    source: "Pixelblaze",
    sha256: Some("2a57128f0b7fc4d709fe75b9e71915b028b27ae5279e35a183ad6d58b9de53a5"),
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
    v_id: f64,
    v_step: f64,
    v_t1: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_h = f64::NAN;
        self.v_id = f64::NAN;
        self.v_step = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_id = 0.0;
        self.v_step = 0.2;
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
    fn f_beforeRender(&mut self, mut v_l241_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(0.01);
        self.v_id = ((self.v_id) + (self.v_step));
        if pb::truth((if (self.v_id) > (132.0) { 1.0 } else { 0.0 })) {
            self.v_id = 0.0;
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l404_index: f64) -> f64 {
        self.v_h = ((self.v_t1) + ((v_l404_index) / (132.0)));
        if pb::truth(
            (if (v_l404_index) == (f64::floor(self.v_id)) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, 1.0);
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        } else {
            let _ = ({
                self.pb.rgb(0.0, 0.0, 0.0);
                f64::NAN
            });
        }
        f64::NAN
    }
}
