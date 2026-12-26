// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/3phupq8mRMWuvACxw
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 7cadc362fc82f6a80c6282f34ad9b862693965042c3a6d1b13e3a224c24ca167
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
    id: "pixelblaze:7cadc362fc82f6a80c6282f34ad9b862693965042c3a6d1b13e3a224c24ca167",
    name: "2D Wandering Fireball",
    source: "Pixelblaze",
    sha256: Some("7cadc362fc82f6a80c6282f34ad9b862693965042c3a6d1b13e3a224c24ca167"),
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
    v_avg: f64,
    v_prod: f64,
    v_t1: f64,
    v_t2: f64,
    v_t3: f64,
    v_tolerance: f64,
    v_xBall: f64,
    v_xBullseye: f64,
    v_yBall: f64,
    v_yBullseye: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_avg = f64::NAN;
        self.v_prod = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_t3 = f64::NAN;
        self.v_tolerance = f64::NAN;
        self.v_xBall = f64::NAN;
        self.v_xBullseye = f64::NAN;
        self.v_yBall = f64::NAN;
        self.v_yBullseye = f64::NAN;
        self.v_xBall = 0.0;
        self.v_yBall = 0.0;
        self.v_t1 = 0.0;
        self.v_t2 = 0.0;
        self.v_t3 = 0.0;
        self.v_tolerance = 0.4;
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
    fn f_beforeRender(&mut self, mut v_l63_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(0.3);
        self.v_t2 = self.pb.time(0.2);
        self.v_t3 = self.pb.time(0.9);
        self.v_xBall = pb::triangle(self.v_t1);
        self.v_yBall = wave(self.v_t2);
        f64::NAN
    }
    fn f_bullseye(&mut self, mut v_l210_val: f64, mut v_l210_target: f64) -> f64 {
        let mut v_l210_diff: f64 = f64::NAN;
        v_l210_diff = f64::abs(((v_l210_val) - (v_l210_target)));
        if pb::truth(
            (if (v_l210_diff) < (self.v_tolerance) {
                1.0
            } else {
                0.0
            }),
        ) {
            return (((self.v_tolerance) - (v_l210_diff)) / (self.v_tolerance));
        } else {
            return 0.0;
        }
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l373_index: f64, mut v_l373_x: f64, mut v_l373_y: f64) -> f64 {
        self.v_xBullseye = ({
            let arg_0: f64 = v_l373_x;
            let arg_1: f64 = self.v_xBall;
            self.f_bullseye(arg_0, arg_1)
        });
        self.v_yBullseye = ({
            let arg_0: f64 = v_l373_y;
            let arg_1: f64 = self.v_yBall;
            self.f_bullseye(arg_0, arg_1)
        });
        self.v_avg = (((self.v_xBullseye) + (self.v_yBullseye)) / (2.0));
        self.v_prod = ((self.v_xBullseye) * (self.v_yBullseye));
        if pb::truth((if (self.v_prod) > (0.2) { 1.0 } else { 0.0 })) {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (
                    (if pb::truth((if (self.v_prod) > (0.7) { 1.0 } else { 0.0 })) {
                        ((self.v_t3) + (0.1))
                    } else {
                        self.v_t3
                    }),
                    ((self.v_prod) + (0.4)),
                    ((self.v_prod) - (0.1)),
                );
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        } else {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (self.v_t3, 0.6, 0.05);
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        }
        f64::NAN
    }
}
