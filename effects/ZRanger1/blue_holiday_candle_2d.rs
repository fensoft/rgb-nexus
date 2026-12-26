// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/9RaWKrtdaqsTMN8to
// Git author: ZRanger1
// Git repository: https://github.com/zranger1/PixelblazePatterns
// Git commit: 1e035748b9d72fd96a6189e289fc995a9adb5d15
// Source: https://github.com/zranger1/PixelblazePatterns/blob/1e035748b9d72fd96a6189e289fc995a9adb5d15/2D_and_3D/blue-holiday-candle2d.js
// Source SHA-256: 02064e18b527b8ec616367a294f76d01ea91275e704b518a34ab01df76fda19b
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
    id: "pixelblaze:02064e18b527b8ec616367a294f76d01ea91275e704b518a34ab01df76fda19b",
    name: "Blue Holiday Candle 2D",
    source: "Pixelblaze",
    sha256: Some("a65e74effbe0940f3def61ad7b7e5ec3c8fe00f579fdd78fbf200cc556b7d9dc"),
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
    v_ak: f64,
    v_b: f64,
    v_d: f64,
    v_f: f64,
    v_g: f64,
    v_h: f64,
    v_i: f64,
    v_livecount: f64,
    v_numTwinklers: f64,
    v_r: f64,
    v_s: f64,
    v_secondcolor: f64,
    v_t1: f64,
    v_t2: f64,
    v_tIndex: Buffer,
    v_tPos: f64,
    v_timebase: f64,
    v_timer: f64,
    v_twinkleIncrement: Buffer,
    v_twinkleSpeed: f64,
    v_twinkleState: Buffer,
    v_twinklers: Buffer,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_ak = f64::NAN;
        self.v_b = f64::NAN;
        self.v_d = f64::NAN;
        self.v_f = f64::NAN;
        self.v_g = f64::NAN;
        self.v_h = f64::NAN;
        self.v_i = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_numTwinklers = f64::NAN;
        self.v_r = f64::NAN;
        self.v_s = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_tPos = f64::NAN;
        self.v_timebase = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_twinkleSpeed = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_numTwinklers = 3.0;
        self.v_twinkleSpeed = 0.01;
        self.v_tIndex = Buffer::zeros(self.v_numTwinklers);
        self.v_tPos = 0.0;
        self.v_twinklers = Buffer::zeros(self.v_numTwinklers);
        self.v_twinkleState = Buffer::zeros(self.v_numTwinklers);
        self.v_twinkleIncrement = Buffer::zeros(self.v_numTwinklers);
        let _ = ({
            self.pb.translate((-(0.5)), (-(0.5)));
            f64::NAN
        });
        let _ = ({
            self.pb.scale(1.0, (-(1.0)));
            f64::NAN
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
    fn f_beforeRender(&mut self, mut v_l630_delta: f64) -> f64 {
        self.v_timebase = (((self.v_timebase) + ((v_l630_delta) / (1000.0))) % (3600.0));
        self.v_t1 = ((-(0.875))
            + (((wave(self.pb.time(0.06))) + ((wave(self.pb.time(0.03))) / (2.0)))
                + ((wave(self.pb.time(0.015))) / (4.0))));
        self.v_t2 = ((self.v_timebase) * (2.0));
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
                    (if (self.v_i) < (self.v_numTwinklers) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if ((self.v_twinkleState.clone()).get(self.v_i)) <= (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_twinklers.clone();
                        let key = self.v_i;
                        let val = f64::floor(self.pb.random(132.0));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_twinkleIncrement.clone();
                        let key = self.v_i;
                        let val = ((0.0075) + ((self.v_twinkleSpeed) * (self.pb.random(1.0))));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_twinkleState.clone();
                        let key = self.v_i;
                        let val = 1.0;
                        buf.set(key, val)
                    });
                } else {
                    let _ = ({
                        let buf = self.v_twinkleState.clone();
                        let key = self.v_i;
                        let val =
                            ((buf.get(key)) - ((self.v_twinkleIncrement.clone()).get(self.v_i)));
                        buf.set(key, val)
                    });
                }
                let _ = ({
                    let buf = self.v_tIndex.clone();
                    let key = self.v_i;
                    let val = self.v_i;
                    buf.set(key, val)
                });
            }
        }
        let _ = ({
            let items = self.v_tIndex.clone();
            items.sort_by(|left, right| {
                ({
                    let arg_0: f64 = left;
                    let arg_1: f64 = right;
                    self.f_sortIndex(arg_0, arg_1)
                })
            });
            f64::NAN
        });
        self.v_ak = self.v_tPos;
        self.v_tPos = 0.0;
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l1348_index: f64,
        mut v_l1348_x: f64,
        mut v_l1348_y: f64,
    ) -> f64 {
        self.v_f = max(
            0.0,
            ((-((f64::abs(v_l1348_x)) - (0.425)))
                * (if (v_l1348_y) < (-(0.4)) { 1.0 } else { 0.0 })),
        );
        v_l1348_x = ((v_l1348_x) * (1.75));
        v_l1348_x = ((v_l1348_x)
            + ((((-(0.5)) + (wave((((6.0) * (v_l1348_y)) * (self.v_t1)))))
                * ((v_l1348_y) + (0.5)))
                * (0.175)));
        self.v_d = (((hypot(v_l1348_x, v_l1348_y)) - (0.1)) + ((v_l1348_y) / (3.0)));
        self.v_s = ((1.0) - (pb::clamp(((self.v_d) / (0.15)), 0.0, 1.0)));
        self.v_s = ((self.v_s)
            + ((self.v_s)
                * ((-(0.5))
                    + ((0.5)
                        * (pb::triangle(
                            (((self.v_t2) + ((v_l1348_x) * (5.0))) + ((v_l1348_y) * (11.0))),
                        ))))));
        self.v_d = f64::abs(((hypot(v_l1348_x, v_l1348_y)) - (0.33)));
        self.v_h = ((1.0) - (pb::smoothstep(0.0, 0.15, self.v_d)));
        self.v_r = (((self.v_s) * (0.2)) + ((self.v_h) * (0.9)));
        self.v_g =
            (((self.v_s) * (0.3)) + (((self.v_h) * (0.4)) * ((1.0) - ((2.0) * (v_l1348_y)))));
        self.v_b = ((self.v_s) + (self.v_f));
        if pb::truth(
            (if (((self.v_r) + (self.v_g)) + (self.v_b)) > (0.05) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (self.v_r, self.v_g, self.v_b);
                self.pb.rgb(__arg0, __arg1, __arg2);
                f64::NAN
            });
        } else {
            if pb::truth(
                ({
                    let __lhs = (if (self.v_tPos) < (self.v_numTwinklers) {
                        1.0
                    } else {
                        0.0
                    });
                    if pb::truth(__lhs) {
                        (if (v_l1348_index)
                            == ((self.v_twinklers.clone())
                                .get((self.v_tIndex.clone()).get(self.v_tPos)))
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
                    let (__arg0, __arg1, __arg2) = (
                        0.025,
                        0.15,
                        ((0.75)
                            * (wave(
                                ((-(0.25))
                                    + ((self.v_twinkleState.clone())
                                        .get((self.v_tIndex.clone()).get(self.v_tPos)))),
                            ))),
                    );
                    self.pb.hsv(__arg0, __arg1, __arg2);
                    f64::NAN
                });
                let _ = ({
                    let old = self.v_tPos;
                    self.v_tPos += 1.0;
                    old
                });
                return f64::NAN;
            }
            let _ = ({
                self.pb.hsv(0.75, 1.0, 0.02);
                f64::NAN
            });
        }
        f64::NAN
    }
    fn f_sortIndex(&mut self, mut v_l547_v1: f64, mut v_l547_v2: f64) -> f64 {
        return (if pb::truth(
            (if ((self.v_twinklers.clone()).get(v_l547_v1))
                < ((self.v_twinklers.clone()).get(v_l547_v2))
            {
                1.0
            } else {
                0.0
            }),
        ) {
            (-(1.0))
        } else {
            0.0
        });
        f64::NAN
    }
}
