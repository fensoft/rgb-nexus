// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/EhA8fr9WHBPTf92rZ
// Git author: zranger1
// Git repository: https://github.com/zranger1/PixelblazePatterns
// Git commit: b04e4a27c6de0cbcd488c247876a3bca8885a69d
// Source: https://github.com/zranger1/PixelblazePatterns/blob/b04e4a27c6de0cbcd488c247876a3bca8885a69d/bouncer3D.js
// Source SHA-256: cc1008527fc6f7048bab3e1a79b7e9c3aa6b85402a13f98a29aea9fbe5f0ebd8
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
    id: "pixelblaze:cc1008527fc6f7048bab3e1a79b7e9c3aa6b85402a13f98a29aea9fbe5f0ebd8",
    name: "Bouncer3D",
    source: "Pixelblaze",
    sha256: Some("7397ee70620f7b69497b87bf98d63071e0522ee7ee96cada48c83276a6dfbc1d"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Balls", "number", 0, 100, 50),
        Parameter::new("pb1", "Size", "number", 0, 100, 50),
        Parameter::new("pb2", "Speed", "number", 0, 100, 50),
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
    v_ballSize: f64,
    v_ballSize3D: f64,
    v_balls: Grid,
    v_h: f64,
    v_livecount: f64,
    v_maxBalls: f64,
    v_numBalls: f64,
    v_secondcolor: f64,
    v_speed: f64,
    v_timer: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_ballSize = f64::NAN;
        self.v_ballSize3D = f64::NAN;
        self.v_h = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_maxBalls = f64::NAN;
        self.v_numBalls = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_maxBalls = 20.0;
        self.v_numBalls = 6.0;
        self.v_ballSize = 0.06;
        self.v_speed = 0.075;
        self.v_ballSize3D = ((self.v_ballSize) * (4.0));
        self.v_balls = Grid::zeros(self.v_maxBalls);
        let _ = self.f_createBalls();
        let _ = self.f_initBalls();
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderBalls(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderSize(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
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
    fn f_beforeRender(&mut self, mut v_l2019_delta: f64) -> f64 {
        let _ = self.f_bounce();
        f64::NAN
    }
    fn f_bounce(&mut self) -> f64 {
        let mut v_l1295_b: Buffer = Default::default();
        let mut v_l1295_i: f64 = f64::NAN;
        v_l1295_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1295_i;
                        v_l1295_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l1295_i) < (self.v_numBalls) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l1295_b = (self.v_balls.clone()).row(v_l1295_i);
                let _ = ({
                    let buf = v_l1295_b.clone();
                    let key = 0.0;
                    let val = ((buf.get(key)) + ((v_l1295_b.clone()).get(3.0)));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l1295_b.clone();
                    let key = 1.0;
                    let val = ((buf.get(key)) + ((v_l1295_b.clone()).get(4.0)));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l1295_b.clone();
                    let key = 2.0;
                    let val = ((buf.get(key)) + ((v_l1295_b.clone()).get(5.0)));
                    buf.set(key, val)
                });
                if pb::truth(
                    (if ((v_l1295_b.clone()).get(0.0)) < (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = (v_l1295_b.clone()).set(0.0, 0.0);
                    let _ = ({
                        let buf = v_l1295_b.clone();
                        let key = 3.0;
                        let val = (-((v_l1295_b.clone()).get(3.0)));
                        buf.set(key, val)
                    });
                    continue;
                }
                if pb::truth(
                    (if ((v_l1295_b.clone()).get(1.0)) < (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = (v_l1295_b.clone()).set(1.0, 0.0);
                    let _ = ({
                        let buf = v_l1295_b.clone();
                        let key = 4.0;
                        let val = (-((v_l1295_b.clone()).get(4.0)));
                        buf.set(key, val)
                    });
                    continue;
                }
                if pb::truth(
                    (if ((v_l1295_b.clone()).get(2.0)) < (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = (v_l1295_b.clone()).set(2.0, 0.0);
                    let _ = ({
                        let buf = v_l1295_b.clone();
                        let key = 5.0;
                        let val = (-((v_l1295_b.clone()).get(5.0)));
                        buf.set(key, val)
                    });
                    continue;
                }
                if pb::truth(
                    (if ((v_l1295_b.clone()).get(0.0)) > (1.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = (v_l1295_b.clone()).set(0.0, 1.0);
                    let _ = ({
                        let buf = v_l1295_b.clone();
                        let key = 3.0;
                        let val = (-((v_l1295_b.clone()).get(3.0)));
                        buf.set(key, val)
                    });
                    continue;
                }
                if pb::truth(
                    (if ((v_l1295_b.clone()).get(1.0)) > (1.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = (v_l1295_b.clone()).set(1.0, 1.0);
                    let _ = ({
                        let buf = v_l1295_b.clone();
                        let key = 4.0;
                        let val = (-((v_l1295_b.clone()).get(4.0)));
                        buf.set(key, val)
                    });
                    continue;
                }
                if pb::truth(
                    (if ((v_l1295_b.clone()).get(2.0)) > (1.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = (v_l1295_b.clone()).set(2.0, 1.0);
                    let _ = ({
                        let buf = v_l1295_b.clone();
                        let key = 5.0;
                        let val = (-((v_l1295_b.clone()).get(5.0)));
                        buf.set(key, val)
                    });
                    continue;
                }
            }
        }
        f64::NAN
    }
    fn f_createBalls(&mut self) -> f64 {
        let mut v_l729_i: f64 = f64::NAN;
        v_l729_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l729_i;
                        v_l729_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l729_i) < (self.v_maxBalls) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_balls.clone();
                    let key = v_l729_i;
                    let val = Buffer::zeros(7.0);
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_initBalls(&mut self) -> f64 {
        let mut v_l897_b: Buffer = Default::default();
        let mut v_l897_i: f64 = f64::NAN;
        v_l897_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l897_i;
                        v_l897_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l897_i) < (self.v_numBalls) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l897_b = (self.v_balls.clone()).row(v_l897_i);
                let _ = ({
                    let buf = v_l897_b.clone();
                    let key = 0.0;
                    let val = self.pb.random(1.0);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l897_b.clone();
                    let key = 1.0;
                    let val = self.pb.random(1.0);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l897_b.clone();
                    let key = 2.0;
                    let val = self.pb.random(1.0);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l897_b.clone();
                    let key = 3.0;
                    let val = ({
                        let (__arg0,) = (self.v_speed,);
                        self.pb.random(__arg0)
                    });
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l897_b.clone();
                    let key = 4.0;
                    let val = ({
                        let (__arg0,) = (self.v_speed,);
                        self.pb.random(__arg0)
                    });
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l897_b.clone();
                    let key = 5.0;
                    let val = ({
                        let (__arg0,) = (self.v_speed,);
                        self.pb.random(__arg0)
                    });
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l897_b.clone();
                    let key = 6.0;
                    let val = self.pb.random(1.0);
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l2066_index: f64,
        mut v_l2066_x: f64,
        mut v_l2066_y: f64,
    ) -> f64 {
        let mut v_l2066_dx: f64 = f64::NAN;
        let mut v_l2066_dy: f64 = f64::NAN;
        let mut v_l2066_i: f64 = f64::NAN;
        let mut v_l2066_s: f64 = f64::NAN;
        let mut v_l2066_v: f64 = f64::NAN;
        v_l2066_s = 1.0;
        v_l2066_v = 0.0;
        v_l2066_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2066_i;
                        v_l2066_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2066_i) < (self.v_numBalls) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if ({
                        v_l2066_dx = f64::abs(
                            ((((self.v_balls.clone()).row(v_l2066_i)).get(0.0)) - (v_l2066_x)),
                        );
                        v_l2066_dx
                    }) > (self.v_ballSize)
                    {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    continue;
                }
                if pb::truth(
                    (if ({
                        v_l2066_dy = f64::abs(
                            ((((self.v_balls.clone()).row(v_l2066_i)).get(1.0)) - (v_l2066_y)),
                        );
                        v_l2066_dy
                    }) <= (self.v_ballSize)
                    {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    v_l2066_v = (((v_l2066_dx) + (v_l2066_dy)) / (self.v_ballSize));
                    v_l2066_v = ((v_l2066_v) * (v_l2066_v));
                    v_l2066_s = ((v_l2066_v) * (4.0));
                    v_l2066_v = ((1.0) - (v_l2066_v));
                    self.v_h = ((self.v_balls.clone()).row(v_l2066_i)).get(6.0);
                    break;
                }
            }
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, v_l2066_s, v_l2066_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_render3D(
        &mut self,
        mut v_l2437_index: f64,
        mut v_l2437_x: f64,
        mut v_l2437_y: f64,
        mut v_l2437_z: f64,
    ) -> f64 {
        let mut v_l2437_dx: f64 = f64::NAN;
        let mut v_l2437_dy: f64 = f64::NAN;
        let mut v_l2437_dz: f64 = f64::NAN;
        let mut v_l2437_i: f64 = f64::NAN;
        let mut v_l2437_s: f64 = f64::NAN;
        let mut v_l2437_v: f64 = f64::NAN;
        v_l2437_v = 0.0;
        v_l2437_s = 1.0;
        v_l2437_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2437_i;
                        v_l2437_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2437_i) < (self.v_numBalls) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if ({
                        v_l2437_dx = f64::abs(
                            ((((self.v_balls.clone()).row(v_l2437_i)).get(0.0)) - (v_l2437_x)),
                        );
                        v_l2437_dx
                    }) > (self.v_ballSize3D)
                    {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    continue;
                }
                if pb::truth(
                    (if ({
                        v_l2437_dy = f64::abs(
                            ((((self.v_balls.clone()).row(v_l2437_i)).get(1.0)) - (v_l2437_y)),
                        );
                        v_l2437_dy
                    }) > (self.v_ballSize3D)
                    {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    continue;
                }
                if pb::truth(
                    (if ({
                        v_l2437_dz = f64::abs(
                            ((((self.v_balls.clone()).row(v_l2437_i)).get(2.0)) - (v_l2437_z)),
                        );
                        v_l2437_dz
                    }) <= (self.v_ballSize3D)
                    {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    v_l2437_v =
                        ((((v_l2437_dx) + (v_l2437_dy)) + (v_l2437_dz)) / (self.v_ballSize3D));
                    v_l2437_v = ((v_l2437_v) * (v_l2437_v));
                    v_l2437_s = ((v_l2437_v) * (4.0));
                    v_l2437_v = ((1.0) - (v_l2437_v));
                    self.v_h = ((self.v_balls.clone()).row(v_l2437_i)).get(6.0);
                    break;
                }
            }
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, v_l2437_s, v_l2437_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderBalls(&mut self, mut v_l475_v: f64) -> f64 {
        self.v_numBalls = f64::floor(((1.0) + ((v_l475_v) * ((self.v_maxBalls) - (1.0)))));
        f64::NAN
    }
    fn f_sliderSize(&mut self, mut v_l550_v: f64) -> f64 {
        self.v_ballSize = ((0.2) * (v_l550_v));
        self.v_ballSize3D = ((self.v_ballSize) * (4.0));
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l629_v: f64) -> f64 {
        self.v_speed = ((0.15) * (v_l629_v));
        let _ = self.f_initBalls();
        f64::NAN
    }
}
