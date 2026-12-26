// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/YaiTChR3s8oARvGQ9
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: aa73a0f25e302c2ebb83bc00ac87a18d637e9af8a9d0972aea3a9b35817012df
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
    id: "pixelblaze:aa73a0f25e302c2ebb83bc00ac87a18d637e9af8a9d0972aea3a9b35817012df",
    name: "matrix rain",
    source: "Pixelblaze",
    sha256: Some("aa73a0f25e302c2ebb83bc00ac87a18d637e9af8a9d0972aea3a9b35817012df"),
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
    v_color: Buffer,
    v_cols: Buffer,
    v_height: f64,
    v_i: f64,
    v_speed: Buffer,
    v_width: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_height = f64::NAN;
        self.v_i = f64::NAN;
        self.v_width = f64::NAN;
        self.v_width = 32.0;
        self.v_height = 8.0;
        self.v_cols = Buffer::zeros(self.v_width);
        self.v_speed = Buffer::zeros(self.v_width);
        self.v_color = Buffer::zeros(self.v_width);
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
                if !pb::truth(
                    (if (self.v_i) < (self.v_width) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_cols.clone();
                    let key = self.v_i;
                    let val = (-(1.0));
                    buf.set(key, val)
                });
            }
        }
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
    fn f_beforeRender(&mut self, mut v_l133_delta: f64) -> f64 {
        let mut v_l133_c: f64 = f64::NAN;
        let mut v_l133_i: f64 = f64::NAN;
        v_l133_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l133_i;
                        v_l133_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l133_i) < (self.v_width) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if ((self.v_cols.clone()).get(v_l133_i)) >= (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    if pb::truth(
                        (if ({
                            let buf = self.v_cols.clone();
                            let key = v_l133_i;
                            let val = ((buf.get(key)) + ((self.v_speed.clone()).get(v_l133_i)));
                            buf.set(key, val)
                        }) >= (self.v_height)
                        {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        let _ = ({
                            let buf = self.v_cols.clone();
                            let key = v_l133_i;
                            let val = (-(1.0));
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        if pb::truth(
            (if (self.pb.random(10.0)) < (4.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l133_c = f64::floor(
                ({
                    let (__arg0,) = (self.v_width,);
                    self.pb.random(__arg0)
                }),
            );
            if pb::truth(
                (if ((self.v_cols.clone()).get(v_l133_c)) == (-(1.0)) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                let _ = ({
                    let buf = self.v_cols.clone();
                    let key = v_l133_c;
                    let val = 0.0;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_speed.clone();
                    let key = v_l133_c;
                    let val = ((0.2) + (self.pb.random(0.3)));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_color.clone();
                    let key = v_l133_c;
                    let val = ((0.42) + (self.pb.random(0.26)));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l476_index: f64, mut v_l476_fx: f64, mut v_l476_fy: f64) -> f64 {
        let mut v_l476_h: f64 = f64::NAN;
        let mut v_l476_s: f64 = f64::NAN;
        let mut v_l476_v: f64 = f64::NAN;
        let mut v_l476_x: f64 = f64::NAN;
        let mut v_l476_y: f64 = f64::NAN;
        v_l476_x = f64::floor(((v_l476_fx) * (self.v_width)));
        v_l476_y = f64::floor(((v_l476_fy) * (self.v_height)));
        v_l476_h = (self.v_color.clone()).get(v_l476_x);
        v_l476_s = 1.0;
        v_l476_v = pb::clamp(((1.4) - (v_l476_fy)), 0.0, 1.0);
        v_l476_v = ((((v_l476_v) * (v_l476_v)) * (v_l476_v)) * (v_l476_v));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                v_l476_h,
                v_l476_s,
                (if pb::truth(
                    (if (f64::floor((self.v_cols.clone()).get(v_l476_x))) == (v_l476_y) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    v_l476_v
                } else {
                    0.0
                }),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
