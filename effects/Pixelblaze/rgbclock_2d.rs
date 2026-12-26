// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/95QZQGENL4fYwtBHy
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 0aeafeaea948a668fed307750a0d14be14547a56c9b17ffeb323ee859c1d8abc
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
    id: "pixelblaze:0aeafeaea948a668fed307750a0d14be14547a56c9b17ffeb323ee859c1d8abc",
    name: "RGBclock 2D",
    source: "Pixelblaze",
    sha256: Some("0aeafeaea948a668fed307750a0d14be14547a56c9b17ffeb323ee859c1d8abc"),
    audio: false,
    clock: true,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Radius Mode", "number", 0, 100, 50),
        Parameter::new("pb1", "Hand Mode", "number", 0, 100, 50),
        Parameter::new("pb2", "Sharpness", "number", 0, 100, 50),
        Parameter::new("pb3", "Strength", "number", 0, 100, 50),
        Parameter::new("pb4", "Breathe", "number", 0, 100, 50),
        Parameter::new("pb5", "Speed", "number", 0, 100, 50),
        Parameter::new("pb6", "Distance", "number", 0, 100, 50),
        Parameter::new("pb7", "Seconds Brightness", "number", 0, 100, 50),
    ],
    create: || Box::new(Pattern::<Kernel>::new(true)),
};

