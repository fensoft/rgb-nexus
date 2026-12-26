// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/wy96bdmQBtFu8vxev
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 6f95bf5bb4561576094b9dd9917b02e2c79cf7db276b1036cea5e04b231ae9dd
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
    id: "pixelblaze:6f95bf5bb4561576094b9dd9917b02e2c79cf7db276b1036cea5e04b231ae9dd",
    name: "Snake 2D",
    source: "Pixelblaze",
    sha256: Some("880b9857d8540104b0cfa7e6883eaad96a330f44ba814a897f461fb751786730"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Speed", "number", 0, 100, 50),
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
    v_adjDeflection: f64,
    v_adjSpeed: f64,
    v_bearing: f64,
    v_cornerDist: f64,
    v_cx: f64,
    v_cy: f64,
    v_deflection: f64,
    v_deviation: f64,
    v_edge: f64,
    v_edgePct: f64,
    v_escapeDeflection: f64,
    v_h: f64,
    v_height: f64,
    v_livecount: f64,
    v_matrix: Grid,
    v_maxDeflection: f64,
    v_nominalDecay: f64,
    v_nominalDeflection: f64,
    v_nominalDelta: f64,
    v_nominalSpeed: f64,
    v_posX: f64,
    v_posY: f64,
    v_proximity: f64,
    v_radius: f64,
    v_s: f64,
    v_secondcolor: f64,
    v_speed: f64,
    v_t1: f64,
    v_t2: f64,
    v_thisTurn: f64,
    v_timer: f64,
    v_towardsAngle: f64,
    v_v: f64,
    v_width: f64,
    v_x: f64,
    v_y: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_adjDeflection = f64::NAN;
        self.v_adjSpeed = f64::NAN;
        self.v_bearing = f64::NAN;
        self.v_cornerDist = f64::NAN;
        self.v_cx = f64::NAN;
        self.v_cy = f64::NAN;
        self.v_deflection = f64::NAN;
        self.v_deviation = f64::NAN;
        self.v_edge = f64::NAN;
        self.v_edgePct = f64::NAN;
        self.v_escapeDeflection = f64::NAN;
        self.v_h = f64::NAN;
        self.v_height = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_maxDeflection = f64::NAN;
        self.v_nominalDecay = f64::NAN;
        self.v_nominalDeflection = f64::NAN;
        self.v_nominalDelta = f64::NAN;
        self.v_nominalSpeed = f64::NAN;
        self.v_posX = f64::NAN;
        self.v_posY = f64::NAN;
        self.v_proximity = f64::NAN;
        self.v_radius = f64::NAN;
        self.v_s = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_thisTurn = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_towardsAngle = f64::NAN;
        self.v_v = f64::NAN;
        self.v_width = f64::NAN;
        self.v_x = f64::NAN;
        self.v_y = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_width = 16.0;
        self.v_edgePct = 0.15;
        self.v_radius = (((f64::sqrt(132.0)) * (3.0)) / (16.0));
        self.v_nominalDecay = 0.98;
        self.v_maxDeflection = 0.2;
        self.v_nominalDeflection = 0.1;
        self.v_nominalSpeed = 0.02;
        self.v_speed = self.v_nominalSpeed;
        self.v_height = ((132.0) / (self.v_width));
        self.v_posX = 0.0;
        self.v_posY = 0.0;
        self.v_bearing = ((PI) / (4.0));
        self.v_deflection = self.v_nominalDeflection;
        self.v_adjSpeed = 0.0;
        self.v_adjDeflection = 0.0;
        self.v_thisTurn = 0.0;
        self.v_nominalDelta = 15.0;
        self.v_cx = ((self.v_width) / (2.0));
        self.v_cy = ((self.v_height) / (2.0));
        self.v_cornerDist = hypot(self.v_cx, self.v_cy);
        self.v_edge = ((min(self.v_width, self.v_height)) * (self.v_edgePct));
        self.v_escapeDeflection = 0.0;
        self.v_matrix = Grid::zeros(self.v_width);
        let _ = ({
            let items = self.v_matrix.clone();
            let dest = items.clone();
            for ix in 0..items.length() as usize {
                let mut v_l2021_v = items.row(ix as f64);
                let next = Buffer::zeros(self.v_height);
                dest.set(ix as f64, next);
            }
            f64::NAN
        });
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSpeed(arg_0)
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
    fn f_angleDiff(&mut self, mut v_l4801_angle: f64, mut v_l4801_target: f64) -> f64 {
        return ((pb::modulo((((v_l4801_angle) - (v_l4801_target)) + (PI)), TAU)) - (PI));
        f64::NAN
    }
    fn f_avoidWalls(&mut self) -> f64 {
        let mut v_l3022_towardsVecX: f64 = f64::NAN;
        let mut v_l3022_towardsVecY: f64 = f64::NAN;
        let mut v_l3022_willEscape: f64 = f64::NAN;
        v_l3022_towardsVecX = 0.0;
        v_l3022_towardsVecY = 0.0;
        if pb::truth(
            (if ((self.v_width) - (self.v_posX)) < (self.v_edge) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l3022_towardsVecX = 1.0;
        }
        if pb::truth(
            (if ((self.v_height) - (self.v_posY)) < (self.v_edge) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l3022_towardsVecY = 1.0;
        }
        if pb::truth(
            (if (self.v_posX) < (self.v_edge) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l3022_towardsVecX = (-(1.0));
        }
        if pb::truth(
            (if (self.v_posY) < (self.v_edge) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l3022_towardsVecY = (-(1.0));
        }
        if pb::truth(
            ({
                let __lhs = (if (v_l3022_towardsVecX) == (0.0) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (v_l3022_towardsVecY) == (0.0) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            if pb::truth(self.v_escapeDeflection) {
                self.v_deflection = ((self.v_nominalDeflection)
                    * (if pb::truth(
                        (if (self.pb.random(2.0)) > (1.0) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        (-(1.0))
                    } else {
                        1.0
                    }));
                self.v_thisTurn = ({
                    self.v_escapeDeflection = 0.0;
                    self.v_escapeDeflection
                });
            }
            return f64::NAN;
        }
        self.v_towardsAngle = (((atan2(v_l3022_towardsVecY, v_l3022_towardsVecX)) + (TAU)) % (TAU));
        if pb::truth(
            (if ((v_l3022_towardsVecX) * (v_l3022_towardsVecY)) != (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_escapeDeflection = ({
                let __lhs = self.v_escapeDeflection;
                if !pb::truth(__lhs) {
                    self.v_maxDeflection
                } else {
                    __lhs
                }
            });
        } else {
            self.v_deviation = ({
                let arg_0: f64 = self.v_bearing;
                let arg_1: f64 = self.v_towardsAngle;
                self.f_angleDiff(arg_0, arg_1)
            });
            self.v_escapeDeflection =
                (if pb::truth((if (self.v_deviation) > (0.0) { 1.0 } else { 0.0 })) {
                    self.v_maxDeflection
                } else {
                    (-(self.v_maxDeflection))
                });
        }
        v_l3022_willEscape = (if (f64::abs(
            ({
                let arg_0: f64 = ((self.v_towardsAngle) + (PI));
                let arg_1: f64 = self.v_bearing;
                self.f_angleDiff(arg_0, arg_1)
            }),
        )) < ((PI) / (8.0))
        {
            1.0
        } else {
            0.0
        });
        self.v_deflection = (if pb::truth(v_l3022_willEscape) {
            0.0
        } else {
            self.v_escapeDeflection
        });
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l2045_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(((6.0) / (65.535)));
        self.v_t2 = self.pb.time(((30.0) / (65.535)));
        let _ = ({
            let arg_0: f64 = v_l2045_delta;
            self.f_changeDirRandomly(arg_0)
        });
        let _ = self.f_avoidWalls();
        self.v_adjSpeed = (((self.v_speed)
            * ({
                let arg_0: f64 = self.v_t2;
                self.f_wander(arg_0)
            }))
            * ((0.5)
                + ((hypot(((self.v_posX) - (self.v_cx)), ((self.v_posY) - (self.v_cy))))
                    / (self.v_cornerDist))));
        self.v_adjDeflection = (((((self.v_deflection) * (self.v_adjSpeed))
            / (self.v_nominalSpeed))
            * (v_l2045_delta))
            / (self.v_nominalDelta));
        self.v_bearing = pb::modulo(((self.v_bearing) + (self.v_adjDeflection)), TAU);
        let _ = self.f_slither();
        self.v_posX =
            ((self.v_posX) + (((self.v_adjSpeed) * (v_l2045_delta)) * (f64::cos(self.v_bearing))));
        self.v_posY =
            ((self.v_posY) + (((self.v_adjSpeed) * (v_l2045_delta)) * (f64::sin(self.v_bearing))));
        let _ = self.f_bounceOffWalls();
        let _ = self.f_prerender();
        f64::NAN
    }
    fn f_bounceOffWalls(&mut self) -> f64 {
        if pb::truth(
            ({
                let __lhs = (if (self.v_posX) <= (0.0) { 1.0 } else { 0.0 });
                if !pb::truth(__lhs) {
                    (if (self.v_posX) >= (self.v_width) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            self.v_bearing = ((-(self.v_bearing)) + (PI));
            self.v_posX = pb::clamp(self.v_posX, 0.0, self.v_width);
        }
        if pb::truth(
            ({
                let __lhs = (if (self.v_posY) <= (0.0) { 1.0 } else { 0.0 });
                if !pb::truth(__lhs) {
                    (if (self.v_posY) >= (self.v_height) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            self.v_bearing = ((self.v_bearing) * (-(1.0)));
            self.v_posY = pb::clamp(self.v_posY, 0.0, self.v_height);
        }
        f64::NAN
    }
    fn f_changeDirRandomly(&mut self, mut v_l2871__delta: f64) -> f64 {
        if pb::truth(
            (if (self.pb.random(((30.0) * (v_l2871__delta)))) < (1.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_deflection = ((self.v_deflection) * (-(1.0)));
        }
        f64::NAN
    }
    fn f_plotAngle(&mut self, mut v_l6568_a: f64, mut v_l6568_x: f64, mut v_l6568_y: f64) -> f64 {
        let mut v_l6568_ad: f64 = f64::NAN;
        let mut v_l6568_bx: f64 = f64::NAN;
        let mut v_l6568_by: f64 = f64::NAN;
        let mut v_l6568_dist: f64 = f64::NAN;
        let mut v_l6568_hc: f64 = f64::NAN;
        let mut v_l6568_pixelAng: f64 = f64::NAN;
        let mut v_l6568_vc: f64 = f64::NAN;
        v_l6568_x = ((v_l6568_x) - (self.v_cx));
        v_l6568_y = ((v_l6568_y) - (self.v_cy));
        v_l6568_pixelAng = atan2(v_l6568_y, v_l6568_x);
        v_l6568_ad = f64::abs(
            ({
                let arg_0: f64 = v_l6568_a;
                let arg_1: f64 = v_l6568_pixelAng;
                self.f_angleDiff(arg_0, arg_1)
            }),
        );
        v_l6568_hc = (((self.v_width) - ((2.0) * (self.v_edge))) / (2.0));
        v_l6568_vc = (((self.v_height) - ((2.0) * (self.v_edge))) / (2.0));
        v_l6568_bx = f64::cos(v_l6568_a);
        v_l6568_by = f64::sin(v_l6568_a);
        v_l6568_dist = ((f64::abs((((v_l6568_x) * (v_l6568_by)) - ((v_l6568_y) * (v_l6568_bx)))))
            / (hypot(v_l6568_bx, v_l6568_by)));
        if pb::truth(
            ({
                let __lhs = ({
                    let __lhs = (if (f64::abs(v_l6568_x)) < (v_l6568_hc) {
                        1.0
                    } else {
                        0.0
                    });
                    if pb::truth(__lhs) {
                        (if (f64::abs(v_l6568_y)) < (v_l6568_vc) {
                            1.0
                        } else {
                            0.0
                        })
                    } else {
                        __lhs
                    }
                });
                if pb::truth(__lhs) {
                    (if (v_l6568_ad) < ((PI) / (2.0)) {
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
                self.pb.hsv(0.0, 0.0, ((1.0) - ((v_l6568_dist) * (2.0))));
                f64::NAN
            });
        }
        f64::NAN
    }
    fn f_prerender(&mut self) -> f64 {
        let mut v_l5357_decay: f64 = f64::NAN;
        let mut v_l5357_distanceToHead: f64 = f64::NAN;
        let mut v_l5357_speedFactor: f64 = f64::NAN;
        v_l5357_decay = ({
            let (__x, __y): (f64, f64) = (
                2.0,
                ((f64::log2(self.v_nominalDecay)) / ((self.v_nominalSpeed) / (self.v_adjSpeed))),
            );
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        });
        v_l5357_speedFactor = ((self.v_adjSpeed) / (self.v_nominalSpeed));
        let _ = ({
            self.v_x = 0.0;
            self.v_x
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_x;
                        self.v_x += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_x) < (self.v_width) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    self.v_y = 0.0;
                    self.v_y
                });
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = self.v_y;
                                self.v_y += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (self.v_y) < (self.v_height) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        let _ = ({
                            let buf = (self.v_matrix.clone()).row(f64::trunc(self.v_x));
                            let key = f64::trunc(self.v_y);
                            let val = ((buf.get(key)) * (v_l5357_decay));
                            buf.set(key, val)
                        });
                        v_l5357_distanceToHead =
                            hypot(((self.v_posX) - (self.v_x)), ((self.v_posY) - (self.v_y)));
                        if pb::truth(
                            (if (v_l5357_distanceToHead) > (self.v_radius) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            continue;
                        }
                        self.v_proximity = ((1.0) - ((v_l5357_distanceToHead) / (self.v_radius)));
                        let _ = ({
                            let buf = (self.v_matrix.clone()).row(f64::trunc(self.v_x));
                            let key = f64::trunc(self.v_y);
                            let val = min(
                                1.0,
                                ((((self.v_matrix.clone()).row(f64::trunc(self.v_x)))
                                    .get(f64::trunc(self.v_y)))
                                    + (({
                                        let (__x, __y): (f64, f64) = (self.v_proximity, 6.0);
                                        if __x.abs() == 1.0 && !__y.is_finite() {
                                            f64::NAN
                                        } else {
                                            pow(__x, __y)
                                        }
                                    }) * (v_l5357_speedFactor))),
                            );
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l6022_index: f64,
        mut v_l6022_x: f64,
        mut v_l6022_y: f64,
    ) -> f64 {
        self.v_v = ((self.v_matrix.clone()).row(f64::trunc(((v_l6022_x) * (self.v_width)))))
            .get(f64::trunc(((v_l6022_y) * (self.v_height))));
        self.v_s = ((1.0)
            - ({
                let (__x, __y): (f64, f64) = (self.v_v, 8.0);
                if __x.abs() == 1.0 && !__y.is_finite() {
                    f64::NAN
                } else {
                    pow(__x, __y)
                }
            }));
        self.v_h = (((self.v_v) / (4.0)) + (self.v_t1));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, ((self.v_v) * (self.v_v)));
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l832__v: f64) -> f64 {
        self.v_speed = (((2.0) * (self.v_nominalSpeed)) * (v_l832__v));
        f64::NAN
    }
    fn f_slither(&mut self) -> f64 {
        self.v_thisTurn = ((self.v_thisTurn) + (self.v_adjDeflection));
        if pb::truth(
            (if (f64::abs(self.v_thisTurn)) > (PI) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_deflection = ((self.v_deflection) * (-(1.0)));
            self.v_thisTurn = 0.0;
        }
        f64::NAN
    }
    fn f_wander(&mut self, mut v_l4441_t: f64) -> f64 {
        v_l4441_t = ((v_l4441_t) * (49.261));
        return ((0.6)
            + (((((3.0) * (wave(((v_l4441_t) / (2.0))))) * (wave(((v_l4441_t) / (3.0)))))
                * (wave(((v_l4441_t) / (5.0)))))
                * (wave(((v_l4441_t) / (7.0))))));
        f64::NAN
    }
}
