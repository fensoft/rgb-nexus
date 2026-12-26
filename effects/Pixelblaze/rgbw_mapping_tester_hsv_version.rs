// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/Fa7KYLvXbYi48hEMR
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 4142933cdff6a0cac68a48e7651bdbb727e221c4c9e614da27fec1e67de54fe5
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
    id: "pixelblaze:4142933cdff6a0cac68a48e7651bdbb727e221c4c9e614da27fec1e67de54fe5",
    name: "RGBW Mapping Tester - HSV Version",
    source: "Pixelblaze",
    sha256: Some("4142933cdff6a0cac68a48e7651bdbb727e221c4c9e614da27fec1e67de54fe5"),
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
        self.v_s = f64::NAN;
        self.v_t1 = f64::NAN;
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
    fn f_beforeRender(&mut self, mut v_l429_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(0.1);
        f64::NAN
    }
    fn f_render(&mut self, mut v_l479_index: f64) -> f64 {
        if pb::truth((if (self.v_t1) < (0.25) { 1.0 } else { 0.0 })) {
            self.v_h = 0.0;
            self.v_s = 1.0;
            self.v_v = 1.0;
        } else {
            if pb::truth(
                ({
                    let __lhs = (if (self.v_t1) >= (0.25) { 1.0 } else { 0.0 });
                    if pb::truth(__lhs) {
                        (if (self.v_t1) < (0.5) { 1.0 } else { 0.0 })
                    } else {
                        __lhs
                    }
                }),
            ) {
                self.v_h = 0.33;
                self.v_s = 1.0;
                self.v_v = 1.0;
            } else {
                if pb::truth(
                    ({
                        let __lhs = (if (self.v_t1) >= (0.5) { 1.0 } else { 0.0 });
                        if pb::truth(__lhs) {
                            (if (self.v_t1) < (0.75) { 1.0 } else { 0.0 })
                        } else {
                            __lhs
                        }
                    }),
                ) {
                    self.v_h = 0.66;
                    self.v_s = 1.0;
                    self.v_v = 1.0;
                } else {
                    if pb::truth((if (self.v_t1) >= (0.75) { 1.0 } else { 0.0 })) {
                        self.v_h = 0.0;
                        self.v_s = 0.0;
                        self.v_v = 0.5;
                    }
                }
            }
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
