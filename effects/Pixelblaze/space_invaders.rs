// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/V1b3C0d3dByG00Gle
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: aae31f1e56bd866fc1a21e9efb8a34a8bb35118bf5390a5dfd9729a4a043366a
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
    id: "pixelblaze:aae31f1e56bd866fc1a21e9efb8a34a8bb35118bf5390a5dfd9729a4a043366a",
    name: "Space Invaders",
    source: "Pixelblaze",
    sha256: Some("aae31f1e56bd866fc1a21e9efb8a34a8bb35118bf5390a5dfd9729a4a043366a"),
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
    v_GRID: f64,
    v_INV_COLS: f64,
    v_INV_ROWS: f64,
    v_SHELTER_Y: f64,
    v_bulletTimer: f64,
    v_eBulletX: f64,
    v_eBulletY: f64,
    v_gameOver: f64,
    v_gameOverTimer: f64,
    v_invDir: f64,
    v_invMoveTimer: f64,
    v_invOffsetX: f64,
    v_invOffsetY: f64,
    v_invStepDelay: f64,
    v_invaders: Buffer,
    v_moveCooldown: f64,
    v_pBulletX: f64,
    v_pBulletY: f64,
    v_playerLives: f64,
    v_playerX: f64,
    v_score: f64,
    v_shelterHP: Buffer,
    v_shelterX: Buffer,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_GRID = f64::NAN;
        self.v_INV_COLS = f64::NAN;
        self.v_INV_ROWS = f64::NAN;
        self.v_SHELTER_Y = f64::NAN;
        self.v_bulletTimer = f64::NAN;
        self.v_eBulletX = f64::NAN;
        self.v_eBulletY = f64::NAN;
        self.v_gameOver = f64::NAN;
        self.v_gameOverTimer = f64::NAN;
        self.v_invDir = f64::NAN;
        self.v_invMoveTimer = f64::NAN;
        self.v_invOffsetX = f64::NAN;
        self.v_invOffsetY = f64::NAN;
        self.v_invStepDelay = f64::NAN;
        self.v_moveCooldown = f64::NAN;
        self.v_pBulletX = f64::NAN;
        self.v_pBulletY = f64::NAN;
        self.v_playerLives = f64::NAN;
        self.v_playerX = f64::NAN;
        self.v_score = f64::NAN;
        self.v_GRID = 16.0;
        self.v_playerX = 7.0;
        self.v_playerLives = 3.0;
        self.v_score = 0.0;
        self.v_gameOver = 0.0;
        self.v_gameOverTimer = 0.0;
        self.v_moveCooldown = 0.0;
        self.v_pBulletX = (-(1.0));
        self.v_pBulletY = (-(1.0));
        self.v_eBulletX = (-(1.0));
        self.v_eBulletY = (-(1.0));
        self.v_INV_ROWS = 3.0;
        self.v_INV_COLS = 6.0;
        self.v_invaders = Buffer::zeros(((self.v_INV_ROWS) * (self.v_INV_COLS)));
        self.v_invOffsetX = 1.0;
        self.v_invOffsetY = 1.0;
        self.v_invDir = 1.0;
        self.v_invMoveTimer = 0.0;
        self.v_invStepDelay = 0.6;
        self.v_SHELTER_Y = 12.0;
        self.v_shelterX = Buffer::from_vec(vec![2.0, 3.0, 6.0, 7.0, 9.0, 10.0, 13.0, 14.0]);
        self.v_shelterHP = Buffer::zeros(8.0);
        self.v_bulletTimer = 0.0;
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
    fn f_beforeRender(&mut self, mut v_l2400_delta: f64) -> f64 {
        let mut v_l2400_aliveCount: f64 = f64::NAN;
        let mut v_l2400_c: f64 = f64::NAN;
        let mut v_l2400_dt: f64 = f64::NAN;
        let mut v_l2400_i: f64 = f64::NAN;
        let mut v_l2400_idx: f64 = f64::NAN;
        let mut v_l2400_ix: f64 = f64::NAN;
        let mut v_l2400_iy: f64 = f64::NAN;
        let mut v_l2400_maxX: f64 = f64::NAN;
        let mut v_l2400_maxY: f64 = f64::NAN;
        let mut v_l2400_minX: f64 = f64::NAN;
        let mut v_l2400_r: f64 = f64::NAN;
        let mut v_l2400_s: f64 = f64::NAN;
        let mut v_l2400_shooterCol: f64 = f64::NAN;
        v_l2400_dt = ((v_l2400_delta) / (1000.0));
        self.v_moveCooldown = 0.0;
        if pb::truth(self.v_gameOver) {
            self.v_gameOverTimer = ((self.v_gameOverTimer) + (v_l2400_dt));
            if pb::truth(
                (if (self.v_gameOverTimer) > (4.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                let _ = self.f_resetGame();
            }
            return f64::NAN;
        }
        self.v_bulletTimer = ((self.v_bulletTimer) + (v_l2400_dt));
        if pb::truth(
            (if (self.v_bulletTimer) >= (0.06) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_bulletTimer = 0.0;
            if pb::truth((if (self.v_pBulletY) >= (0.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let old = self.v_pBulletY;
                    self.v_pBulletY -= 1.0;
                    old
                });
                if pb::truth((if (self.v_pBulletY) >= (0.0) { 1.0 } else { 0.0 })) {
                    if pb::truth(
                        ({
                            let arg_0: f64 = self.v_pBulletX;
                            let arg_1: f64 = self.v_pBulletY;
                            self.f_damageShelter(arg_0, arg_1)
                        }),
                    ) {
                        self.v_pBulletY = (-(1.0));
                    } else {
                        v_l2400_r = 0.0;
                        {
                            let mut initial = true;
                            while self.fuel > 0 {
                                self.fuel -= 1;
                                if !initial {
                                    let _ = ({
                                        let old = v_l2400_r;
                                        v_l2400_r += 1.0;
                                        old
                                    });
                                }
                                initial = false;
                                if !pb::truth(
                                    (if (v_l2400_r) < (self.v_INV_ROWS) {
                                        1.0
                                    } else {
                                        0.0
                                    }),
                                ) {
                                    break;
                                }
                                v_l2400_c = 0.0;
                                {
                                    let mut initial = true;
                                    while self.fuel > 0 {
                                        self.fuel -= 1;
                                        if !initial {
                                            let _ = ({
                                                let old = v_l2400_c;
                                                v_l2400_c += 1.0;
                                                old
                                            });
                                        }
                                        initial = false;
                                        if !pb::truth(
                                            (if (v_l2400_c) < (self.v_INV_COLS) {
                                                1.0
                                            } else {
                                                0.0
                                            }),
                                        ) {
                                            break;
                                        }
                                        v_l2400_idx =
                                            (((v_l2400_r) * (self.v_INV_COLS)) + (v_l2400_c));
                                        if pb::truth((self.v_invaders.clone()).get(v_l2400_idx)) {
                                            v_l2400_ix =
                                                ((self.v_invOffsetX) + ((v_l2400_c) * (2.0)));
                                            v_l2400_iy =
                                                ((self.v_invOffsetY) + ((v_l2400_r) * (2.0)));
                                            if pb::truth(
                                                ({
                                                    let __lhs =
                                                        (if (v_l2400_ix) == (self.v_pBulletX) {
                                                            1.0
                                                        } else {
                                                            0.0
                                                        });
                                                    if pb::truth(__lhs) {
                                                        (if (v_l2400_iy) == (self.v_pBulletY) {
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
                                                    let buf = self.v_invaders.clone();
                                                    let key = v_l2400_idx;
                                                    let val = 0.0;
                                                    buf.set(key, val)
                                                });
                                                self.v_pBulletY = (-(1.0));
                                                self.v_score = ((self.v_score)
                                                    + (((self.v_INV_ROWS) - (v_l2400_r)) * (10.0)));
                                                self.v_invStepDelay =
                                                    max(0.12, ((self.v_invStepDelay) * (0.93)));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if pb::truth((if (self.v_eBulletY) >= (0.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let old = self.v_eBulletY;
                    self.v_eBulletY += 1.0;
                    old
                });
                if pb::truth(
                    (if (self.v_eBulletY) >= (self.v_GRID) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    self.v_eBulletY = (-(1.0));
                } else {
                    if pb::truth(
                        ({
                            let arg_0: f64 = self.v_eBulletX;
                            let arg_1: f64 = self.v_eBulletY;
                            self.f_damageShelter(arg_0, arg_1)
                        }),
                    ) {
                        self.v_eBulletY = (-(1.0));
                    } else {
                        if pb::truth(
                            ({
                                let __lhs = (if (self.v_eBulletY) == ((self.v_GRID) - (1.0)) {
                                    1.0
                                } else {
                                    0.0
                                });
                                if pb::truth(__lhs) {
                                    (if (self.v_eBulletX) == (self.v_playerX) {
                                        1.0
                                    } else {
                                        0.0
                                    })
                                } else {
                                    __lhs
                                }
                            }),
                        ) {
                            self.v_eBulletY = (-(1.0));
                            let _ = ({
                                let old = self.v_playerLives;
                                self.v_playerLives -= 1.0;
                                old
                            });
                            if pb::truth(
                                (if (self.v_playerLives) <= (0.0) {
                                    1.0
                                } else {
                                    0.0
                                }),
                            ) {
                                self.v_playerLives = 0.0;
                                self.v_gameOver = 1.0;
                                self.v_gameOverTimer = 0.0;
                            }
                        }
                    }
                }
            }
        }
        self.v_invMoveTimer = ((self.v_invMoveTimer) + (v_l2400_dt));
        if pb::truth(
            (if (self.v_invMoveTimer) >= (self.v_invStepDelay) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_invMoveTimer = 0.0;
            v_l2400_minX = self.v_GRID;
            v_l2400_maxX = (-(1.0));
            v_l2400_maxY = (-(1.0));
            v_l2400_aliveCount = 0.0;
            v_l2400_r = 0.0;
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !initial {
                        let _ = ({
                            let old = v_l2400_r;
                            v_l2400_r += 1.0;
                            old
                        });
                    }
                    initial = false;
                    if !pb::truth(
                        (if (v_l2400_r) < (self.v_INV_ROWS) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        break;
                    }
                    v_l2400_c = 0.0;
                    {
                        let mut initial = true;
                        while self.fuel > 0 {
                            self.fuel -= 1;
                            if !initial {
                                let _ = ({
                                    let old = v_l2400_c;
                                    v_l2400_c += 1.0;
                                    old
                                });
                            }
                            initial = false;
                            if !pb::truth(
                                (if (v_l2400_c) < (self.v_INV_COLS) {
                                    1.0
                                } else {
                                    0.0
                                }),
                            ) {
                                break;
                            }
                            if pb::truth(
                                (self.v_invaders.clone())
                                    .get((((v_l2400_r) * (self.v_INV_COLS)) + (v_l2400_c))),
                            ) {
                                let _ = ({
                                    let old = v_l2400_aliveCount;
                                    v_l2400_aliveCount += 1.0;
                                    old
                                });
                                v_l2400_ix = ((self.v_invOffsetX) + ((v_l2400_c) * (2.0)));
                                v_l2400_iy = ((self.v_invOffsetY) + ((v_l2400_r) * (2.0)));
                                v_l2400_minX = min(v_l2400_minX, v_l2400_ix);
                                v_l2400_maxX = max(v_l2400_maxX, v_l2400_ix);
                                v_l2400_maxY = max(v_l2400_maxY, v_l2400_iy);
                            }
                        }
                    }
                }
            }
            if pb::truth(
                (if (v_l2400_aliveCount) == (0.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_score = ((self.v_score) + (100.0));
                self.v_invOffsetX = 1.0;
                self.v_invOffsetY = 1.0;
                self.v_invDir = 1.0;
                self.v_invStepDelay = 0.5;
                v_l2400_i = 0.0;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l2400_i;
                                v_l2400_i += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l2400_i) < ((self.v_invaders.clone()).length()) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        let _ = ({
                            let buf = self.v_invaders.clone();
                            let key = v_l2400_i;
                            let val = 1.0;
                            buf.set(key, val)
                        });
                    }
                }
                v_l2400_s = 0.0;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l2400_s;
                                v_l2400_s += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l2400_s) < ((self.v_shelterHP.clone()).length()) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        let _ = ({
                            let buf = self.v_shelterHP.clone();
                            let key = v_l2400_s;
                            let val =
                                min(1.0, (((self.v_shelterHP.clone()).get(v_l2400_s)) + (0.5)));
                            buf.set(key, val)
                        });
                    }
                }
                return f64::NAN;
            }
            if pb::truth(
                (if (v_l2400_maxY) >= ((self.v_GRID) - (1.0)) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_playerLives = 0.0;
                self.v_gameOver = 1.0;
                self.v_gameOverTimer = 0.0;
                return f64::NAN;
            }
            if pb::truth(
                ({
                    let __lhs = ({
                        let __lhs = (if (self.v_invDir) > (0.0) { 1.0 } else { 0.0 });
                        if pb::truth(__lhs) {
                            (if (v_l2400_maxX) >= ((self.v_GRID) - (1.0)) {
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
                            let __lhs = (if (self.v_invDir) < (0.0) { 1.0 } else { 0.0 });
                            if pb::truth(__lhs) {
                                (if (v_l2400_minX) <= (0.0) { 1.0 } else { 0.0 })
                            } else {
                                __lhs
                            }
                        })
                    } else {
                        __lhs
                    }
                }),
            ) {
                self.v_invDir = (-(self.v_invDir));
                let _ = ({
                    let old = self.v_invOffsetY;
                    self.v_invOffsetY += 1.0;
                    old
                });
            } else {
                self.v_invOffsetX = ((self.v_invOffsetX) + (self.v_invDir));
            }
            v_l2400_r = 0.0;
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !initial {
                        let _ = ({
                            let old = v_l2400_r;
                            v_l2400_r += 1.0;
                            old
                        });
                    }
                    initial = false;
                    if !pb::truth(
                        (if (v_l2400_r) < (self.v_INV_ROWS) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        break;
                    }
                    v_l2400_c = 0.0;
                    {
                        let mut initial = true;
                        while self.fuel > 0 {
                            self.fuel -= 1;
                            if !initial {
                                let _ = ({
                                    let old = v_l2400_c;
                                    v_l2400_c += 1.0;
                                    old
                                });
                            }
                            initial = false;
                            if !pb::truth(
                                (if (v_l2400_c) < (self.v_INV_COLS) {
                                    1.0
                                } else {
                                    0.0
                                }),
                            ) {
                                break;
                            }
                            if pb::truth(
                                (self.v_invaders.clone())
                                    .get((((v_l2400_r) * (self.v_INV_COLS)) + (v_l2400_c))),
                            ) {
                                let _ = ({
                                    let arg_0: f64 = ((self.v_invOffsetX) + ((v_l2400_c) * (2.0)));
                                    let arg_1: f64 = ((self.v_invOffsetY) + ((v_l2400_r) * (2.0)));
                                    self.f_crushShelterAt(arg_0, arg_1)
                                });
                            }
                        }
                    }
                }
            }
            if pb::truth(
                ({
                    let __lhs = (if (self.v_eBulletY) < (0.0) { 1.0 } else { 0.0 });
                    if pb::truth(__lhs) {
                        (if (self.pb.random(1.0)) < (0.45) {
                            1.0
                        } else {
                            0.0
                        })
                    } else {
                        __lhs
                    }
                }),
            ) {
                v_l2400_shooterCol = f64::floor(
                    ({
                        let (__arg0,) = (self.v_INV_COLS,);
                        self.pb.random(__arg0)
                    }),
                );
                v_l2400_r = ((self.v_INV_ROWS) - (1.0));
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l2400_r;
                                v_l2400_r -= 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth((if (v_l2400_r) >= (0.0) { 1.0 } else { 0.0 })) {
                            break;
                        }
                        if pb::truth(
                            (self.v_invaders.clone())
                                .get((((v_l2400_r) * (self.v_INV_COLS)) + (v_l2400_shooterCol))),
                        ) {
                            self.v_eBulletX =
                                ((self.v_invOffsetX) + ((v_l2400_shooterCol) * (2.0)));
                            self.v_eBulletY =
                                (((self.v_invOffsetY) + ((v_l2400_r) * (2.0))) + (1.0));
                            break;
                        }
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_crushShelterAt(&mut self, mut v_l2161_gx: f64, mut v_l2161_gy: f64) -> f64 {
        let mut v_l2161_i: f64 = f64::NAN;
        if pb::truth(
            (if (v_l2161_gy) != (self.v_SHELTER_Y) {
                1.0
            } else {
                0.0
            }),
        ) {
            return f64::NAN;
        }
        v_l2161_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2161_i;
                        v_l2161_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l2161_i) < (8.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(
                    ({
                        let __lhs = (if ((self.v_shelterX.clone()).get(v_l2161_i)) == (v_l2161_gx) {
                            1.0
                        } else {
                            0.0
                        });
                        if pb::truth(__lhs) {
                            (if ((self.v_shelterHP.clone()).get(v_l2161_i)) > (0.0) {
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
                        let buf = self.v_shelterHP.clone();
                        let key = v_l2161_i;
                        let val = 0.0;
                        buf.set(key, val)
                    });
                }
            }
        }
        f64::NAN
    }
    fn f_damageShelter(&mut self, mut v_l1860_gx: f64, mut v_l1860_gy: f64) -> f64 {
        let mut v_l1860_i: f64 = f64::NAN;
        if pb::truth(
            (if (v_l1860_gy) != (self.v_SHELTER_Y) {
                1.0
            } else {
                0.0
            }),
        ) {
            return 0.0;
        }
        v_l1860_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1860_i;
                        v_l1860_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1860_i) < (8.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(
                    ({
                        let __lhs = (if ((self.v_shelterX.clone()).get(v_l1860_i)) == (v_l1860_gx) {
                            1.0
                        } else {
                            0.0
                        });
                        if pb::truth(__lhs) {
                            (if ((self.v_shelterHP.clone()).get(v_l1860_i)) > (0.0) {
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
                        let buf = self.v_shelterHP.clone();
                        let key = v_l1860_i;
                        let val = max(0.0, (((self.v_shelterHP.clone()).get(v_l1860_i)) - (0.34)));
                        buf.set(key, val)
                    });
                    return 1.0;
                }
            }
        }
        return 0.0;
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l6022_index: f64,
        mut v_l6022_x: f64,
        mut v_l6022_y: f64,
    ) -> f64 {
        let mut v_l6022_alienHue: f64 = f64::NAN;
        let mut v_l6022_c: f64 = f64::NAN;
        let mut v_l6022_gx: f64 = f64::NAN;
        let mut v_l6022_gy: f64 = f64::NAN;
        let mut v_l6022_hp: f64 = f64::NAN;
        let mut v_l6022_ix: f64 = f64::NAN;
        let mut v_l6022_iy: f64 = f64::NAN;
        let mut v_l6022_pulse: f64 = f64::NAN;
        let mut v_l6022_r: f64 = f64::NAN;
        let mut v_l6022_s: f64 = f64::NAN;
        let mut v_l6022_shieldHue: f64 = f64::NAN;
        let mut v_l6022_shieldVal: f64 = f64::NAN;
        v_l6022_gx = f64::floor(((v_l6022_x) * ((self.v_GRID) - (0.0001))));
        v_l6022_gy = f64::floor(((v_l6022_y) * ((self.v_GRID) - (0.0001))));
        if pb::truth(self.v_gameOver) {
            v_l6022_pulse = wave(self.pb.time(0.015));
            let _ = ({
                self.pb.hsv(0.0, 1.0, ((v_l6022_pulse) * (0.4)));
                f64::NAN
            });
            return f64::NAN;
        }
        if pb::truth(
            ({
                let __lhs = (if (v_l6022_gy) == ((self.v_GRID) - (1.0)) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (v_l6022_gx) == (self.v_playerX) {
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
                self.pb.hsv(0.5, 1.0, 1.0);
                f64::NAN
            });
            return f64::NAN;
        }
        if pb::truth(
            ({
                let __lhs = (if (v_l6022_gx) == (self.v_pBulletX) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (v_l6022_gy) == (self.v_pBulletY) {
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
                self.pb.hsv(0.0, 0.0, 1.0);
                f64::NAN
            });
            return f64::NAN;
        }
        if pb::truth(
            ({
                let __lhs = (if (v_l6022_gx) == (self.v_eBulletX) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (v_l6022_gy) == (self.v_eBulletY) {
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
                self.pb.hsv(0.08, 1.0, 1.0);
                f64::NAN
            });
            return f64::NAN;
        }
        if pb::truth(
            (if (v_l6022_gy) == (self.v_SHELTER_Y) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l6022_s = 0.0;
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !initial {
                        let _ = ({
                            let old = v_l6022_s;
                            v_l6022_s += 1.0;
                            old
                        });
                    }
                    initial = false;
                    if !pb::truth((if (v_l6022_s) < (8.0) { 1.0 } else { 0.0 })) {
                        break;
                    }
                    if pb::truth(
                        ({
                            let __lhs =
                                (if ((self.v_shelterX.clone()).get(v_l6022_s)) == (v_l6022_gx) {
                                    1.0
                                } else {
                                    0.0
                                });
                            if pb::truth(__lhs) {
                                (if ((self.v_shelterHP.clone()).get(v_l6022_s)) > (0.0) {
                                    1.0
                                } else {
                                    0.0
                                })
                            } else {
                                __lhs
                            }
                        }),
                    ) {
                        v_l6022_hp = (self.v_shelterHP.clone()).get(v_l6022_s);
                        v_l6022_shieldHue = ((v_l6022_hp) * (0.33));
                        v_l6022_shieldVal = ((0.25) + ((v_l6022_hp) * (0.75)));
                        let _ = ({
                            self.pb.hsv(v_l6022_shieldHue, 1.0, v_l6022_shieldVal);
                            f64::NAN
                        });
                        return f64::NAN;
                    }
                }
            }
        }
        v_l6022_r = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l6022_r;
                        v_l6022_r += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l6022_r) < (self.v_INV_ROWS) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l6022_c = 0.0;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l6022_c;
                                v_l6022_c += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l6022_c) < (self.v_INV_COLS) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        if pb::truth(
                            (self.v_invaders.clone())
                                .get((((v_l6022_r) * (self.v_INV_COLS)) + (v_l6022_c))),
                        ) {
                            v_l6022_ix = ((self.v_invOffsetX) + ((v_l6022_c) * (2.0)));
                            v_l6022_iy = ((self.v_invOffsetY) + ((v_l6022_r) * (2.0)));
                            if pb::truth(
                                ({
                                    let __lhs = (if (v_l6022_ix) == (v_l6022_gx) {
                                        1.0
                                    } else {
                                        0.0
                                    });
                                    if pb::truth(__lhs) {
                                        (if (v_l6022_iy) == (v_l6022_gy) {
                                            1.0
                                        } else {
                                            0.0
                                        })
                                    } else {
                                        __lhs
                                    }
                                }),
                            ) {
                                v_l6022_alienHue = ((0.85) - ((v_l6022_r) * (0.11)));
                                let _ = ({
                                    self.pb.hsv(v_l6022_alienHue, 1.0, 0.9);
                                    f64::NAN
                                });
                                return f64::NAN;
                            }
                        }
                    }
                }
            }
        }
        let _ = ({
            self.pb.hsv(0.0, 0.0, 0.0);
            f64::NAN
        });
        f64::NAN
    }
    fn f_resetGame(&mut self) -> f64 {
        let mut v_l1425_i: f64 = f64::NAN;
        let mut v_l1425_s: f64 = f64::NAN;
        self.v_playerX = 7.0;
        self.v_playerLives = 3.0;
        self.v_score = 0.0;
        self.v_gameOver = 0.0;
        self.v_moveCooldown = 0.0;
        self.v_pBulletY = (-(1.0));
        self.v_eBulletY = (-(1.0));
        self.v_invOffsetX = 1.0;
        self.v_invOffsetY = 1.0;
        self.v_invDir = 1.0;
        self.v_invStepDelay = 0.6;
        v_l1425_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1425_i;
                        v_l1425_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l1425_i) < ((self.v_invaders.clone()).length()) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_invaders.clone();
                    let key = v_l1425_i;
                    let val = 1.0;
                    buf.set(key, val)
                });
            }
        }
        v_l1425_s = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1425_s;
                        v_l1425_s += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l1425_s) < ((self.v_shelterHP.clone()).length()) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_shelterHP.clone();
                    let key = v_l1425_s;
                    let val = 1.0;
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_showNumberLives(&mut self) -> f64 {
        return self.v_playerLives;
        f64::NAN
    }
    fn f_showNumberScore(&mut self) -> f64 {
        return self.v_score;
        f64::NAN
    }
    fn f_triggerFire(&mut self) -> f64 {
        if pb::truth(self.v_gameOver) {
            let _ = self.f_resetGame();
            return f64::NAN;
        }
        if pb::truth((if (self.v_pBulletY) < (0.0) { 1.0 } else { 0.0 })) {
            self.v_pBulletX = self.v_playerX;
            self.v_pBulletY = ((self.v_GRID) - (2.0));
        }
        f64::NAN
    }
    fn f_triggerMoveLeft(&mut self) -> f64 {
        if pb::truth(
            ({
                let __lhs = ({
                    let __lhs = (if !pb::truth(self.v_gameOver) {
                        1.0
                    } else {
                        0.0
                    });
                    if pb::truth(__lhs) {
                        (if !pb::truth(self.v_moveCooldown) {
                            1.0
                        } else {
                            0.0
                        })
                    } else {
                        __lhs
                    }
                });
                if pb::truth(__lhs) {
                    (if (self.v_playerX) > (0.0) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
            let _ = ({
                let old = self.v_playerX;
                self.v_playerX -= 1.0;
                old
            });
            self.v_moveCooldown = 1.0;
        }
        f64::NAN
    }
    fn f_triggerMoveRight(&mut self) -> f64 {
        if pb::truth(
            ({
                let __lhs = ({
                    let __lhs = (if !pb::truth(self.v_gameOver) {
                        1.0
                    } else {
                        0.0
                    });
                    if pb::truth(__lhs) {
                        (if !pb::truth(self.v_moveCooldown) {
                            1.0
                        } else {
                            0.0
                        })
                    } else {
                        __lhs
                    }
                });
                if pb::truth(__lhs) {
                    (if (self.v_playerX) < ((self.v_GRID) - (1.0)) {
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
                let old = self.v_playerX;
                self.v_playerX += 1.0;
                old
            });
            self.v_moveCooldown = 1.0;
        }
        f64::NAN
    }
}
