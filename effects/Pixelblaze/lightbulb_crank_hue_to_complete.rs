// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/pMMer2SYzSjZyi6mZ
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Pattern author: Jeff Vyduna
// Source SHA-256: af6683b180d4ad48abbfde6bfaf1aebf3729857bd9bf7ff93ece713b61c5a588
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
    id: "pixelblaze:af6683b180d4ad48abbfde6bfaf1aebf3729857bd9bf7ff93ece713b61c5a588",
    name: "Lightbulb - Crank Hue to Complete",
    source: "Pixelblaze",
    sha256: Some("7c5a4ea9d4ef622f843f4e97cc8f0f6232ce75a7e51a09a16d7c728dfb603885"),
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
    v_activationsPerState: f64,
    v_anyStateTimeout: f64,
    v_currentStateActivations: f64,
    v_currentStateIdx: f64,
    v_currentStateTime: f64,
    v_h: f64,
    v_hueBlue: f64,
    v_hueGreen: f64,
    v_hueOrange: f64,
    v_huePurple: f64,
    v_hueRed: f64,
    v_hueStates: Grid,
    v_hueWarmWhite: f64,
    v_hueYellow: f64,
    v_intensityStateFns: Buffer,
    v_livecount: f64,
    v_lowerCoilPBNodeID: f64,
    v_s: f64,
    v_satStates: Grid,
    v_secondcolor: f64,
    v_sensorActivatedValue: f64,
    v_sensorSimMode: f64,
    v_sensorTriggered: f64,
    v_sensorTriggeredWasPreviously: f64,
    v_simulateSensorActive: f64,
    v_stateCount: f64,
    v_successFlashDuration: f64,
    v_successFlashes: f64,
    v_successStateDuration: f64,
    v_successStateIdx: f64,
    v_timer: f64,
    v_upperCoilPBNodeID: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_activationsPerState = f64::NAN;
        self.v_anyStateTimeout = f64::NAN;
        self.v_currentStateActivations = f64::NAN;
        self.v_currentStateIdx = f64::NAN;
        self.v_currentStateTime = f64::NAN;
        self.v_h = f64::NAN;
        self.v_hueBlue = f64::NAN;
        self.v_hueGreen = f64::NAN;
        self.v_hueOrange = f64::NAN;
        self.v_huePurple = f64::NAN;
        self.v_hueRed = f64::NAN;
        self.v_hueWarmWhite = f64::NAN;
        self.v_hueYellow = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_lowerCoilPBNodeID = f64::NAN;
        self.v_s = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_sensorActivatedValue = f64::NAN;
        self.v_sensorSimMode = f64::NAN;
        self.v_sensorTriggered = f64::NAN;
        self.v_sensorTriggeredWasPreviously = f64::NAN;
        self.v_simulateSensorActive = f64::NAN;
        self.v_stateCount = f64::NAN;
        self.v_successFlashDuration = f64::NAN;
        self.v_successFlashes = f64::NAN;
        self.v_successStateDuration = f64::NAN;
        self.v_successStateIdx = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_upperCoilPBNodeID = f64::NAN;
        self.v_v = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_sensorSimMode = 0.0;
        self.v_simulateSensorActive = 0.0;
        self.v_sensorActivatedValue = 0.0;
        self.v_upperCoilPBNodeID = 0.0;
        self.v_lowerCoilPBNodeID = 1.0;
        self.v_hueWarmWhite = 0.05;
        self.v_hueRed = 0.0;
        self.v_hueOrange = ((1.0) / (12.0));
        self.v_hueYellow = ((1.0) / (6.0));
        self.v_hueGreen = ((1.0) / (3.0));
        self.v_hueBlue = ((2.0) / (3.0));
        self.v_huePurple = ((9.0) / (12.0));
        0.0;
        0.0;
        0.0;
        self.v_successFlashes = 5.0;
        self.v_successFlashDuration = 0.333;
        self.v_successStateDuration = ((self.v_successFlashes) * (self.v_successFlashDuration));
        0.0;
        self.v_hueStates = Grid::from_vec(vec![
            Buffer::from_vec(vec![
                self.v_hueYellow,
                self.v_hueRed,
                self.v_hueOrange,
                self.v_hueYellow,
                self.v_hueGreen,
                self.v_hueBlue,
                self.v_huePurple,
                self.v_hueWarmWhite,
            ]),
            Buffer::from_vec(vec![
                self.v_hueWarmWhite,
                self.v_hueRed,
                self.v_hueOrange,
                self.v_hueYellow,
                self.v_hueGreen,
                self.v_hueBlue,
                self.v_huePurple,
                self.v_hueWarmWhite,
            ]),
        ]);
        self.v_satStates = Grid::from_vec(vec![
            Buffer::from_vec(vec![1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0]),
            Buffer::from_vec(vec![0.7, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.7]),
        ]);
        ({
            self.v_intensityStateFns =
                Buffer::from_vec(vec![0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0]);
            0.0
        });
        self.v_stateCount = ((self.v_hueStates.clone()).row(0.0)).length();
        self.v_successStateIdx = ((self.v_stateCount) - (1.0));
        if pb::truth(
            ({
                let __lhs = ({
                    let __lhs = ({
                        let __lhs = ({
                            let __lhs = (if (self.v_stateCount)
                                != (((self.v_hueStates.clone()).row(1.0)).length())
                            {
                                1.0
                            } else {
                                0.0
                            });
                            if !pb::truth(__lhs) {
                                (if (self.v_stateCount)
                                    != (((self.v_satStates.clone()).row(0.0)).length())
                                {
                                    1.0
                                } else {
                                    0.0
                                })
                            } else {
                                __lhs
                            }
                        });
                        if !pb::truth(__lhs) {
                            (if (self.v_stateCount)
                                != (((self.v_satStates.clone()).row(1.0)).length())
                            {
                                1.0
                            } else {
                                0.0
                            })
                        } else {
                            __lhs
                        }
                    });
                    if !pb::truth(__lhs) {
                        (if (self.v_stateCount) != ((self.v_intensityStateFns.clone()).length()) {
                            1.0
                        } else {
                            0.0
                        })
                    } else {
                        __lhs
                    }
                });
                if !pb::truth(__lhs) {
                    (if (self.v_stateCount) != ((self.v_intensityStateFns.clone()).length()) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            let _ = ((0.0) / (0.0));
        }
        self.v_currentStateIdx = 0.0;
        self.v_currentStateTime = 0.0;
        self.v_activationsPerState = 5.0;
        self.v_currentStateActivations = 0.0;
        self.v_anyStateTimeout = 10.0;
        self.v_sensorTriggered = 0.0;
        self.v_sensorTriggeredWasPreviously = 0.0;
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
    fn f_beforeRender(&mut self, mut v_l4045_delta: f64) -> f64 {
        let mut v_l4045_sensorValue: f64 = f64::NAN;
        self.v_currentStateTime = ((self.v_currentStateTime) + ((v_l4045_delta) / (1000.0)));
        self.v_currentStateTime = ((self.v_currentStateTime) % ((60.0) * (60.0)));
        v_l4045_sensorValue = ((1.0) - (self.pb.button_pressed()));
        if pb::truth(self.v_sensorSimMode) {
            self.v_sensorTriggered = self.v_simulateSensorActive;
        } else {
            self.v_sensorTriggered = (if (v_l4045_sensorValue) == (self.v_sensorActivatedValue) {
                1.0
            } else {
                0.0
            });
        }
        if pb::truth(
            ({
                let __lhs = (if (self.v_sensorTriggeredWasPreviously) == (0.0) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    self.v_sensorTriggered
                } else {
                    __lhs
                }
            }),
        ) {
            let _ = ({
                let old = self.v_currentStateActivations;
                self.v_currentStateActivations += 1.0;
                old
            });
            self.v_currentStateTime = 0.0;
        }
        if pb::truth(
            ({
                let __lhs = (if (self.v_currentStateIdx) == (0.0) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_currentStateActivations) > (0.0) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            let _ = self.f_gotoNextState();
            self.v_currentStateActivations = 1.0;
        }
        if pb::truth(
            (if (self.v_currentStateActivations) >= (self.v_activationsPerState) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = self.f_gotoNextState();
        }
        if pb::truth(
            ({
                let __lhs = (if (self.v_currentStateIdx) == (self.v_successStateIdx) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_currentStateTime) >= (self.v_successStateDuration) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            let _ = self.f_resetToInitialState();
        }
        if pb::truth(
            ({
                let __lhs = (if (self.v_currentStateIdx) != (0.0) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_currentStateTime) > (self.v_anyStateTimeout) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            let _ = self.f_resetToInitialState();
        }
        self.v_sensorTriggeredWasPreviously = self.v_sensorTriggered;
        f64::NAN
    }
    fn f_bright(&mut self) -> f64 {
        1.0
    }
    fn f_gotoNextState(&mut self) -> f64 {
        self.v_currentStateActivations = 0.0;
        self.v_currentStateTime = 0.0;
        self.v_currentStateIdx = (((self.v_currentStateIdx) + (1.0)) % (self.v_stateCount));
        f64::NAN
    }
    fn f_osc(&mut self, mut v_l1491_period: f64) -> f64 {
        wave(self.pb.time(((v_l1491_period) / (65.535))))
    }
    fn f_render(&mut self, mut v_l5938_index: f64) -> f64 {
        self.v_h = ((self.v_hueStates.clone()).row(f64::trunc(0.0)))
            .get(f64::trunc(self.v_currentStateIdx));
        self.v_s = ((self.v_satStates.clone()).row(f64::trunc(0.0)))
            .get(f64::trunc(self.v_currentStateIdx));
        self.v_v = (match ((self.v_intensityStateFns.clone())
            .get(f64::trunc(self.v_currentStateIdx))) as usize
        {
            0 => self.f_slowPulse(),
            1 => self.f_bright(),
            2 => self.f_bright(),
            3 => self.f_bright(),
            4 => self.f_bright(),
            5 => self.f_bright(),
            6 => self.f_bright(),
            7 => self.f_successFlash(),
            _ => f64::NAN,
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_resetToInitialState(&mut self) -> f64 {
        self.v_currentStateIdx = 0.0;
        self.v_currentStateTime = 0.0;
        self.v_currentStateActivations = 0.0;
        f64::NAN
    }
    fn f_slowPulse(&mut self) -> f64 {
        ((0.5) + ((0.5) * (self.f_osc(4.0))))
    }
    fn f_successFlash(&mut self) -> f64 {
        let mut v_l1838_v: f64 = f64::NAN;
        v_l1838_v = ((1.0) - ((self.v_currentStateTime) % (self.v_successFlashDuration)));
        return ((v_l1838_v) * (v_l1838_v));
        f64::NAN
    }
    fn f_toggleSensorSimulationMode(&mut self, mut v_l748_isActive: f64) -> f64 {
        self.v_sensorSimMode = v_l748_isActive;
        f64::NAN
    }
    fn f_toggleSimulateSensorActive(&mut self, mut v_l921_isActive: f64) -> f64 {
        self.v_simulateSensorActive = v_l921_isActive;
        f64::NAN
    }
}
