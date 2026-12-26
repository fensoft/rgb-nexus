// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/MbWh4ZKPiJtPNyjxL
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 75d8102dcca885516ec3b10a1ca19b4624e769c2be8bddd02b52f0259a40554f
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
    id: "pixelblaze:75d8102dcca885516ec3b10a1ca19b4624e769c2be8bddd02b52f0259a40554f",
    name: "color bands (buffered)",
    source: "Pixelblaze",
    sha256: Some("75d8102dcca885516ec3b10a1ca19b4624e769c2be8bddd02b52f0259a40554f"),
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
    v_hues: Buffer,
    v_i: f64,
    v_s: f64,
    v_saturations: Buffer,
    v_t1: f64,
    v_t2: f64,
    v_t3: f64,
    v_v: f64,
    v_values: Buffer,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_i = f64::NAN;
        self.v_s = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_t3 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_hues = Buffer::zeros(132.0);
        self.v_saturations = Buffer::zeros(132.0);
        self.v_values = Buffer::zeros(132.0);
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
    fn f_beforeRender(&mut self, mut v_l359_delta: f64) -> f64 {
        self.v_t1 = ((self.pb.time(0.5)) * (2.0));
        self.v_t2 = self.pb.time(0.25);
        self.v_t3 = self.pb.time(0.15);
        let _ = ({
            self.v_i = 0.0;
            self.v_i
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_i;
                        self.v_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (self.v_i) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_hues.clone();
                    let key = self.v_i;
                    let val = ((self.v_i) / ((132.0) / (2.0)));
                    buf.set(key, val)
                });
                self.v_s = wave((((-(self.v_i)) / (3.0)) + (self.v_t2)));
                let _ = ({
                    let buf = self.v_saturations.clone();
                    let key = self.v_i;
                    let val = ((1.0) - ((((self.v_s) * (self.v_s)) * (self.v_s)) * (self.v_s)));
                    buf.set(key, val)
                });
                self.v_v = (((wave((((self.v_i) / (2.0)) + (self.v_t3))))
                    * (wave((((self.v_i) / (5.0)) - (self.v_t3)))))
                    + (wave((((self.v_i) / (7.0)) + (self.v_t3)))));
                let _ = ({
                    let buf = self.v_values.clone();
                    let key = self.v_i;
                    let val = ((((self.v_v) * (self.v_v)) * (self.v_v)) * (self.v_v));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l653_index: f64) -> f64 {
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                (self.v_hues.clone()).get(v_l653_index),
                (self.v_saturations.clone()).get(v_l653_index),
                (self.v_values.clone()).get(v_l653_index),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
