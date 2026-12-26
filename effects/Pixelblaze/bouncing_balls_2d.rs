// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/k6H5xvKpbuChrEcLo
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Pattern author: ChrisNZ
// Source SHA-256: 64be23540e65800a102ad0dfe645caa8ef54b7db19d5e5b2b970a84a53d28c38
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
    id: "pixelblaze:64be23540e65800a102ad0dfe645caa8ef54b7db19d5e5b2b970a84a53d28c38",
    name: "Bouncing Balls 2D",
    source: "Pixelblaze",
    sha256: Some("a2b166d5679a7d01a73e65dcaa9ae2fe63fe0f4334c3baf93e218d175d2ed9dd"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Gravity", "number", 0, 100, 50),
        Parameter::new("pb1", "Show Rainbow", "number", 0, 100, 50),
        Parameter::new("pb2", "Randomness", "number", 0, 100, 50),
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
    v_ballHeight: Buffer,
    v_dampening: f64,
    v_debounce: f64,
    v_diff: Buffer,
    v_gravity: f64,
    v_height: f64,
    v_i: f64,
    v_impactVelocity: Buffer,
    v_impactVelocityStart: f64,
    v_livecount: f64,
    v_motionThreshold: f64,
    v_prevAccel: Buffer,
    v_rainbow: f64,
    v_randomness: f64,
    v_secondcolor: f64,
    v_startDelay: Buffer,
    v_startHeight: f64,
    v_time: f64,
    v_timeSinceLastBounce: Buffer,
    v_timer: f64,
    v_width: f64,
    v_xPixel: f64,
    v_yBall: f64,
    v_yPixel: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_dampening = f64::NAN;
        self.v_debounce = f64::NAN;
        self.v_gravity = f64::NAN;
        self.v_height = f64::NAN;
        self.v_i = f64::NAN;
        self.v_impactVelocityStart = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_motionThreshold = f64::NAN;
        self.v_rainbow = f64::NAN;
        self.v_randomness = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_startHeight = f64::NAN;
        self.v_time = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_width = f64::NAN;
        self.v_xPixel = f64::NAN;
        self.v_yBall = f64::NAN;
        self.v_yPixel = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_time = 0.0;
        self.v_width = 22.0;
        self.v_height = ((132.0) / (self.v_width));
        self.v_gravity = (-(9.81));
        self.v_motionThreshold = 0.03;
        self.v_rainbow = 1.0;
        self.v_randomness = 100.0;
        self.v_debounce = 0.0;
        self.v_prevAccel = Buffer::zeros(3.0);
        self.v_diff = Buffer::zeros(3.0);
        self.v_dampening = 0.9;
        self.v_startHeight = 1.0;
        self.v_impactVelocityStart = 0.0;
        self.v_ballHeight = Buffer::zeros(self.v_width);
        self.v_impactVelocity = Buffer::zeros(self.v_width);
        self.v_timeSinceLastBounce = Buffer::zeros(self.v_width);
        self.v_startDelay = Buffer::zeros(self.v_width);
        let _ = self.f_resetAll();
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderGravity(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderShowRainbow(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderRandomness(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l3054_delta: f64) -> f64 {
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
                if pb::truth(
                    (if ((self.v_startDelay.clone()).get(f64::trunc(self.v_i))) > (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_startDelay.clone();
                        let key = f64::trunc(self.v_i);
                        let val = ((buf.get(key)) - (v_l3054_delta));
                        buf.set(key, val)
                    });
                    continue;
                }
                let _ = ({
                    let buf = self.v_timeSinceLastBounce.clone();
                    let key = f64::trunc(self.v_i);
                    let val = ((buf.get(key)) + (v_l3054_delta));
                    buf.set(key, val)
                });
                self.v_time =
                    (((self.v_timeSinceLastBounce.clone()).get(f64::trunc(self.v_i))) / (1000.0));
                let _ = ({
                    let buf = self.v_ballHeight.clone();
                    let key = f64::trunc(self.v_i);
                    let val = (((((0.5) * (self.v_gravity)) * (self.v_time)) * (self.v_time))
                        + (((self.v_impactVelocity.clone()).get(f64::trunc(self.v_i)))
                            * (self.v_time)));
                    buf.set(key, val)
                });
                if pb::truth(
                    (if ((self.v_ballHeight.clone()).get(f64::trunc(self.v_i))) < (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_ballHeight.clone();
                        let key = f64::trunc(self.v_i);
                        let val = 0.0;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_impactVelocity.clone();
                        let key = f64::trunc(self.v_i);
                        let val = ((buf.get(key)) * (self.v_dampening));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_timeSinceLastBounce.clone();
                        let key = f64::trunc(self.v_i);
                        let val = 0.0;
                        buf.set(key, val)
                    });
                    if pb::truth(
                        (if ((self.v_impactVelocity.clone()).get(f64::trunc(self.v_i))) < (1.0) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        let _ = ({
                            let arg_0: f64 = self.v_i;
                            self.f_init(arg_0)
                        });
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_init(&mut self, mut v_l2843_i: f64) -> f64 {
        let _ = ({
            let buf = self.v_ballHeight.clone();
            let key = f64::trunc(v_l2843_i);
            let val = 0.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_impactVelocity.clone();
            let key = f64::trunc(v_l2843_i);
            let val = self.v_impactVelocityStart;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_timeSinceLastBounce.clone();
            let key = f64::trunc(v_l2843_i);
            let val = 0.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_startDelay.clone();
            let key = f64::trunc(v_l2843_i);
            let val = ({
                let (__arg0,) = (self.v_randomness,);
                self.pb.random(__arg0)
            });
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_initGravity(&mut self) -> f64 {
        self.v_impactVelocityStart =
            f64::sqrt((((-(2.0)) * (self.v_gravity)) * (self.v_startHeight)));
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l3996_index: f64,
        mut v_l3996_x: f64,
        mut v_l3996_y: f64,
    ) -> f64 {
        self.v_xPixel = f64::floor(((v_l3996_x) * (self.v_width)));
        self.v_yPixel = (((self.v_height) - (1.0)) - (f64::floor(((v_l3996_y) * (self.v_height)))));
        self.v_yBall = f64::floor(
            (((self.v_ballHeight.clone()).get(f64::trunc(self.v_xPixel))) * (self.v_height)),
        );
        if pb::truth(
            (if (self.v_yPixel) == (self.v_yBall) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                self.pb.rgb(1.0, 1.0, 1.0);
                f64::NAN
            });
        } else {
            if pb::truth(
                ({
                    let __lhs = self.v_rainbow;
                    if pb::truth(__lhs) {
                        (if (self.v_yPixel) < (self.v_yBall) {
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
                    let (__arg0, __arg1, __arg2) = (
                        ((((self.v_yBall) - (self.v_yPixel)) / (self.v_height))
                            + (wave(v_l3996_x))),
                        1.0,
                        1.0,
                    );
                    self.pb.hsv(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            }
        }
        f64::NAN
    }
    fn f_resetAll(&mut self) -> f64 {
        let _ = self.f_initGravity();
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
                    let arg_0: f64 = self.v_i;
                    self.f_init(arg_0)
                });
            }
        }
        f64::NAN
    }
    fn f_sliderGravity(&mut self, mut v_l1269_v: f64) -> f64 {
        self.v_gravity = (((-(v_l1269_v)) * (29.0)) - (1.0));
        let _ = self.f_resetAll();
        f64::NAN
    }
    fn f_sliderMotionSensitivity(&mut self, mut v_l1431_v: f64) -> f64 {
        self.v_motionThreshold = ((((v_l1431_v) * (v_l1431_v)) * (0.07055)) + (0.0195));
        f64::NAN
    }
    fn f_sliderRandomness(&mut self, mut v_l1680_v: f64) -> f64 {
        self.v_randomness = (((v_l1680_v) * (v_l1680_v)) * (500.0));
        f64::NAN
    }
    fn f_sliderShowRainbow(&mut self, mut v_l1602_v: f64) -> f64 {
        self.v_rainbow = (if (v_l1602_v) >= (0.5) { 1.0 } else { 0.0 });
        f64::NAN
    }
}
