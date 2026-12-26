// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/kLnxBack5F9En5ZR4
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: c2ba3ab9ff1ed2450b35a0b4bb7b4765eaaea98909697d80a7593fe00ecd9cbc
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
    id: "pixelblaze:c2ba3ab9ff1ed2450b35a0b4bb7b4765eaaea98909697d80a7593fe00ecd9cbc",
    name: "2D Bouncing Additive Primaries",
    source: "Pixelblaze",
    sha256: Some("c2ba3ab9ff1ed2450b35a0b4bb7b4765eaaea98909697d80a7593fe00ecd9cbc"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Ball Radius", "number", 0, 100, 50),
        Parameter::new("pb1", "Ball Speed", "number", 0, 100, 50),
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
    v_b: f64,
    v_bb: Buffer,
    v_bg: Buffer,
    v_br: Buffer,
    v_bx: Buffer,
    v_by: Buffer,
    v_g: f64,
    v_r: f64,
    v_radius: f64,
    v_shade: f64,
    v_speed: f64,
    v_vx: Buffer,
    v_vy: Buffer,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_b = f64::NAN;
        self.v_g = f64::NAN;
        self.v_r = f64::NAN;
        self.v_radius = f64::NAN;
        self.v_shade = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_radius = 0.5;
        self.v_speed = 0.5;
        self.v_br = Buffer::from_vec(vec![1.0, 0.0, 0.0]);
        self.v_bg = Buffer::from_vec(vec![0.0, 1.0, 0.0]);
        self.v_bb = Buffer::from_vec(vec![0.0, 0.0, 1.0]);
        self.v_bx = Buffer::zeros(3.0);
        let _ = ({
            let items = self.v_bx.clone();
            let dest = items.clone();
            for ix in 0..items.length() as usize {
                let mut v_l216_v = items.get(ix as f64);
                let mut v_l216_i = ix as f64;
                let mut v_l216_a = items.clone();
                let _ = (|| -> f64 {
                    let _ = ({
                        let buf = v_l216_a.clone();
                        let key = v_l216_i;
                        let val = (((v_l216_i) / (3.0)) + ((self.pb.random(1.0)) / (3.0)));
                        buf.set(key, val)
                    });
                    f64::NAN
                })();
            }
            f64::NAN
        });
        self.v_by = Buffer::zeros(3.0);
        let _ = ({
            let items = self.v_by.clone();
            let dest = items.clone();
            for ix in 0..items.length() as usize {
                let mut v_l298_v = items.get(ix as f64);
                let mut v_l298_i = ix as f64;
                let mut v_l298_a = items.clone();
                let _ = (|| -> f64 {
                    let _ = ({
                        let buf = v_l298_a.clone();
                        let key = v_l298_i;
                        let val = (((v_l298_i) / (3.0)) + ((self.pb.random(1.0)) / (3.0)));
                        buf.set(key, val)
                    });
                    f64::NAN
                })();
            }
            f64::NAN
        });
        self.v_vx = Buffer::zeros(3.0);
        let _ = ({
            let items = self.v_vx.clone();
            let dest = items.clone();
            for ix in 0..items.length() as usize {
                let mut v_l380_v = items.get(ix as f64);
                let mut v_l380_i = ix as f64;
                let mut v_l380_a = items.clone();
                let _ = (|| -> f64 {
                    let _ = ({
                        let buf = v_l380_a.clone();
                        let key = v_l380_i;
                        let val = (((1.0) / (4.0)) + (((1.0) - (self.pb.random(2.0))) / (6.0)));
                        buf.set(key, val)
                    });
                    f64::NAN
                })();
            }
            f64::NAN
        });
        self.v_vy = Buffer::zeros(3.0);
        let _ = ({
            let items = self.v_vy.clone();
            let dest = items.clone();
            for ix in 0..items.length() as usize {
                let mut v_l466_v = items.get(ix as f64);
                let mut v_l466_i = ix as f64;
                let mut v_l466_a = items.clone();
                let _ = (|| -> f64 {
                    let _ = ({
                        let buf = v_l466_a.clone();
                        let key = v_l466_i;
                        let val = (((self.v_vx.clone()).get(v_l466_i))
                            + (((1.0) - (self.pb.random(2.0))) / (6.0)));
                        buf.set(key, val)
                    });
                    f64::NAN
                })();
            }
            f64::NAN
        });
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderBallRadius(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderBallSpeed(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l533_delta: f64) -> f64 {
        let _ = ({
            let items = self.v_bx.clone();
            let dest = items.clone();
            for ix in 0..items.length() as usize {
                let mut v_l579_v = items.get(ix as f64);
                let mut v_l579_i = ix as f64;
                let mut v_l579_a = items.clone();
                let _ = (|| -> f64 {
                    let _ = ({
                        let buf = v_l579_a.clone();
                        let key = v_l579_i;
                        let val = ((buf.get(key))
                            + ((self.v_speed) * ((self.v_vx.clone()).get(v_l579_i))));
                        buf.set(key, val)
                    });
                    if pb::truth(
                        ({
                            let __lhs = (if ((v_l579_a.clone()).get(v_l579_i)) >= (1.0) {
                                1.0
                            } else {
                                0.0
                            });
                            if !pb::truth(__lhs) {
                                (if ((v_l579_a.clone()).get(v_l579_i)) <= (0.0) {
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
                            let buf = v_l579_a.clone();
                            let key = v_l579_i;
                            let val = pb::clamp((v_l579_a.clone()).get(v_l579_i), 0.0, 1.0);
                            buf.set(key, val)
                        });
                        let _ = ({
                            let buf = self.v_vx.clone();
                            let key = v_l579_i;
                            let val = ((buf.get(key)) * (-(1.0)));
                            buf.set(key, val)
                        });
                    }
                    f64::NAN
                })();
            }
            f64::NAN
        });
        let _ = ({
            let items = self.v_by.clone();
            let dest = items.clone();
            for ix in 0..items.length() as usize {
                let mut v_l710_v = items.get(ix as f64);
                let mut v_l710_i = ix as f64;
                let mut v_l710_a = items.clone();
                let _ = (|| -> f64 {
                    let _ = ({
                        let buf = v_l710_a.clone();
                        let key = v_l710_i;
                        let val = ((buf.get(key))
                            + ((self.v_speed) * ((self.v_vy.clone()).get(v_l710_i))));
                        buf.set(key, val)
                    });
                    if pb::truth(
                        ({
                            let __lhs = (if ((v_l710_a.clone()).get(v_l710_i)) >= (1.0) {
                                1.0
                            } else {
                                0.0
                            });
                            if !pb::truth(__lhs) {
                                (if ((v_l710_a.clone()).get(v_l710_i)) <= (0.0) {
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
                            let buf = v_l710_a.clone();
                            let key = v_l710_i;
                            let val = pb::clamp((v_l710_a.clone()).get(v_l710_i), 0.0, 1.0);
                            buf.set(key, val)
                        });
                        let _ = ({
                            let buf = self.v_vy.clone();
                            let key = v_l710_i;
                            let val = ((buf.get(key)) * (-(1.0)));
                            buf.set(key, val)
                        });
                    }
                    f64::NAN
                })();
            }
            f64::NAN
        });
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l833_index: f64, mut v_l833_x: f64, mut v_l833_y: f64) -> f64 {
        let mut v_l833_ball: f64 = f64::NAN;
        let mut v_l833_distance: f64 = f64::NAN;
        self.v_r = 0.0;
        self.v_g = 0.0;
        self.v_b = 0.0;
        v_l833_ball = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l833_ball;
                        v_l833_ball += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l833_ball) < (3.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                v_l833_distance = hypot(
                    ((v_l833_x) - ((self.v_bx.clone()).get(v_l833_ball))),
                    ((v_l833_y) - ((self.v_by.clone()).get(v_l833_ball))),
                );
                if pb::truth(
                    (if (v_l833_distance) < (self.v_radius) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    self.v_shade = ({
                        let (__x, __y): (f64, f64) =
                            (((1.0) - ((v_l833_distance) / (self.v_radius))), 2.0);
                        if __x.abs() == 1.0 && !__y.is_finite() {
                            f64::NAN
                        } else {
                            pow(__x, __y)
                        }
                    });
                    self.v_r =
                        ((self.v_r) + ((self.v_shade) * ((self.v_br.clone()).get(v_l833_ball))));
                    self.v_g =
                        ((self.v_g) + ((self.v_shade) * ((self.v_bg.clone()).get(v_l833_ball))));
                    self.v_b =
                        ((self.v_b) + ((self.v_shade) * ((self.v_bb.clone()).get(v_l833_ball))));
                }
            }
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_r, self.v_g, self.v_b);
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderBallRadius(&mut self, mut v_l18_v: f64) -> f64 {
        self.v_radius = v_l18_v;
        f64::NAN
    }
    fn f_sliderBallSpeed(&mut self, mut v_l82_v: f64) -> f64 {
        self.v_speed = v_l82_v;
        f64::NAN
    }
}
