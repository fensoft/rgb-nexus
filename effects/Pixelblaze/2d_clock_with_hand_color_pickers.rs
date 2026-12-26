// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/LKxjLSFNKYE2YWzQg
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 7bc953bbc2b76069b27f212ab2e3f678476bc1bb930b543fd779182271faee43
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
    id: "pixelblaze:7bc953bbc2b76069b27f212ab2e3f678476bc1bb930b543fd779182271faee43",
    name: "2d Clock with Hand Color Pickers",
    source: "Pixelblaze",
    sha256: Some("7bc953bbc2b76069b27f212ab2e3f678476bc1bb930b543fd779182271faee43"),
    audio: false,
    clock: true,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Radius Mode", "number", 0, 100, 50),
        Parameter::new("pb1", "Sharpness", "number", 0, 100, 50),
        Parameter::new("pb2", "Strength", "number", 0, 100, 50),
        Parameter::new("pb3", "Breathe", "number", 0, 100, 50),
        Parameter::new("pb4", "Speed", "number", 0, 100, 50),
        Parameter::new("pb5", "Distance", "number", 0, 100, 50),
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
    v_distance: f64,
    v_green: f64,
    v_hours: f64,
    v_lastSeconds: f64,
    v_minutes: f64,
    v_r: f64,
    v_red: f64,
    v_rf: f64,
    v_rgbPickerHourHandColorB: f64,
    v_rgbPickerHourHandColorG: f64,
    v_rgbPickerHourHandColorR: f64,
    v_rgbPickerMinuteHandColorB: f64,
    v_rgbPickerMinuteHandColorG: f64,
    v_rgbPickerMinuteHandColorR: f64,
    v_rgbPickerSecondHandColorB: f64,
    v_rgbPickerSecondHandColorG: f64,
    v_rgbPickerSecondHandColorR: f64,
    v_rh: f64,
    v_rm: f64,
    v_rmode: f64,
    v_rmodeFns: Buffer,
    v_rs: f64,
    v_secondFraction: f64,
    v_seconds: f64,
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
        self.v_distance = f64::NAN;
        self.v_green = f64::NAN;
        self.v_hours = f64::NAN;
        self.v_lastSeconds = f64::NAN;
        self.v_minutes = f64::NAN;
        self.v_r = f64::NAN;
        self.v_red = f64::NAN;
        self.v_rf = f64::NAN;
        self.v_rgbPickerHourHandColorB = f64::NAN;
        self.v_rgbPickerHourHandColorG = f64::NAN;
        self.v_rgbPickerHourHandColorR = f64::NAN;
        self.v_rgbPickerMinuteHandColorB = f64::NAN;
        self.v_rgbPickerMinuteHandColorG = f64::NAN;
        self.v_rgbPickerMinuteHandColorR = f64::NAN;
        self.v_rgbPickerSecondHandColorB = f64::NAN;
        self.v_rgbPickerSecondHandColorG = f64::NAN;
        self.v_rgbPickerSecondHandColorR = f64::NAN;
        self.v_rh = f64::NAN;
        self.v_rm = f64::NAN;
        self.v_rmode = f64::NAN;
        self.v_rs = f64::NAN;
        self.v_secondFraction = f64::NAN;
        self.v_seconds = f64::NAN;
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
        self.v_rgbPickerHourHandColorR = 0.0;
        self.v_rgbPickerHourHandColorG = 0.0;
        self.v_rgbPickerHourHandColorB = 1.0;
        self.v_rgbPickerMinuteHandColorR = 0.0;
        self.v_rgbPickerMinuteHandColorG = 1.0;
        self.v_rgbPickerMinuteHandColorB = 0.0;
        self.v_rgbPickerSecondHandColorR = 1.0;
        self.v_rgbPickerSecondHandColorG = 0.0;
        self.v_rgbPickerSecondHandColorB = 0.0;
        self.v_rmodeFns = Buffer::zeros(4.0);
        self.v_rmode = 1.0;
        self.v_lastSeconds = self.clock[2];
        let _ = (self.v_rmodeFns.clone()).set(0.0, 0.0);
        let _ = (self.v_rmodeFns.clone()).set(1.0, 1.0);
        let _ = (self.v_rmodeFns.clone()).set(2.0, 2.0);
        let _ = (self.v_rmodeFns.clone()).set(3.0, 3.0);
        0.0;
        self.v_HALF_PI = ((PI) / (2.0));
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderRadiusMode(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderSharpness(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderStrength(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderBreathe(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[4]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[5]) / (100.0));
            self.f_sliderDistance(arg_0)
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
    fn f_angleGradient(&mut self, mut v_l5491_t: f64, mut v_l5491_rf: f64) -> f64 {
        return ({
            let (__x, __y): (f64, f64) = (
                (((self.v_strength) - (pb::triangle(((self.v_a) + (v_l5491_t))))) * (v_l5491_rf)),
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
    fn f_arctan2(&mut self, mut v_l6505_y: f64, mut v_l6505_x: f64) -> f64 {
        if pb::truth((if (v_l6505_x) > (0.0) { 1.0 } else { 0.0 })) {
            return f64::atan(((v_l6505_y) / (v_l6505_x)));
        }
        if pb::truth((if (v_l6505_y) > (0.0) { 1.0 } else { 0.0 })) {
            return ((self.v_HALF_PI) - (f64::atan(((v_l6505_x) / (v_l6505_y)))));
        }
        if pb::truth((if (v_l6505_y) < (0.0) { 1.0 } else { 0.0 })) {
            return ((-(self.v_HALF_PI)) - (f64::atan(((v_l6505_x) / (v_l6505_y)))));
        }
        if pb::truth((if (v_l6505_x) < (0.0) { 1.0 } else { 0.0 })) {
            return ((PI) + (f64::atan(((v_l6505_y) / (v_l6505_x)))));
        }
        return 1.0;
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l2848_delta: f64) -> f64 {
        if pb::truth(
            (if (self.v_lastSeconds) != (self.clock[2]) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_secondFraction = ((v_l2848_delta) / (2000.0));
            self.v_lastSeconds = self.clock[2];
        } else {
            self.v_secondFraction = ((self.v_secondFraction) + ((v_l2848_delta) / (1000.0)));
        }
        self.v_seconds = self.clock[2];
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
    fn f_callback_4874(&mut self) -> f64 {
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
    fn f_callback_5173(&mut self) -> f64 {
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
    fn f_callback_5497(&mut self) -> f64 {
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
    fn f_callback_5647(&mut self) -> f64 {
        self.v_rf = 1.0;
        self.v_rs = 1.0;
        self.v_rm = 1.0;
        self.v_rh = 1.0;
        f64::NAN
    }
    fn f_cmodeFns(&mut self) -> f64 {
        self.v_white = 0.0;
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
        if pb::truth(
            (if ({
                let arg_0: f64 = ((self.v_hours) / (12.0));
                let arg_1: f64 = self.v_rh;
                self.f_angleGradient(arg_0, arg_1)
            }) > (0.5)
            {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (
                    self.v_rgbPickerHourHandColorR,
                    self.v_rgbPickerHourHandColorG,
                    self.v_rgbPickerHourHandColorB,
                );
                self.pb.rgb(__arg0, __arg1, __arg2);
                f64::NAN
            });
        } else {
            if pb::truth(
                (if ({
                    let arg_0: f64 = ((self.v_minutes) / (60.0));
                    let arg_1: f64 = self.v_rm;
                    self.f_angleGradient(arg_0, arg_1)
                }) > (0.5)
                {
                    1.0
                } else {
                    0.0
                }),
            ) {
                let _ = ({
                    let (__arg0, __arg1, __arg2) = (
                        self.v_rgbPickerMinuteHandColorR,
                        self.v_rgbPickerMinuteHandColorG,
                        self.v_rgbPickerMinuteHandColorB,
                    );
                    self.pb.rgb(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            } else {
                if pb::truth(
                    (if ({
                        let arg_0: f64 = ((self.v_seconds) / (60.0));
                        let arg_1: f64 = self.v_rs;
                        self.f_angleGradient(arg_0, arg_1)
                    }) > (0.5)
                    {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let (__arg0, __arg1, __arg2) = (
                            self.v_rgbPickerSecondHandColorR,
                            self.v_rgbPickerSecondHandColorG,
                            self.v_rgbPickerSecondHandColorB,
                        );
                        self.pb.rgb(__arg0, __arg1, __arg2);
                        f64::NAN
                    });
                } else {
                    let _ = ({
                        let (__arg0, __arg1, __arg2) = (self.v_red, self.v_green, self.v_blue);
                        self.pb.rgb(__arg0, __arg1, __arg2);
                        f64::NAN
                    });
                }
            }
        }
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l6708_index: f64,
        mut v_l6708_x: f64,
        mut v_l6708_y: f64,
    ) -> f64 {
        v_l6708_x = ((v_l6708_x) - (0.5));
        v_l6708_y = ((v_l6708_y) - (0.5));
        self.v_a = (((PI)
            + ({
                let arg_0: f64 = v_l6708_x;
                let arg_1: f64 = v_l6708_y;
                self.f_arctan2(arg_0, arg_1)
            }))
            / (TAU));
        self.v_r = f64::sqrt((((v_l6708_x) * (v_l6708_x)) + ((v_l6708_y) * (v_l6708_y))));
        let _ = (match ((self.v_rmodeFns.clone()).get(self.v_rmode)) as usize {
            0 => self.f_callback_4874(),
            1 => self.f_callback_5173(),
            2 => self.f_callback_5497(),
            3 => self.f_callback_5647(),
            _ => f64::NAN,
        });
        let _ = self.f_cmodeFns();
        f64::NAN
    }
    fn f_rgbPickerHourHandColor(
        &mut self,
        mut v_l1290_r: f64,
        mut v_l1290_g: f64,
        mut v_l1290_b: f64,
    ) -> f64 {
        self.v_rgbPickerHourHandColorR = v_l1290_r;
        self.v_rgbPickerHourHandColorG = v_l1290_g;
        self.v_rgbPickerHourHandColorB = v_l1290_b;
        f64::NAN
    }
    fn f_rgbPickerMinuteHandColor(
        &mut self,
        mut v_l1468_r: f64,
        mut v_l1468_g: f64,
        mut v_l1468_b: f64,
    ) -> f64 {
        self.v_rgbPickerMinuteHandColorR = v_l1468_r;
        self.v_rgbPickerMinuteHandColorG = v_l1468_g;
        self.v_rgbPickerMinuteHandColorB = v_l1468_b;
        f64::NAN
    }
    fn f_rgbPickerSecondHandColor(
        &mut self,
        mut v_l1655_r: f64,
        mut v_l1655_g: f64,
        mut v_l1655_b: f64,
    ) -> f64 {
        self.v_rgbPickerSecondHandColorR = v_l1655_r;
        self.v_rgbPickerSecondHandColorG = v_l1655_g;
        self.v_rgbPickerSecondHandColorB = v_l1655_b;
        f64::NAN
    }
    fn f_sliderBreathe(&mut self, mut v_l2407_v: f64) -> f64 {
        self.v_sharpnessVariation = ((v_l2407_v) * (10.0));
        f64::NAN
    }
    fn f_sliderDistance(&mut self, mut v_l2704_v: f64) -> f64 {
        self.v_distance = ((1.0) + ((v_l2704_v) * (5.0)));
        f64::NAN
    }
    fn f_sliderRadiusMode(&mut self, mut v_l2002_v: f64) -> f64 {
        self.v_rmode = f64::floor(((0.5) + ((v_l2002_v) * (3.0))));
        f64::NAN
    }
    fn f_sliderSharpness(&mut self, mut v_l2115_v: f64) -> f64 {
        self.v_sharpness = ((1.0) + (((v_l2115_v) * (v_l2115_v)) * (40.0)));
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l2592_v: f64) -> f64 {
        self.v_sharpnessSpeed = ((1.0) - ((v_l2592_v) * (0.9847412109375)));
        f64::NAN
    }
    fn f_sliderStrength(&mut self, mut v_l2248_v: f64) -> f64 {
        self.v_strength = ((1.0) + ((v_l2248_v) * (v_l2248_v)));
        f64::NAN
    }
}
