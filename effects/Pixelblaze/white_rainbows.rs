// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/WAz3Qc8JWw8rW3P8u
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 625d96bae318f422fa434eae1277cd46637512f8a5088468ac662109b18fd279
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
    id: "pixelblaze:625d96bae318f422fa434eae1277cd46637512f8a5088468ac662109b18fd279",
    name: "White Rainbows",
    source: "Pixelblaze",
    sha256: Some("625d96bae318f422fa434eae1277cd46637512f8a5088468ac662109b18fd279"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Rainbow", "number", 0, 100, 50),
        Parameter::new("pb1", "Number", "number", 0, 100, 50),
    ],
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
    v_howmany: f64,
    v_index: f64,
    v_pixels_sat: Buffer,
    v_pixels_val: Buffer,
    v_rainbow: f64,
    v_s: f64,
    v_t1: f64,
    v_t2: f64,
    v_t3: f64,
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
        self.v_howmany = f64::NAN;
        self.v_index = f64::NAN;
        self.v_rainbow = f64::NAN;
        self.v_s = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_t3 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_pixels_val = Buffer::zeros(132.0);
        self.v_pixels_sat = Buffer::zeros(132.0);
        self.v_howmany = 4.0;
        self.v_rainbow = 1.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderRainbow(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderNumber(arg_0)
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
            self.f_render(arg_0)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l223_delta: f64) -> f64 {
        let mut v_l223_t: f64 = f64::NAN;
        self.v_t1 = self.pb.time(0.1);
        self.v_t2 = ((1.0) - (self.v_t1));
        self.v_t3 = ({
            let (__arg0,) = (((0.1) - ((0.07) * (self.v_rainbow))),);
            self.pb.time(__arg0)
        });
        v_l223_t = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l223_t;
                        v_l223_t += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l223_t) < (self.v_howmany) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_index = f64::floor(
                    ((((self.v_t1) + ((v_l223_t) / (self.v_howmany))) % (1.0)) * (132.0)),
                );
                let _ = ({
                    let buf = self.v_pixels_sat.clone();
                    let key = self.v_index;
                    let val = 0.2;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_pixels_val.clone();
                    let key = self.v_index;
                    let val = 1.0;
                    buf.set(key, val)
                });
                self.v_index = f64::floor(
                    ((((self.v_t2) + ((v_l223_t) / (self.v_howmany))) % (1.0)) * (132.0)),
                );
                let _ = ({
                    let buf = self.v_pixels_sat.clone();
                    let key = self.v_index;
                    let val = 0.2;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_pixels_val.clone();
                    let key = self.v_index;
                    let val = 1.0;
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l576_index: f64) -> f64 {
        self.v_h = ((self.v_t3) + ((((16.0) * (v_l576_index)) / (132.0)) * (self.v_rainbow)));
        let _ = ({
            let buf = self.v_pixels_sat.clone();
            let key = v_l576_index;
            let val = ((buf.get(key)) * (1.3));
            buf.set(key, val)
        });
        self.v_s = (self.v_pixels_sat.clone()).get(v_l576_index);
        let _ = ({
            let buf = self.v_pixels_val.clone();
            let key = v_l576_index;
            let val = (((self.v_pixels_val.clone()).get(v_l576_index)) * (0.92));
            buf.set(key, val)
        });
        self.v_v = (self.v_pixels_val.clone()).get(v_l576_index);
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderNumber(&mut self, mut v_l170_v: f64) -> f64 {
        self.v_howmany = f64::floor(((v_l170_v) * (12.0)));
        f64::NAN
    }
    fn f_sliderRainbow(&mut self, mut v_l119_v: f64) -> f64 {
        self.v_rainbow = (if (v_l119_v) > (0.5) { 1.0 } else { 0.0 });
        f64::NAN
    }
}
