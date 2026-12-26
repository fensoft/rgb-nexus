// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/ahgw85DE8PhXqEd7J
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 6de5007656dea3e249dd2228287162692a97507b457bf7dd7087e15406a57ad2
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
    id: "pixelblaze:6de5007656dea3e249dd2228287162692a97507b457bf7dd7087e15406a57ad2",
    name: "Tempest",
    source: "Pixelblaze",
    sha256: Some("6de5007656dea3e249dd2228287162692a97507b457bf7dd7087e15406a57ad2"),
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
    v_INNER_D: f64,
    v_MAX_ENEMIES: f64,
    v_MAX_SHOTS: f64,
    v_NUM_LANES: f64,
    v_OUTER_D: f64,
    v_aiFireCooldown: f64,
    v_aiMoveCooldown: f64,
    v_autoPilot: f64,
    v_enemyActive: Buffer,
    v_enemyD: Buffer,
    v_enemyFlipTimer: Buffer,
    v_enemyLane: Buffer,
    v_enemySpeed: Buffer,
    v_fireTriggered: f64,
    v_gameOverTimer: f64,
    v_leftTriggered: f64,
    v_playerLane: f64,
    v_rightTriggered: f64,
    v_roundWeb: f64,
    v_shotActive: Buffer,
    v_shotD: Buffer,
    v_shotLane: Buffer,
    v_spawnTimer: f64,
    v_waveDifficulty: f64,
    v_zapTriggered: f64,
    v_zapperCharges: f64,
    v_zapperFlash: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_INNER_D = f64::NAN;
        self.v_MAX_ENEMIES = f64::NAN;
        self.v_MAX_SHOTS = f64::NAN;
        self.v_NUM_LANES = f64::NAN;
        self.v_OUTER_D = f64::NAN;
        self.v_aiFireCooldown = f64::NAN;
        self.v_aiMoveCooldown = f64::NAN;
        self.v_autoPilot = f64::NAN;
        self.v_fireTriggered = f64::NAN;
        self.v_gameOverTimer = f64::NAN;
        self.v_leftTriggered = f64::NAN;
        self.v_playerLane = f64::NAN;
        self.v_rightTriggered = f64::NAN;
        self.v_roundWeb = f64::NAN;
        self.v_spawnTimer = f64::NAN;
        self.v_waveDifficulty = f64::NAN;
        self.v_zapTriggered = f64::NAN;
        self.v_zapperCharges = f64::NAN;
        self.v_zapperFlash = f64::NAN;
        self.v_NUM_LANES = 12.0;
        self.v_MAX_ENEMIES = 14.0;
        self.v_MAX_SHOTS = 8.0;
        self.v_INNER_D = 0.06;
        self.v_OUTER_D = 0.96;
        self.v_playerLane = 0.0;
        self.v_zapperCharges = 1.0;
        self.v_zapperFlash = 0.0;
        self.v_spawnTimer = 1.0;
        self.v_waveDifficulty = 1.0;
        self.v_gameOverTimer = 0.0;
        self.v_roundWeb = 0.0;
        self.v_autoPilot = 1.0;
        self.v_leftTriggered = 0.0;
        self.v_rightTriggered = 0.0;
        self.v_fireTriggered = 0.0;
        self.v_zapTriggered = 0.0;
        self.v_aiMoveCooldown = 0.0;
        self.v_aiFireCooldown = 0.0;
        self.v_shotActive = Buffer::zeros(self.v_MAX_SHOTS);
        self.v_shotLane = Buffer::zeros(self.v_MAX_SHOTS);
        self.v_shotD = Buffer::zeros(self.v_MAX_SHOTS);
        self.v_enemyActive = Buffer::zeros(self.v_MAX_ENEMIES);
        self.v_enemyLane = Buffer::zeros(self.v_MAX_ENEMIES);
        self.v_enemyD = Buffer::zeros(self.v_MAX_ENEMIES);
        self.v_enemySpeed = Buffer::zeros(self.v_MAX_ENEMIES);
        self.v_enemyFlipTimer = Buffer::zeros(self.v_MAX_ENEMIES);
        let _ = self.f_resetGame();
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
    fn f_beforeRender(&mut self, mut v_l2915_delta: f64) -> f64 {
        let mut v_l2915_diff: f64 = f64::NAN;
        let mut v_l2915_dt: f64 = f64::NAN;
        let mut v_l2915_e: f64 = f64::NAN;
        let mut v_l2915_i: f64 = f64::NAN;
        let mut v_l2915_maxD: f64 = f64::NAN;
        let mut v_l2915_s: f64 = f64::NAN;
        let mut v_l2915_step: f64 = f64::NAN;
        let mut v_l2915_threatIdx: f64 = f64::NAN;
        v_l2915_dt = min(((v_l2915_delta) / (1000.0)), 0.1);
        if pb::truth(
            (if (self.v_zapperFlash) > (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_zapperFlash = ((self.v_zapperFlash) - (v_l2915_dt));
        }
        if pb::truth(
            (if (self.v_gameOverTimer) > (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_gameOverTimer = ((self.v_gameOverTimer) - (v_l2915_dt));
            if pb::truth(
                (if (self.v_gameOverTimer) <= (0.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                let _ = self.f_resetGame();
            }
            self.v_leftTriggered = 0.0;
            self.v_rightTriggered = 0.0;
            self.v_fireTriggered = 0.0;
            self.v_zapTriggered = 0.0;
            return f64::NAN;
        }
        if pb::truth(self.v_autoPilot) {
            self.v_aiMoveCooldown = ((self.v_aiMoveCooldown) - (v_l2915_dt));
            self.v_aiFireCooldown = ((self.v_aiFireCooldown) - (v_l2915_dt));
            v_l2915_threatIdx = (-(1.0));
            v_l2915_maxD = (-(1.0));
            v_l2915_i = 0.0;
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !initial {
                        let _ = ({
                            let old = v_l2915_i;
                            v_l2915_i += 1.0;
                            old
                        });
                    }
                    initial = false;
                    if !pb::truth(
                        (if (v_l2915_i) < (self.v_MAX_ENEMIES) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        break;
                    }
                    if pb::truth(
                        ({
                            let __lhs = (self.v_enemyActive.clone()).get(v_l2915_i);
                            if pb::truth(__lhs) {
                                (if ((self.v_enemyD.clone()).get(v_l2915_i)) > (v_l2915_maxD) {
                                    1.0
                                } else {
                                    0.0
                                })
                            } else {
                                __lhs
                            }
                        }),
                    ) {
                        v_l2915_maxD = (self.v_enemyD.clone()).get(v_l2915_i);
                        v_l2915_threatIdx = v_l2915_i;
                    }
                }
            }
            if pb::truth(
                (if (v_l2915_threatIdx) >= (0.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                v_l2915_diff = ({
                    let arg_0: f64 = (self.v_enemyLane.clone()).get(v_l2915_threatIdx);
                    let arg_1: f64 = self.v_playerLane;
                    self.f_laneDiff(arg_0, arg_1)
                });
                if pb::truth(
                    ({
                        let __lhs = (if (v_l2915_diff) != (0.0) { 1.0 } else { 0.0 });
                        if pb::truth(__lhs) {
                            (if (self.v_aiMoveCooldown) <= (0.0) {
                                1.0
                            } else {
                                0.0
                            })
                        } else {
                            __lhs
                        }
                    }),
                ) {
                    if pb::truth((if (v_l2915_diff) > (0.0) { 1.0 } else { 0.0 })) {
                        self.v_rightTriggered = 1.0;
                    } else {
                        self.v_leftTriggered = 1.0;
                    }
                    self.v_aiMoveCooldown = 0.14;
                } else {
                    if pb::truth(
                        ({
                            let __lhs = (if (v_l2915_diff) == (0.0) { 1.0 } else { 0.0 });
                            if pb::truth(__lhs) {
                                (if (self.v_aiFireCooldown) <= (0.0) {
                                    1.0
                                } else {
                                    0.0
                                })
                            } else {
                                __lhs
                            }
                        }),
                    ) {
                        self.v_fireTriggered = 1.0;
                        self.v_aiFireCooldown = 0.22;
                    }
                }
                if pb::truth(
                    ({
                        let __lhs = ({
                            let __lhs = (if (v_l2915_maxD) > ((self.v_OUTER_D) - (0.1)) {
                                1.0
                            } else {
                                0.0
                            });
                            if pb::truth(__lhs) {
                                (if (v_l2915_diff) != (0.0) { 1.0 } else { 0.0 })
                            } else {
                                __lhs
                            }
                        });
                        if pb::truth(__lhs) {
                            (if (self.v_zapperCharges) > (0.0) {
                                1.0
                            } else {
                                0.0
                            })
                        } else {
                            __lhs
                        }
                    }),
                ) {
                    self.v_zapTriggered = 1.0;
                }
            }
        }
        if pb::truth(self.v_leftTriggered) {
            self.v_playerLane = ({
                let arg_0: f64 = ((self.v_playerLane) - (1.0));
                self.f_wrapLane(arg_0)
            });
        }
        if pb::truth(self.v_rightTriggered) {
            self.v_playerLane = ({
                let arg_0: f64 = ((self.v_playerLane) + (1.0));
                self.f_wrapLane(arg_0)
            });
        }
        if pb::truth(self.v_fireTriggered) {
            let _ = self.f_fireShot();
        }
        if pb::truth(self.v_zapTriggered) {
            let _ = self.f_triggerZap();
        }
        self.v_leftTriggered = 0.0;
        self.v_rightTriggered = 0.0;
        self.v_fireTriggered = 0.0;
        self.v_zapTriggered = 0.0;
        v_l2915_s = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2915_s;
                        v_l2915_s += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2915_s) < (self.v_MAX_SHOTS) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if !pb::truth((self.v_shotActive.clone()).get(v_l2915_s)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    continue;
                }
                let _ = ({
                    let buf = self.v_shotD.clone();
                    let key = v_l2915_s;
                    let val = ((buf.get(key)) - ((1.45) * (v_l2915_dt)));
                    buf.set(key, val)
                });
                if pb::truth(
                    (if ((self.v_shotD.clone()).get(v_l2915_s)) <= (self.v_INNER_D) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_shotActive.clone();
                        let key = v_l2915_s;
                        let val = 0.0;
                        buf.set(key, val)
                    });
                }
            }
        }
        self.v_spawnTimer = ((self.v_spawnTimer) - (v_l2915_dt));
        if pb::truth(
            (if (self.v_spawnTimer) <= (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = self.f_spawnEnemy();
            self.v_waveDifficulty = min(((self.v_waveDifficulty) + (0.04)), 2.2);
            self.v_spawnTimer = max(0.55, ((1.8) / (self.v_waveDifficulty)));
        }
        v_l2915_e = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2915_e;
                        v_l2915_e += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2915_e) < (self.v_MAX_ENEMIES) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if !pb::truth((self.v_enemyActive.clone()).get(v_l2915_e)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    continue;
                }
                let _ = ({
                    let buf = self.v_enemyD.clone();
                    let key = v_l2915_e;
                    let val = ((buf.get(key))
                        + (((self.v_enemySpeed.clone()).get(v_l2915_e)) * (v_l2915_dt)));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_enemyFlipTimer.clone();
                    let key = v_l2915_e;
                    let val = ((buf.get(key)) - (v_l2915_dt));
                    buf.set(key, val)
                });
                if pb::truth(
                    ({
                        let __lhs = ({
                            let __lhs =
                                (if ((self.v_enemyFlipTimer.clone()).get(v_l2915_e)) <= (0.0) {
                                    1.0
                                } else {
                                    0.0
                                });
                            if pb::truth(__lhs) {
                                (if ((self.v_enemyD.clone()).get(v_l2915_e)) > (0.22) {
                                    1.0
                                } else {
                                    0.0
                                })
                            } else {
                                __lhs
                            }
                        });
                        if pb::truth(__lhs) {
                            (if ((self.v_enemyD.clone()).get(v_l2915_e))
                                < ((self.v_OUTER_D) - (0.15))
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
                        let buf = self.v_enemyLane.clone();
                        let key = v_l2915_e;
                        let val = ({
                            let arg_0: f64 = (((self.v_enemyLane.clone()).get(v_l2915_e))
                                + (if pb::truth(
                                    (if (self.pb.random(1.0)) > (0.5) {
                                        1.0
                                    } else {
                                        0.0
                                    }),
                                ) {
                                    1.0
                                } else {
                                    (-(1.0))
                                }));
                            self.f_wrapLane(arg_0)
                        });
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_enemyFlipTimer.clone();
                        let key = v_l2915_e;
                        let val = (((0.9) + (self.pb.random(1.1))) / (self.v_waveDifficulty));
                        buf.set(key, val)
                    });
                }
                v_l2915_s = 0.0;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l2915_s;
                                v_l2915_s += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l2915_s) < (self.v_MAX_SHOTS) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        if pb::truth(
                            (if !pb::truth((self.v_shotActive.clone()).get(v_l2915_s)) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            continue;
                        }
                        if pb::truth(
                            ({
                                let __lhs = (if ((self.v_shotLane.clone()).get(v_l2915_s))
                                    == ((self.v_enemyLane.clone()).get(v_l2915_e))
                                {
                                    1.0
                                } else {
                                    0.0
                                });
                                if pb::truth(__lhs) {
                                    (if (f64::abs(
                                        (((self.v_shotD.clone()).get(v_l2915_s))
                                            - ((self.v_enemyD.clone()).get(v_l2915_e))),
                                    )) < (0.09)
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
                                let buf = self.v_shotActive.clone();
                                let key = v_l2915_s;
                                let val = 0.0;
                                buf.set(key, val)
                            });
                            let _ = ({
                                let buf = self.v_enemyActive.clone();
                                let key = v_l2915_e;
                                let val = 0.0;
                                buf.set(key, val)
                            });
                            break;
                        }
                    }
                }
                if pb::truth(
                    (if !pb::truth((self.v_enemyActive.clone()).get(v_l2915_e)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    continue;
                }
                if pb::truth(
                    (if ((self.v_enemyD.clone()).get(v_l2915_e)) >= (self.v_OUTER_D) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    if pb::truth(
                        (if ((self.v_enemyLane.clone()).get(v_l2915_e)) == (self.v_playerLane) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        self.v_gameOverTimer = 0.8;
                        return f64::NAN;
                    } else {
                        let _ = ({
                            let buf = self.v_enemyD.clone();
                            let key = v_l2915_e;
                            let val = self.v_OUTER_D;
                            buf.set(key, val)
                        });
                        if pb::truth(
                            (if ((self.v_enemyFlipTimer.clone()).get(v_l2915_e)) <= (0.0) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            v_l2915_step = (if pb::truth(
                                (if ({
                                    let arg_0: f64 = self.v_playerLane;
                                    let arg_1: f64 = (self.v_enemyLane.clone()).get(v_l2915_e);
                                    self.f_laneDiff(arg_0, arg_1)
                                }) > (0.0)
                                {
                                    1.0
                                } else {
                                    0.0
                                }),
                            ) {
                                1.0
                            } else {
                                (-(1.0))
                            });
                            let _ = ({
                                let buf = self.v_enemyLane.clone();
                                let key = v_l2915_e;
                                let val = ({
                                    let arg_0: f64 = (((self.v_enemyLane.clone()).get(v_l2915_e))
                                        + (v_l2915_step));
                                    self.f_wrapLane(arg_0)
                                });
                                buf.set(key, val)
                            });
                            let _ = ({
                                let buf = self.v_enemyFlipTimer.clone();
                                let key = v_l2915_e;
                                let val = 0.45;
                                buf.set(key, val)
                            });
                        }
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_fireShot(&mut self) -> f64 {
        let mut v_l1812_i: f64 = f64::NAN;
        v_l1812_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1812_i;
                        v_l1812_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l1812_i) < (self.v_MAX_SHOTS) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if !pb::truth((self.v_shotActive.clone()).get(v_l1812_i)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_shotActive.clone();
                        let key = v_l1812_i;
                        let val = 1.0;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_shotLane.clone();
                        let key = v_l1812_i;
                        let val = self.v_playerLane;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_shotD.clone();
                        let key = v_l1812_i;
                        let val = ((self.v_OUTER_D) - (0.04));
                        buf.set(key, val)
                    });
                    return f64::NAN;
                }
            }
        }
        f64::NAN
    }
    fn f_laneDiff(&mut self, mut v_l1626_target: f64, mut v_l1626_current: f64) -> f64 {
        let mut v_l1626_d: f64 = f64::NAN;
        v_l1626_d = (({
            let arg_0: f64 = v_l1626_target;
            self.f_wrapLane(arg_0)
        }) - ({
            let arg_0: f64 = v_l1626_current;
            self.f_wrapLane(arg_0)
        }));
        if pb::truth(
            (if (v_l1626_d) > ((self.v_NUM_LANES) / (2.0)) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l1626_d = ((v_l1626_d) - (self.v_NUM_LANES));
        }
        if pb::truth(
            (if (v_l1626_d) < ((-(self.v_NUM_LANES)) / (2.0)) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l1626_d = ((v_l1626_d) + (self.v_NUM_LANES));
        }
        return v_l1626_d;
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l5912_index: f64,
        mut v_l5912_x: f64,
        mut v_l5912_y: f64,
    ) -> f64 {
        let mut v_l5912_angle: f64 = f64::NAN;
        let mut v_l5912_d: f64 = f64::NAN;
        let mut v_l5912_depthShade: f64 = f64::NAN;
        let mut v_l5912_dx: f64 = f64::NAN;
        let mut v_l5912_dy: f64 = f64::NAN;
        let mut v_l5912_eIdx: f64 = f64::NAN;
        let mut v_l5912_h: f64 = f64::NAN;
        let mut v_l5912_lane: f64 = f64::NAN;
        let mut v_l5912_laneFloat: f64 = f64::NAN;
        let mut v_l5912_laneFrac: f64 = f64::NAN;
        let mut v_l5912_onPit: f64 = f64::NAN;
        let mut v_l5912_onRim: f64 = f64::NAN;
        let mut v_l5912_onSpoke: f64 = f64::NAN;
        let mut v_l5912_s: f64 = f64::NAN;
        let mut v_l5912_sIdx: f64 = f64::NAN;
        let mut v_l5912_v: f64 = f64::NAN;
        v_l5912_h = 0.0;
        v_l5912_s = 0.0;
        v_l5912_v = 0.0;
        if pb::truth(
            (if (self.v_gameOverTimer) > (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (
                    0.0,
                    1.0,
                    (((f64::floor(((self.v_gameOverTimer) * (12.0)))) % (2.0)) * (0.8)),
                );
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
            return f64::NAN;
        }
        v_l5912_dx = ((v_l5912_x) - (0.5));
        v_l5912_dy = ((v_l5912_y) - (0.5));
        v_l5912_d = (if pb::truth(self.v_roundWeb) {
            ((hypot(v_l5912_dx, v_l5912_dy)) * (2.0))
        } else {
            ((max(f64::abs(v_l5912_dx), f64::abs(v_l5912_dy))) * (2.0))
        });
        if pb::truth((if (v_l5912_d) > (1.02) { 1.0 } else { 0.0 })) {
            let _ = ({
                self.pb.hsv(0.0, 0.0, 0.0);
                f64::NAN
            });
            return f64::NAN;
        }
        v_l5912_angle = atan2(v_l5912_dy, v_l5912_dx);
        if pb::truth((if (v_l5912_angle) < (0.0) { 1.0 } else { 0.0 })) {
            v_l5912_angle = ((v_l5912_angle) + (TAU));
        }
        v_l5912_laneFloat = (((v_l5912_angle) / (TAU)) * (self.v_NUM_LANES));
        v_l5912_lane = ((f64::floor(v_l5912_laneFloat)) % (self.v_NUM_LANES));
        v_l5912_laneFrac = ((v_l5912_laneFloat) - (f64::floor(v_l5912_laneFloat)));
        v_l5912_depthShade = ((0.04)
            + ((0.24)
                * ({
                    let (__x, __y): (f64, f64) = (pb::clamp(v_l5912_d, 0.0, 1.0), 1.4);
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                })));
        v_l5912_onRim = (if (v_l5912_d) >= ((self.v_OUTER_D) - (0.05)) {
            1.0
        } else {
            0.0
        });
        v_l5912_onPit = (if (v_l5912_d) <= ((self.v_INNER_D) + (0.05)) {
            1.0
        } else {
            0.0
        });
        v_l5912_onSpoke = ({
            let __lhs = (if (v_l5912_d) > (self.v_INNER_D) {
                1.0
            } else {
                0.0
            });
            if pb::truth(__lhs) {
                ({
                    let __lhs = (if (v_l5912_laneFrac) < (0.16) {
                        1.0
                    } else {
                        0.0
                    });
                    if !pb::truth(__lhs) {
                        (if (v_l5912_laneFrac) > (0.84) {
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
        v_l5912_h = 0.64;
        v_l5912_s = 1.0;
        v_l5912_v = ((v_l5912_depthShade) * (0.35));
        if pb::truth(
            ({
                let __lhs = v_l5912_onRim;
                if !pb::truth(__lhs) {
                    v_l5912_onSpoke
                } else {
                    __lhs
                }
            }),
        ) {
            v_l5912_v = ((v_l5912_depthShade) * (1.4));
        }
        if pb::truth(v_l5912_onPit) {
            v_l5912_h = 0.78;
            v_l5912_v = 0.18;
        }
        if pb::truth(
            ({
                let __lhs = (if (v_l5912_lane) == (self.v_playerLane) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (v_l5912_d) > (self.v_INNER_D) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l5912_h = 0.15;
            v_l5912_s = 0.9;
            v_l5912_v = max(v_l5912_v, ((v_l5912_depthShade) * (1.1)));
        }
        if pb::truth(
            (if (self.v_zapperFlash) > (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l5912_h = 0.52;
            v_l5912_s = 0.4;
            v_l5912_v = max(v_l5912_v, ((self.v_zapperFlash) * (2.5)));
        }
        v_l5912_sIdx = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l5912_sIdx;
                        v_l5912_sIdx += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l5912_sIdx) < (self.v_MAX_SHOTS) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if !pb::truth((self.v_shotActive.clone()).get(v_l5912_sIdx)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    continue;
                }
                if pb::truth(
                    ({
                        let __lhs =
                            (if ((self.v_shotLane.clone()).get(v_l5912_sIdx)) == (v_l5912_lane) {
                                1.0
                            } else {
                                0.0
                            });
                        if pb::truth(__lhs) {
                            (if (f64::abs(
                                ((v_l5912_d) - ((self.v_shotD.clone()).get(v_l5912_sIdx))),
                            )) < (0.075)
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
                    v_l5912_h = 0.33;
                    v_l5912_s = 1.0;
                    v_l5912_v = 1.0;
                }
            }
        }
        v_l5912_eIdx = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l5912_eIdx;
                        v_l5912_eIdx += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l5912_eIdx) < (self.v_MAX_ENEMIES) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if !pb::truth((self.v_enemyActive.clone()).get(v_l5912_eIdx)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    continue;
                }
                if pb::truth(
                    ({
                        let __lhs =
                            (if ((self.v_enemyLane.clone()).get(v_l5912_eIdx)) == (v_l5912_lane) {
                                1.0
                            } else {
                                0.0
                            });
                        if pb::truth(__lhs) {
                            (if (f64::abs(
                                ((v_l5912_d) - ((self.v_enemyD.clone()).get(v_l5912_eIdx))),
                            )) < (0.08)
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
                    v_l5912_h = 0.92;
                    v_l5912_s = 1.0;
                    v_l5912_v = ((0.45)
                        + ((0.55)
                            * (pb::clamp((self.v_enemyD.clone()).get(v_l5912_eIdx), 0.0, 1.0))));
                }
            }
        }
        if pb::truth(
            ({
                let __lhs = (if (v_l5912_lane) == (self.v_playerLane) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (v_l5912_d) >= ((self.v_OUTER_D) - (0.06)) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l5912_h = 0.14;
            v_l5912_s = 1.0;
            v_l5912_v = 1.0;
        }
        let _ = ({
            self.pb.hsv(v_l5912_h, v_l5912_s, v_l5912_v);
            f64::NAN
        });
        f64::NAN
    }
    fn f_resetGame(&mut self) -> f64 {
        let mut v_l2568_i: f64 = f64::NAN;
        self.v_playerLane = 0.0;
        self.v_zapperCharges = 1.0;
        self.v_zapperFlash = 0.0;
        self.v_spawnTimer = 0.6;
        self.v_waveDifficulty = 1.0;
        self.v_gameOverTimer = 0.0;
        v_l2568_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2568_i;
                        v_l2568_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2568_i) < (self.v_MAX_ENEMIES) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_enemyActive.clone();
                    let key = v_l2568_i;
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        v_l2568_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2568_i;
                        v_l2568_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2568_i) < (self.v_MAX_SHOTS) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_shotActive.clone();
                    let key = v_l2568_i;
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        let _ = self.f_spawnEnemy();
        let _ = self.f_spawnEnemy();
        f64::NAN
    }
    fn f_spawnEnemy(&mut self) -> f64 {
        let mut v_l2201_i: f64 = f64::NAN;
        v_l2201_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2201_i;
                        v_l2201_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2201_i) < (self.v_MAX_ENEMIES) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if !pb::truth((self.v_enemyActive.clone()).get(v_l2201_i)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_enemyActive.clone();
                        let key = v_l2201_i;
                        let val = 1.0;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_enemyLane.clone();
                        let key = v_l2201_i;
                        let val = f64::floor(
                            ({
                                let (__arg0,) = (self.v_NUM_LANES,);
                                self.pb.random(__arg0)
                            }),
                        );
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_enemyD.clone();
                        let key = v_l2201_i;
                        let val = self.v_INNER_D;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_enemySpeed.clone();
                        let key = v_l2201_i;
                        let val = (((0.14) + (self.pb.random(0.1))) * (self.v_waveDifficulty));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_enemyFlipTimer.clone();
                        let key = v_l2201_i;
                        let val = ((0.8) + (self.pb.random(1.2)));
                        buf.set(key, val)
                    });
                    return f64::NAN;
                }
            }
        }
        f64::NAN
    }
    fn f_toggleAutoPilot(&mut self, mut v_l823_v: f64) -> f64 {
        self.v_autoPilot = (if (v_l823_v) > (0.5) { 1.0 } else { 0.0 });
        f64::NAN
    }
    fn f_toggleRoundWeb(&mut self, mut v_l876_v: f64) -> f64 {
        self.v_roundWeb = (if (v_l876_v) > (0.5) { 1.0 } else { 0.0 });
        f64::NAN
    }
    fn f_triggerFire(&mut self) -> f64 {
        self.v_fireTriggered = 1.0;
        f64::NAN
    }
    fn f_triggerRotateLeft(&mut self) -> f64 {
        self.v_leftTriggered = 1.0;
        f64::NAN
    }
    fn f_triggerRotateRight(&mut self) -> f64 {
        self.v_rightTriggered = 1.0;
        f64::NAN
    }
    fn f_triggerSuperzapper(&mut self) -> f64 {
        self.v_zapTriggered = 1.0;
        f64::NAN
    }
    fn f_triggerZap(&mut self) -> f64 {
        let mut v_l2024_i: f64 = f64::NAN;
        if pb::truth(
            (if (self.v_zapperCharges) <= (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            return f64::NAN;
        }
        let _ = ({
            let old = self.v_zapperCharges;
            self.v_zapperCharges -= 1.0;
            old
        });
        self.v_zapperFlash = 0.35;
        v_l2024_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2024_i;
                        v_l2024_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2024_i) < (self.v_MAX_ENEMIES) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_enemyActive.clone();
                    let key = v_l2024_i;
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_wrapLane(&mut self, mut v_l1547_l: f64) -> f64 {
        return ((((v_l1547_l) % (self.v_NUM_LANES)) + (self.v_NUM_LANES)) % (self.v_NUM_LANES));
        f64::NAN
    }
}
