// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/bQLnSWhcA4PNjuLtK
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: b2ac34918f2fd9af92ab82d66697bb55c8233ad9374fc81eb0cf37a5668e3655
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
    id: "pixelblaze:b2ac34918f2fd9af92ab82d66697bb55c8233ad9374fc81eb0cf37a5668e3655",
    name: "RYB colors",
    source: "Pixelblaze",
    sha256: Some("b2ac34918f2fd9af92ab82d66697bb55c8233ad9374fc81eb0cf37a5668e3655"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Wheel Type", "number", 0, 100, 50),
        Parameter::new("pb1", "Brightness", "number", 0, 100, 50),
        Parameter::new("pb2", "Saturation", "number", 0, 100, 50),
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
    v_a: f64,
    v_b: f64,
    v_brightness: f64,
    v_f: f64,
    v_g: f64,
    v_i: f64,
    v_p: f64,
    v_q: f64,
    v_s: f64,
    v_sat: f64,
    v_t: f64,
    v_t1: f64,
    v_v: f64,
    v_value: f64,
    v_wheeltype: f64,
    v_x0: f64,
    v_x1: f64,
    v_x2: f64,
    v_x3: f64,
    v_y0: f64,
    v_y1: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_a = f64::NAN;
        self.v_b = f64::NAN;
        self.v_brightness = f64::NAN;
        self.v_f = f64::NAN;
        self.v_g = f64::NAN;
        self.v_i = f64::NAN;
        self.v_p = f64::NAN;
        self.v_q = f64::NAN;
        self.v_s = f64::NAN;
        self.v_sat = f64::NAN;
        self.v_t = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_value = f64::NAN;
        self.v_wheeltype = f64::NAN;
        self.v_x0 = f64::NAN;
        self.v_x1 = f64::NAN;
        self.v_x2 = f64::NAN;
        self.v_x3 = f64::NAN;
        self.v_y0 = f64::NAN;
        self.v_y1 = f64::NAN;
        self.v_wheeltype = 0.0;
        self.v_brightness = 1.0;
        self.v_sat = 1.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderWheelType(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderBrightness(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderSaturation(arg_0)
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
            let arg_1: f64 = x;
            let arg_2: f64 = y;
            self.f_render2D(arg_0, arg_1, arg_2)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l336_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(0.15);
        let _ = ({
            self.pb.reset_transform();
            f64::NAN
        });
        let _ = ({
            self.pb.translate((-(0.5)), (-(0.5)));
            f64::NAN
        });
        let _ = ({
            let (__arg0,) = (((self.v_t1) * (TAU)),);
            self.pb.rotate(__arg0);
            f64::NAN
        });
        f64::NAN
    }
    fn f_cubicInt(&mut self, mut v_l1428_t: f64, mut v_l1428_A: f64, mut v_l1428_B: f64) -> f64 {
        return ((v_l1428_A)
            + ((((v_l1428_t) * (v_l1428_t)) * ((3.0) - ((2.0) * (v_l1428_t))))
                * ((v_l1428_B) - (v_l1428_A))));
        f64::NAN
    }
    fn f_getB(&mut self, mut v_l3336_iR: f64, mut v_l3336_iY: f64, mut v_l3336_iB: f64) -> f64 {
        self.v_x0 = 1.0;
        self.v_x1 = 0.0;
        self.v_x2 = ({
            let arg_0: f64 = v_l3336_iB;
            self.f_cubicInt(arg_0, 0.0, 1.0)
        });
        self.v_x3 = 0.0;
        self.v_y0 = ({
            let arg_0: f64 = v_l3336_iY;
            let arg_1: f64 = self.v_x0;
            let arg_2: f64 = self.v_x1;
            self.f_cubicInt(arg_0, arg_1, arg_2)
        });
        self.v_y1 = ({
            let arg_0: f64 = v_l3336_iY;
            let arg_1: f64 = self.v_x2;
            let arg_2: f64 = self.v_x3;
            self.f_cubicInt(arg_0, arg_1, arg_2)
        });
        return ({
            let arg_0: f64 = v_l3336_iR;
            let arg_1: f64 = self.v_y0;
            let arg_2: f64 = self.v_y1;
            self.f_cubicInt(arg_0, arg_1, arg_2)
        });
        f64::NAN
    }
    fn f_getG(&mut self, mut v_l2787_iR: f64, mut v_l2787_iY: f64, mut v_l2787_iB: f64) -> f64 {
        self.v_x0 = ({
            let arg_0: f64 = v_l2787_iB;
            self.f_cubicInt(arg_0, 1.0, 0.0)
        });
        self.v_x1 = 1.0;
        self.v_x2 = 0.0;
        self.v_x3 = ({
            let arg_0: f64 = v_l2787_iB;
            self.f_cubicInt(arg_0, 0.5, 0.0)
        });
        self.v_y0 = ({
            let arg_0: f64 = v_l2787_iY;
            let arg_1: f64 = self.v_x0;
            let arg_2: f64 = self.v_x1;
            self.f_cubicInt(arg_0, arg_1, arg_2)
        });
        self.v_y1 = ({
            let arg_0: f64 = v_l2787_iY;
            let arg_1: f64 = self.v_x2;
            let arg_2: f64 = self.v_x3;
            self.f_cubicInt(arg_0, arg_1, arg_2)
        });
        return ({
            let arg_0: f64 = v_l2787_iR;
            let arg_1: f64 = self.v_y0;
            let arg_2: f64 = self.v_y1;
            self.f_cubicInt(arg_0, arg_1, arg_2)
        });
        f64::NAN
    }
    fn f_getR(&mut self, mut v_l2227_iR: f64, mut v_l2227_iY: f64, mut v_l2227_iB: f64) -> f64 {
        self.v_x0 = ({
            let arg_0: f64 = v_l2227_iB;
            self.f_cubicInt(arg_0, 1.0, 0.0)
        });
        self.v_x1 = self.v_x0;
        self.v_x2 = 1.0;
        self.v_x3 = self.v_x0;
        self.v_y0 = self.v_x0;
        self.v_y1 = ({
            let arg_0: f64 = v_l2227_iY;
            let arg_1: f64 = self.v_x2;
            let arg_2: f64 = self.v_x3;
            self.f_cubicInt(arg_0, arg_1, arg_2)
        });
        return ({
            let arg_0: f64 = v_l2227_iR;
            let arg_1: f64 = self.v_y0;
            let arg_2: f64 = self.v_y1;
            self.f_cubicInt(arg_0, arg_1, arg_2)
        });
        f64::NAN
    }
    fn f_hsvwheel(&mut self, mut v_l592_a: f64) -> f64 {
        let _ = ({
            let (__arg0, __arg1, __arg2) = (v_l592_a, self.v_sat, self.v_brightness);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l443_index: f64, mut v_l443_x: f64, mut v_l443_y: f64) -> f64 {
        self.v_a = pb::modulo(((atan2(v_l443_y, v_l443_x)) / (TAU)), 1.0);
        if pb::truth(
            (if (self.v_wheeltype) == (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let arg_0: f64 = self.v_a;
                let arg_1: f64 = f64::NAN;
                self.f_rybwheel(arg_0, arg_1)
            });
        } else {
            let _ = ({
                let arg_0: f64 = self.v_a;
                self.f_hsvwheel(arg_0)
            });
        }
        f64::NAN
    }
    fn f_ryb(&mut self, mut v_l1348_R: f64, mut v_l1348_Y: f64, mut v_l1348_B: f64) -> f64 {
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ({
                    let arg_0: f64 = v_l1348_R;
                    let arg_1: f64 = v_l1348_Y;
                    let arg_2: f64 = v_l1348_B;
                    self.f_getR(arg_0, arg_1, arg_2)
                }),
                ({
                    let arg_0: f64 = v_l1348_R;
                    let arg_1: f64 = v_l1348_Y;
                    let arg_2: f64 = v_l1348_B;
                    self.f_getG(arg_0, arg_1, arg_2)
                }),
                ({
                    let arg_0: f64 = v_l1348_R;
                    let arg_1: f64 = v_l1348_Y;
                    let arg_2: f64 = v_l1348_B;
                    self.f_getB(arg_0, arg_1, arg_2)
                }),
            );
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_rybwheel(&mut self, mut v_l646_a: f64, mut v_l646_r: f64) -> f64 {
        self.v_v = ((1.0) - (pb::clamp(((self.v_brightness) / (2.0)), 0.0, 1.0)));
        self.v_value = (((self.v_sat) * (min(self.v_v, ((1.0) - (self.v_v))))) + (self.v_v));
        self.v_s = (if pb::truth(self.v_value) {
            ((2.0) - (((2.0) * (self.v_v)) / (self.v_value)))
        } else {
            0.0
        });
        self.v_v = self.v_value;
        self.v_i = f64::floor(((v_l646_a) * (6.0)));
        self.v_f = (((v_l646_a) * (6.0)) - (self.v_i));
        self.v_q = ((self.v_v) * ((1.0) - ((self.v_s) * (self.v_f))));
        self.v_t = ((self.v_v) * ((1.0) - ((self.v_s) * ((1.0) - (self.v_f)))));
        self.v_p = ((self.v_v) * ((1.0) - (self.v_s)));
        if pb::truth((if (self.v_i) == (0.0) { 1.0 } else { 0.0 })) {
            v_l646_r = self.v_v;
            self.v_g = self.v_t;
            self.v_b = self.v_p;
        } else {
            if pb::truth((if (self.v_i) == (1.0) { 1.0 } else { 0.0 })) {
                v_l646_r = self.v_q;
                self.v_g = self.v_v;
                self.v_b = self.v_p;
            } else {
                if pb::truth((if (self.v_i) == (2.0) { 1.0 } else { 0.0 })) {
                    v_l646_r = self.v_p;
                    self.v_g = self.v_v;
                    self.v_b = self.v_t;
                } else {
                    if pb::truth((if (self.v_i) == (3.0) { 1.0 } else { 0.0 })) {
                        v_l646_r = self.v_p;
                        self.v_g = self.v_q;
                        self.v_b = self.v_v;
                    } else {
                        if pb::truth((if (self.v_i) == (4.0) { 1.0 } else { 0.0 })) {
                            v_l646_r = self.v_t;
                            self.v_g = self.v_p;
                            self.v_b = self.v_v;
                        } else {
                            if pb::truth((if (self.v_i) == (5.0) { 1.0 } else { 0.0 })) {
                                v_l646_r = self.v_v;
                                self.v_g = self.v_p;
                                self.v_b = self.v_q;
                            }
                        }
                    }
                }
            }
        }
        let _ = ({
            let arg_0: f64 = ((v_l646_r) * (v_l646_r));
            let arg_1: f64 = ((self.v_g) * (self.v_g));
            let arg_2: f64 = ((self.v_b) * (self.v_b));
            self.f_ryb(arg_0, arg_1, arg_2)
        });
        f64::NAN
    }
    fn f_sliderBrightness(&mut self, mut v_l243_v: f64) -> f64 {
        self.v_brightness = v_l243_v;
        f64::NAN
    }
    fn f_sliderSaturation(&mut self, mut v_l293_v: f64) -> f64 {
        self.v_sat = v_l293_v;
        f64::NAN
    }
    fn f_sliderWheelType(&mut self, mut v_l185_v: f64) -> f64 {
        self.v_wheeltype = f64::floor(((v_l185_v) + (0.5)));
        f64::NAN
    }
}
