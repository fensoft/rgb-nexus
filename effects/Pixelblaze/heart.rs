// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/ssi9FdRrLyh2LiHfH
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 82aa3b1b432cb0bfba46d6052604cf7d04feb4a2b71121b22ea3fa1fc1902cd2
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
    id: "pixelblaze:82aa3b1b432cb0bfba46d6052604cf7d04feb4a2b71121b22ea3fa1fc1902cd2",
    name: "heart",
    source: "Pixelblaze",
    sha256: Some("82aa3b1b432cb0bfba46d6052604cf7d04feb4a2b71121b22ea3fa1fc1902cd2"),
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
    v_L: f64,
    v_Lv: f64,
    v_d: f64,
    v_delta: f64,
    v_height: f64,
    v_ratio: f64,
    v_sqr2_2: f64,
    v_t1: f64,
    v_v: f64,
    v_xc: f64,
    v_xd: f64,
    v_xn: f64,
    v_xpos: f64,
    v_yc: f64,
    v_yd: f64,
    v_yn: f64,
    v_ypos: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_L = f64::NAN;
        self.v_Lv = f64::NAN;
        self.v_d = f64::NAN;
        self.v_delta = f64::NAN;
        self.v_height = f64::NAN;
        self.v_ratio = f64::NAN;
        self.v_sqr2_2 = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_xc = f64::NAN;
        self.v_xd = f64::NAN;
        self.v_xn = f64::NAN;
        self.v_xpos = f64::NAN;
        self.v_yc = f64::NAN;
        self.v_yd = f64::NAN;
        self.v_yn = f64::NAN;
        self.v_ypos = f64::NAN;
        self.v_ratio = ((0.5) + (((3.0) * (f64::sqrt(2.0))) / (4.0)));
        self.v_sqr2_2 = ((f64::sqrt(2.0)) / (2.0));
        self.v_delta = 0.05;
        self.v_height = 0.8;
        self.v_xpos = 0.5;
        self.v_ypos = (((1.0) - (self.v_height)) / (2.0));
        self.v_L = ((self.v_height) / (self.v_ratio));
        self.v_Lv = ((self.v_L) * (self.v_sqr2_2));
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
    fn f_beforeRender(&mut self, mut v_l1138_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(0.02);
        self.v_height = ((0.5) + ((0.3) * (f64::sin(((self.v_t1) * (PI))))));
        self.v_L = ((self.v_height) / (self.v_ratio));
        self.v_Lv = ((self.v_L) * (self.v_sqr2_2));
        self.v_xc = ((self.v_Lv) / (2.0));
        self.v_yc = (((3.0) * (self.v_Lv)) / (2.0));
        self.v_ypos = ((0.5) + ((self.v_height) / (2.0)));
        self.v_xpos = 0.5;
        f64::NAN
    }
    fn f_drawHeart(
        &mut self,
        mut v_l1868_x: f64,
        mut v_l1868_y: f64,
        mut v_l1868_x0: f64,
        mut v_l1868_y0: f64,
        mut v_l1868_height: f64,
    ) -> f64 {
        self.v_v = 0.0;
        self.v_xn = f64::abs(((v_l1868_x) - (v_l1868_x0)));
        self.v_yn = ((v_l1868_y0) - (v_l1868_y));
        if pb::truth((if (self.v_yn) < (self.v_Lv) { 1.0 } else { 0.0 })) {
            if pb::truth((if (self.v_xn) < (self.v_yn) { 1.0 } else { 0.0 })) {
                self.v_v = 1.0;
            } else {
                self.v_d = (((self.v_xn) - (self.v_yn)) * (self.v_sqr2_2));
                if pb::truth(
                    (if (self.v_d) < (self.v_delta) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    self.v_v = ((1.0) - ((self.v_d) / (self.v_delta)));
                }
            }
        } else {
            self.v_yd = f64::abs(((self.v_yn) - (self.v_yc)));
            if pb::truth(
                (if (self.v_yn) < ((2.0) * (self.v_Lv)) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                if pb::truth(
                    (if (self.v_xn)
                        < (((self.v_Lv) / (2.0))
                            + (f64::sqrt(
                                ((((self.v_L) * (self.v_L)) / (4.0)) - ((self.v_yd) * (self.v_yd))),
                            )))
                    {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    self.v_v = 1.0;
                }
            } else {
                self.v_xd = f64::abs(((self.v_xn) - (self.v_xc)));
                if pb::truth(
                    (if (self.v_xd)
                        < (f64::sqrt(
                            ((((self.v_L) * (self.v_L)) / (4.0)) - ((self.v_yd) * (self.v_yd))),
                        ))
                    {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    self.v_v = 1.0;
                }
            }
            if pb::truth((if (self.v_v) == (0.0) { 1.0 } else { 0.0 })) {
                self.v_d = ((hypot(((self.v_xn) - (self.v_xc)), ((self.v_yn) - (self.v_yc))))
                    - ((self.v_L) / (2.0)));
                if pb::truth(
                    (if (self.v_d) < (self.v_delta) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    self.v_v = ((1.0) - ((self.v_d) / (self.v_delta)));
                }
            }
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                (((v_l1868_y) / (2.0)) + (self.v_t1)),
                1.0,
                ((self.v_v) * (self.v_v)),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l3699_index: f64,
        mut v_l3699_x: f64,
        mut v_l3699_y: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l3699_x;
            let arg_1: f64 = v_l3699_y;
            let arg_2: f64 = self.v_xpos;
            let arg_3: f64 = self.v_ypos;
            let arg_4: f64 = self.v_height;
            self.f_drawHeart(arg_0, arg_1, arg_2, arg_3, arg_4)
        });
        f64::NAN
    }
}