#[derive(Default)]
struct Kernel {
    pb: pb::Runtime,
    palette: Option<Buffer>,
    clock: [f64; 4],
    fuel: u32,
    depth: u8,
    v_HALF_PI: f64,
    v_a: f64,
    v_blue: f64,
    v_cmode: f64,
    v_cmodeFns: Buffer,
    v_distance: f64,
    v_green: f64,
    v_hours: f64,
    v_lastSeconds: f64,
    v_minutes: f64,
    v_r: f64,
    v_red: f64,
    v_rf: f64,
    v_rh: f64,
    v_rm: f64,
    v_rmode: f64,
    v_rmodeFns: Buffer,
    v_rs: f64,
    v_secondFraction: f64,
    v_seconds: f64,
    v_secondsBrightness: f64,
    v_sharpness: f64,
    v_sharpnessP: f64,
    v_sharpnessSpeed: f64,
    v_sharpnessVariation: f64,
    v_strength: f64,
    v_t1: f64,
    v_white: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_HALF_PI = f64::NAN;
        self.v_a = f64::NAN;
        self.v_blue = f64::NAN;
        self.v_cmode = f64::NAN;
        self.v_distance = f64::NAN;
        self.v_green = f64::NAN;
        self.v_hours = f64::NAN;
        self.v_lastSeconds = f64::NAN;
        self.v_minutes = f64::NAN;
        self.v_r = f64::NAN;
        self.v_red = f64::NAN;
        self.v_rf = f64::NAN;
        self.v_rh = f64::NAN;
        self.v_rm = f64::NAN;
        self.v_rmode = f64::NAN;
        self.v_rs = f64::NAN;
        self.v_secondFraction = f64::NAN;
        self.v_seconds = f64::NAN;
        self.v_secondsBrightness = f64::NAN;
        self.v_sharpness = f64::NAN;
        self.v_sharpnessP = f64::NAN;
        self.v_sharpnessSpeed = f64::NAN;
        self.v_sharpnessVariation = f64::NAN;
        self.v_strength = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_white = f64::NAN;
        self.v_sharpness = 14.0;
        self.v_sharpnessVariation = 0.0;
        self.v_sharpnessSpeed = 1.0;
        self.v_distance = 1.0;
        self.v_strength = 1.03;
        self.v_secondsBrightness = 0.1;
        self.v_rmodeFns = Buffer::zeros(4.0);
        self.v_rmode = 1.0;
        self.v_cmodeFns = Buffer::zeros(4.0);
        self.v_cmode = 0.0;
        self.v_lastSeconds = self.clock[2];
        let _ = (self.v_rmodeFns.clone()).set(0.0, 0.0);
        let _ = (self.v_rmodeFns.clone()).set(1.0, 1.0);
        let _ = (self.v_rmodeFns.clone()).set(2.0, 2.0);
        let _ = (self.v_rmodeFns.clone()).set(3.0, 3.0);
        let _ = (self.v_cmodeFns.clone()).set(0.0, 0.0);
        let _ = (self.v_cmodeFns.clone()).set(1.0, 1.0);
        let _ = (self.v_cmodeFns.clone()).set(2.0, 2.0);
        let _ = (self.v_cmodeFns.clone()).set(3.0, 3.0);
        self.v_HALF_PI = ((PI) / (2.0));
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderRadiusMode(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderHandMode(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderSharpness(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderStrength(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[4]) / (100.0));
            self.f_sliderBreathe(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[5]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[6]) / (100.0));
            self.f_sliderDistance(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[7]) / (100.0));
            self.f_sliderSecondsBrightness(arg_0)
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
    fn f_angleGradient(&mut self, mut v_l5106_t: f64, mut v_l5106_rf: f64) -> f64 {
        return ({
            let (__x, __y): (f64, f64) = (
                (((self.v_strength) - (pb::triangle(((self.v_a) + (v_l5106_t))))) * (v_l5106_rf)),
                self.v_sharpnessP,
            );
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        });
        f64::NAN
    }
    fn f_arctan2(&mut self, mut v_l6971_y: f64, mut v_l6971_x: f64) -> f64 {
        if pb::truth((if (v_l6971_x) > (0.0) { 1.0 } else { 0.0 })) {
            return f64::atan(((v_l6971_y) / (v_l6971_x)));
        }
        if pb::truth((if (v_l6971_y) > (0.0) { 1.0 } else { 0.0 })) {
            return ((self.v_HALF_PI) - (f64::atan(((v_l6971_x) / (v_l6971_y)))));
        }
        if pb::truth((if (v_l6971_y) < (0.0) { 1.0 } else { 0.0 })) {
            return ((-(self.v_HALF_PI)) - (f64::atan(((v_l6971_x) / (v_l6971_y)))));
        }
        if pb::truth((if (v_l6971_x) < (0.0) { 1.0 } else { 0.0 })) {
            return ((PI) + (f64::atan(((v_l6971_y) / (v_l6971_x)))));
        }
        return 1.0;
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l2122_delta: f64) -> f64 {
        if pb::truth(
            (if (self.v_lastSeconds) != (self.clock[2]) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_secondFraction = ((v_l2122_delta) / (2000.0));
            self.v_lastSeconds = self.clock[2];
        } else {
            self.v_secondFraction = ((self.v_secondFraction) + ((v_l2122_delta) / (1000.0)));
        }
        self.v_seconds = ((self.v_lastSeconds) + (self.v_secondFraction));
        self.v_minutes = ((self.clock[1]) + ((self.v_seconds) / (60.0)));
        self.v_hours = (((self.clock[0]) % (12.0)) + ((self.v_minutes) / (60.0)));
        self.v_t1 = ({
            let (__arg0,) = (self.v_sharpnessSpeed,);
            self.pb.time(__arg0)
        });
        self.v_sharpnessP =
            ((self.v_sharpness) + (((wave(self.v_t1)) - (0.5)) * (self.v_sharpnessVariation)));
        f64::NAN
    }
    fn f_callback_4010(&mut self) -> f64 {
        self.v_rf = min(
            ((pb::triangle((((0.4) + (0.2)) + ((self.v_r) * (self.v_distance))))) * (1.05)),
            1.0,
        );
        self.v_rs = min(
            ((pb::triangle((((0.4) + (0.333)) + ((self.v_r) * (self.v_distance))))) * (1.05)),
            1.0,
        );
        self.v_rm = min(
            ((pb::triangle((((0.4) + (0.666)) + ((self.v_r) * (self.v_distance))))) * (1.2)),
            1.0,
        );
        self.v_rh = min(
            ((pb::triangle((((0.4) + (0.0)) + ((self.v_r) * (self.v_distance))))) * (1.2)),
            1.0,
        );
        f64::NAN
    }
    fn f_callback_4302(&mut self) -> f64 {
        self.v_rf = min(
            ((pb::triangle((((self.v_r) * (1.8)) * (self.v_distance)))) * (1.05)),
            1.0,
        );
        self.v_rs = min(
            ((pb::triangle((((self.v_r) * (1.1)) * (self.v_distance)))) * (1.05)),
            1.0,
        );
        self.v_rm = min(
            ((pb::triangle((((self.v_r) * (1.4)) * (self.v_distance)))) * (1.2)),
            1.0,
        );
        self.v_rh = min(
            ({
                let __lhs = (if (self.v_r) < (0.6) { 1.0 } else { 0.0 });
                if pb::truth(__lhs) {
                    ((pb::triangle((((self.v_r) * (2.3)) * (self.v_distance)))) * (1.6))
                } else {
                    __lhs
                }
            }),
            1.0,
        );
        self.v_rf = (if (f64::abs(((self.v_r) - (0.1)))) < (0.15) {
            1.0
        } else {
            0.0
        });
        self.v_rh = pb::clamp(((1.22) - ((self.v_r) * (self.v_distance))), 0.0, 1.0);
        f64::NAN
    }
    fn f_callback_4605(&mut self) -> f64 {
        self.v_rf = (if (f64::abs(((self.v_r) - (0.1)))) < (0.15) {
            1.0
        } else {
            0.0
        });
        self.v_rs = (if (f64::abs(((self.v_r) - (0.4)))) < (0.2) {
            1.0
        } else {
            0.0
        });
        self.v_rm = (if (f64::abs(((self.v_r) - (0.3)))) < (0.15) {
            1.0
        } else {
            0.0
        });
        self.v_rh = (if (f64::abs(((self.v_r) - (0.1)))) < (0.2) {
            1.0
        } else {
            0.0
        });
        f64::NAN
    }
    fn f_callback_4747(&mut self) -> f64 {
        self.v_rf = 1.0;
        self.v_rs = 1.0;
        self.v_rm = 1.0;
        self.v_rh = 1.0;
        f64::NAN
    }
    fn f_callback_5381(&mut self) -> f64 {
        self.v_white = ((min(
            1.0,
            ({
                let arg_0: f64 = self.v_secondFraction;
                let arg_1: f64 = self.v_rf;
                self.f_angleGradient(arg_0, arg_1)
            }),
        )) * (self.v_secondsBrightness));
        self.v_red = (({
            let arg_0: f64 = ((self.v_seconds) / (60.0));
            let arg_1: f64 = self.v_rs;
            self.f_angleGradient(arg_0, arg_1)
        }) + (self.v_white));
        self.v_green = (({
            let arg_0: f64 = ((self.v_minutes) / (60.0));
            let arg_1: f64 = self.v_rm;
            self.f_angleGradient(arg_0, arg_1)
        }) + (self.v_white));
        self.v_blue = (({
            let arg_0: f64 = ((self.v_hours) / (12.0));
            let arg_1: f64 = self.v_rh;
            self.f_angleGradient(arg_0, arg_1)
        }) + (self.v_white));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_red, self.v_green, self.v_blue);
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_callback_5651(&mut self) -> f64 {
        self.v_white = ((if ({
            let arg_0: f64 = self.v_secondFraction;
            let arg_1: f64 = self.v_rf;
            self.f_angleGradient(arg_0, arg_1)
        }) > (0.5)
        {
            1.0
        } else {
            0.0
        }) * (self.v_secondsBrightness));
        self.v_red = ((if ({
            let arg_0: f64 = ((self.v_seconds) / (60.0));
            let arg_1: f64 = self.v_rs;
            self.f_angleGradient(arg_0, arg_1)
        }) > (0.5)
        {
            1.0
        } else {
            0.0
        }) + (self.v_white));
        self.v_green = ((if ({
            let arg_0: f64 = ((self.v_minutes) / (60.0));
            let arg_1: f64 = self.v_rm;
            self.f_angleGradient(arg_0, arg_1)
        }) > (0.5)
        {
            1.0
        } else {
            0.0
        }) + (self.v_white));
        self.v_blue = ((if ({
            let arg_0: f64 = ((self.v_hours) / (12.0));
            let arg_1: f64 = self.v_rh;
            self.f_angleGradient(arg_0, arg_1)
        }) > (0.5)
        {
            1.0
        } else {
            0.0
        }) + (self.v_white));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_red, self.v_green, self.v_blue);
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_callback_5949(&mut self) -> f64 {
        let mut v_l5793_tf: f64 = f64::NAN;
        let mut v_l5793_th: f64 = f64::NAN;
        let mut v_l5793_tm: f64 = f64::NAN;
        let mut v_l5793_ts: f64 = f64::NAN;
        v_l5793_tf = pb::triangle(((self.v_a) + (self.v_secondFraction)));
        v_l5793_ts = pb::triangle(((self.v_a) + ((self.v_seconds) / (60.0))));
        v_l5793_tm = pb::triangle(((self.v_a) + ((self.v_minutes) / (60.0))));
        v_l5793_th = pb::triangle(((self.v_a) + ((self.v_hours) / (12.0))));
        self.v_white = ((min(
            1.0,
            ({
                let (__x, __y): (f64, f64) = (
                    ((((self.v_strength) - (v_l5793_tf))
                        + (((pb::triangle(((v_l5793_tf) - (self.v_t1)))) * (self.v_strength))
                            * (0.2)))
                        * (self.v_rs)),
                    self.v_sharpnessP,
                );
                if __x.abs() == 1.0 && !__y.is_finite() {
                    f64::NAN
                } else {
                    pow(__x, __y)
                }
            }),
        )) * (self.v_secondsBrightness));
        self.v_red = (({
            let (__x, __y): (f64, f64) = (
                ((((self.v_strength) - (v_l5793_ts))
                    + (((pb::triangle(((v_l5793_ts) - (self.v_t1)))) * (self.v_strength))
                        * (0.2)))
                    * (self.v_rs)),
                self.v_sharpnessP,
            );
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        }) + (self.v_white));
        self.v_green = (({
            let (__x, __y): (f64, f64) = (
                ((((self.v_strength) - (v_l5793_tm))
                    + (((pb::triangle(((v_l5793_tm) - (self.v_t1)))) * (self.v_strength))
                        * (0.2)))
                    * (self.v_rm)),
                self.v_sharpnessP,
            );
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        }) + (self.v_white));
        self.v_blue = (({
            let (__x, __y): (f64, f64) = (
                ((((self.v_strength) - (v_l5793_th))
                    + (((pb::triangle(((v_l5793_th) - (self.v_t1)))) * (self.v_strength))
                        * (0.2)))
                    * (self.v_rh)),
                self.v_sharpnessP,
            );
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        }) + (self.v_white));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_red, self.v_green, self.v_blue);
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_callback_6601(&mut self) -> f64 {
        let mut v_l6373_th: f64 = f64::NAN;
        let mut v_l6373_tm: f64 = f64::NAN;
        let mut v_l6373_ts: f64 = f64::NAN;
        self.v_white = ((if ({
            let arg_0: f64 = self.v_secondFraction;
            let arg_1: f64 = self.v_rf;
            self.f_angleGradient(arg_0, arg_1)
        }) > (0.5)
        {
            1.0
        } else {
            0.0
        }) * (self.v_secondsBrightness));
        v_l6373_ts = pb::triangle(((self.v_a) + ((self.v_seconds) / (60.0))));
        v_l6373_tm = pb::triangle(((self.v_a) + ((self.v_minutes) / (60.0))));
        v_l6373_th = pb::triangle(((self.v_a) + ((self.v_hours) / (12.0))));
        self.v_red = (({
            let (__x, __y): (f64, f64) = (
                (((((self.v_strength) - (v_l6373_ts))
                    * (pb::triangle(pb::triangle(((v_l6373_ts) - (self.v_t1))))))
                    * (self.v_strength))
                    * (self.v_rs)),
                self.v_sharpnessP,
            );
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        }) + (self.v_white));
        self.v_green = (({
            let (__x, __y): (f64, f64) = (
                (((((self.v_strength) - (v_l6373_tm))
                    * (pb::triangle(pb::triangle(((v_l6373_tm) - (self.v_t1))))))
                    * (self.v_strength))
                    * (self.v_rm)),
                self.v_sharpnessP,
            );
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        }) + (self.v_white));
        self.v_blue = (({
            let (__x, __y): (f64, f64) = (
                (((((self.v_strength) - (v_l6373_th))
                    * (pb::triangle(pb::triangle(((v_l6373_th) - (self.v_t1))))))
                    * (self.v_strength))
                    * (self.v_rh)),
                self.v_sharpnessP,
            );
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        }) + (self.v_white));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_red, self.v_green, self.v_blue);
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l7158_index: f64,
        mut v_l7158_x: f64,
        mut v_l7158_y: f64,
    ) -> f64 {
        v_l7158_x = ((v_l7158_x) - (0.5));
        v_l7158_y = ((v_l7158_y) - (0.5));
        self.v_a = (((PI)
            + ({
                let arg_0: f64 = v_l7158_x;
                let arg_1: f64 = v_l7158_y;
                self.f_arctan2(arg_0, arg_1)
            }))
            / (TAU));
        self.v_r = f64::sqrt((((v_l7158_x) * (v_l7158_x)) + ((v_l7158_y) * (v_l7158_y))));
        let _ = (match ((self.v_rmodeFns.clone()).get(self.v_rmode)) as usize {
            0 => self.f_callback_4010(),
            1 => self.f_callback_4302(),
            2 => self.f_callback_4605(),
            3 => self.f_callback_4747(),
            _ => f64::NAN,
        });
        let _ = (match ((self.v_cmodeFns.clone()).get(self.v_cmode)) as usize {
            0 => self.f_callback_5381(),
            1 => self.f_callback_5651(),
            2 => self.f_callback_5949(),
            3 => self.f_callback_6601(),
            _ => f64::NAN,
        });
        f64::NAN
    }
    fn f_sliderBreathe(&mut self, mut v_l1556_v: f64) -> f64 {
        self.v_sharpnessVariation = ((v_l1556_v) * (10.0));
        f64::NAN
    }
    fn f_sliderDistance(&mut self, mut v_l1838_v: f64) -> f64 {
        self.v_distance = ((1.0) + ((v_l1838_v) * (5.0)));
        f64::NAN
    }
    fn f_sliderHandMode(&mut self, mut v_l1179_v: f64) -> f64 {
        self.v_cmode = f64::floor(((0.5) + ((v_l1179_v) * (3.0))));
        f64::NAN
    }
    fn f_sliderRadiusMode(&mut self, mut v_l1060_v: f64) -> f64 {
        self.v_rmode = f64::floor(((0.5) + ((v_l1060_v) * (3.0))));
        f64::NAN
    }
    fn f_sliderSecondsBrightness(&mut self, mut v_l1971_v: f64) -> f64 {
        self.v_secondsBrightness = ((v_l1971_v) * (v_l1971_v));
        f64::NAN
    }
    fn f_sliderSharpness(&mut self, mut v_l1283_v: f64) -> f64 {
        self.v_sharpness = ((1.0) + (((v_l1283_v) * (v_l1283_v)) * (40.0)));
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l1733_v: f64) -> f64 {
        self.v_sharpnessSpeed = ((1.0) - ((v_l1733_v) * (0.9847412109375)));
        f64::NAN
    }
    fn f_sliderStrength(&mut self, mut v_l1407_v: f64) -> f64 {
        self.v_strength = ((1.0) + ((v_l1407_v) * (v_l1407_v)));
        f64::NAN
    }
}
