// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/qQbHfjbMeCXZCx7Cg
// Git author: zranger1
// Git repository: https://github.com/zranger1/PixelblazePatterns
// Git commit: d875999a6d3b53c002d534c836d55612aa25d5c5
// Source: https://github.com/zranger1/PixelblazePatterns/blob/d875999a6d3b53c002d534c836d55612aa25d5c5/2D_and_3D/stairmaster2d.js
// Source SHA-256: 9bc052d4148aa5d760c9cc7137b3e3518571a8c739cf6ce2462a25cd95dd9b0a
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
    id: "pixelblaze:9bc052d4148aa5d760c9cc7137b3e3518571a8c739cf6ce2462a25cd95dd9b0a",
    name: "Stairmaster 2D",
    source: "Pixelblaze",
    sha256: Some("9bc052d4148aa5d760c9cc7137b3e3518571a8c739cf6ce2462a25cd95dd9b0a"),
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
    v_b: f64,
    v_ballRadius: f64,
    v_ballTimer: f64,
    v_masterClock: f64,
    v_numSteps: f64,
    v_stairTimer: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_b = f64::NAN;
        self.v_ballRadius = f64::NAN;
        self.v_ballTimer = f64::NAN;
        self.v_masterClock = f64::NAN;
        self.v_numSteps = f64::NAN;
        self.v_stairTimer = f64::NAN;
        self.v_numSteps = 4.0;
        self.v_ballRadius = 0.125;
        self.v_masterClock = 0.08;
        let _ = ({
            self.pb.translate(0.0, (-(0.25)));
            f64::NAN
        });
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
    fn f_beforeRender(&mut self, mut v_l513_delta: f64) -> f64 {
        self.v_stairTimer = ({
            let (__arg0,) = (self.v_masterClock,);
            self.pb.time(__arg0)
        });
        self.v_ballTimer = ((-(0.1))
            + ((wave(
                ({
                    let (__arg0,) = (((self.v_masterClock) / (self.v_numSteps)),);
                    self.pb.time(__arg0)
                }),
            )) * (0.32)));
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l641_index: f64, mut v_l641_x: f64, mut v_l641_y: f64) -> f64 {
        let mut v_l641_ball: f64 = f64::NAN;
        let mut v_l641_stairs: f64 = f64::NAN;
        v_l641_stairs = (((v_l641_y) + (self.v_stairTimer))
            - ((f64::floor((((self.v_stairTimer) + (v_l641_x)) * (self.v_numSteps))))
                / (self.v_numSteps)));
        v_l641_ball = hypot(((v_l641_x) - (0.5)), ((v_l641_y) - (self.v_ballTimer)));
        v_l641_ball = (if pb::truth(
            (if (v_l641_ball) > (self.v_ballRadius) {
                1.0
            } else {
                0.0
            }),
        ) {
            0.0
        } else {
            ((1.0) - ((v_l641_ball) / (self.v_ballRadius)))
        });
        self.v_b = max(v_l641_stairs, v_l641_ball);
        let _ = ({
            let (__arg0, __arg1, __arg2) = (v_l641_x, ((1.25) - (v_l641_y)), self.v_b);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
