// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/tMc8n9TTToG2pweJz
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 8136c3aa34e05efdf704ca31486d2d8c2cd9c8e4196a99355a339d31e259b873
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
    id: "pixelblaze:8136c3aa34e05efdf704ca31486d2d8c2cd9c8e4196a99355a339d31e259b873",
    name: "2D Fireworks Fade",
    source: "Pixelblaze",
    sha256: Some("2ad898b62cdf284e02dfae2a14157ff940a90774934d2e6baafb4c5a1278eec8"),
    audio: false,
    clock: true,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Skip", "number", 0, 100, 50),
        Parameter::new("pb1", "Start Offset", "number", 0, 100, 50),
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
    v_ISEM: f64,
    v_ISER: f64,
    v_a: f64,
    v_b: f64,
    v_beforeRenders: Buffer,
    v_blue: f64,
    v_bluev: f64,
    v_c: f64,
    v_count: f64,
    v_friction: f64,
    v_green: f64,
    v_greenv: f64,
    v_h: f64,
    v_i: f64,
    v_leadPosition: f64,
    v_livecount: f64,
    v_midIndex: f64,
    v_modeCount: f64,
    v_modeTime: f64,
    v_numSparks: f64,
    v_pctIntoXfFade: f64,
    v_pixels: Buffer,
    v_randomColorIndex: f64,
    v_red: f64,
    v_redv: f64,
    v_renderers: Buffer,
    v_rnum: f64,
    v_s: f64,
    v_secondcolor: f64,
    v_secondsPerMode: f64,
    v_skew: f64,
    v_skip: f64,
    v_sparkX: Buffer,
    v_sparkle: f64,
    v_sparks: Buffer,
    v_startOffset: f64,
    v_t1: f64,
    v_thisPixelMode: f64,
    v_timer: f64,
    v_v: f64,
    v_white: f64,
    v_xFadePct: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_ISEM = f64::NAN;
        self.v_ISER = f64::NAN;
        self.v_a = f64::NAN;
        self.v_b = f64::NAN;
        self.v_blue = f64::NAN;
        self.v_bluev = f64::NAN;
        self.v_c = f64::NAN;
        self.v_count = f64::NAN;
        self.v_friction = f64::NAN;
        self.v_green = f64::NAN;
        self.v_greenv = f64::NAN;
        self.v_h = f64::NAN;
        self.v_i = f64::NAN;
        self.v_leadPosition = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_midIndex = f64::NAN;
        self.v_modeCount = f64::NAN;
        self.v_modeTime = f64::NAN;
        self.v_numSparks = f64::NAN;
        self.v_pctIntoXfFade = f64::NAN;
        self.v_randomColorIndex = f64::NAN;
        self.v_red = f64::NAN;
        self.v_redv = f64::NAN;
        self.v_rnum = f64::NAN;
        self.v_s = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_secondsPerMode = f64::NAN;
        self.v_skew = f64::NAN;
        self.v_skip = f64::NAN;
        self.v_sparkle = f64::NAN;
        self.v_startOffset = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_thisPixelMode = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_white = f64::NAN;
        self.v_xFadePct = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_secondsPerMode = 15.0;
        self.v_xFadePct = 0.1;
        self.v_modeCount = 6.0;
        self.v_beforeRenders = Buffer::zeros(self.v_modeCount);
        self.v_renderers = Buffer::zeros(self.v_modeCount);
        let _ = (self.v_beforeRenders.clone()).set(0.0, 0.0);
        let _ = (self.v_renderers.clone()).set(0.0, 0.0);
        let _ = (self.v_beforeRenders.clone()).set(1.0, 1.0);
        let _ = (self.v_renderers.clone()).set(1.0, 1.0);
        self.v_count = 0.0;
        let _ = (self.v_renderers.clone()).set(2.0, 2.0);
        let _ = (self.v_beforeRenders.clone()).set(2.0, 2.0);
        self.v_numSparks = f64::floor(((132.0) / (6.0)));
        self.v_midIndex = ((132.0) / (2.0));
        self.v_ISEM = 0.45;
        self.v_ISER = ((0.66) * (self.v_ISEM));
        self.v_friction = (((1.0) / (132.0)) / (2.0));
        self.v_sparks = Buffer::zeros(self.v_numSparks);
        self.v_sparkX = Buffer::zeros(self.v_numSparks);
        self.v_pixels = Buffer::zeros(132.0);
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
                    (if (self.v_i) < (self.v_numSparks) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_sparkX.clone();
                    let key = f64::trunc(self.v_i);
                    let val = self.pb.random(132.0);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_sparks.clone();
                    let key = f64::trunc(self.v_i);
                    let val = (((self.v_ISEM)
                        * ((1.0)
                            - ((f64::abs(
                                (((self.v_sparkX.clone()).get(f64::trunc(self.v_i)))
                                    - (self.v_midIndex)),
                            )) / (self.v_midIndex))))
                        + ({
                            let (__arg0,) = (self.v_ISER,);
                            self.pb.random(__arg0)
                        }));
                    buf.set(key, val)
                });
                if pb::truth(
                    (if ((self.v_sparkX.clone()).get(f64::trunc(self.v_i))) < ((132.0) / (2.0)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_sparks.clone();
                        let key = f64::trunc(self.v_i);
                        let val = ((buf.get(key)) * (-(1.0)));
                        buf.set(key, val)
                    });
                }
            }
        }
        let _ = (self.v_beforeRenders.clone()).set(3.0, 3.0);
        let _ = (self.v_renderers.clone()).set(3.0, 3.0);
        self.v_redv = 255.0;
        self.v_greenv = 202.0;
        self.v_bluev = 112.0;
        self.v_skip = 3.0;
        self.v_startOffset = 0.0;
        self.v_sparkle = 0.0;
        let _ = (self.v_renderers.clone()).set(4.0, 4.0);
        let _ = (self.v_beforeRenders.clone()).set(4.0, 4.0);
        let _ = (self.v_renderers.clone()).set(5.0, 5.0);
        let _ = (self.v_beforeRenders.clone()).set(5.0, 5.0);
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSkip(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderStartOffset(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l193_delta: f64) -> f64 {
        let mut v_l193_m: f64 = f64::NAN;
        if pb::truth(
            ({
                let __lhs = (if (self.clock[0]) < (21.0) { 1.0 } else { 0.0 });
                if !pb::truth(__lhs) {
                    (if (self.clock[0]) >= (23.0) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
        } else {
        }
        self.v_modeTime = (({
            let (__arg0,) = ((((self.v_secondsPerMode) * (self.v_modeCount)) / (65.536)),);
            self.pb.time(__arg0)
        }) * (self.v_modeCount));
        self.v_pctIntoXfFade = max(
            ((((self.v_modeTime) % (1.0)) - ((1.0) - (self.v_xFadePct))) / (self.v_xFadePct)),
            0.0,
        );
        v_l193_m = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l193_m;
                        v_l193_m += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l193_m) < (self.v_modeCount) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = (match ((self.v_beforeRenders.clone()).get(f64::trunc(v_l193_m))) as usize {
                    0 => {
                        ({
                            let arg_0: f64 = v_l193_delta;
                            self.f_callback_1307(arg_0)
                        })
                    }
                    1 => {
                        ({
                            let arg_0: f64 = v_l193_delta;
                            self.f_callback_2365(arg_0)
                        })
                    }
                    2 => {
                        ({
                            let arg_0: f64 = v_l193_delta;
                            self.f_callback_3896(arg_0)
                        })
                    }
                    3 => {
                        ({
                            let arg_0: f64 = v_l193_delta;
                            self.f_callback_5062(arg_0)
                        })
                    }
                    4 => {
                        ({
                            let arg_0: f64 = v_l193_delta;
                            self.f_callback_8491(arg_0)
                        })
                    }
                    5 => {
                        ({
                            let arg_0: f64 = v_l193_delta;
                            self.f_callback_9034(arg_0)
                        })
                    }
                    _ => f64::NAN,
                });
            }
        }
        f64::NAN
    }
    fn f_callback_1307(&mut self, mut v_l1242_delta: f64) -> f64 {
        f64::NAN
    }
    fn f_callback_1343(
        &mut self,
        mut v_l1272_index: f64,
        mut v_l1272_x: f64,
        mut v_l1272_y: f64,
    ) -> f64 {
        self.v_rnum = ((self.pb.time(0.08)) * (4.0));
        if pb::truth((if (self.v_rnum) <= (1.0) { 1.0 } else { 0.0 })) {
            if pb::truth(
                (if (self.pb.random(1.0)) > (0.3) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_h = ((1.0) - (self.pb.random(0.015)));
            } else {
                self.v_h = ((0.0) + (self.pb.random(0.015)));
            }
        } else {
            if pb::truth((if (self.v_rnum) <= (2.0) { 1.0 } else { 0.0 })) {
                self.v_h = (((0.65) - (self.pb.random(0.03))) - (0.015));
            }
        }
        if pb::truth(
            ({
                let __lhs = (if (self.v_rnum) > (2.0) { 1.0 } else { 0.0 });
                if pb::truth(__lhs) {
                    (if (self.v_rnum) <= (3.0) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
            self.v_s = 0.0;
        } else {
            self.v_s = (if (self.pb.random(100.0)) < (90.0) {
                1.0
            } else {
                0.0
            });
        }
        self.v_v = (if (self.pb.random(1.0)) > (0.98) {
            1.0
        } else {
            0.0
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_callback_2365(&mut self, mut v_l2276_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(0.4);
        if pb::truth(
            (if (((self.v_t1) * (10.0)) % (5.0)) < (1.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_h = ((1.0) - ((self.v_t1) / (20.0)));
        } else {
            self.v_h = ((0.67) - ((self.v_t1) / (20.0)));
        }
        self.v_a = f64::sin(((self.pb.time(0.1)) * (TAU)));
        self.v_b = f64::sin(((self.pb.time(0.05)) * (TAU)));
        self.v_c = f64::sin(((self.pb.time(0.07)) * (TAU)));
        f64::NAN
    }
    fn f_callback_2705(
        &mut self,
        mut v_l2610_index: f64,
        mut v_l2610_x: f64,
        mut v_l2610_y: f64,
    ) -> f64 {
        self.v_v = pb::triangle(
            (((((3.0) * (wave(self.v_t1))) + ((self.v_a) * (v_l2610_x)))
                + ((self.v_b) * (v_l2610_y)))
                + (self.v_c)),
        );
        self.v_v = ({
            let (__x, __y): (f64, f64) = (self.v_v, 5.0);
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        });
        self.v_s = (if (self.v_v) < (0.8) { 1.0 } else { 0.0 });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_callback_3158(
        &mut self,
        mut v_l3033_index: f64,
        mut v_l3033_x: f64,
        mut v_l3033_y: f64,
    ) -> f64 {
        let mut v_l3033_s: f64 = f64::NAN;
        if pb::truth((if (v_l3033_index) == (0.0) { 1.0 } else { 0.0 })) {
            self.v_count = 0.0;
        }
        if pb::truth(
            ({
                let __lhs = (if (v_l3033_index) < (33.0) { 1.0 } else { 0.0 });
                if pb::truth(__lhs) {
                    (if (pb::round((((v_l3033_index) - (0.0)) / (4.0))))
                        == (((v_l3033_index) - (0.0)) / (4.0))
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
            let _ = ({
                let old = self.v_count;
                self.v_count += 1.0;
                old
            });
            v_l3033_s = ({
                let (__arg0,) = (self.v_sparkle,);
                self.pb.random(__arg0)
            });
            if pb::truth((if (self.v_count) == (1.0) { 1.0 } else { 0.0 })) {
                let _ = self.f_rgbConvert(255.0, 0.0, 0.0);
            } else {
                if pb::truth((if (self.v_count) == (2.0) { 1.0 } else { 0.0 })) {
                    let _ = self.f_rgbConvert(255.0, 255.0, 255.0);
                } else {
                    let _ = self.f_rgbConvert(0.0, 0.0, 255.0);
                    self.v_count = 0.0;
                }
            }
        } else {
            if pb::truth(
                ({
                    let __lhs = (if (v_l3033_index) >= (33.0) { 1.0 } else { 0.0 });
                    if pb::truth(__lhs) {
                        (if (pb::round((((v_l3033_index) - (1.0)) / (4.0))))
                            == (((v_l3033_index) - (1.0)) / (4.0))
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
                let _ = ({
                    let old = self.v_count;
                    self.v_count += 1.0;
                    old
                });
                v_l3033_s = ({
                    let (__arg0,) = (self.v_sparkle,);
                    self.pb.random(__arg0)
                });
                if pb::truth((if (self.v_count) == (1.0) { 1.0 } else { 0.0 })) {
                    let _ = self.f_rgbConvert(255.0, 0.0, 0.0);
                } else {
                    if pb::truth((if (self.v_count) == (2.0) { 1.0 } else { 0.0 })) {
                        let _ = self.f_rgbConvert(255.0, 255.0, 255.0);
                    } else {
                        let _ = self.f_rgbConvert(0.0, 0.0, 255.0);
                        self.v_count = 0.0;
                    }
                }
            } else {
                let _ = ({
                    self.pb.rgb(0.0, 0.0, 0.0);
                    f64::NAN
                });
            }
        }
        f64::NAN
    }
    fn f_callback_3896(&mut self, mut v_l3699_delta: f64) -> f64 {
        f64::NAN
    }
    fn f_callback_5062(&mut self, mut v_l4859_delta: f64) -> f64 {
        v_l4859_delta = ((v_l4859_delta) * (0.1));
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
                if !pb::truth((if (self.v_i) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pixels.clone();
                    let key = f64::trunc(self.v_i);
                    let val = ((buf.get(key)) * (min(((0.1) / (v_l4859_delta)), 0.99)));
                    buf.set(key, val)
                });
            }
        }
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
                    (if (self.v_i) < (self.v_numSparks) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if (f64::abs((self.v_sparks.clone()).get(f64::trunc(self.v_i)))) < (0.001) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_sparks.clone();
                        let key = f64::trunc(self.v_i);
                        let val = ((self.v_ISEM)
                            + ({
                                let (__arg0,) = (self.v_ISER,);
                                self.pb.random(__arg0)
                            }));
                        buf.set(key, val)
                    });
                    if pb::truth(
                        (if (self.pb.random(1.0)) > (0.5) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        let _ = ({
                            let buf = self.v_sparks.clone();
                            let key = f64::trunc(self.v_i);
                            let val = ((buf.get(key)) * (-(1.0)));
                            buf.set(key, val)
                        });
                    }
                    let _ = ({
                        let buf = self.v_sparkX.clone();
                        let key = f64::trunc(self.v_i);
                        let val = self.v_midIndex;
                        buf.set(key, val)
                    });
                }
                let _ = ({
                    let buf = self.v_sparks.clone();
                    let key = f64::trunc(self.v_i);
                    let val = ((buf.get(key))
                        - (((self.v_friction) * (v_l4859_delta))
                            * (if pb::truth(
                                (if ((self.v_sparks.clone()).get(f64::trunc(self.v_i))) > (0.0) {
                                    1.0
                                } else {
                                    0.0
                                }),
                            ) {
                                1.0
                            } else {
                                (-(1.0))
                            })));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_sparkX.clone();
                    let key = f64::trunc(self.v_i);
                    let val = ((buf.get(key))
                        + (((self.v_sparks.clone()).get(f64::trunc(self.v_i))) * (v_l4859_delta)));
                    buf.set(key, val)
                });
                if pb::truth(
                    ({
                        let __lhs =
                            (if ((self.v_sparkX.clone()).get(f64::trunc(self.v_i))) >= (132.0) {
                                1.0
                            } else {
                                0.0
                            });
                        if !pb::truth(__lhs) {
                            (if ((self.v_sparkX.clone()).get(f64::trunc(self.v_i))) < (0.0) {
                                1.0
                            } else {
                                0.0
                            })
                        } else {
                            __lhs
                        }
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_sparkX.clone();
                        let key = f64::trunc(self.v_i);
                        let val = 0.0;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_sparks.clone();
                        let key = f64::trunc(self.v_i);
                        let val = 0.0;
                        buf.set(key, val)
                    });
                }
                let _ = ({
                    let buf = self.v_pixels.clone();
                    let key = f64::trunc((self.v_sparkX.clone()).get(f64::trunc(self.v_i)));
                    let val = ((buf.get(key))
                        + (f64::abs((self.v_sparks.clone()).get(f64::trunc(self.v_i)))));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_callback_7017(
        &mut self,
        mut v_l6784_index: f64,
        mut v_l6784_x: f64,
        mut v_l6784_y: f64,
    ) -> f64 {
        self.v_v = (self.v_pixels.clone()).get(f64::trunc(((v_l6784_x) * (132.0))));
        self.v_v = ((self.v_v) * (self.v_v));
        self.v_randomColorIndex = pb::round(self.pb.random(11.0));
        if pb::truth((if (v_l6784_x) < (0.4) { 1.0 } else { 0.0 })) {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (1.0, ((2.0) - (self.v_v)), self.v_v);
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        } else {
            if pb::truth((if (v_l6784_x) < (0.6) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let (__arg0, __arg1, __arg2) = (0.0, 0.0, self.v_v);
                    self.pb.hsv(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            } else {
                let _ = ({
                    let (__arg0, __arg1, __arg2) = (0.63, ((2.0) - (self.v_v)), self.v_v);
                    self.pb.hsv(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            }
        }
        f64::NAN
    }
    fn f_callback_8060(
        &mut self,
        mut v_l7767_index: f64,
        mut v_l7767_x: f64,
        mut v_l7767_y: f64,
    ) -> f64 {
        let mut v_l7767_s: f64 = f64::NAN;
        if pb::truth(
            ({
                let __lhs = (if (v_l7767_index) < (33.0) { 1.0 } else { 0.0 });
                if pb::truth(__lhs) {
                    (if (pb::round((((v_l7767_index) - (0.0)) / (4.0))))
                        == (((v_l7767_index) - (0.0)) / (4.0))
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
            v_l7767_s = ({
                let (__arg0,) = (self.v_sparkle,);
                self.pb.random(__arg0)
            });
            let _ = self.f_rgbConvert(255.0, 202.0, 112.0);
        } else {
            if pb::truth(
                ({
                    let __lhs = (if (v_l7767_index) >= (33.0) { 1.0 } else { 0.0 });
                    if pb::truth(__lhs) {
                        (if (pb::round((((v_l7767_index) - (0.0)) / (7.0))))
                            == (((v_l7767_index) - (0.0)) / (7.0))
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
                v_l7767_s = ({
                    let (__arg0,) = (self.v_sparkle,);
                    self.pb.random(__arg0)
                });
                let _ = self.f_rgbConvert(255.0, 202.0, 112.0);
            } else {
                let _ = ({
                    self.pb.rgb(0.0, 0.0, 0.0);
                    f64::NAN
                });
            }
        }
        f64::NAN
    }
    fn f_callback_8491(&mut self, mut v_l8132_delta: f64) -> f64 {
        f64::NAN
    }
    fn f_callback_8696(
        &mut self,
        mut v_l8295_index: f64,
        mut v_l8295_x: f64,
        mut v_l8295_y: f64,
    ) -> f64 {
        self.v_red = ({
            self.v_green = ({
                self.v_blue = 0.0;
                self.v_blue
            });
            self.v_green
        });
        self.v_leadPosition = ((self.pb.time(0.08)) * (132.0));
        self.v_blue =
            (if (f64::abs((((self.v_leadPosition) - ((v_l8295_x) * (132.0))) - (0.0)))) < (1.0) {
                1.0
            } else {
                0.0
            });
        self.v_white =
            (if (f64::abs((((self.v_leadPosition) - ((v_l8295_x) * (132.0))) - (8.0)))) < (1.0) {
                1.0
            } else {
                0.0
            });
        self.v_red =
            (if (f64::abs((((self.v_leadPosition) - ((v_l8295_x) * (132.0))) - (16.0)))) < (1.0) {
                1.0
            } else {
                0.0
            });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ((self.v_red) + (self.v_white)),
                self.v_white,
                ((self.v_blue) + (self.v_white)),
            );
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_callback_9034(&mut self, mut v_l8597_delta: f64) -> f64 {
        f64::NAN
    }
    fn f_render(&mut self, mut v_l164_delta: f64) -> f64 {
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l677_i: f64, mut v_l677_x: f64, mut v_l677_y: f64) -> f64 {
        self.v_skew = (if (self.pb.random(1.0)) < (wave((((self.v_pctIntoXfFade) - (0.5)) / (2.0))))
        {
            1.0
        } else {
            0.0
        });
        self.v_thisPixelMode =
            f64::floor((((self.v_modeTime) + (self.v_skew)) % (self.v_modeCount)));
        let _ = (match ((self.v_renderers.clone()).get(f64::trunc(self.v_thisPixelMode))) as usize {
            0 => {
                ({
                    let arg_0: f64 = v_l677_i;
                    let arg_1: f64 = v_l677_x;
                    let arg_2: f64 = v_l677_y;
                    self.f_callback_1343(arg_0, arg_1, arg_2)
                })
            }
            1 => {
                ({
                    let arg_0: f64 = v_l677_i;
                    let arg_1: f64 = v_l677_x;
                    let arg_2: f64 = v_l677_y;
                    self.f_callback_2705(arg_0, arg_1, arg_2)
                })
            }
            2 => {
                ({
                    let arg_0: f64 = v_l677_i;
                    let arg_1: f64 = v_l677_x;
                    let arg_2: f64 = v_l677_y;
                    self.f_callback_3158(arg_0, arg_1, arg_2)
                })
            }
            3 => {
                ({
                    let arg_0: f64 = v_l677_i;
                    let arg_1: f64 = v_l677_x;
                    let arg_2: f64 = v_l677_y;
                    self.f_callback_7017(arg_0, arg_1, arg_2)
                })
            }
            4 => {
                ({
                    let arg_0: f64 = v_l677_i;
                    let arg_1: f64 = v_l677_x;
                    let arg_2: f64 = v_l677_y;
                    self.f_callback_8060(arg_0, arg_1, arg_2)
                })
            }
            5 => {
                ({
                    let arg_0: f64 = v_l677_i;
                    let arg_1: f64 = v_l677_x;
                    let arg_2: f64 = v_l677_y;
                    self.f_callback_8696(arg_0, arg_1, arg_2)
                })
            }
            _ => f64::NAN,
        });
        f64::NAN
    }
    fn f_rgbConvert(
        &mut self,
        mut v_l8153__r: f64,
        mut v_l8153__g: f64,
        mut v_l8153__b: f64,
    ) -> f64 {
        let _ = ({
            self.pb.rgb(
                ((v_l8153__r) / (255.0)),
                ((v_l8153__g) / (255.0)),
                ((v_l8153__b) / (255.0)),
            );
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderSkip(&mut self, mut v_l7642_c: f64) -> f64 {
        self.v_skip = pb::round(((v_l7642_c) * (11.0)));
        f64::NAN
    }
    fn f_sliderStartOffset(&mut self, mut v_l7690_s: f64) -> f64 {
        self.v_startOffset = pb::round(((v_l7690_s) * (11.0)));
        f64::NAN
    }
}
