// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/wJBXRv3ExxS5wPsdq
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: bcb1d0c6ea1cb81984129131f9d7dd13c53a737e652135d32f3f3205c10337e5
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
    id: "pixelblaze:bcb1d0c6ea1cb81984129131f9d7dd13c53a737e652135d32f3f3205c10337e5",
    name: "Unstable Orbits",
    source: "Pixelblaze",
    sha256: Some("bcb1d0c6ea1cb81984129131f9d7dd13c53a737e652135d32f3f3205c10337e5"),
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
    v_dotX: f64,
    v_dotY: f64,
    v_fadeRate: f64,
    v_index: f64,
    v_iterLED: f64,
    v_ledH: Buffer,
    v_ledS: Buffer,
    v_ledV: Buffer,
    v_normalized: f64,
    v_numDot: f64,
    v_numDots: f64,
    v_t1: f64,
    v_t2: f64,
    v_width: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_dotX = f64::NAN;
        self.v_dotY = f64::NAN;
        self.v_fadeRate = f64::NAN;
        self.v_index = f64::NAN;
        self.v_iterLED = f64::NAN;
        self.v_normalized = f64::NAN;
        self.v_numDot = f64::NAN;
        self.v_numDots = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_width = f64::NAN;
        self.v_width = f64::sqrt(132.0);
        self.v_numDots = f64::floor(((self.v_width) * (1.5)));
        self.v_ledH = Buffer::zeros(132.0);
        self.v_ledS = Buffer::zeros(132.0);
        self.v_ledV = Buffer::zeros(132.0);
        self.v_dotX = 0.0;
        self.v_dotY = 0.0;
        self.v_fadeRate = 0.88;
        self.v_normalized = 0.0;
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
    fn f_beforeRender(&mut self, mut v_l235_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(0.02);
        self.v_t2 = ((wave(self.v_t1)) / (3.0));
        let _ = ({
            self.v_iterLED = 0.0;
            self.v_iterLED
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_iterLED;
                        self.v_iterLED += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (self.v_iterLED) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_ledV.clone();
                    let key = self.v_iterLED;
                    let val = ((buf.get(key)) * (self.v_fadeRate));
                    buf.set(key, val)
                });
            }
        }
        let _ = ({
            self.v_numDot = 0.0;
            self.v_numDot
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_numDot;
                        self.v_numDot += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_numDot) < (self.v_numDots) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_dotX = f64::floor(
                    ((self.v_width) * (wave(((self.v_t1) + ((TAU) / (self.v_numDot)))))),
                );
                self.v_dotY = f64::floor(
                    ((self.v_width) * (wave(((self.v_t2) + ((TAU) / (self.v_numDot)))))),
                );
                self.v_index = pb::clamp(
                    (((self.v_dotX) * (self.v_width)) + (self.v_dotY)),
                    0.0,
                    ((132.0) - (1.0)),
                );
                self.v_normalized = (((self.v_numDot) + (1.0)) / ((self.v_numDots) + (1.0)));
                let _ = ({
                    let buf = self.v_ledH.clone();
                    let key = self.v_index;
                    let val = self.v_normalized;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_ledS.clone();
                    let key = self.v_index;
                    let val = 1.0;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_ledV.clone();
                    let key = self.v_index;
                    let val = 1.0;
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l870_index: f64, mut v_l870_Xf: f64, mut v_l870_Yf: f64) -> f64 {
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                (self.v_ledH.clone()).get(v_l870_index),
                (self.v_ledS.clone()).get(v_l870_index),
                (self.v_ledV.clone()).get(v_l870_index),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
