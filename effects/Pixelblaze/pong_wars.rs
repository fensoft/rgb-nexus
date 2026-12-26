// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/VibeCodedByGoogle
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: eed3ae7383bc0c90fac1ba3e2c238ecdb442f75378639be732123119392aac3a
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
    id: "pixelblaze:eed3ae7383bc0c90fac1ba3e2c238ecdb442f75378639be732123119392aac3a",
    name: "Pong Wars",
    source: "Pixelblaze",
    sha256: Some("eed3ae7383bc0c90fac1ba3e2c238ecdb442f75378639be732123119392aac3a"),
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
    v_bx: Buffer,
    v_by: Buffer,
    v_firstFrame: f64,
    v_grid: Buffer,
    v_height: f64,
    v_hues: Buffer,
    v_minX: f64,
    v_minY: f64,
    v_resetTimer: f64,
    v_speed: f64,
    v_vx: Buffer,
    v_vy: Buffer,
    v_width: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_firstFrame = f64::NAN;
        self.v_height = f64::NAN;
        self.v_minX = f64::NAN;
        self.v_minY = f64::NAN;
        self.v_resetTimer = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_width = f64::NAN;
        self.v_width = 0.0;
        self.v_height = 0.0;
        self.v_minX = 1.0;
        self.v_minY = 1.0;
        self.v_firstFrame = 1.0;
        self.v_grid = Buffer::zeros(132.0);
        self.v_hues = Buffer::zeros(4.0);
        let _ = (self.v_hues.clone()).set(0.0, 0.0);
        let _ = (self.v_hues.clone()).set(1.0, 0.33);
        let _ = (self.v_hues.clone()).set(2.0, 0.66);
        let _ = (self.v_hues.clone()).set(3.0, 0.14);
        self.v_bx = Buffer::zeros(4.0);
        self.v_by = Buffer::zeros(4.0);
        self.v_vx = Buffer::zeros(4.0);
        self.v_vy = Buffer::zeros(4.0);
        self.v_speed = 0.015;
        self.v_resetTimer = 0.0;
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
    fn f_beforeRender(&mut self, mut v_l1292_delta: f64) -> f64 {
        let mut v_l1292_allSame: f64 = f64::NAN;
        let mut v_l1292_curGx: f64 = f64::NAN;
        let mut v_l1292_curGy: f64 = f64::NAN;
        let mut v_l1292_dt: f64 = f64::NAN;
        let mut v_l1292_firstTeam: f64 = f64::NAN;
        let mut v_l1292_gx: f64 = f64::NAN;
        let mut v_l1292_gy: f64 = f64::NAN;
        let mut v_l1292_i: f64 = f64::NAN;
        let mut v_l1292_j: f64 = f64::NAN;
        let mut v_l1292_nextX: f64 = f64::NAN;
        let mut v_l1292_nextY: f64 = f64::NAN;
        if pb::truth(self.v_firstFrame) {
            if pb::truth(
                ({
                    let __lhs = (if (self.v_minX) < (1.0) { 1.0 } else { 0.0 });
                    if pb::truth(__lhs) {
                        (if (self.v_minY) < (1.0) { 1.0 } else { 0.0 })
                    } else {
                        __lhs
                    }
                }),
            ) {
                self.v_width = ((pb::round(((1.0) / (self.v_minX)))) + (1.0));
                self.v_height = ((pb::round(((1.0) / (self.v_minY)))) + (1.0));
                self.v_firstFrame = 0.0;
                let _ = self.f_initGame();
            }
            return f64::NAN;
        }
        v_l1292_dt = min(v_l1292_delta, 50.0);
        v_l1292_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1292_i;
                        v_l1292_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1292_i) < (4.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                v_l1292_nextX = (((self.v_bx.clone()).get(v_l1292_i))
                    + (((self.v_vx.clone()).get(v_l1292_i)) * (v_l1292_dt)));
                v_l1292_nextY = (((self.v_by.clone()).get(v_l1292_i))
                    + (((self.v_vy.clone()).get(v_l1292_i)) * (v_l1292_dt)));
                if pb::truth((if (v_l1292_nextX) < (0.0) { 1.0 } else { 0.0 })) {
                    v_l1292_nextX = 0.0;
                    let _ = ({
                        let buf = self.v_vx.clone();
                        let key = v_l1292_i;
                        let val = f64::abs((self.v_vx.clone()).get(v_l1292_i));
                        buf.set(key, val)
                    });
                } else {
                    if pb::truth(
                        (if (v_l1292_nextX) >= (self.v_width) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        v_l1292_nextX = ((self.v_width) - (0.01));
                        let _ = ({
                            let buf = self.v_vx.clone();
                            let key = v_l1292_i;
                            let val = (-(f64::abs((self.v_vx.clone()).get(v_l1292_i))));
                            buf.set(key, val)
                        });
                    }
                }
                if pb::truth((if (v_l1292_nextY) < (0.0) { 1.0 } else { 0.0 })) {
                    v_l1292_nextY = 0.0;
                    let _ = ({
                        let buf = self.v_vy.clone();
                        let key = v_l1292_i;
                        let val = f64::abs((self.v_vy.clone()).get(v_l1292_i));
                        buf.set(key, val)
                    });
                } else {
                    if pb::truth(
                        (if (v_l1292_nextY) >= (self.v_height) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        v_l1292_nextY = ((self.v_height) - (0.01));
                        let _ = ({
                            let buf = self.v_vy.clone();
                            let key = v_l1292_i;
                            let val = (-(f64::abs((self.v_vy.clone()).get(v_l1292_i))));
                            buf.set(key, val)
                        });
                    }
                }
                v_l1292_gx = f64::floor(v_l1292_nextX);
                v_l1292_curGy = f64::floor((self.v_by.clone()).get(v_l1292_i));
                if pb::truth(
                    (if ((self.v_grid.clone())
                        .get((((v_l1292_curGy) * (self.v_width)) + (v_l1292_gx))))
                        != (v_l1292_i)
                    {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_grid.clone();
                        let key = (((v_l1292_curGy) * (self.v_width)) + (v_l1292_gx));
                        let val = v_l1292_i;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_vx.clone();
                        let key = v_l1292_i;
                        let val = (-((self.v_vx.clone()).get(v_l1292_i)));
                        buf.set(key, val)
                    });
                    v_l1292_nextX = (self.v_bx.clone()).get(v_l1292_i);
                }
                v_l1292_curGx = f64::floor(v_l1292_nextX);
                v_l1292_gy = f64::floor(v_l1292_nextY);
                if pb::truth(
                    (if ((self.v_grid.clone())
                        .get((((v_l1292_gy) * (self.v_width)) + (v_l1292_curGx))))
                        != (v_l1292_i)
                    {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_grid.clone();
                        let key = (((v_l1292_gy) * (self.v_width)) + (v_l1292_curGx));
                        let val = v_l1292_i;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_vy.clone();
                        let key = v_l1292_i;
                        let val = (-((self.v_vy.clone()).get(v_l1292_i)));
                        buf.set(key, val)
                    });
                    v_l1292_nextY = (self.v_by.clone()).get(v_l1292_i);
                }
                let _ = ({
                    let buf = self.v_bx.clone();
                    let key = v_l1292_i;
                    let val = v_l1292_nextX;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_by.clone();
                    let key = v_l1292_i;
                    let val = v_l1292_nextY;
                    buf.set(key, val)
                });
            }
        }
        v_l1292_firstTeam = (self.v_grid.clone()).get(0.0);
        v_l1292_allSame = 1.0;
        v_l1292_j = 1.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1292_j;
                        v_l1292_j += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1292_j) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(
                    (if ((self.v_grid.clone()).get(v_l1292_j)) != (v_l1292_firstTeam) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    v_l1292_allSame = 0.0;
                    break;
                }
            }
        }
        if pb::truth(v_l1292_allSame) {
            self.v_resetTimer = ((self.v_resetTimer) + (v_l1292_dt));
            if pb::truth(
                (if (self.v_resetTimer) > (3000.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_resetTimer = 0.0;
                let _ = self.f_initGame();
            }
        } else {
            self.v_resetTimer = 0.0;
        }
        f64::NAN
    }
    fn f_initGame(&mut self) -> f64 {
        let mut v_l608_angle: f64 = f64::NAN;
        let mut v_l608_i: f64 = f64::NAN;
        let mut v_l608_team: f64 = f64::NAN;
        let mut v_l608_x: f64 = f64::NAN;
        let mut v_l608_y: f64 = f64::NAN;
        v_l608_y = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l608_y;
                        v_l608_y += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l608_y) < (self.v_height) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l608_x = 0.0;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l608_x;
                                v_l608_x += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l608_x) < (self.v_width) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        v_l608_team = ((if pb::truth(
                            (if (v_l608_x) >= ((self.v_width) / (2.0)) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            1.0
                        } else {
                            0.0
                        }) + (if pb::truth(
                            (if (v_l608_y) >= ((self.v_height) / (2.0)) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            2.0
                        } else {
                            0.0
                        }));
                        let _ = ({
                            let buf = self.v_grid.clone();
                            let key = (((v_l608_y) * (self.v_width)) + (v_l608_x));
                            let val = v_l608_team;
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        v_l608_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l608_i;
                        v_l608_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l608_i) < (4.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_bx.clone();
                    let key = v_l608_i;
                    let val = ((if pb::truth(
                        (if ((v_l608_i) % (2.0)) == (0.0) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        0.25
                    } else {
                        0.75
                    }) * (self.v_width));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_by.clone();
                    let key = v_l608_i;
                    let val = ((if pb::truth((if (v_l608_i) < (2.0) { 1.0 } else { 0.0 })) {
                        0.25
                    } else {
                        0.75
                    }) * (self.v_height));
                    buf.set(key, val)
                });
                v_l608_angle = self.pb.random(((PI) * (2.0)));
                if pb::truth(
                    ({
                        let __lhs = (if (f64::abs(f64::cos(v_l608_angle))) < (0.2) {
                            1.0
                        } else {
                            0.0
                        });
                        if !pb::truth(__lhs) {
                            (if (f64::abs(f64::sin(v_l608_angle))) < (0.2) {
                                1.0
                            } else {
                                0.0
                            })
                        } else {
                            __lhs
                        }
                    }),
                ) {
                    v_l608_angle = ((v_l608_angle) + (0.4));
                }
                let _ = ({
                    let buf = self.v_vx.clone();
                    let key = v_l608_i;
                    let val = ((f64::cos(v_l608_angle)) * (self.v_speed));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_vy.clone();
                    let key = v_l608_i;
                    let val = ((f64::sin(v_l608_angle)) * (self.v_speed));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l3009_index: f64,
        mut v_l3009_x: f64,
        mut v_l3009_y: f64,
    ) -> f64 {
        let mut v_l3009_ballRadius: f64 = f64::NAN;
        let mut v_l3009_dist: f64 = f64::NAN;
        let mut v_l3009_dx: f64 = f64::NAN;
        let mut v_l3009_dy: f64 = f64::NAN;
        let mut v_l3009_gx: f64 = f64::NAN;
        let mut v_l3009_gy: f64 = f64::NAN;
        let mut v_l3009_h: f64 = f64::NAN;
        let mut v_l3009_i: f64 = f64::NAN;
        let mut v_l3009_intensity: f64 = f64::NAN;
        let mut v_l3009_px: f64 = f64::NAN;
        let mut v_l3009_py: f64 = f64::NAN;
        let mut v_l3009_s: f64 = f64::NAN;
        let mut v_l3009_team: f64 = f64::NAN;
        let mut v_l3009_v: f64 = f64::NAN;
        if pb::truth(self.v_firstFrame) {
            if pb::truth(
                ({
                    let __lhs = (if (v_l3009_x) > (0.0) { 1.0 } else { 0.0 });
                    if pb::truth(__lhs) {
                        (if (v_l3009_x) < (self.v_minX) {
                            1.0
                        } else {
                            0.0
                        })
                    } else {
                        __lhs
                    }
                }),
            ) {
                self.v_minX = v_l3009_x;
            }
            if pb::truth(
                ({
                    let __lhs = (if (v_l3009_y) > (0.0) { 1.0 } else { 0.0 });
                    if pb::truth(__lhs) {
                        (if (v_l3009_y) < (self.v_minY) {
                            1.0
                        } else {
                            0.0
                        })
                    } else {
                        __lhs
                    }
                }),
            ) {
                self.v_minY = v_l3009_y;
            }
            let _ = ({
                self.pb.rgb(0.0, 0.0, 0.0);
                f64::NAN
            });
            return f64::NAN;
        }
        v_l3009_px = ((v_l3009_x) * (self.v_width));
        v_l3009_py = ((v_l3009_y) * (self.v_height));
        v_l3009_gx = pb::clamp(f64::floor(v_l3009_px), 0.0, ((self.v_width) - (1.0)));
        v_l3009_gy = pb::clamp(f64::floor(v_l3009_py), 0.0, ((self.v_height) - (1.0)));
        v_l3009_team = (self.v_grid.clone()).get((((v_l3009_gy) * (self.v_width)) + (v_l3009_gx)));
        v_l3009_h = (self.v_hues.clone()).get(v_l3009_team);
        v_l3009_s = 1.0;
        v_l3009_v = 0.35;
        v_l3009_ballRadius = 1.0;
        v_l3009_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l3009_i;
                        v_l3009_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l3009_i) < (4.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                v_l3009_dx = (((self.v_bx.clone()).get(v_l3009_i)) - ((v_l3009_gx) + (0.5)));
                v_l3009_dy = (((self.v_by.clone()).get(v_l3009_i)) - ((v_l3009_gy) + (0.5)));
                v_l3009_dist = hypot(v_l3009_dx, v_l3009_dy);
                if pb::truth(
                    (if (v_l3009_dist) < (v_l3009_ballRadius) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    v_l3009_intensity = ((1.0) - ((v_l3009_dist) / (v_l3009_ballRadius)));
                    if pb::truth(
                        (if (v_l3009_intensity) > (0.1) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        v_l3009_h = (self.v_hues.clone()).get(v_l3009_i);
                        v_l3009_s = pb::mix(v_l3009_s, 0.2, v_l3009_intensity);
                        v_l3009_v = max(v_l3009_v, v_l3009_intensity);
                    }
                }
            }
        }
        let _ = ({
            self.pb.hsv(v_l3009_h, v_l3009_s, v_l3009_v);
            f64::NAN
        });
        f64::NAN
    }
}
