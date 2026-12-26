// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/TWpdYdkQyqTLoZyaK
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Pattern author: Parker Holley
// Source SHA-256: c1033a829715100634b3ee34d1d98bf60b9eee9e63905d9bf243c0f92da7e52a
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
    id: "pixelblaze:c1033a829715100634b3ee34d1d98bf60b9eee9e63905d9bf243c0f92da7e52a",
    name: "twinkly stars",
    source: "Pixelblaze",
    sha256: Some("c1033a829715100634b3ee34d1d98bf60b9eee9e63905d9bf243c0f92da7e52a"),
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
    v_runs: Buffer,
    v_runsToBlue: f64,
    v_s: f64,
    v_twinkleChance: f64,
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
        self.v_runsToBlue = f64::NAN;
        self.v_s = f64::NAN;
        self.v_twinkleChance = f64::NAN;
        self.v_v = f64::NAN;
        self.v_runs = Buffer::zeros(132.0);
        self.v_runsToBlue = 50.0;
        self.v_twinkleChance = 1.0;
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
    fn f_prob(&mut self, mut v_l184_factorOf100: f64) -> f64 {
        let mut v_l184_rngGoal: f64 = f64::NAN;
        v_l184_rngGoal = ((100.0) / (v_l184_factorOf100));
        if pb::truth(
            (if (self.pb.random(v_l184_rngGoal)) >= ((v_l184_rngGoal) - (0.5)) {
                1.0
            } else {
                0.0
            }),
        ) {
            return 1.0;
        } else {
            return 0.0;
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l1059_index: f64) -> f64 {
        self.v_h = 0.66;
        self.v_s = 1.0;
        if pb::truth(
            (if ((self.v_runs.clone()).get(v_l1059_index)) < (self.v_runsToBlue) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_s = ((0.0)
                + (((1.0) / (self.v_runsToBlue)) * ((self.v_runs.clone()).get(v_l1059_index))));
            let _ = ({
                let buf = self.v_runs.clone();
                let key = v_l1059_index;
                let old = buf.get(key);
                let new = buf.set(key, old + 1.0);
                old
            });
        } else {
            if pb::truth(
                ({
                    let arg_0: f64 = self.v_twinkleChance;
                    self.f_prob(arg_0)
                }),
            ) {
                self.v_s = 0.0;
                let _ = ({
                    let buf = self.v_runs.clone();
                    let key = v_l1059_index;
                    let val = 1.0;
                    buf.set(key, val)
                });
            }
        }
        self.v_v = 1.0;
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
