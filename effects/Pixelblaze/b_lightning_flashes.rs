// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/9LN8AR5TjKJGfLfa3
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 912cf8373465fcfcfa2aa161866f8cb82afaed0e7ca075789a1be9d84172192c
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
    id: "pixelblaze:912cf8373465fcfcfa2aa161866f8cb82afaed0e7ca075789a1be9d84172192c",
    name: "b_lightning_flashes",
    source: "Pixelblaze",
    sha256: Some("9fc183c338ba66f3f7eb7d17a5e2ff1bf05418cb81a4eb4e59b75c88acb17a5d"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Lightning Length", "number", 0, 100, 50),
        Parameter::new("pb1", "Speed", "number", 0, 100, 50),
        Parameter::new("pb2", "off Duration Random", "number", 0, 100, 50),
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
    v_accumMs: f64,
    v_blinkDuration: f64,
    v_hue: f64,
    v_integer: f64,
    v_integermax: f64,
    v_livecount: f64,
    v_offDuration: f64,
    v_offDurationRandomVar: f64,
    v_pixel: f64,
    v_pixelsBeforeAfter: f64,
    v_secondcolor: f64,
    v_speed: f64,
    v_timer: f64,
    v_twinkling: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_accumMs = f64::NAN;
        self.v_blinkDuration = f64::NAN;
        self.v_hue = f64::NAN;
        self.v_integer = f64::NAN;
        self.v_integermax = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_offDuration = f64::NAN;
        self.v_offDurationRandomVar = f64::NAN;
        self.v_pixel = f64::NAN;
        self.v_pixelsBeforeAfter = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_twinkling = f64::NAN;
        self.v_v = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_accumMs = 0.0;
        self.v_blinkDuration = 0.0;
        self.v_offDuration = 0.0;
        self.v_pixel = 0.0;
        self.v_hue = 0.0;
        self.v_twinkling = 0.0;
        self.v_speed = 0.6;
        self.v_pixelsBeforeAfter = 12.0;
        self.v_offDurationRandomVar = 200.0;
        self.v_integer = 1.0;
        self.v_integermax = 30.0;
        self.v_speed = 0.6;
        self.v_pixelsBeforeAfter = 12.0;
        self.v_offDurationRandomVar = 200.0;
        self.v_integer = 1.0;
        self.v_integermax = 30.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderLightningLength(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_slideroffDurationRandom(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l2953_delta: f64) -> f64 {
        self.v_accumMs = ((self.v_accumMs) + (v_l2953_delta));
        self.v_v = pb::triangle(((self.v_accumMs) / (self.v_blinkDuration)));
        if pb::truth(
            (if (self.pb.random(132.0)) < ((1.0) / (v_l2953_delta)) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_twinkling = (if !pb::truth(self.v_twinkling) {
                1.0
            } else {
                0.0
            });
        }
        if pb::truth((if (self.v_v) > (0.6) { 1.0 } else { 0.0 })) {
            self.v_v = ((self.v_v) - ((self.v_twinkling) * (0.5)));
        }
        self.v_v = ((self.v_v) * (self.v_v));
        if pb::truth(
            (if (self.v_accumMs) > (self.v_blinkDuration) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_v = 0.0;
        }
        if pb::truth(
            (if (self.v_accumMs) > ((self.v_blinkDuration) + (self.v_offDuration)) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = self.f_next();
        }
        f64::NAN
    }
    fn f_lerp(&mut self, mut v_l2899_a: f64, mut v_l2899_b: f64, mut v_l2899_t: f64) -> f64 {
        return ((v_l2899_a) + (((v_l2899_b) - (v_l2899_a)) * (v_l2899_t)));
        f64::NAN
    }
    fn f_next(&mut self) -> f64 {
        self.v_hue = (((self.pb.random(0.15)) - (0.075)) + (0.6));
        self.v_pixel = f64::floor(
            (({
                let (__arg0,) = (((132.0) - ((2.0) * (self.v_pixelsBeforeAfter))),);
                self.pb.random(__arg0)
            }) + (self.v_pixelsBeforeAfter)),
        );
        self.v_blinkDuration = ((200.0) + ((self.pb.random(400.0)) / (self.v_speed)));
        self.v_offDuration = (({
            let (__arg0,) = (self.v_offDurationRandomVar,);
            self.pb.random(__arg0)
        }) * (self.v_speed));
        self.v_accumMs = 0.0;
        f64::NAN
    }
    fn f_render(&mut self, mut v_l3424_index: f64) -> f64 {
        let mut v_l3424_distance: f64 = f64::NAN;
        let mut v_l3424_interpolatedV: f64 = f64::NAN;
        let mut v_l3424_isInRange: f64 = f64::NAN;
        v_l3424_isInRange = ({
            let __lhs = (if (v_l3424_index) >= ((self.v_pixel) - (self.v_pixelsBeforeAfter)) {
                1.0
            } else {
                0.0
            });
            if pb::truth(__lhs) {
                (if (v_l3424_index) <= ((self.v_pixel) + (self.v_pixelsBeforeAfter)) {
                    1.0
                } else {
                    0.0
                })
            } else {
                __lhs
            }
        });
        if pb::truth(v_l3424_isInRange) {
            v_l3424_distance = f64::abs(((v_l3424_index) - (self.v_pixel)));
            v_l3424_interpolatedV = ({
                let arg_1: f64 = self.v_v;
                let arg_2: f64 = ((1.0) - ((v_l3424_distance) / (self.v_pixelsBeforeAfter)));
                self.f_lerp(0.0, arg_1, arg_2)
            });
            let _ = ({
                let (__arg0, __arg1, __arg2) = (
                    self.v_hue,
                    ((if (v_l3424_interpolatedV) > (0.65) {
                        1.0
                    } else {
                        0.0
                    }) * (0.8)),
                    ((v_l3424_interpolatedV) * (2.0)),
                );
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        } else {
            let _ = ({
                self.pb.hsv(0.0, 0.0, 0.0);
                f64::NAN
            });
        }
        f64::NAN
    }
    fn f_sliderLightningLength(&mut self, mut v_l1114_n: f64) -> f64 {
        self.v_pixelsBeforeAfter = min(
            self.v_integermax,
            pb::round(((v_l1114_n) * (self.v_integermax))),
        );
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l1213_i: f64) -> f64 {
        self.v_speed = ((0.01) + ((v_l1213_i) * (2.0)));
        f64::NAN
    }
    fn f_slideroffDurationRandom(&mut self, mut v_l1264_i: f64) -> f64 {
        self.v_offDurationRandomVar = ((100.0) + ((v_l1264_i) * (1800.0)));
        f64::NAN
    }
}
