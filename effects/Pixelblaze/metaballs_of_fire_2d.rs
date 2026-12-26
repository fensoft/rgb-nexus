// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/qqRRJY3MeyMZdgmGy
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 7a4c9789a2ceca614cd2984c9f53f3b656eea33a34f754b2df31074cc8b4c03a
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
    id: "pixelblaze:7a4c9789a2ceca614cd2984c9f53f3b656eea33a34f754b2df31074cc8b4c03a",
    name: "Metaballs of Fire 2D",
    source: "Pixelblaze",
    sha256: Some("7a4c9789a2ceca614cd2984c9f53f3b656eea33a34f754b2df31074cc8b4c03a"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Number Of Points", "number", 0, 100, 50),
        Parameter::new("pb1", "Speed", "number", 0, 100, 50),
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
    v_maxPoints: f64,
    v_numPoints: f64,
    v_speed: f64,
    v_splatter: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_maxPoints = f64::NAN;
        self.v_numPoints = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_splatter = f64::NAN;
        self.v_maxPoints = 8.0;
        self.v_Points = Grid::zeros(self.v_maxPoints);
        self.v_numPoints = 5.0;
        self.v_speed = 0.05;
        self.v_splatter = 1.75;
        let _ = self.f_createPoints();
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderNumberOfPoints(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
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
    fn f_beforeRender(&mut self, mut v_l1949_delta: f64) -> f64 {
        let _ = self.f_bounce();
        f64::NAN
    }
    fn f_bounce(&mut self) -> f64 {
        let mut v_l1235_b: Buffer = Default::default();
        let mut v_l1235_i: f64 = f64::NAN;
        v_l1235_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1235_i;
                        v_l1235_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l1235_i) < (self.v_numPoints) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l1235_b = (self.v_Points.clone()).row(v_l1235_i);
                let _ = ({
                    let buf = v_l1235_b.clone();
                    let key = 0.0;
                    let val = ((buf.get(key)) + (((v_l1235_b.clone()).get(2.0)) * (self.v_speed)));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l1235_b.clone();
                    let key = 1.0;
                    let val = ((buf.get(key)) + (((v_l1235_b.clone()).get(3.0)) * (self.v_speed)));
                    buf.set(key, val)
                });
                if pb::truth(
                    (if ((v_l1235_b.clone()).get(0.0)) < (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = (v_l1235_b.clone()).set(0.0, 0.0);
                    let _ = ({
                        let buf = v_l1235_b.clone();
                        let key = 2.0;
                        let val = (-((v_l1235_b.clone()).get(2.0)));
                        buf.set(key, val)
                    });
                    continue;
                }
                if pb::truth(
                    (if ((v_l1235_b.clone()).get(1.0)) < (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = (v_l1235_b.clone()).set(1.0, 0.0);
                    let _ = ({
                        let buf = v_l1235_b.clone();
                        let key = 3.0;
                        let val = (-((v_l1235_b.clone()).get(3.0)));
                        buf.set(key, val)
                    });
                    continue;
                }
                if pb::truth(
                    (if ((v_l1235_b.clone()).get(0.0)) > (1.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = (v_l1235_b.clone()).set(0.0, 1.0);
                    let _ = ({
                        let buf = v_l1235_b.clone();
                        let key = 2.0;
                        let val = (-((v_l1235_b.clone()).get(2.0)));
                        buf.set(key, val)
                    });
                    continue;
                }
                if pb::truth(
                    (if ((v_l1235_b.clone()).get(1.0)) > (1.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = (v_l1235_b.clone()).set(1.0, 1.0);
                    let _ = ({
                        let buf = v_l1235_b.clone();
                        let key = 3.0;
                        let val = (-((v_l1235_b.clone()).get(3.0)));
                        buf.set(key, val)
                    });
                    continue;
                }
            }
        }
        f64::NAN
    }
    fn f_createPoints(&mut self) -> f64 {
        let mut v_l1053_i: f64 = f64::NAN;
        v_l1053_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1053_i;
                        v_l1053_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l1053_i) < (self.v_maxPoints) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_Points.clone();
                    let key = v_l1053_i;
                    let val = Buffer::zeros(4.0);
                    buf.set(key, val)
                });
            }
        }
        let _ = self.f_initPoints();
        f64::NAN
    }
    fn f_initPoints(&mut self) -> f64 {
        let mut v_l735_b: Buffer = Default::default();
        let mut v_l735_i: f64 = f64::NAN;
        v_l735_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l735_i;
                        v_l735_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l735_i) < (self.v_numPoints) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l735_b = (self.v_Points.clone()).row(v_l735_i);
                let _ = ({
                    let buf = v_l735_b.clone();
                    let key = 0.0;
                    let val = self.pb.random(1.0);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l735_b.clone();
                    let key = 1.0;
                    let val = self.pb.random(1.0);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l735_b.clone();
                    let key = 2.0;
                    let val = ((-(0.5)) + (self.pb.random(1.0)));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l735_b.clone();
                    let key = 3.0;
                    let val = ((-(0.5)) + (self.pb.random(1.0)));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l2167_index: f64,
        mut v_l2167_x: f64,
        mut v_l2167_y: f64,
    ) -> f64 {
        let mut v_l2167_h: f64 = f64::NAN;
        let mut v_l2167_i: f64 = f64::NAN;
        let mut v_l2167_minDistance: f64 = f64::NAN;
        let mut v_l2167_r: f64 = f64::NAN;
        let mut v_l2167_v: f64 = f64::NAN;
        v_l2167_minDistance = 1.0;
        let _ = ({
            v_l2167_i = 0.0;
            v_l2167_i
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2167_i;
                        v_l2167_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2167_i) < (self.v_numPoints) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l2167_r = (((v_l2167_minDistance)
                    * (hypot(
                        ((((self.v_Points.clone()).row(v_l2167_i)).get(0.0)) - (v_l2167_x)),
                        ((((self.v_Points.clone()).row(v_l2167_i)).get(1.0)) - (v_l2167_y)),
                    )))
                    * (self.v_splatter));
                v_l2167_minDistance = min(v_l2167_r, v_l2167_minDistance);
            }
        }
        if pb::truth(
            (if (v_l2167_minDistance) >= (0.082) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                self.pb.rgb(0.0, 0.0, 0.0);
                f64::NAN
            });
        } else {
            let _ = ({
                self.pb.hsv(
                    ((0.082) - (v_l2167_minDistance)),
                    1.0,
                    ((1.2) - (wave(((5.0) * (v_l2167_minDistance))))),
                );
                f64::NAN
            });
        }
        f64::NAN
    }
    fn f_sliderNumberOfPoints(&mut self, mut v_l417_v: f64) -> f64 {
        let mut v_l417_n: f64 = f64::NAN;
        v_l417_n = f64::floor(((4.0) + ((v_l417_v) * ((self.v_maxPoints) - (4.0)))));
        if pb::truth(
            (if (v_l417_n) != (self.v_numPoints) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_numPoints = v_l417_n;
            self.v_splatter = ((1.5) + (((self.v_numPoints) - (4.0)) / (7.8)));
            let _ = self.f_initPoints();
        }
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l609_v: f64) -> f64 {
        self.v_speed = ((0.15) * (v_l609_v));
        f64::NAN
    }
}
