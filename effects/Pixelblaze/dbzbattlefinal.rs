// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/6Y2XsvEn2Qn62hjJT
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: b57b443b8df22d804eae922d988947911a7f852e3229b3783c48366038362422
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
    id: "pixelblaze:b57b443b8df22d804eae922d988947911a7f852e3229b3783c48366038362422",
    name: "DBZBattleFinal",
    source: "Pixelblaze",
    sha256: Some("b57b443b8df22d804eae922d988947911a7f852e3229b3783c48366038362422"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Speed", "number", 0, 100, 50),
        Parameter::new("pb1", "Scale", "number", 0, 100, 50),
        Parameter::new("pb2", "Saiyan Color", "number", 0, 100, 50),
        Parameter::new("pb3", "Rival Color", "number", 0, 100, 50),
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
    v_HUE1: f64,
    v_HUE2: f64,
    v_MAX_RINGS: f64,
    v_PI: f64,
    v_RING_DUR: f64,
    v_RING_SPEED: f64,
    v_SCALE: f64,
    v_SPEED: f64,
    v_clashCount: f64,
    v_clashesBeforeFire: f64,
    v_f1AggrTimer: f64,
    v_f1Intent: f64,
    v_f1OscAmp: f64,
    v_f1OscFreq: f64,
    v_f1ReadyToFire: f64,
    v_f1VX: f64,
    v_f1VY: f64,
    v_f1X: f64,
    v_f1Y: f64,
    v_f2AggrTimer: f64,
    v_f2Intent: f64,
    v_f2OscAmp: f64,
    v_f2OscFreq: f64,
    v_f2OscPhase: f64,
    v_f2ReadyToFire: f64,
    v_f2VX: f64,
    v_f2VY: f64,
    v_f2X: f64,
    v_f2Y: f64,
    v_finalePhase: f64,
    v_finaleTimer: f64,
    v_i: f64,
    v_proj1Active: f64,
    v_proj1X: f64,
    v_proj1Y: f64,
    v_proj2Active: f64,
    v_proj2X: f64,
    v_proj2Y: f64,
    v_ringAge: Buffer,
    v_ringX: Buffer,
    v_ringY: Buffer,
    v_totalTime: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_HUE1 = f64::NAN;
        self.v_HUE2 = f64::NAN;
        self.v_MAX_RINGS = f64::NAN;
        self.v_PI = f64::NAN;
        self.v_RING_DUR = f64::NAN;
        self.v_RING_SPEED = f64::NAN;
        self.v_SCALE = f64::NAN;
        self.v_SPEED = f64::NAN;
        self.v_clashCount = f64::NAN;
        self.v_clashesBeforeFire = f64::NAN;
        self.v_f1AggrTimer = f64::NAN;
        self.v_f1Intent = f64::NAN;
        self.v_f1OscAmp = f64::NAN;
        self.v_f1OscFreq = f64::NAN;
        self.v_f1ReadyToFire = f64::NAN;
        self.v_f1VX = f64::NAN;
        self.v_f1VY = f64::NAN;
        self.v_f1X = f64::NAN;
        self.v_f1Y = f64::NAN;
        self.v_f2AggrTimer = f64::NAN;
        self.v_f2Intent = f64::NAN;
        self.v_f2OscAmp = f64::NAN;
        self.v_f2OscFreq = f64::NAN;
        self.v_f2OscPhase = f64::NAN;
        self.v_f2ReadyToFire = f64::NAN;
        self.v_f2VX = f64::NAN;
        self.v_f2VY = f64::NAN;
        self.v_f2X = f64::NAN;
        self.v_f2Y = f64::NAN;
        self.v_finalePhase = f64::NAN;
        self.v_finaleTimer = f64::NAN;
        self.v_i = f64::NAN;
        self.v_proj1Active = f64::NAN;
        self.v_proj1X = f64::NAN;
        self.v_proj1Y = f64::NAN;
        self.v_proj2Active = f64::NAN;
        self.v_proj2X = f64::NAN;
        self.v_proj2Y = f64::NAN;
        self.v_totalTime = f64::NAN;
        self.v_PI = 3.14159;
        self.v_f1X = 0.08;
        self.v_f1Y = 0.5;
        self.v_f1VX = 0.0;
        self.v_f1VY = 0.0;
        self.v_f2X = 0.92;
        self.v_f2Y = 0.5;
        self.v_f2VX = 0.0;
        self.v_f2VY = 0.0;
        self.v_proj1Active = 0.0;
        self.v_proj1X = 0.0;
        self.v_proj1Y = 0.0;
        self.v_proj2Active = 0.0;
        self.v_proj2X = 0.0;
        self.v_proj2Y = 0.0;
        self.v_MAX_RINGS = 8.0;
        self.v_ringX = Buffer::zeros(self.v_MAX_RINGS);
        self.v_ringY = Buffer::zeros(self.v_MAX_RINGS);
        self.v_ringAge = Buffer::zeros(self.v_MAX_RINGS);
        self.v_i = 0.0;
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
                    (if (self.v_i) < (self.v_MAX_RINGS) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_ringAge.clone();
                    let key = self.v_i;
                    let val = 99.0;
                    buf.set(key, val)
                });
            }
        }
        self.v_RING_DUR = 1.2;
        self.v_RING_SPEED = 0.55;
        self.v_SPEED = 0.4;
        self.v_SCALE = 1.0;
        self.v_HUE1 = 0.12;
        self.v_HUE2 = 0.78;
        self.v_f1Intent = 0.0;
        self.v_f2Intent = 0.0;
        self.v_f1AggrTimer = 0.0;
        self.v_f2AggrTimer = 0.0;
        self.v_f1ReadyToFire = 0.0;
        self.v_f2ReadyToFire = 0.0;
        self.v_f1OscFreq = 12.0;
        self.v_f2OscFreq = 14.0;
        self.v_f1OscAmp = 0.02;
        self.v_f2OscAmp = 0.02;
        self.v_f2OscPhase = self.v_PI;
        self.v_clashCount = 0.0;
        self.v_clashesBeforeFire = 2.0;
        self.v_finalePhase = 0.0;
        self.v_finaleTimer = 0.0;
        self.v_totalTime = 0.0;
        let _ = self.f_resumeBattle();
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderScale(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderSaiyanColor(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderRivalColor(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l2684_delta: f64) -> f64 {
        let mut v_l2684_clashPower: f64 = f64::NAN;
        let mut v_l2684_cx: f64 = f64::NAN;
        let mut v_l2684_cy: f64 = f64::NAN;
        let mut v_l2684_dt: f64 = f64::NAN;
        let mut v_l2684_f1TargetVX: f64 = f64::NAN;
        let mut v_l2684_f2TargetVX: f64 = f64::NAN;
        let mut v_l2684_i: f64 = f64::NAN;
        let mut v_l2684_pSpeed: f64 = f64::NAN;
        let mut v_l2684_pSpeed2: f64 = f64::NAN;
        v_l2684_dt = ((v_l2684_delta) / (1000.0));
        self.v_totalTime = ((self.v_totalTime) + (v_l2684_dt));
        v_l2684_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2684_i;
                        v_l2684_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2684_i) < (self.v_MAX_RINGS) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if ((self.v_ringAge.clone()).get(v_l2684_i)) < (99.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_ringAge.clone();
                        let key = v_l2684_i;
                        let val = ((buf.get(key)) + (v_l2684_dt));
                        buf.set(key, val)
                    });
                }
            }
        }
        if pb::truth(
            (if (self.v_finalePhase) == (1.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l2684_pSpeed = ((self.v_SPEED) * (6.0));
            if pb::truth(self.v_proj1Active) {
                self.v_proj1X = ((self.v_proj1X) + ((v_l2684_pSpeed) * (v_l2684_dt)));
                if pb::truth(
                    ({
                        let __lhs = (if (f64::abs(((self.v_proj1X) - (self.v_f2X))))
                            < ((0.05) * (self.v_SCALE))
                        {
                            1.0
                        } else {
                            0.0
                        });
                        if pb::truth(__lhs) {
                            (if (f64::abs(((self.v_proj1Y) - (self.v_f2Y)))) < (0.08) {
                                1.0
                            } else {
                                0.0
                            })
                        } else {
                            __lhs
                        }
                    }),
                ) {
                    self.v_proj1Active = 0.0;
                    let _ = ({
                        let arg_0: f64 = self.v_f2X;
                        let arg_1: f64 = self.v_f2Y;
                        self.f_spawnRing(arg_0, arg_1)
                    });
                    self.v_f2VX = ((self.v_SPEED) * ((2.0) + (self.pb.random(1.5))));
                    self.v_f2VY = ((((self.pb.random(1.0)) - (0.5)) * (self.v_SPEED)) * (2.0));
                }
                if pb::truth((if (self.v_proj1X) > (1.1) { 1.0 } else { 0.0 })) {
                    self.v_proj1Active = 0.0;
                }
            }
            if pb::truth(self.v_proj2Active) {
                self.v_proj2X = ((self.v_proj2X) - ((v_l2684_pSpeed) * (v_l2684_dt)));
                if pb::truth(
                    ({
                        let __lhs = (if (f64::abs(((self.v_proj2X) - (self.v_f1X))))
                            < ((0.05) * (self.v_SCALE))
                        {
                            1.0
                        } else {
                            0.0
                        });
                        if pb::truth(__lhs) {
                            (if (f64::abs(((self.v_proj2Y) - (self.v_f1Y)))) < (0.08) {
                                1.0
                            } else {
                                0.0
                            })
                        } else {
                            __lhs
                        }
                    }),
                ) {
                    self.v_proj2Active = 0.0;
                    let _ = ({
                        let arg_0: f64 = self.v_f1X;
                        let arg_1: f64 = self.v_f1Y;
                        self.f_spawnRing(arg_0, arg_1)
                    });
                    self.v_f1VX = ((-(self.v_SPEED)) * ((2.0) + (self.pb.random(1.5))));
                    self.v_f1VY = ((((self.pb.random(1.0)) - (0.5)) * (self.v_SPEED)) * (2.0));
                }
                if pb::truth((if (self.v_proj2X) < (-(0.1)) { 1.0 } else { 0.0 })) {
                    self.v_proj2Active = 0.0;
                }
            }
            self.v_f1X = ((self.v_f1X) + ((self.v_f1VX) * (v_l2684_dt)));
            self.v_f1VX = ((self.v_f1VX) * (0.85));
            self.v_f2X = ((self.v_f2X) + ((self.v_f2VX) * (v_l2684_dt)));
            self.v_f2VX = ((self.v_f2VX) * (0.85));
            self.v_f1Y = ((self.v_f1Y) + ((self.v_f1VY) * (v_l2684_dt)));
            self.v_f1VY = ((self.v_f1VY) * (0.85));
            self.v_f2Y = ((self.v_f2Y) + ((self.v_f2VY) * (v_l2684_dt)));
            self.v_f2VY = ((self.v_f2VY) * (0.85));
            self.v_f1X = ({
                let arg_0: f64 = self.v_f1X;
                self.f_clamp(arg_0, 0.03, 0.45)
            });
            self.v_f2X = ({
                let arg_0: f64 = self.v_f2X;
                self.f_clamp(arg_0, 0.55, 0.97)
            });
            self.v_f1Y = ({
                let arg_0: f64 = self.v_f1Y;
                self.f_clamp(arg_0, 0.1, 0.9)
            });
            self.v_f2Y = ({
                let arg_0: f64 = self.v_f2Y;
                self.f_clamp(arg_0, 0.1, 0.9)
            });
            if pb::truth(
                ({
                    let __lhs = (if !pb::truth(self.v_proj1Active) {
                        1.0
                    } else {
                        0.0
                    });
                    if pb::truth(__lhs) {
                        (if !pb::truth(self.v_proj2Active) {
                            1.0
                        } else {
                            0.0
                        })
                    } else {
                        __lhs
                    }
                }),
            ) {
                self.v_finalePhase = 2.0;
                self.v_finaleTimer = ((0.4) + (self.pb.random(0.5)));
            }
            return f64::NAN;
        }
        if pb::truth(
            (if (self.v_finalePhase) == (2.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_finaleTimer = ((self.v_finaleTimer) - (v_l2684_dt));
            self.v_f1Y = ((self.v_f1Y) + ((((0.5) - (self.v_f1Y)) * (v_l2684_dt)) * (2.0)));
            self.v_f2Y = ((self.v_f2Y) + ((((0.5) - (self.v_f2Y)) * (v_l2684_dt)) * (2.0)));
            if pb::truth(
                (if ((self.v_f2X) - (self.v_f1X)) > (0.6) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_f1VX = ((self.v_f1VX) + ((self.v_SPEED) * (v_l2684_dt)));
                self.v_f2VX = ((self.v_f2VX) - ((self.v_SPEED) * (v_l2684_dt)));
                self.v_f1X = ((self.v_f1X) + ((self.v_f1VX) * (v_l2684_dt)));
                self.v_f2X = ((self.v_f2X) + ((self.v_f2VX) * (v_l2684_dt)));
            }
            if pb::truth(
                (if (self.v_finaleTimer) <= (0.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                let _ = self.f_resumeBattle();
            }
            return f64::NAN;
        }
        v_l2684_pSpeed2 = ((self.v_SPEED) * (5.0));
        if pb::truth(self.v_proj1Active) {
            self.v_proj1X = ((self.v_proj1X) + ((v_l2684_pSpeed2) * (v_l2684_dt)));
            if pb::truth(
                ({
                    let __lhs = (if (f64::abs(((self.v_proj1X) - (self.v_f2X))))
                        < ((0.05) * (self.v_SCALE))
                    {
                        1.0
                    } else {
                        0.0
                    });
                    if pb::truth(__lhs) {
                        (if (f64::abs(((self.v_proj1Y) - (self.v_f2Y)))) < (0.1) {
                            1.0
                        } else {
                            0.0
                        })
                    } else {
                        __lhs
                    }
                }),
            ) {
                self.v_proj1Active = 0.0;
                let _ = ({
                    let arg_0: f64 = self.v_f2X;
                    let arg_1: f64 = self.v_f2Y;
                    self.f_spawnRing(arg_0, arg_1)
                });
                self.v_f2VX = ((self.v_SPEED) * ((1.5) + (self.pb.random(1.0))));
                self.v_f2VY = (((self.pb.random(1.0)) - (0.5)) * (self.v_SPEED));
                self.v_f2Intent = 0.0;
                self.v_f2AggrTimer = ((0.3) + (self.pb.random(0.4)));
            }
            if pb::truth((if (self.v_proj1X) > (1.1) { 1.0 } else { 0.0 })) {
                self.v_proj1Active = 0.0;
            }
        }
        if pb::truth(self.v_proj2Active) {
            self.v_proj2X = ((self.v_proj2X) - ((v_l2684_pSpeed2) * (v_l2684_dt)));
            if pb::truth(
                ({
                    let __lhs = (if (f64::abs(((self.v_proj2X) - (self.v_f1X))))
                        < ((0.05) * (self.v_SCALE))
                    {
                        1.0
                    } else {
                        0.0
                    });
                    if pb::truth(__lhs) {
                        (if (f64::abs(((self.v_proj2Y) - (self.v_f1Y)))) < (0.1) {
                            1.0
                        } else {
                            0.0
                        })
                    } else {
                        __lhs
                    }
                }),
            ) {
                self.v_proj2Active = 0.0;
                let _ = ({
                    let arg_0: f64 = self.v_f1X;
                    let arg_1: f64 = self.v_f1Y;
                    self.f_spawnRing(arg_0, arg_1)
                });
                self.v_f1VX = ((-(self.v_SPEED)) * ((1.5) + (self.pb.random(1.0))));
                self.v_f1VY = (((self.pb.random(1.0)) - (0.5)) * (self.v_SPEED));
                self.v_f1Intent = 0.0;
                self.v_f1AggrTimer = ((0.3) + (self.pb.random(0.4)));
            }
            if pb::truth((if (self.v_proj2X) < (-(0.1)) { 1.0 } else { 0.0 })) {
                self.v_proj2Active = 0.0;
            }
        }
        self.v_f1AggrTimer = ((self.v_f1AggrTimer) - (v_l2684_dt));
        self.v_f2AggrTimer = ((self.v_f2AggrTimer) - (v_l2684_dt));
        if pb::truth(
            (if (self.v_f1AggrTimer) <= (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = self.f_pickF1Intent();
        }
        if pb::truth(
            (if (self.v_f2AggrTimer) <= (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = self.f_pickF2Intent();
        }
        v_l2684_f1TargetVX = 0.0;
        if pb::truth((if (self.v_f1Intent) == (1.0) { 1.0 } else { 0.0 })) {
            v_l2684_f1TargetVX = ((self.v_SPEED) * ((1.0) + (self.pb.random(0.5))));
        } else {
            if pb::truth((if (self.v_f1Intent) == (2.0) { 1.0 } else { 0.0 })) {
                v_l2684_f1TargetVX = ((-(self.v_SPEED)) * ((0.6) + (self.pb.random(0.4))));
            } else {
                if pb::truth((if (self.v_f1Intent) == (3.0) { 1.0 } else { 0.0 })) {
                    v_l2684_f1TargetVX = (if pb::truth(
                        (if (self.v_f1AggrTimer) > (0.2) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        ((self.v_SPEED) * (0.8))
                    } else {
                        ((-(self.v_SPEED)) * (0.9))
                    });
                } else {
                    if pb::truth((if (self.v_f1Intent) == (4.0) { 1.0 } else { 0.0 })) {
                        if pb::truth((if (self.v_f1X) > (0.18) { 1.0 } else { 0.0 })) {
                            v_l2684_f1TargetVX = ((-(self.v_SPEED)) * (1.4));
                        } else {
                            self.v_f1ReadyToFire = 1.0;
                        }
                        if pb::truth(
                            ({
                                let __lhs = self.v_f1ReadyToFire;
                                if pb::truth(__lhs) {
                                    (if !pb::truth(self.v_proj1Active) {
                                        1.0
                                    } else {
                                        0.0
                                    })
                                } else {
                                    __lhs
                                }
                            }),
                        ) {
                            self.v_proj1X = self.v_f1X;
                            self.v_proj1Y = self.v_f1Y;
                            self.v_proj1Active = 1.0;
                            self.v_f1Intent = 1.0;
                            self.v_f1AggrTimer = ((0.2) + (self.pb.random(0.4)));
                            self.v_f1ReadyToFire = 0.0;
                        }
                    }
                }
            }
        }
        self.v_f1VX =
            ((self.v_f1VX) + ((((v_l2684_f1TargetVX) - (self.v_f1VX)) * (v_l2684_dt)) * (4.0)));
        self.v_f1X = ((self.v_f1X) + ((self.v_f1VX) * (v_l2684_dt)));
        v_l2684_f2TargetVX = 0.0;
        if pb::truth((if (self.v_f2Intent) == (1.0) { 1.0 } else { 0.0 })) {
            v_l2684_f2TargetVX = ((-(self.v_SPEED)) * ((1.0) + (self.pb.random(0.5))));
        } else {
            if pb::truth((if (self.v_f2Intent) == (2.0) { 1.0 } else { 0.0 })) {
                v_l2684_f2TargetVX = ((self.v_SPEED) * ((0.6) + (self.pb.random(0.4))));
            } else {
                if pb::truth((if (self.v_f2Intent) == (3.0) { 1.0 } else { 0.0 })) {
                    v_l2684_f2TargetVX = (if pb::truth(
                        (if (self.v_f2AggrTimer) > (0.2) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        ((-(self.v_SPEED)) * (0.8))
                    } else {
                        ((self.v_SPEED) * (0.9))
                    });
                } else {
                    if pb::truth((if (self.v_f2Intent) == (4.0) { 1.0 } else { 0.0 })) {
                        if pb::truth((if (self.v_f2X) < (0.82) { 1.0 } else { 0.0 })) {
                            v_l2684_f2TargetVX = ((self.v_SPEED) * (1.4));
                        } else {
                            self.v_f2ReadyToFire = 1.0;
                        }
                        if pb::truth(
                            ({
                                let __lhs = self.v_f2ReadyToFire;
                                if pb::truth(__lhs) {
                                    (if !pb::truth(self.v_proj2Active) {
                                        1.0
                                    } else {
                                        0.0
                                    })
                                } else {
                                    __lhs
                                }
                            }),
                        ) {
                            self.v_proj2X = self.v_f2X;
                            self.v_proj2Y = self.v_f2Y;
                            self.v_proj2Active = 1.0;
                            self.v_f2Intent = 1.0;
                            self.v_f2AggrTimer = ((0.2) + (self.pb.random(0.4)));
                            self.v_f2ReadyToFire = 0.0;
                        }
                    }
                }
            }
        }
        self.v_f2VX =
            ((self.v_f2VX) + ((((v_l2684_f2TargetVX) - (self.v_f2VX)) * (v_l2684_dt)) * (4.0)));
        self.v_f2X = ((self.v_f2X) + ((self.v_f2VX) * (v_l2684_dt)));
        self.v_f1Y = ({
            let arg_0: f64 = ((0.5)
                + (((f64::sin(((self.v_totalTime) * (self.v_f1OscFreq)))) * (self.v_f1OscAmp))
                    * (self.v_SCALE)));
            self.f_clamp(arg_0, 0.1, 0.9)
        });
        self.v_f2Y = ({
            let arg_0: f64 = ((0.5)
                + (((f64::sin(
                    (((self.v_totalTime) * (self.v_f2OscFreq)) + (self.v_f2OscPhase)),
                )) * (self.v_f2OscAmp))
                    * (self.v_SCALE)));
            self.f_clamp(arg_0, 0.1, 0.9)
        });
        self.v_f1X = ({
            let arg_0: f64 = self.v_f1X;
            self.f_clamp(arg_0, 0.03, 0.93)
        });
        self.v_f2X = ({
            let arg_0: f64 = self.v_f2X;
            self.f_clamp(arg_0, 0.07, 0.97)
        });
        if pb::truth(
            (if ((self.v_f2X) - (self.v_f1X)) < ((0.06) * (self.v_SCALE)) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l2684_cx = (((self.v_f1X) + (self.v_f2X)) * (0.5));
            v_l2684_cy = (((self.v_f1Y) + (self.v_f2Y)) * (0.5));
            let _ = ({
                let arg_0: f64 = v_l2684_cx;
                let arg_1: f64 = v_l2684_cy;
                self.f_spawnRing(arg_0, arg_1)
            });
            v_l2684_clashPower = ((1.2) + (self.pb.random(1.8)));
            self.v_f1VX = ((-(self.v_SPEED)) * (v_l2684_clashPower));
            self.v_f2VX = ((self.v_SPEED) * (v_l2684_clashPower));
            self.v_f1Y = ((self.v_f1Y) + (((self.pb.random(1.0)) - (0.5)) * (0.08)));
            self.v_f2Y = ((self.v_f2Y) + (((self.pb.random(1.0)) - (0.5)) * (0.08)));
            self.v_f1OscFreq = ((14.0) + (self.pb.random(10.0)));
            self.v_f2OscFreq = ((14.0) + (self.pb.random(10.0)));
            self.v_f1OscAmp = ((0.03) + (self.pb.random(0.05)));
            self.v_f2OscAmp = ((0.03) + (self.pb.random(0.05)));
            let _ = ({
                let old = self.v_clashCount;
                self.v_clashCount += 1.0;
                old
            });
            if pb::truth(
                (if (self.v_clashCount) >= (self.v_clashesBeforeFire) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_finalePhase = 1.0;
                self.v_proj1X = self.v_f1X;
                self.v_proj1Y = self.v_f1Y;
                self.v_proj1Active = 1.0;
                self.v_proj2X = self.v_f2X;
                self.v_proj2Y = self.v_f2Y;
                self.v_proj2Active = 1.0;
            } else {
                self.v_f1AggrTimer = ((0.2) + (self.pb.random(0.5)));
                self.v_f2AggrTimer = ((0.2) + (self.pb.random(0.5)));
                self.v_f1Intent = (if pb::truth(
                    (if (self.pb.random(1.0)) < (0.6) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    1.0
                } else {
                    3.0
                });
                self.v_f2Intent = (if pb::truth(
                    (if (self.pb.random(1.0)) < (0.6) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    1.0
                } else {
                    3.0
                });
            }
        }
        f64::NAN
    }
    fn f_clamp(&mut self, mut v_l1290_v: f64, mut v_l1290_lo: f64, mut v_l1290_hi: f64) -> f64 {
        return (if pb::truth((if (v_l1290_v) < (v_l1290_lo) { 1.0 } else { 0.0 })) {
            v_l1290_lo
        } else {
            (if pb::truth((if (v_l1290_v) > (v_l1290_hi) { 1.0 } else { 0.0 })) {
                v_l1290_hi
            } else {
                v_l1290_v
            })
        });
        f64::NAN
    }
    fn f_pickF1Intent(&mut self) -> f64 {
        let mut v_l1818_gap: f64 = f64::NAN;
        let mut v_l1818_r: f64 = f64::NAN;
        if pb::truth((if (self.v_f1Intent) == (4.0) { 1.0 } else { 0.0 })) {
            return f64::NAN;
        }
        v_l1818_r = self.pb.random(1.0);
        v_l1818_gap = ((self.v_f2X) - (self.v_f1X));
        if pb::truth((if (v_l1818_gap) < (0.25) { 1.0 } else { 0.0 })) {
            self.v_f1Intent = (if pb::truth((if (v_l1818_r) < (0.5) { 1.0 } else { 0.0 })) {
                2.0
            } else {
                3.0
            });
        } else {
            if pb::truth((if (v_l1818_r) < (0.12) { 1.0 } else { 0.0 })) {
                self.v_f1Intent = 4.0;
                self.v_f1ReadyToFire = 0.0;
            } else {
                if pb::truth((if (v_l1818_r) < (0.6) { 1.0 } else { 0.0 })) {
                    self.v_f1Intent = 1.0;
                } else {
                    if pb::truth((if (v_l1818_r) < (0.78) { 1.0 } else { 0.0 })) {
                        self.v_f1Intent = 3.0;
                    } else {
                        self.v_f1Intent = 2.0;
                    }
                }
            }
        }
        self.v_f1AggrTimer = ((0.3) + (self.pb.random(0.8)));
        self.v_f1OscFreq = ((10.0) + (self.pb.random(12.0)));
        self.v_f1OscAmp = ((0.015) + (self.pb.random(0.04)));
        f64::NAN
    }
    fn f_pickF2Intent(&mut self) -> f64 {
        let mut v_l2243_gap: f64 = f64::NAN;
        let mut v_l2243_r: f64 = f64::NAN;
        if pb::truth((if (self.v_f2Intent) == (4.0) { 1.0 } else { 0.0 })) {
            return f64::NAN;
        }
        v_l2243_r = self.pb.random(1.0);
        v_l2243_gap = ((self.v_f2X) - (self.v_f1X));
        if pb::truth((if (v_l2243_gap) < (0.25) { 1.0 } else { 0.0 })) {
            self.v_f2Intent = (if pb::truth((if (v_l2243_r) < (0.5) { 1.0 } else { 0.0 })) {
                2.0
            } else {
                3.0
            });
        } else {
            if pb::truth((if (v_l2243_r) < (0.12) { 1.0 } else { 0.0 })) {
                self.v_f2Intent = 4.0;
                self.v_f2ReadyToFire = 0.0;
            } else {
                if pb::truth((if (v_l2243_r) < (0.6) { 1.0 } else { 0.0 })) {
                    self.v_f2Intent = 1.0;
                } else {
                    if pb::truth((if (v_l2243_r) < (0.78) { 1.0 } else { 0.0 })) {
                        self.v_f2Intent = 3.0;
                    } else {
                        self.v_f2Intent = 2.0;
                    }
                }
            }
        }
        self.v_f2AggrTimer = ((0.3) + (self.pb.random(0.8)));
        self.v_f2OscFreq = ((10.0) + (self.pb.random(12.0)));
        self.v_f2OscAmp = ((0.015) + (self.pb.random(0.04)));
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l7504_index: f64,
        mut v_l7504_x: f64,
        mut v_l7504_y: f64,
    ) -> f64 {
        let mut v_l7504_AR: f64 = f64::NAN;
        let mut v_l7504_PR: f64 = f64::NAN;
        let mut v_l7504_R: f64 = f64::NAN;
        let mut v_l7504_d1: f64 = f64::NAN;
        let mut v_l7504_d1x: f64 = f64::NAN;
        let mut v_l7504_d1y: f64 = f64::NAN;
        let mut v_l7504_d2: f64 = f64::NAN;
        let mut v_l7504_d2x: f64 = f64::NAN;
        let mut v_l7504_d2y: f64 = f64::NAN;
        let mut v_l7504_diff: f64 = f64::NAN;
        let mut v_l7504_dist: f64 = f64::NAN;
        let mut v_l7504_front: f64 = f64::NAN;
        let mut v_l7504_i: f64 = f64::NAN;
        let mut v_l7504_p1dx: f64 = f64::NAN;
        let mut v_l7504_p1dy: f64 = f64::NAN;
        let mut v_l7504_p2dx: f64 = f64::NAN;
        let mut v_l7504_p2dy: f64 = f64::NAN;
        let mut v_l7504_rdx: f64 = f64::NAN;
        let mut v_l7504_rdy: f64 = f64::NAN;
        let mut v_l7504_ringB: f64 = f64::NAN;
        let mut v_l7504_t: f64 = f64::NAN;
        let mut v_l7504_thick: f64 = f64::NAN;
        v_l7504_R = ((0.02) * (self.v_SCALE));
        v_l7504_AR = ((0.052) * (self.v_SCALE));
        v_l7504_PR = ((0.016) * (self.v_SCALE));
        v_l7504_ringB = 0.0;
        v_l7504_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l7504_i;
                        v_l7504_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l7504_i) < (self.v_MAX_RINGS) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if ((self.v_ringAge.clone()).get(v_l7504_i)) >= (self.v_RING_DUR) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    continue;
                }
                v_l7504_rdx = ((v_l7504_x) - ((self.v_ringX.clone()).get(v_l7504_i)));
                v_l7504_rdy = ((v_l7504_y) - ((self.v_ringY.clone()).get(v_l7504_i)));
                v_l7504_dist =
                    f64::sqrt((((v_l7504_rdx) * (v_l7504_rdx)) + ((v_l7504_rdy) * (v_l7504_rdy))));
                v_l7504_front = (((self.v_ringAge.clone()).get(v_l7504_i)) * (self.v_RING_SPEED));
                v_l7504_diff = f64::abs(((v_l7504_dist) - (v_l7504_front)));
                v_l7504_thick = 0.045;
                if pb::truth(
                    (if (v_l7504_diff) < (v_l7504_thick) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    v_l7504_t = (((1.0)
                        - (((self.v_ringAge.clone()).get(v_l7504_i)) / (self.v_RING_DUR)))
                        * ((1.0) - ((v_l7504_diff) / (v_l7504_thick))));
                    if pb::truth(
                        (if (v_l7504_t) > (v_l7504_ringB) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        v_l7504_ringB = v_l7504_t;
                    }
                }
            }
        }
        if pb::truth((if (v_l7504_ringB) > (0.04) { 1.0 } else { 0.0 })) {
            let _ = ({
                self.pb.hsv(0.0, 0.0, v_l7504_ringB);
                f64::NAN
            });
            return f64::NAN;
        }
        v_l7504_d1x = ((v_l7504_x) - (self.v_f1X));
        v_l7504_d1y = ((v_l7504_y) - (self.v_f1Y));
        v_l7504_d1 = f64::sqrt((((v_l7504_d1x) * (v_l7504_d1x)) + ((v_l7504_d1y) * (v_l7504_d1y))));
        if pb::truth(
            (if (v_l7504_d1) < (v_l7504_AR) {
                1.0
            } else {
                0.0
            }),
        ) {
            if pb::truth((if (v_l7504_d1) < (v_l7504_R) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let (__arg0, __arg1, __arg2) = (self.v_HUE1, 0.4, 1.0);
                    self.pb.hsv(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            } else {
                let _ = ({
                    let (__arg0, __arg1, __arg2) = (
                        self.v_HUE1,
                        1.0,
                        (((1.0) - (((v_l7504_d1) - (v_l7504_R)) / ((v_l7504_AR) - (v_l7504_R))))
                            * (0.7)),
                    );
                    self.pb.hsv(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            }
            return f64::NAN;
        }
        v_l7504_d2x = ((v_l7504_x) - (self.v_f2X));
        v_l7504_d2y = ((v_l7504_y) - (self.v_f2Y));
        v_l7504_d2 = f64::sqrt((((v_l7504_d2x) * (v_l7504_d2x)) + ((v_l7504_d2y) * (v_l7504_d2y))));
        if pb::truth(
            (if (v_l7504_d2) < (v_l7504_AR) {
                1.0
            } else {
                0.0
            }),
        ) {
            if pb::truth((if (v_l7504_d2) < (v_l7504_R) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let (__arg0, __arg1, __arg2) = (self.v_HUE2, 0.7, 1.0);
                    self.pb.hsv(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            } else {
                let _ = ({
                    let (__arg0, __arg1, __arg2) = (
                        self.v_HUE2,
                        1.0,
                        (((1.0) - (((v_l7504_d2) - (v_l7504_R)) / ((v_l7504_AR) - (v_l7504_R))))
                            * (0.7)),
                    );
                    self.pb.hsv(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            }
            return f64::NAN;
        }
        if pb::truth(self.v_proj1Active) {
            v_l7504_p1dx = ((v_l7504_x) - (self.v_proj1X));
            v_l7504_p1dy = ((v_l7504_y) - (self.v_proj1Y));
            if pb::truth(
                (if (((v_l7504_p1dx) * (v_l7504_p1dx)) + ((v_l7504_p1dy) * (v_l7504_p1dy)))
                    < ((v_l7504_PR) * (v_l7504_PR))
                {
                    1.0
                } else {
                    0.0
                }),
            ) {
                let _ = ({
                    self.pb.hsv(0.58, 1.0, 1.0);
                    f64::NAN
                });
                return f64::NAN;
            }
        }
        if pb::truth(self.v_proj2Active) {
            v_l7504_p2dx = ((v_l7504_x) - (self.v_proj2X));
            v_l7504_p2dy = ((v_l7504_y) - (self.v_proj2Y));
            if pb::truth(
                (if (((v_l7504_p2dx) * (v_l7504_p2dx)) + ((v_l7504_p2dy) * (v_l7504_p2dy)))
                    < ((v_l7504_PR) * (v_l7504_PR))
                {
                    1.0
                } else {
                    0.0
                }),
            ) {
                let _ = ({
                    self.pb.hsv(0.58, 1.0, 1.0);
                    f64::NAN
                });
                return f64::NAN;
            }
        }
        let _ = ({
            self.pb.hsv(0.0, 0.0, 0.0);
            f64::NAN
        });
        f64::NAN
    }
    fn f_resumeBattle(&mut self) -> f64 {
        self.v_clashCount = 0.0;
        self.v_clashesBeforeFire = ((1.0) + (f64::floor(self.pb.random(3.0))));
        self.v_finalePhase = 0.0;
        self.v_proj1Active = 0.0;
        self.v_proj2Active = 0.0;
        self.v_f1Intent = 0.0;
        self.v_f2Intent = 0.0;
        self.v_f1ReadyToFire = 0.0;
        self.v_f2ReadyToFire = 0.0;
        if pb::truth(
            (if ((self.v_f2X) - (self.v_f1X)) > (0.7) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_f1VX = ((self.v_SPEED) * (0.8));
            self.v_f2VX = ((-(self.v_SPEED)) * (0.8));
        }
        let _ = self.f_pickF1Intent();
        let _ = self.f_pickF2Intent();
        f64::NAN
    }
    fn f_sliderRivalColor(&mut self, mut v_l1032_v: f64) -> f64 {
        self.v_HUE2 = ((0.62) + ((v_l1032_v) * (0.25)));
        f64::NAN
    }
    fn f_sliderSaiyanColor(&mut self, mut v_l982_v: f64) -> f64 {
        self.v_HUE1 = ((v_l982_v) * (0.18));
        f64::NAN
    }
    fn f_sliderScale(&mut self, mut v_l926_v: f64) -> f64 {
        self.v_SCALE = ((0.4) + ((v_l926_v) * (1.4)));
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l869_v: f64) -> f64 {
        self.v_SPEED = ((0.15) + ((v_l869_v) * (0.7)));
        f64::NAN
    }
    fn f_spawnRing(&mut self, mut v_l1090_x: f64, mut v_l1090_y: f64) -> f64 {
        let mut v_l1090_i: f64 = f64::NAN;
        let mut v_l1090_oldest: f64 = f64::NAN;
        v_l1090_oldest = 0.0;
        v_l1090_i = 1.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1090_i;
                        v_l1090_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l1090_i) < (self.v_MAX_RINGS) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if ((self.v_ringAge.clone()).get(v_l1090_i))
                        > ((self.v_ringAge.clone()).get(v_l1090_oldest))
                    {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    v_l1090_oldest = v_l1090_i;
                }
            }
        }
        let _ = ({
            let buf = self.v_ringX.clone();
            let key = v_l1090_oldest;
            let val = v_l1090_x;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_ringY.clone();
            let key = v_l1090_oldest;
            let val = v_l1090_y;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_ringAge.clone();
            let key = v_l1090_oldest;
            let val = 0.0;
            buf.set(key, val)
        });
        f64::NAN
    }
}
