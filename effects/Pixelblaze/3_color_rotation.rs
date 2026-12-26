// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/jbnv2oKd3XainEAqT
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 3c997f7b1db003aeb059b99fefeb42aeab769b022d6c928dc9becea05d3b28f3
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
    id: "pixelblaze:3c997f7b1db003aeb059b99fefeb42aeab769b022d6c928dc9becea05d3b28f3",
    name: "3 color rotation",
    source: "Pixelblaze",
    sha256: Some("3c997f7b1db003aeb059b99fefeb42aeab769b022d6c928dc9becea05d3b28f3"),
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
    v_loop: f64,
    v_reset: f64,
    v_size: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_loop = f64::NAN;
        self.v_reset = f64::NAN;
        self.v_size = f64::NAN;
        self.v_loop = 0.0;
        self.v_reset = 0.0;
        self.v_size = 5.0;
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
    fn f_beforeRender(&mut self, mut v_l64_delta: f64) -> f64 {
        let _ = ({
            let old = self.v_reset;
            self.v_reset += 1.0;
            old
        });
        if pb::truth((if (self.v_reset) > (50.0) { 1.0 } else { 0.0 })) {
            self.v_reset = 0.0;
            self.v_loop = ((self.v_loop) + (1.0));
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l156_index: f64) -> f64 {
        if pb::truth(
            (if (pb::modulo(
                ((self.v_loop) + (pb::round(((v_l156_index) / (self.v_size))))),
                3.0,
            )) == (1.0)
            {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                self.pb.hsv(0.5, 1.0, 1.0);
                f64::NAN
            });
        }
        if pb::truth(
            (if (pb::modulo(
                ((self.v_loop) + (pb::round(((v_l156_index) / (self.v_size))))),
                3.0,
            )) == (2.0)
            {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                self.pb.hsv(0.9, 1.0, 1.0);
                f64::NAN
            });
        }
        if pb::truth(
            (if (pb::modulo(
                ((self.v_loop) + (pb::round(((v_l156_index) / (self.v_size))))),
                3.0,
            )) == (3.0)
            {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                self.pb.hsv(0.15, 1.0, 1.0);
                f64::NAN
            });
        }
        f64::NAN
    }
}
