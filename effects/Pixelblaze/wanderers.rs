// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/kjKedaEku25Napvnv
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 83a1b760e601ac66b47126d9e1e3e4ff08834d2c3250f79f7af3d0871f03757c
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
    id: "pixelblaze:83a1b760e601ac66b47126d9e1e3e4ff08834d2c3250f79f7af3d0871f03757c",
    name: "wanderers",
    source: "Pixelblaze",
    sha256: Some("83a1b760e601ac66b47126d9e1e3e4ff08834d2c3250f79f7af3d0871f03757c"),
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
    v_cols: f64,
    v_i: f64,
    v_n: f64,
    v_pixels: Buffer,
    v_rows: f64,
    v_speed: f64,
    v_wars: Buffer,
    v_zigzag: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_cols = f64::NAN;
        self.v_i = f64::NAN;
        self.v_n = f64::NAN;
        self.v_rows = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_zigzag = f64::NAN;
        self.v_rows = 8.0;
        self.v_cols = 32.0;
        self.v_zigzag = 1.0;
        self.v_n = 50.0;
        self.v_speed = 100.0;
        0.0;
        self.v_pixels = Buffer::zeros(132.0);
        self.v_wars = Buffer::zeros(self.v_n);
        self.v_i = 0.0;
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
                if !pb::truth((if (self.v_i) < (self.v_n) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_wars.clone();
                    let key = self.v_i;
                    let val = f64::floor(self.pb.random(132.0));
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
            self.f_render(arg_0)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l856_delta: f64) -> f64 {
        let mut v_l856_i: f64 = f64::NAN;
        v_l856_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l856_i;
                        v_l856_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l856_i) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pixels.clone();
                    let key = v_l856_i;
                    let val = (-(1.0));
                    buf.set(key, val)
                });
            }
        }
        v_l856_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l856_i;
                        v_l856_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l856_i) < (self.v_n) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_wars.clone();
                    let key = v_l856_i;
                    let val = ({
                        let arg_0: f64 = (self.v_wars.clone()).get(v_l856_i);
                        self.f_wander(arg_0)
                    });
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_pixels.clone();
                    let key = (self.v_wars.clone()).get(v_l856_i);
                    let val = ((v_l856_i) / (self.v_n));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_mapY(&mut self, mut v_l196_x: f64, mut v_l196_y: f64) -> f64 {
        (if pb::truth(
            ({
                let __lhs = self.v_zigzag;
                if pb::truth(__lhs) {
                    ((v_l196_x) % (2.0))
                } else {
                    __lhs
                }
            }),
        ) {
            (((self.v_rows) - (1.0)) - (v_l196_y))
        } else {
            v_l196_y
        })
    }
    fn f_render(&mut self, mut v_l1050_index: f64) -> f64 {
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                (self.v_pixels.clone()).get(v_l1050_index),
                1.0,
                (if pb::truth(
                    (if ((self.v_pixels.clone()).get(v_l1050_index)) < (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    0.0
                } else {
                    1.0
                }),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_wander(&mut self, mut v_l244_p: f64) -> f64 {
        let mut v_l244_r: f64 = f64::NAN;
        let mut v_l244_x: f64 = f64::NAN;
        let mut v_l244_y: f64 = f64::NAN;
        v_l244_x = f64::floor(((v_l244_p) / (self.v_rows)));
        v_l244_y = ({
            let arg_0: f64 = v_l244_x;
            let arg_1: f64 = ((v_l244_p) % (self.v_rows));
            self.f_mapY(arg_0, arg_1)
        });
        v_l244_r = ({
            let (__arg0,) = (self.v_speed,);
            self.pb.random(__arg0)
        });
        if pb::truth((if (v_l244_r) < (1.0) { 1.0 } else { 0.0 })) {
            v_l244_x = (((v_l244_x) + (1.0)) % (self.v_cols));
        } else {
            if pb::truth((if (v_l244_r) < (2.0) { 1.0 } else { 0.0 })) {
                if pb::truth(
                    (if ({
                        v_l244_x = ((v_l244_x) - (1.0));
                        v_l244_x
                    }) < (0.0)
                    {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    v_l244_x = ((v_l244_x) + (self.v_cols));
                }
            } else {
                if pb::truth((if (v_l244_r) < (3.0) { 1.0 } else { 0.0 })) {
                    v_l244_y = pb::clamp(((v_l244_y) + (1.0)), 0.0, ((self.v_rows) - (1.0)));
                } else {
                    if pb::truth((if (v_l244_r) < (4.0) { 1.0 } else { 0.0 })) {
                        v_l244_y = pb::clamp(((v_l244_y) - (1.0)), 0.0, ((self.v_rows) - (1.0)));
                    }
                }
            }
        }
        return (((v_l244_x) * (self.v_rows))
            + ({
                let arg_0: f64 = v_l244_x;
                let arg_1: f64 = v_l244_y;
                self.f_mapY(arg_0, arg_1)
            }));
        f64::NAN
    }
}
