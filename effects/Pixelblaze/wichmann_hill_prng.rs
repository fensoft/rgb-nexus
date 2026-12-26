// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/qxWPfHcPe9fgQzqbL
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: db52da6e6756cb01974769f80545d477159a0961699622a6b79495d543ef9c16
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
    id: "pixelblaze:db52da6e6756cb01974769f80545d477159a0961699622a6b79495d543ef9c16",
    name: "Wichmann–Hill PRNG",
    source: "Pixelblaze",
    sha256: Some("db52da6e6756cb01974769f80545d477159a0961699622a6b79495d543ef9c16"),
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
    v_calls: f64,
    v_calls2: f64,
    v_h: f64,
    v_max: f64,
    v_min: f64,
    v_result: f64,
    v_s: f64,
    v_s1: f64,
    v_s2: f64,
    v_s3: f64,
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
        self.v_calls = f64::NAN;
        self.v_calls2 = f64::NAN;
        self.v_h = f64::NAN;
        self.v_max = f64::NAN;
        self.v_min = f64::NAN;
        self.v_result = f64::NAN;
        self.v_s = f64::NAN;
        self.v_s1 = f64::NAN;
        self.v_s2 = f64::NAN;
        self.v_s3 = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_s1 = f64::floor(((self.pb.random(30000.0)) + (1.0)));
        self.v_s2 = f64::floor(((self.pb.random(30000.0)) + (1.0)));
        self.v_s3 = f64::floor(((self.pb.random(30000.0)) + (1.0)));
        self.v_min = 1.0;
        self.v_max = 0.0;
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
    fn f_beforeRender(&mut self, mut v_l792_delta: f64) -> f64 {
        self.v_result = self.f_whrand();
        if pb::truth(
            (if (self.v_min) > (self.v_result) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_min = self.v_result;
        }
        if pb::truth(
            (if (self.v_max) < (self.v_result) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_max = self.v_result;
        }
        self.v_t1 = self.pb.time(0.1);
        f64::NAN
    }
    fn f_render(&mut self, mut v_l1007_index: f64) -> f64 {
        self.v_h = self.f_whrand();
        if pb::truth((if (self.v_min) > (self.v_h) { 1.0 } else { 0.0 })) {
            self.v_min = self.v_h;
        }
        if pb::truth((if (self.v_max) < (self.v_h) { 1.0 } else { 0.0 })) {
            self.v_max = self.v_h;
        }
        self.v_s = 1.0;
        self.v_v = self.f_whrand();
        if pb::truth((if (self.v_min) > (self.v_v) { 1.0 } else { 0.0 })) {
            self.v_min = self.v_v;
        }
        if pb::truth((if (self.v_max) < (self.v_v) { 1.0 } else { 0.0 })) {
            self.v_max = self.v_v;
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_whrand(&mut self) -> f64 {
        self.v_s1 = (((171.0) * (pb::modulo(self.v_s1, 177.0)))
            - ((2.0) * (f64::floor(((self.v_s1) / (177.0))))));
        self.v_s2 = (((172.0) * (pb::modulo(self.v_s2, 176.0)))
            - ((35.0) * (f64::floor(((self.v_s2) / (176.0))))));
        self.v_s3 = (((170.0) * (pb::modulo(self.v_s3, 178.0)))
            - ((63.0) * (f64::floor(((self.v_s3) / (178.0))))));
        self.v_calls = ((self.v_calls) + (1.0));
        if pb::truth(
            (if (self.v_calls) == (32000.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_calls = 0.0;
            self.v_calls2 = ((self.v_calls2) + (1.0));
        }
        return pb::modulo(
            ((((self.v_s1) / (30269.0)) + ((self.v_s2) / (30307.0))) + ((self.v_s3) / (30323.0))),
            1.0,
        );
        f64::NAN
    }
    fn f_whseed(&mut self, mut v_l364_v1: f64, mut v_l364_v2: f64, mut v_l364_v3: f64) -> f64 {
        self.v_s1 = v_l364_v1;
        self.v_s2 = v_l364_v2;
        self.v_s3 = v_l364_v3;
        f64::NAN
    }
}
