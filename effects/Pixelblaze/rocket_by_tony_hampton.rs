// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/v6ndPCnzTtKL3SkLD
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 501dde5f35b21966d57acb28c04a1ea8a0d1a9ae3570322d33724ee4c868e026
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
    id: "pixelblaze:501dde5f35b21966d57acb28c04a1ea8a0d1a9ae3570322d33724ee4c868e026",
    name: "Rocket by Tony Hampton",
    source: "Pixelblaze",
    sha256: Some("501dde5f35b21966d57acb28c04a1ea8a0d1a9ae3570322d33724ee4c868e026"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Flight Time", "number", 0, 100, 50),
        Parameter::new("pb1", "Rocket Size", "number", 0, 100, 50),
        Parameter::new("pb2", "Boost Delay", "number", 0, 100, 50),
        Parameter::new("pb3", "Boost Multiplier", "number", 0, 100, 50),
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
    v_ISEM: f64,
    v_ISER: f64,
    v_baseAccel: f64,
    v_boostDelay: f64,
    v_boostMultiplier: f64,
    v_effectiveSparks: f64,
    v_elapsedTime: f64,
    v_exhaustHue: f64,
    v_exhaustSat: f64,
    v_exhaustVal: f64,
    v_flightTime: f64,
    v_friction: f64,
    v_i: f64,
    v_j: f64,
    v_k: f64,
    v_maxSparks: f64,
    v_multiColor: f64,
    v_pixelsB: Buffer,
    v_pixelsG: Buffer,
    v_pixelsR: Buffer,
    v_rocketHue: f64,
    v_rocketPos: f64,
    v_rocketSat: f64,
    v_rocketSize: f64,
    v_rocketVal: f64,
    v_rocketVel: f64,
    v_sparkHue: Buffer,
    v_sparkX: Buffer,
    v_sparks: Buffer,
    v_tempRgb: Buffer,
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
        self.v_baseAccel = f64::NAN;
        self.v_boostDelay = f64::NAN;
        self.v_boostMultiplier = f64::NAN;
        self.v_effectiveSparks = f64::NAN;
        self.v_elapsedTime = f64::NAN;
        self.v_exhaustHue = f64::NAN;
        self.v_exhaustSat = f64::NAN;
        self.v_exhaustVal = f64::NAN;
        self.v_flightTime = f64::NAN;
        self.v_friction = f64::NAN;
        self.v_i = f64::NAN;
        self.v_j = f64::NAN;
        self.v_k = f64::NAN;
        self.v_maxSparks = f64::NAN;
        self.v_multiColor = f64::NAN;
        self.v_rocketHue = f64::NAN;
        self.v_rocketPos = f64::NAN;
        self.v_rocketSat = f64::NAN;
        self.v_rocketSize = f64::NAN;
        self.v_rocketVal = f64::NAN;
        self.v_rocketVel = f64::NAN;
        self.v_maxSparks = f64::floor(((132.0) / (6.0)));
        self.v_ISEM = 1.0;
        self.v_ISER = ((0.4) * (self.v_ISEM));
        self.v_friction = ((0.9) / (132.0));
        self.v_sparks = Buffer::zeros(self.v_maxSparks);
        self.v_sparkX = Buffer::zeros(self.v_maxSparks);
        self.v_sparkHue = Buffer::zeros(self.v_maxSparks);
        self.v_pixelsR = Buffer::zeros(132.0);
        self.v_pixelsG = Buffer::zeros(132.0);
        self.v_pixelsB = Buffer::zeros(132.0);
        self.v_flightTime = 5.0;
        self.v_rocketSize = 5.0;
        self.v_boostDelay = 1.0;
        self.v_boostMultiplier = 2.0;
        self.v_exhaustHue = 0.02;
        self.v_exhaustSat = 1.0;
        self.v_exhaustVal = 1.0;
        self.v_rocketHue = 0.0;
        self.v_rocketSat = 0.0;
        self.v_rocketVal = 1.0;
        self.v_multiColor = 0.0;
        self.v_rocketPos = 0.0;
        self.v_rocketVel = 0.0;
        self.v_baseAccel = 0.0;
        self.v_elapsedTime = 0.0;
        self.v_effectiveSparks = 0.0;
        self.v_tempRgb = Buffer::zeros(3.0);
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
                    (if (self.v_i) < (self.v_maxSparks) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_sparkX.clone();
                    let key = self.v_i;
                    let val = self.pb.random(132.0);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_sparks.clone();
                    let key = self.v_i;
                    let val = (((self.v_ISEM)
                        * ((1.0) - (((self.v_sparkX.clone()).get(self.v_i)) / (132.0))))
                        + ({
                            let (__arg0,) = (self.v_ISER,);
                            self.pb.random(__arg0)
                        }));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_sparkHue.clone();
                    let key = self.v_i;
                    let val = self.pb.random(1.0);
                    buf.set(key, val)
                });
            }
        }
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderFlightTime(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderRocketSize(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderBoostDelay(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderBoostMultiplier(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l3371_delta: f64) -> f64 {
        let mut v_l3371_bodyIdx: f64 = f64::NAN;
        let mut v_l3371_burstIdx: f64 = f64::NAN;
        let mut v_l3371_contribV: f64 = f64::NAN;
        let mut v_l3371_coolFactor: f64 = f64::NAN;
        let mut v_l3371_currentAccel: f64 = f64::NAN;
        let mut v_l3371_dt: f64 = f64::NAN;
        let mut v_l3371_h: f64 = f64::NAN;
        let mut v_l3371_s: f64 = f64::NAN;
        let mut v_l3371_sparkIdx: f64 = f64::NAN;
        let mut v_l3371_v: f64 = f64::NAN;
        v_l3371_dt = ((v_l3371_delta) / (1000.0));
        v_l3371_delta = ((v_l3371_delta) * (0.1));
        v_l3371_coolFactor = min(((0.1) / (v_l3371_delta)), 0.99);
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
                    let buf = self.v_pixelsR.clone();
                    let key = self.v_i;
                    let val = ((buf.get(key)) * (v_l3371_coolFactor));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_pixelsG.clone();
                    let key = self.v_i;
                    let val = ((buf.get(key)) * (v_l3371_coolFactor));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_pixelsB.clone();
                    let key = self.v_i;
                    let val = ((buf.get(key)) * (v_l3371_coolFactor));
                    buf.set(key, val)
                });
            }
        }
        self.v_elapsedTime = ((self.v_elapsedTime) + (v_l3371_dt));
        self.v_baseAccel = (((2.0) * (132.0)) / ((self.v_flightTime) * (self.v_flightTime)));
        v_l3371_currentAccel = ((self.v_baseAccel)
            * (if pb::truth(
                (if (self.v_elapsedTime) > (self.v_boostDelay) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_boostMultiplier
            } else {
                1.0
            }));
        self.v_rocketVel = ((self.v_rocketVel) + ((v_l3371_currentAccel) * (v_l3371_dt)));
        self.v_rocketPos = ((self.v_rocketPos) + ((self.v_rocketVel) * (v_l3371_dt)));
        if pb::truth(
            (if (self.v_rocketPos) >= (132.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_rocketPos = 0.0;
            self.v_rocketVel = 0.0;
            self.v_elapsedTime = 0.0;
        }
        self.v_effectiveSparks = f64::floor(((self.v_maxSparks) * ((self.v_rocketSize) / (20.0))));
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
                    (if (self.v_i) < (self.v_effectiveSparks) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if ((self.v_sparks.clone()).get(self.v_i)) <= (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    if pb::truth(
                        ({
                            let __lhs = (if ((self.v_sparks.clone()).get(self.v_i)) <= (0.0) {
                                1.0
                            } else {
                                0.0
                            });
                            if pb::truth(__lhs) {
                                (if ((self.v_sparks.clone()).get(self.v_i)) > (-(0.1)) {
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
                            self.v_k = 0.0;
                            self.v_k
                        });
                        {
                            let mut initial = true;
                            while self.fuel > 0 {
                                self.fuel -= 1;
                                if !initial {
                                    let _ = ({
                                        let old = self.v_k;
                                        self.v_k += 1.0;
                                        old
                                    });
                                }
                                initial = false;
                                if !pb::truth((if (self.v_k) < (3.0) { 1.0 } else { 0.0 })) {
                                    break;
                                }
                                v_l3371_burstIdx =
                                    (((self.v_i) + (self.v_k)) % (self.v_effectiveSparks));
                                let _ = ({
                                    let buf = self.v_sparks.clone();
                                    let key = v_l3371_burstIdx;
                                    let val = ((0.2) + (self.pb.random(0.3)));
                                    buf.set(key, val)
                                });
                                let _ = ({
                                    let buf = self.v_sparkX.clone();
                                    let key = v_l3371_burstIdx;
                                    let val = ((((self.v_sparkX.clone()).get(self.v_i))
                                        + (self.pb.random(2.0)))
                                        - (1.0));
                                    buf.set(key, val)
                                });
                                let _ = ({
                                    let buf = self.v_sparkHue.clone();
                                    let key = v_l3371_burstIdx;
                                    let val = self.pb.random(1.0);
                                    buf.set(key, val)
                                });
                            }
                        }
                    }
                    let _ = ({
                        let buf = self.v_sparks.clone();
                        let key = self.v_i;
                        let val = ((self.v_ISEM)
                            + ({
                                let (__arg0,) = (self.v_ISER,);
                                self.pb.random(__arg0)
                            }));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_sparkX.clone();
                        let key = self.v_i;
                        let val = self.v_rocketPos;
                        buf.set(key, val)
                    });
                    if pb::truth(self.v_multiColor) {
                        let _ = ({
                            let buf = self.v_sparkHue.clone();
                            let key = self.v_i;
                            let val = self.pb.random(1.0);
                            buf.set(key, val)
                        });
                    }
                }
                let _ = ({
                    let buf = self.v_sparks.clone();
                    let key = self.v_i;
                    let val = ((buf.get(key)) - ((self.v_friction) * (v_l3371_delta)));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_sparks.clone();
                    let key = self.v_i;
                    let val = max((self.v_sparks.clone()).get(self.v_i), 0.0);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_sparkX.clone();
                    let key = self.v_i;
                    let val = ((buf.get(key))
                        - ((((self.v_sparks.clone()).get(self.v_i))
                            * ((self.v_sparks.clone()).get(self.v_i)))
                            * (v_l3371_delta)));
                    buf.set(key, val)
                });
                if pb::truth(
                    ({
                        let __lhs = (if ((self.v_sparkX.clone()).get(self.v_i)) < (0.0) {
                            1.0
                        } else {
                            0.0
                        });
                        if !pb::truth(__lhs) {
                            (if ((self.v_sparkX.clone()).get(self.v_i)) >= (132.0) {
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
                        let key = self.v_i;
                        let val = self.v_rocketPos;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_sparks.clone();
                        let key = self.v_i;
                        let val = 0.0;
                        buf.set(key, val)
                    });
                }
                v_l3371_sparkIdx = f64::floor((self.v_sparkX.clone()).get(self.v_i));
                if pb::truth(
                    ({
                        let __lhs = (if (v_l3371_sparkIdx) >= (0.0) {
                            1.0
                        } else {
                            0.0
                        });
                        if pb::truth(__lhs) {
                            (if (v_l3371_sparkIdx) < (132.0) {
                                1.0
                            } else {
                                0.0
                            })
                        } else {
                            __lhs
                        }
                    }),
                ) {
                    v_l3371_contribV = (self.v_sparks.clone()).get(self.v_i);
                    v_l3371_contribV = ((v_l3371_contribV) * (v_l3371_contribV));
                    v_l3371_h = (if pb::truth(self.v_multiColor) {
                        (self.v_sparkHue.clone()).get(self.v_i)
                    } else {
                        self.v_exhaustHue
                    });
                    if pb::truth((if (v_l3371_contribV) < (0.5) { 1.0 } else { 0.0 })) {
                        v_l3371_h = ((v_l3371_h) + ((0.1) + (self.pb.random(0.2))));
                    }
                    v_l3371_s = max(
                        0.0,
                        min(1.0, ((self.v_exhaustSat) * ((1.1) - (v_l3371_contribV)))),
                    );
                    v_l3371_v = max(0.0, min(1.0, ((v_l3371_contribV) * (self.v_exhaustVal))));
                    let _ = ({
                        let arg_0: f64 = v_l3371_h;
                        let arg_1: f64 = v_l3371_s;
                        let arg_2: f64 = v_l3371_v;
                        self.f_hsvToRgb(arg_0, arg_1, arg_2)
                    });
                    let _ = ({
                        let buf = self.v_pixelsR.clone();
                        let key = v_l3371_sparkIdx;
                        let val = ((buf.get(key)) + ((self.v_tempRgb.clone()).get(0.0)));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_pixelsG.clone();
                        let key = v_l3371_sparkIdx;
                        let val = ((buf.get(key)) + ((self.v_tempRgb.clone()).get(1.0)));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_pixelsB.clone();
                        let key = v_l3371_sparkIdx;
                        let val = ((buf.get(key)) + ((self.v_tempRgb.clone()).get(2.0)));
                        buf.set(key, val)
                    });
                }
            }
        }
        let _ = ({
            self.v_j = 0.0;
            self.v_j
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_j;
                        self.v_j += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_j) < (self.v_rocketSize) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l3371_bodyIdx = f64::floor(((self.v_rocketPos) + (self.v_j)));
                if pb::truth(
                    ({
                        let __lhs = (if (v_l3371_bodyIdx) >= (0.0) { 1.0 } else { 0.0 });
                        if pb::truth(__lhs) {
                            (if (v_l3371_bodyIdx) < (132.0) {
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
                        let arg_0: f64 = self.v_rocketHue;
                        let arg_1: f64 = self.v_rocketSat;
                        let arg_2: f64 = self.v_rocketVal;
                        self.f_hsvToRgb(arg_0, arg_1, arg_2)
                    });
                    let _ = ({
                        let buf = self.v_pixelsR.clone();
                        let key = v_l3371_bodyIdx;
                        let val = ((buf.get(key)) + ((self.v_tempRgb.clone()).get(0.0)));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_pixelsG.clone();
                        let key = v_l3371_bodyIdx;
                        let val = ((buf.get(key)) + ((self.v_tempRgb.clone()).get(1.0)));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_pixelsB.clone();
                        let key = v_l3371_bodyIdx;
                        let val = ((buf.get(key)) + ((self.v_tempRgb.clone()).get(2.0)));
                        buf.set(key, val)
                    });
                }
            }
        }
        f64::NAN
    }
    fn f_hsvPickerExhaustColor(
        &mut self,
        mut v_l1862_h: f64,
        mut v_l1862_s: f64,
        mut v_l1862_v: f64,
    ) -> f64 {
        self.v_exhaustHue = v_l1862_h;
        self.v_exhaustSat = v_l1862_s;
        self.v_exhaustVal = v_l1862_v;
        f64::NAN
    }
    fn f_hsvPickerRocketColor(
        &mut self,
        mut v_l2046_h: f64,
        mut v_l2046_s: f64,
        mut v_l2046_v: f64,
    ) -> f64 {
        self.v_rocketHue = v_l2046_h;
        self.v_rocketSat = v_l2046_s;
        self.v_rocketVal = v_l2046_v;
        f64::NAN
    }
    fn f_hsvToRgb(&mut self, mut v_l2510_h: f64, mut v_l2510_s: f64, mut v_l2510_v: f64) -> f64 {
        let mut v_l2510_f: f64 = f64::NAN;
        let mut v_l2510_i: f64 = f64::NAN;
        let mut v_l2510_p: f64 = f64::NAN;
        let mut v_l2510_q: f64 = f64::NAN;
        let mut v_l2510_t: f64 = f64::NAN;
        v_l2510_h = ((pb::modulo(v_l2510_h, 1.0)) * (6.0));
        v_l2510_i = f64::floor(v_l2510_h);
        v_l2510_f = ((v_l2510_h) - (v_l2510_i));
        v_l2510_p = ((v_l2510_v) * ((1.0) - (v_l2510_s)));
        v_l2510_q = ((v_l2510_v) * ((1.0) - ((v_l2510_f) * (v_l2510_s))));
        v_l2510_t = ((v_l2510_v) * ((1.0) - (((1.0) - (v_l2510_f)) * (v_l2510_s))));
        if pb::truth((if (v_l2510_i) == (0.0) { 1.0 } else { 0.0 })) {
            let _ = ({
                let buf = self.v_tempRgb.clone();
                let key = 0.0;
                let val = v_l2510_v;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_tempRgb.clone();
                let key = 1.0;
                let val = v_l2510_t;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_tempRgb.clone();
                let key = 2.0;
                let val = v_l2510_p;
                buf.set(key, val)
            });
        } else {
            if pb::truth((if (v_l2510_i) == (1.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let buf = self.v_tempRgb.clone();
                    let key = 0.0;
                    let val = v_l2510_q;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_tempRgb.clone();
                    let key = 1.0;
                    let val = v_l2510_v;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_tempRgb.clone();
                    let key = 2.0;
                    let val = v_l2510_p;
                    buf.set(key, val)
                });
            } else {
                if pb::truth((if (v_l2510_i) == (2.0) { 1.0 } else { 0.0 })) {
                    let _ = ({
                        let buf = self.v_tempRgb.clone();
                        let key = 0.0;
                        let val = v_l2510_p;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_tempRgb.clone();
                        let key = 1.0;
                        let val = v_l2510_v;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_tempRgb.clone();
                        let key = 2.0;
                        let val = v_l2510_t;
                        buf.set(key, val)
                    });
                } else {
                    if pb::truth((if (v_l2510_i) == (3.0) { 1.0 } else { 0.0 })) {
                        let _ = ({
                            let buf = self.v_tempRgb.clone();
                            let key = 0.0;
                            let val = v_l2510_p;
                            buf.set(key, val)
                        });
                        let _ = ({
                            let buf = self.v_tempRgb.clone();
                            let key = 1.0;
                            let val = v_l2510_q;
                            buf.set(key, val)
                        });
                        let _ = ({
                            let buf = self.v_tempRgb.clone();
                            let key = 2.0;
                            let val = v_l2510_v;
                            buf.set(key, val)
                        });
                    } else {
                        if pb::truth((if (v_l2510_i) == (4.0) { 1.0 } else { 0.0 })) {
                            let _ = ({
                                let buf = self.v_tempRgb.clone();
                                let key = 0.0;
                                let val = v_l2510_t;
                                buf.set(key, val)
                            });
                            let _ = ({
                                let buf = self.v_tempRgb.clone();
                                let key = 1.0;
                                let val = v_l2510_p;
                                buf.set(key, val)
                            });
                            let _ = ({
                                let buf = self.v_tempRgb.clone();
                                let key = 2.0;
                                let val = v_l2510_v;
                                buf.set(key, val)
                            });
                        } else {
                            let _ = ({
                                let buf = self.v_tempRgb.clone();
                                let key = 0.0;
                                let val = v_l2510_v;
                                buf.set(key, val)
                            });
                            let _ = ({
                                let buf = self.v_tempRgb.clone();
                                let key = 1.0;
                                let val = v_l2510_p;
                                buf.set(key, val)
                            });
                            let _ = ({
                                let buf = self.v_tempRgb.clone();
                                let key = 2.0;
                                let val = v_l2510_q;
                                buf.set(key, val)
                            });
                        }
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l6185_index: f64) -> f64 {
        let mut v_l6185_b: f64 = f64::NAN;
        let mut v_l6185_g: f64 = f64::NAN;
        let mut v_l6185_r: f64 = f64::NAN;
        v_l6185_r = min(1.0, (self.v_pixelsR.clone()).get(v_l6185_index));
        v_l6185_g = min(1.0, (self.v_pixelsG.clone()).get(v_l6185_index));
        v_l6185_b = min(1.0, (self.v_pixelsB.clone()).get(v_l6185_index));
        let _ = ({
            self.pb.rgb(v_l6185_r, v_l6185_g, v_l6185_b);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderBoostDelay(&mut self, mut v_l1547_v: f64) -> f64 {
        self.v_boostDelay = ((0.5) + ((v_l1547_v) * (4.5)));
        f64::NAN
    }
    fn f_sliderBoostMultiplier(&mut self, mut v_l1668_v: f64) -> f64 {
        self.v_boostMultiplier = ((1.0) + ((v_l1668_v) * (99.0)));
        f64::NAN
    }
    fn f_sliderFlightTime(&mut self, mut v_l1305_v: f64) -> f64 {
        self.v_flightTime = ((1.0) + ((v_l1305_v) * (19.0)));
        f64::NAN
    }
    fn f_sliderRocketSize(&mut self, mut v_l1423_v: f64) -> f64 {
        self.v_rocketSize = ((1.0) + (f64::floor(((v_l1423_v) * (19.0)))));
        f64::NAN
    }
    fn f_toggleMultiColor(&mut self, mut v_l2175_v: f64) -> f64 {
        self.v_multiColor = v_l2175_v;
        f64::NAN
    }
}
