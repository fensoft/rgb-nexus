// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/w2BcxzPJYEmuwoimz
// Git author: zranger1
// Git repository: https://github.com/zranger1/PixelblazePatterns
// Git commit: 6592eeaf4e4d9e269b7cd570bc64d9a6fe731cfd
// Source: https://github.com/zranger1/PixelblazePatterns/blob/6592eeaf4e4d9e269b7cd570bc64d9a6fe731cfd/2D_and_3D/icefloes2d.js
// Source SHA-256: babb236ea92b28e445d2de137e16b20cb6c6f572e4e2ebca2ff8d0b1705630f4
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
    id: "pixelblaze:babb236ea92b28e445d2de137e16b20cb6c6f572e4e2ebca2ff8d0b1705630f4",
    name: "Ice Floes 2D",
    source: "Pixelblaze",
    sha256: Some("babb236ea92b28e445d2de137e16b20cb6c6f572e4e2ebca2ff8d0b1705630f4"),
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
    v_Points: Grid,
    v_frameTimer: f64,
    v_numPoints: f64,
    v_simulationSpeed: f64,
    v_speed: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_frameTimer = f64::NAN;
        self.v_numPoints = f64::NAN;
        self.v_simulationSpeed = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_frameTimer = 9999.0;
        self.v_simulationSpeed = 60.0;
        self.v_numPoints = 4.0;
        self.v_Points = Grid::zeros(self.v_numPoints);
        self.v_speed = 0.575;
        let _ = self.f_createPoints();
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
    fn f_beforeRender(&mut self, mut v_l1769_delta: f64) -> f64 {
        self.v_frameTimer = ((self.v_frameTimer) + (v_l1769_delta));
        if pb::truth(
            (if (self.v_frameTimer) > (self.v_simulationSpeed) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let arg_0: f64 = self.v_frameTimer;
                self.f_doRiver(arg_0)
            });
            self.v_frameTimer = 0.0;
        }
        f64::NAN
    }
    fn f_createPoints(&mut self) -> f64 {
        let mut v_l921_i: f64 = f64::NAN;
        v_l921_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l921_i;
                        v_l921_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l921_i) < (self.v_numPoints) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_Points.clone();
                    let key = v_l921_i;
                    let val = Buffer::zeros(4.0);
                    buf.set(key, val)
                });
            }
        }
        let _ = self.f_initPoints();
        f64::NAN
    }
    fn f_doRiver(&mut self, mut v_l1054_delta: f64) -> f64 {
        let mut v_l1054_b: Buffer = Default::default();
        let mut v_l1054_i: f64 = f64::NAN;
        v_l1054_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1054_i;
                        v_l1054_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l1054_i) < (self.v_numPoints) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l1054_b = (self.v_Points.clone()).row(v_l1054_i);
                let _ = ({
                    let buf = v_l1054_b.clone();
                    let key = 0.0;
                    let val = pb::frac(
                        (((v_l1054_b.clone()).get(0.0))
                            + (((v_l1054_b.clone()).get(2.0)) * (self.v_speed))),
                    );
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l1054_b.clone();
                    let key = 1.0;
                    let val =
                        pb::frac((((v_l1054_b.clone()).get(1.0)) + ((v_l1054_b.clone()).get(3.0))));
                    buf.set(key, val)
                });
                if pb::truth(
                    (if ((v_l1054_b.clone()).get(0.0)) < (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = (v_l1054_b.clone()).set(0.0, 0.9998);
                } else {
                    if pb::truth(
                        (if ((v_l1054_b.clone()).get(1.0)) < (0.0) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        let _ = (v_l1054_b.clone()).set(1.0, 0.9998);
                    }
                }
                if pb::truth(
                    (if ((v_l1054_b.clone()).get(1.0)) < (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = (v_l1054_b.clone()).set(1.0, 0.0);
                    let _ = ({
                        let buf = v_l1054_b.clone();
                        let key = 3.0;
                        let val = (-((v_l1054_b.clone()).get(3.0)));
                        buf.set(key, val)
                    });
                    continue;
                }
                if pb::truth(
                    (if ((v_l1054_b.clone()).get(1.0)) > (1.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = (v_l1054_b.clone()).set(1.0, 1.0);
                    let _ = ({
                        let buf = v_l1054_b.clone();
                        let key = 3.0;
                        let val = (-((v_l1054_b.clone()).get(3.0)));
                        buf.set(key, val)
                    });
                    continue;
                }
            }
        }
        f64::NAN
    }
    fn f_initPoints(&mut self) -> f64 {
        let mut v_l584_b: Buffer = Default::default();
        let mut v_l584_i: f64 = f64::NAN;
        v_l584_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l584_i;
                        v_l584_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l584_i) < (self.v_numPoints) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l584_b = (self.v_Points.clone()).row(v_l584_i);
                let _ = ({
                    let buf = v_l584_b.clone();
                    let key = 0.0;
                    let val = self.pb.random(1.0);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l584_b.clone();
                    let key = 1.0;
                    let val = self.pb.random(1.0);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l584_b.clone();
                    let key = 2.0;
                    let val = ((self.pb.random(0.02)) - (0.05));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l584_b.clone();
                    let key = 3.0;
                    let val = ((0.015) * ((self.pb.random(1.0)) - (0.5)));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l2170_index: f64,
        mut v_l2170_x: f64,
        mut v_l2170_y: f64,
    ) -> f64 {
        let mut v_l2170_bri: f64 = f64::NAN;
        let mut v_l2170_h: f64 = f64::NAN;
        let mut v_l2170_i: f64 = f64::NAN;
        let mut v_l2170_minDistance: f64 = f64::NAN;
        let mut v_l2170_r: f64 = f64::NAN;
        let mut v_l2170_v: f64 = f64::NAN;
        v_l2170_minDistance = 1.0;
        let _ = ({
            v_l2170_i = 0.0;
            v_l2170_i
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2170_i;
                        v_l2170_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2170_i) < (self.v_numPoints) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l2170_r = ({
                    let arg_0: f64 = f64::abs(
                        ((((self.v_Points.clone()).row(v_l2170_i)).get(0.0)) - (v_l2170_x)),
                    );
                    let arg_1: f64 = f64::abs(
                        ((((self.v_Points.clone()).row(v_l2170_i)).get(1.0)) - (v_l2170_y)),
                    );
                    self.f_wrappedEuclid(arg_0, arg_1)
                });
                if pb::truth(
                    (if (v_l2170_r) <= (v_l2170_minDistance) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    v_l2170_h = (if pb::truth(
                        (if (f64::abs(((v_l2170_r) - (v_l2170_minDistance)))) < (0.12) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        0.6667
                    } else {
                        ((0.55) + ((v_l2170_r) * (0.15)))
                    });
                    v_l2170_minDistance = v_l2170_r;
                }
            }
        }
        v_l2170_bri = ((1.0) - (v_l2170_minDistance));
        v_l2170_bri = (((v_l2170_bri) * (v_l2170_bri)) * (v_l2170_bri));
        let _ = ({
            self.pb.hsv(
                v_l2170_h,
                (if pb::truth((if (v_l2170_h) == (0.6667) { 1.0 } else { 0.0 })) {
                    1.0
                } else {
                    ((1.21) - (v_l2170_bri))
                }),
                v_l2170_bri,
            );
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l468_v: f64) -> f64 {
        self.v_speed = ((2.0) * (v_l468_v));
        f64::NAN
    }
    fn f_wrappedEuclid(&mut self, mut v_l1602_dx: f64, mut v_l1602_dy: f64) -> f64 {
        if pb::truth((if (v_l1602_dx) > (0.5) { 1.0 } else { 0.0 })) {
            v_l1602_dx = ((1.0) - (v_l1602_dx));
        }
        if pb::truth((if (v_l1602_dy) > (0.5) { 1.0 } else { 0.0 })) {
            v_l1602_dy = ((1.0) - (v_l1602_dy));
        }
        return hypot(v_l1602_dx, v_l1602_dy);
        f64::NAN
    }
}
