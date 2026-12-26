// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/M82AkZabqsnH7rc7J
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: ce9ef073f3b663aba1e46f460dfe821ee028e4a2354fb4e7e977823712c791ae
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
    id: "pixelblaze:ce9ef073f3b663aba1e46f460dfe821ee028e4a2354fb4e7e977823712c791ae",
    name: "Custom Sequences",
    source: "Pixelblaze",
    sha256: Some("5014f345cecc508c3f42fb2a1eb5cae3d61c9b233ea5aa512acee77fe7a075f8"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Color Length", "number", 0, 100, 50),
        Parameter::new("pb1", "Chase Speed", "number", 0, 100, 50),
        Parameter::new("pb2", "Fade Out", "number", 0, 100, 50),
        Parameter::new("pb3", "Color Smoothing", "number", 0, 100, 50),
        Parameter::new("pb4", "Twinkle White", "number", 0, 100, 50),
        Parameter::new("pb5", "Twinkle Off", "number", 0, 100, 50),
        Parameter::new("pb6", "Blink", "number", 0, 100, 50),
        Parameter::new("pb7", "Number Of Colors Used", "number", 0, 100, 50),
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
    v_B: Buffer,
    v_G: Buffer,
    v_MAX_COLOR_COUNT: f64,
    v_MAX_SEGMENT_LENGTH: f64,
    v_R: Buffer,
    v_animOffset: f64,
    v_animTimer: f64,
    v_blendedB: f64,
    v_blendedG: f64,
    v_blendedR: f64,
    v_blink: f64,
    v_blinkPeriod: f64,
    v_blinkSlider: f64,
    v_chaseSpeed: f64,
    v_chaseSpeedSlider: f64,
    v_colorCount: f64,
    v_easeInOutExp: f64,
    v_fadeLen: f64,
    v_fadeOut: f64,
    v_fadeRun: f64,
    v_i: f64,
    v_livecount: f64,
    v_pct1: f64,
    v_randoms: Buffer,
    v_secondcolor: f64,
    v_segLength: f64,
    v_smoothing: f64,
    v_timer: f64,
    v_twinkleOff: f64,
    v_twinkleOffPeriod: f64,
    v_twinkleWhite: f64,
    v_twinkleWhitePeriod: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_MAX_COLOR_COUNT = f64::NAN;
        self.v_MAX_SEGMENT_LENGTH = f64::NAN;
        self.v_animOffset = f64::NAN;
        self.v_animTimer = f64::NAN;
        self.v_blendedB = f64::NAN;
        self.v_blendedG = f64::NAN;
        self.v_blendedR = f64::NAN;
        self.v_blink = f64::NAN;
        self.v_blinkPeriod = f64::NAN;
        self.v_blinkSlider = f64::NAN;
        self.v_chaseSpeed = f64::NAN;
        self.v_chaseSpeedSlider = f64::NAN;
        self.v_colorCount = f64::NAN;
        self.v_easeInOutExp = f64::NAN;
        self.v_fadeLen = f64::NAN;
        self.v_fadeOut = f64::NAN;
        self.v_fadeRun = f64::NAN;
        self.v_i = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_pct1 = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_segLength = f64::NAN;
        self.v_smoothing = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_twinkleOff = f64::NAN;
        self.v_twinkleOffPeriod = f64::NAN;
        self.v_twinkleWhite = f64::NAN;
        self.v_twinkleWhitePeriod = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_MAX_COLOR_COUNT = 12.0;
        self.v_R = Buffer::zeros(self.v_MAX_COLOR_COUNT);
        self.v_G = Buffer::zeros(self.v_MAX_COLOR_COUNT);
        self.v_B = Buffer::zeros(self.v_MAX_COLOR_COUNT);
        let _ = (self.v_R.clone()).set(0.0, 1.0);
        let _ = (self.v_B.clone()).set(1.0, 1.0);
        self.v_segLength = 1.0;
        self.v_fadeLen = ((self.v_segLength) - (1.0));
        self.v_MAX_SEGMENT_LENGTH = ((132.0) * (3.0));
        self.v_chaseSpeed = 0.05;
        self.v_chaseSpeedSlider = 0.5;
        self.v_fadeOut = 0.0;
        self.v_fadeRun = 0.0;
        self.v_smoothing = 1.0;
        self.v_easeInOutExp = 0.0;
        self.v_twinkleWhite = 0.0;
        self.v_twinkleWhitePeriod = 0.0;
        self.v_twinkleOff = 0.0;
        self.v_twinkleOffPeriod = 0.0;
        self.v_blinkSlider = 0.0;
        self.v_blinkPeriod = 0.0;
        self.v_colorCount = 4.0;
        self.v_randoms = Buffer::zeros(((132.0) + (1.0)));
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
                if !pb::truth((if (self.v_i) <= (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_randoms.clone();
                    let key = f64::trunc(self.v_i);
                    let val = self.pb.random(1.0);
                    buf.set(key, val)
                });
            }
        }
        self.v_animTimer = 0.0;
        self.v_animOffset = 0.0;
        self.v_blink = 0.0;
        self.v_blendedR = 0.0;
        self.v_blendedG = 0.0;
        self.v_blendedB = 0.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderColorLength(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderChaseSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderFadeOut(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderColorSmoothing(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[4]) / (100.0));
            self.f_sliderTwinkleWhite(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[5]) / (100.0));
            self.f_sliderTwinkleOff(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[6]) / (100.0));
            self.f_sliderBlink(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[7]) / (100.0));
            self.f_sliderNumberOfColorsUsed(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l3561_delta: f64) -> f64 {
        self.v_animTimer = ({
            let arg_0: f64 =
                ((self.v_animTimer) + (((v_l3561_delta) * (self.v_chaseSpeed)) / (512.0)));
            self.f_mod(arg_0, 1.0)
        });
        self.v_animOffset = (((-(self.v_animTimer)) * (self.v_segLength)) * (self.v_colorCount));
        self.v_blink = (if pb::truth(self.v_blinkSlider) {
            self.f_blinkFn()
        } else {
            1.0
        });
        f64::NAN
    }
    fn f_blendRGB(
        &mut self,
        mut v_l7001_r1: f64,
        mut v_l7001_g1: f64,
        mut v_l7001_b1: f64,
        mut v_l7001_r2: f64,
        mut v_l7001_g2: f64,
        mut v_l7001_b2: f64,
        mut v_l7001_pct2: f64,
    ) -> f64 {
        self.v_pct1 = ((1.0) - (v_l7001_pct2));
        self.v_blendedR = (((self.v_pct1) * (v_l7001_r1)) + ((v_l7001_pct2) * (v_l7001_r2)));
        self.v_blendedG = (((self.v_pct1) * (v_l7001_g1)) + ((v_l7001_pct2) * (v_l7001_g2)));
        self.v_blendedB = (((self.v_pct1) * (v_l7001_b1)) + ((v_l7001_pct2) * (v_l7001_b2)));
        f64::NAN
    }
    fn f_blinkFn(&mut self) -> f64 {
        let mut v_l7906_blinkNow: f64 = f64::NAN;
        v_l7906_blinkNow = (if ({
            let (__arg0,) = (((self.v_blinkPeriod) / (65.536)),);
            self.pb.time(__arg0)
        }) < ((0.3) / (self.v_blinkPeriod))
        {
            1.0
        } else {
            0.0
        });
        return ((1.0) - ((v_l7906_blinkNow) * (pb::square(self.pb.time(0.001525), 0.5))));
        f64::NAN
    }
    fn f_easeIn(&mut self, mut v_l6496_x: f64, mut v_l6496_s: f64) -> f64 {
        if pb::truth((if (v_l6496_s) == (0.0) { 1.0 } else { 0.0 })) {
            return 0.0;
        }
        if pb::truth((if (v_l6496_s) == (1.0) { 1.0 } else { 0.0 })) {
            return v_l6496_x;
        }
        v_l6496_s = (((v_l6496_s) + (1.0)) / (2.0));
        v_l6496_s = ((1.0) - (v_l6496_s));
        v_l6496_s = ((((v_l6496_s) * (v_l6496_s)) * (v_l6496_s)) * (v_l6496_s));
        return ({
            let (__x, __y): (f64, f64) = (v_l6496_x, ((1.0) + ((100.0) * (v_l6496_s))));
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        });
        f64::NAN
    }
    fn f_easeInOut(&mut self, mut v_l6059_x: f64, mut v_l6059_s: f64) -> f64 {
        if pb::truth(
            (if (self.v_smoothing) == (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            return (if (v_l6059_x) >= (0.5) { 1.0 } else { 0.0 });
        }
        if pb::truth(
            (if (self.v_smoothing) == (1.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            return v_l6059_x;
        }
        if pb::truth((if (v_l6059_x) < (0.5) { 1.0 } else { 0.0 })) {
            v_l6059_x = ((1.0) - (v_l6059_x));
            return ((1.0)
                - ((({
                    let (__x, __y): (f64, f64) =
                        ((((2.0) * (v_l6059_x)) - (1.0)), self.v_easeInOutExp);
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                }) + (1.0))
                    / (2.0)));
        } else {
            return ((({
                let (__x, __y): (f64, f64) = ((((2.0) * (v_l6059_x)) - (1.0)), self.v_easeInOutExp);
                if __x.abs() == 1.0 && !__y.is_finite() {
                    f64::NAN
                } else {
                    pow(__x, __y)
                }
            }) + (1.0))
                / (2.0));
        }
        f64::NAN
    }
    fn f_fadeFn(&mut self, mut v_l6754_x: f64) -> f64 {
        let mut v_l6754_v: f64 = f64::NAN;
        if pb::truth((if (self.v_fadeOut) == (0.0) { 1.0 } else { 0.0 })) {
            return 1.0;
        }
        v_l6754_v = ((1.0)
            - ((((self.v_fadeOut) * (4.0))
                * (if pb::truth(
                    (if (self.v_chaseSpeedSlider) < (0.5) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    v_l6754_x
                } else {
                    ((self.v_fadeLen) - (v_l6754_x))
                }))
                / (self.v_fadeLen)));
        return (((v_l6754_v) * (v_l6754_v)) * (v_l6754_v));
        f64::NAN
    }
    fn f_mod(&mut self, mut v_l578_dividend: f64, mut v_l578_divisor: f64) -> f64 {
        let mut v_l578_res: f64 = f64::NAN;
        v_l578_res = ((v_l578_dividend) % (v_l578_divisor));
        if pb::truth(
            ({
                let __lhs = (if (v_l578_res) != (0.0) { 1.0 } else { 0.0 });
                if pb::truth(__lhs) {
                    (if (if (v_l578_res) > (0.0) { 1.0 } else { 0.0 })
                        != (if (v_l578_divisor) > (0.0) { 1.0 } else { 0.0 })
                    {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l578_res = ((v_l578_res) + (v_l578_divisor));
        }
        return v_l578_res;
        f64::NAN
    }
    fn f_render(&mut self, mut v_l3781_index: f64) -> f64 {
        let mut v_l3781_blendPct: f64 = f64::NAN;
        let mut v_l3781_colorIdx: f64 = f64::NAN;
        let mut v_l3781_easeFn: f64 = f64::NAN;
        let mut v_l3781_fade: f64 = f64::NAN;
        let mut v_l3781_nextColorIdx: f64 = f64::NAN;
        let mut v_l3781_skipSmoothingBlack: f64 = f64::NAN;
        let mut v_l3781_tBoostWhite: f64 = f64::NAN;
        let mut v_l3781_twinkleOV: f64 = f64::NAN;
        let mut v_l3781_twinkleOffTimer: f64 = f64::NAN;
        let mut v_l3781_twinkleTimer: f64 = f64::NAN;
        let mut v_l3781_twinkleWV: f64 = f64::NAN;
        v_l3781_colorIdx = ({
            let arg_0: f64 =
                f64::floor((((v_l3781_index) + (self.v_animOffset)) / (self.v_segLength)));
            let arg_1: f64 = self.v_colorCount;
            self.f_mod(arg_0, arg_1)
        });
        v_l3781_nextColorIdx = (((v_l3781_colorIdx) + (1.0)) % (self.v_colorCount));
        v_l3781_skipSmoothingBlack = (if (self.v_fadeOut) != (0.0) { 1.0 } else { 0.0 });
        if pb::truth(
            ({
                let __lhs = (if (self.v_smoothing) > (0.0) { 1.0 } else { 0.0 });
                if pb::truth(__lhs) {
                    (if (self.v_fadeOut) > (0.0) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l3781_skipSmoothingBlack = ({
                let __lhs = ({
                    let __lhs = ({
                        let __lhs = (if ((self.v_R.clone()).get(f64::trunc(v_l3781_nextColorIdx)))
                            < (0.01)
                        {
                            1.0
                        } else {
                            0.0
                        });
                        if pb::truth(__lhs) {
                            (if ((self.v_G.clone()).get(f64::trunc(v_l3781_nextColorIdx))) < (0.01)
                            {
                                1.0
                            } else {
                                0.0
                            })
                        } else {
                            __lhs
                        }
                    });
                    if pb::truth(__lhs) {
                        (if ((self.v_B.clone()).get(f64::trunc(v_l3781_nextColorIdx))) < (0.01) {
                            1.0
                        } else {
                            0.0
                        })
                    } else {
                        __lhs
                    }
                });
                if !pb::truth(__lhs) {
                    ({
                        let __lhs = ({
                            let __lhs = (if ((self.v_R.clone()).get(f64::trunc(v_l3781_colorIdx)))
                                < (0.01)
                            {
                                1.0
                            } else {
                                0.0
                            });
                            if pb::truth(__lhs) {
                                (if ((self.v_G.clone()).get(f64::trunc(v_l3781_colorIdx))) < (0.01)
                                {
                                    1.0
                                } else {
                                    0.0
                                })
                            } else {
                                __lhs
                            }
                        });
                        if pb::truth(__lhs) {
                            (if ((self.v_B.clone()).get(f64::trunc(v_l3781_colorIdx))) < (0.01) {
                                1.0
                            } else {
                                0.0
                            })
                        } else {
                            __lhs
                        }
                    })
                } else {
                    __lhs
                }
            });
        }
        if pb::truth(
            ({
                let __lhs = v_l3781_skipSmoothingBlack;
                if !pb::truth(__lhs) {
                    (if (self.v_smoothing) == (0.0) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            self.v_blendedR = (self.v_R.clone()).get(f64::trunc(v_l3781_colorIdx));
            self.v_blendedG = (self.v_G.clone()).get(f64::trunc(v_l3781_colorIdx));
            self.v_blendedB = (self.v_B.clone()).get(f64::trunc(v_l3781_colorIdx));
        } else {
            v_l3781_blendPct = (({
                let arg_0: f64 = ((v_l3781_index) + (self.v_animOffset));
                let arg_1: f64 = self.v_segLength;
                self.f_mod(arg_0, arg_1)
            }) / (self.v_segLength));
            v_l3781_easeFn = (if pb::truth((if (self.v_fadeOut) == (0.0) { 1.0 } else { 0.0 })) {
                1.0
            } else {
                2.0
            });
            v_l3781_blendPct = (match (v_l3781_easeFn) as usize {
                1 => {
                    ({
                        let arg_0: f64 = v_l3781_blendPct;
                        let arg_1: f64 = self.v_smoothing;
                        self.f_easeInOut(arg_0, arg_1)
                    })
                }
                2 => {
                    ({
                        let arg_0: f64 = v_l3781_blendPct;
                        let arg_1: f64 = self.v_smoothing;
                        self.f_easeIn(arg_0, arg_1)
                    })
                }
                _ => f64::NAN,
            });
            let _ = ({
                let arg_0: f64 = (self.v_R.clone()).get(f64::trunc(v_l3781_colorIdx));
                let arg_1: f64 = (self.v_G.clone()).get(f64::trunc(v_l3781_colorIdx));
                let arg_2: f64 = (self.v_B.clone()).get(f64::trunc(v_l3781_colorIdx));
                let arg_3: f64 = (self.v_R.clone()).get(f64::trunc(v_l3781_nextColorIdx));
                let arg_4: f64 = (self.v_G.clone()).get(f64::trunc(v_l3781_nextColorIdx));
                let arg_5: f64 = (self.v_B.clone()).get(f64::trunc(v_l3781_nextColorIdx));
                let arg_6: f64 = v_l3781_blendPct;
                self.f_blendRGB(arg_0, arg_1, arg_2, arg_3, arg_4, arg_5, arg_6)
            });
        }
        v_l3781_fade = ({
            let arg_0: f64 = ({
                let arg_0: f64 = ((v_l3781_index) + (f64::floor(self.v_animOffset)));
                let arg_1: f64 = self.v_segLength;
                self.f_mod(arg_0, arg_1)
            });
            self.f_fadeFn(arg_0)
        });
        v_l3781_twinkleOV = 1.0;
        v_l3781_twinkleWV = ({
            let __lhs = (if (self.v_twinkleWhite) == (0.0) {
                1.0
            } else {
                0.0
            });
            if !pb::truth(__lhs) {
                0.25
            } else {
                __lhs
            }
        });
        v_l3781_tBoostWhite = 0.0;
        if pb::truth(
            (if ((((self.v_blendedR) + (self.v_blendedG)) + (self.v_blendedB)) * (v_l3781_fade))
                > (0.4)
            {
                1.0
            } else {
                0.0
            }),
        ) {
            if pb::truth(self.v_twinkleWhite) {
                v_l3781_twinkleTimer = (self.v_randoms.clone()).get(f64::trunc(
                    ((((132.0) + (v_l3781_index)) + (self.v_animOffset)) % (132.0)),
                ));
                v_l3781_twinkleWV = ({
                    let arg_1: f64 = self.v_twinkleWhitePeriod;
                    let arg_2: f64 = v_l3781_twinkleTimer;
                    self.f_twinkleFn(1.0, arg_1, arg_2, 5.0)
                });
                if pb::truth(
                    (if (v_l3781_twinkleWV) > (1.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    v_l3781_tBoostWhite = (((v_l3781_twinkleWV) - (1.0)) / (4.0));
                }
                v_l3781_twinkleWV = ((v_l3781_twinkleWV) % (1.0));
            }
            if pb::truth(self.v_twinkleOff) {
                v_l3781_twinkleOffTimer = (self.v_randoms.clone()).get(f64::trunc(
                    ((((((132.0) * (3.0)) / (2.0)) + (v_l3781_index)) + (self.v_animOffset))
                        % (132.0)),
                ));
                v_l3781_twinkleOV = ((1.25)
                    - ({
                        let arg_1: f64 = self.v_twinkleOffPeriod;
                        let arg_2: f64 = v_l3781_twinkleOffTimer;
                        self.f_twinkleFn(6.0, arg_1, arg_2, 1.25)
                    }));
            }
        }
        v_l3781_fade = ((v_l3781_fade)
            * (((((v_l3781_fade) * (v_l3781_fade)) * (v_l3781_twinkleWV)) * (v_l3781_twinkleOV))
                * (self.v_blink)));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                (((self.v_blendedR) * (v_l3781_fade)) + (v_l3781_tBoostWhite)),
                (((self.v_blendedG) * (v_l3781_fade)) + (v_l3781_tBoostWhite)),
                (((self.v_blendedB) * (v_l3781_fade)) + (v_l3781_tBoostWhite)),
            );
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_rgbPickerColor_1(
        &mut self,
        mut v_l2477__r: f64,
        mut v_l2477__g: f64,
        mut v_l2477__b: f64,
    ) -> f64 {
        let _ = ({
            let buf = self.v_R.clone();
            let key = 0.0;
            let val = v_l2477__r;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_G.clone();
            let key = 0.0;
            let val = v_l2477__g;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_B.clone();
            let key = 0.0;
            let val = v_l2477__b;
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_rgbPickerColor_10(
        &mut self,
        mut v_l3179__r: f64,
        mut v_l3179__g: f64,
        mut v_l3179__b: f64,
    ) -> f64 {
        let _ = ({
            let buf = self.v_R.clone();
            let key = 9.0;
            let val = v_l3179__r;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_G.clone();
            let key = 9.0;
            let val = v_l3179__g;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_B.clone();
            let key = 9.0;
            let val = v_l3179__b;
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_rgbPickerColor_11(
        &mut self,
        mut v_l3257__r: f64,
        mut v_l3257__g: f64,
        mut v_l3257__b: f64,
    ) -> f64 {
        let _ = ({
            let buf = self.v_R.clone();
            let key = 10.0;
            let val = v_l3257__r;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_G.clone();
            let key = 10.0;
            let val = v_l3257__g;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_B.clone();
            let key = 10.0;
            let val = v_l3257__b;
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_rgbPickerColor_12(
        &mut self,
        mut v_l3335__r: f64,
        mut v_l3335__g: f64,
        mut v_l3335__b: f64,
    ) -> f64 {
        let _ = ({
            let buf = self.v_R.clone();
            let key = 11.0;
            let val = v_l3335__r;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_G.clone();
            let key = 11.0;
            let val = v_l3335__g;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_B.clone();
            let key = 11.0;
            let val = v_l3335__b;
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_rgbPickerColor_2(
        &mut self,
        mut v_l2555__r: f64,
        mut v_l2555__g: f64,
        mut v_l2555__b: f64,
    ) -> f64 {
        let _ = ({
            let buf = self.v_R.clone();
            let key = 1.0;
            let val = v_l2555__r;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_G.clone();
            let key = 1.0;
            let val = v_l2555__g;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_B.clone();
            let key = 1.0;
            let val = v_l2555__b;
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_rgbPickerColor_3(
        &mut self,
        mut v_l2633__r: f64,
        mut v_l2633__g: f64,
        mut v_l2633__b: f64,
    ) -> f64 {
        let _ = ({
            let buf = self.v_R.clone();
            let key = 2.0;
            let val = v_l2633__r;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_G.clone();
            let key = 2.0;
            let val = v_l2633__g;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_B.clone();
            let key = 2.0;
            let val = v_l2633__b;
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_rgbPickerColor_4(
        &mut self,
        mut v_l2711__r: f64,
        mut v_l2711__g: f64,
        mut v_l2711__b: f64,
    ) -> f64 {
        let _ = ({
            let buf = self.v_R.clone();
            let key = 3.0;
            let val = v_l2711__r;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_G.clone();
            let key = 3.0;
            let val = v_l2711__g;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_B.clone();
            let key = 3.0;
            let val = v_l2711__b;
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_rgbPickerColor_5(
        &mut self,
        mut v_l2789__r: f64,
        mut v_l2789__g: f64,
        mut v_l2789__b: f64,
    ) -> f64 {
        let _ = ({
            let buf = self.v_R.clone();
            let key = 4.0;
            let val = v_l2789__r;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_G.clone();
            let key = 4.0;
            let val = v_l2789__g;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_B.clone();
            let key = 4.0;
            let val = v_l2789__b;
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_rgbPickerColor_6(
        &mut self,
        mut v_l2867__r: f64,
        mut v_l2867__g: f64,
        mut v_l2867__b: f64,
    ) -> f64 {
        let _ = ({
            let buf = self.v_R.clone();
            let key = 5.0;
            let val = v_l2867__r;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_G.clone();
            let key = 5.0;
            let val = v_l2867__g;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_B.clone();
            let key = 5.0;
            let val = v_l2867__b;
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_rgbPickerColor_7(
        &mut self,
        mut v_l2945__r: f64,
        mut v_l2945__g: f64,
        mut v_l2945__b: f64,
    ) -> f64 {
        let _ = ({
            let buf = self.v_R.clone();
            let key = 6.0;
            let val = v_l2945__r;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_G.clone();
            let key = 6.0;
            let val = v_l2945__g;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_B.clone();
            let key = 6.0;
            let val = v_l2945__b;
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_rgbPickerColor_8(
        &mut self,
        mut v_l3023__r: f64,
        mut v_l3023__g: f64,
        mut v_l3023__b: f64,
    ) -> f64 {
        let _ = ({
            let buf = self.v_R.clone();
            let key = 7.0;
            let val = v_l3023__r;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_G.clone();
            let key = 7.0;
            let val = v_l3023__g;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_B.clone();
            let key = 7.0;
            let val = v_l3023__b;
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_rgbPickerColor_9(
        &mut self,
        mut v_l3101__r: f64,
        mut v_l3101__g: f64,
        mut v_l3101__b: f64,
    ) -> f64 {
        let _ = ({
            let buf = self.v_R.clone();
            let key = 8.0;
            let val = v_l3101__r;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_G.clone();
            let key = 8.0;
            let val = v_l3101__g;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_B.clone();
            let key = 8.0;
            let val = v_l3101__b;
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_sliderBlink(&mut self, mut v_l2225__v: f64) -> f64 {
        self.v_blinkSlider = v_l2225__v;
        self.v_blinkPeriod = ((2.0) + (((58.0) * ((1.0) - (v_l2225__v))) * ((1.0) - (v_l2225__v))));
        f64::NAN
    }
    fn f_sliderChaseSpeed(&mut self, mut v_l1257__v: f64) -> f64 {
        self.v_chaseSpeedSlider = v_l1257__v;
        self.v_chaseSpeed = ((v_l1257__v) - (0.5));
        if pb::truth(
            (if (f64::abs(self.v_chaseSpeed)) < (0.1) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_chaseSpeed = 0.0;
        } else {
            self.v_chaseSpeed = ((self.v_chaseSpeed)
                + ((if pb::truth(
                    (if (self.v_chaseSpeed) > (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    (-(1.0))
                } else {
                    1.0
                }) * (0.1)));
            self.v_chaseSpeed = ((self.v_chaseSpeed) * (2.5));
        }
        self.v_chaseSpeed = ((4.0)
            * ({
                let (__x, __y): (f64, f64) = (self.v_chaseSpeed, 5.0);
                if __x.abs() == 1.0 && !__y.is_finite() {
                    f64::NAN
                } else {
                    pow(__x, __y)
                }
            }));
        f64::NAN
    }
    fn f_sliderColorLength(&mut self, mut v_l1083__v: f64) -> f64 {
        self.v_segLength = f64::ceil(
            (((((v_l1083__v) * (v_l1083__v)) * (v_l1083__v))
                * ((self.v_MAX_SEGMENT_LENGTH) - (1.0)))
                + (0.001)),
        );
        self.v_fadeLen = ((self.v_segLength) - (1.0));
        f64::NAN
    }
    fn f_sliderColorSmoothing(&mut self, mut v_l1713__v: f64) -> f64 {
        let mut v_l1713_s0: f64 = f64::NAN;
        self.v_smoothing = v_l1713__v;
        v_l1713_s0 = ((1.0) - (self.v_smoothing));
        self.v_easeInOutExp =
            ((1.0) / ((1.0) + ((((40.0) * (v_l1713_s0)) * (v_l1713_s0)) * (v_l1713_s0))));
        f64::NAN
    }
    fn f_sliderFadeOut(&mut self, mut v_l1626__v: f64) -> f64 {
        self.v_fadeOut = ((v_l1626__v) * (v_l1626__v));
        f64::NAN
    }
    fn f_sliderNumberOfColorsUsed(&mut self, mut v_l2379__v: f64) -> f64 {
        self.v_colorCount =
            f64::ceil((((v_l2379__v) * ((self.v_MAX_COLOR_COUNT) - (1.0))) + (0.001)));
        f64::NAN
    }
    fn f_sliderTwinkleOff(&mut self, mut v_l2066__v: f64) -> f64 {
        self.v_twinkleOff = v_l2066__v;
        self.v_twinkleOffPeriod =
            ((132.0) * ((1.0) - ((0.99) * (f64::sqrt(f64::sqrt(self.v_twinkleOff))))));
        f64::NAN
    }
    fn f_sliderTwinkleWhite(&mut self, mut v_l1909__v: f64) -> f64 {
        self.v_twinkleWhite = v_l1909__v;
        self.v_twinkleWhitePeriod = ((132.0) * ((1.0) - ((0.9) * (self.v_twinkleWhite))));
        f64::NAN
    }
    fn f_twinkleFn(
        &mut self,
        mut v_l7639_tD: f64,
        mut v_l7639_period: f64,
        mut v_l7639_offset: f64,
        mut v_l7639_peak: f64,
    ) -> f64 {
        let mut v_l7639_t: f64 = f64::NAN;
        let mut v_l7639_v: f64 = f64::NAN;
        v_l7639_t = ((v_l7639_period)
            * (((self.pb.time(((v_l7639_period) / (65.536)))) + (v_l7639_offset)) % (1.0)));
        v_l7639_tD = min(v_l7639_tD, v_l7639_period);
        if pb::truth((if (v_l7639_t) < (v_l7639_tD) { 1.0 } else { 0.0 })) {
            v_l7639_v =
                ((f64::abs(f64::sin(((((v_l7639_t) / (v_l7639_tD)) + (0.5)) * (PI))))) + (1.0));
            return ((((v_l7639_peak) + (1.5)) * (((1.0) / (v_l7639_v)) - (0.5))) + (0.25));
        } else {
            return 0.25;
        }
        f64::NAN
    }
}
