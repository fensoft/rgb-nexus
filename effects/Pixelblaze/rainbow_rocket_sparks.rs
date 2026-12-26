// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/FxwNyX6zQZAusmaKc
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 3065433c91808616e37b7ca7f7b3f46092570be084ceb7955ba34b5ba9c6ebf6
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
    id: "pixelblaze:3065433c91808616e37b7ca7f7b3f46092570be084ceb7955ba34b5ba9c6ebf6",
    name: "Rainbow rocket sparks",
    source: "Pixelblaze",
    sha256: Some("3065433c91808616e37b7ca7f7b3f46092570be084ceb7955ba34b5ba9c6ebf6"),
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
    v_canSpark: f64,
    v_h: f64,
    v_isFire: f64,
    v_isSpark: f64,
    v_t1: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_canSpark = f64::NAN;
        self.v_h = f64::NAN;
        self.v_isFire = f64::NAN;
        self.v_isSpark = f64::NAN;
        self.v_t1 = f64::NAN;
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
    fn f_beforeRender(&mut self, mut v_l652_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(0.04);
        f64::NAN
    }
    fn f_render(&mut self, mut v_l852_index: f64) -> f64 {
        self.v_canSpark = pb::square((((v_l852_index) / (132.0)) + (self.v_t1)), 0.15);
        self.v_isSpark = ({
            let __lhs = self.v_canSpark;
            if pb::truth(__lhs) {
                (if (self.pb.random(1.0)) > (0.95) {
                    1.0
                } else {
                    0.0
                })
            } else {
                __lhs
            }
        });
        self.v_isFire = pb::square(((((v_l852_index) / (132.0)) + (self.v_t1)) + (0.05)), 0.08);
        self.v_h = (((v_l852_index) / ((132.0) / (8.0))) % (1.0));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                self.v_h,
                self.v_isFire,
                ({
                    let __lhs = self.v_isFire;
                    if !pb::truth(__lhs) {
                        self.v_isSpark
                    } else {
                        __lhs
                    }
                }),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
