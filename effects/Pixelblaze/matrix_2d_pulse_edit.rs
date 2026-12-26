// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/NTu3cbwyHP27AFvtv
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 9bb30491ad8cb7b71583e70b36794a005ab1b17494b6da4f10671997ca4af8ff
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
    id: "pixelblaze:9bb30491ad8cb7b71583e70b36794a005ab1b17494b6da4f10671997ca4af8ff",
    name: "matrix 2D pulse edit",
    source: "Pixelblaze",
    sha256: Some("9bb30491ad8cb7b71583e70b36794a005ab1b17494b6da4f10671997ca4af8ff"),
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
    v_t1: f64,
    v_t2: f64,
    v_t3: f64,
    v_v: f64,
    v_w: f64,
    v_x: f64,
    v_y: f64,
    v_z: f64,
    v_zigzag: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_h = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_t3 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_w = f64::NAN;
        self.v_x = f64::NAN;
        self.v_y = f64::NAN;
        self.v_z = f64::NAN;
        self.v_zigzag = f64::NAN;
        self.v_w = 8.0;
        self.v_zigzag = 0.0;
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
    fn f_beforeRender(&mut self, mut v_l217_delta: f64) -> f64 {
        self.v_t1 = ((self.pb.time(0.04)) * (TAU));
        self.v_t2 = ((self.pb.time(0.07)) * (TAU));
        self.v_z = ((1.0) + ((wave(self.pb.time(0.2))) * (5.0)));
        self.v_t3 = self.pb.time(0.1);
        f64::NAN
    }
    fn f_render(&mut self, mut v_l335_index: f64) -> f64 {
        self.v_y = f64::floor(((v_l335_index) / (3.0)));
        self.v_x = ((v_l335_index) % (self.v_z));
        if pb::truth(self.v_zigzag) {
            self.v_x = (if pb::truth(
                (if ((self.v_y) % (2.0)) == (0.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_x
            } else {
                (((self.v_w) - (1.0)) - (self.v_x))
            });
        }
        self.v_h = ((((0.3)
            + (f64::sin(((((self.v_x) / (self.v_w)) * (self.v_z)) + (self.v_t1)))))
            + (f64::cos(((((self.v_y) / (self.v_w)) * (self.v_z)) + (self.v_t2)))))
            * (0.5));
        self.v_v = self.v_h;
        self.v_v = (((self.v_v) * (self.v_v)) * (self.v_v));
        if pb::truth((if (self.v_h) > (0.75) { 1.0 } else { 0.0 })) {
            self.v_h = ((self.v_h) % (0.63));
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, ((self.v_v) / (3.0)));
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
