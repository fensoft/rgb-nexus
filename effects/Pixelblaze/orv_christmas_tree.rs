// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/FrKXKh3QmKNwHxBFT
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 893d2ca4d79297a5ed9b76545ca4237e631e73e8fc7652bbedbd82bc0c5a865e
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
    id: "pixelblaze:893d2ca4d79297a5ed9b76545ca4237e631e73e8fc7652bbedbd82bc0c5a865e",
    name: "Orv - Christmas Tree",
    source: "Pixelblaze",
    sha256: Some("893d2ca4d79297a5ed9b76545ca4237e631e73e8fc7652bbedbd82bc0c5a865e"),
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
    v_absX: f64,
    v_decay: f64,
    v_i: f64,
    v_lightHue: f64,
    v_lightSaturation: f64,
    v_maxSpeed: f64,
    v_newThreshhold: f64,
    v_numStars: f64,
    v_pixValue: f64,
    v_pixelValues: Buffer,
    v_starHue: f64,
    v_starPixelPositions: Buffer,
    v_starSaturation: f64,
    v_starValues: Buffer,
    v_xSlant: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_absX = f64::NAN;
        self.v_decay = f64::NAN;
        self.v_i = f64::NAN;
        self.v_lightHue = f64::NAN;
        self.v_lightSaturation = f64::NAN;
        self.v_maxSpeed = f64::NAN;
        self.v_newThreshhold = f64::NAN;
        self.v_numStars = f64::NAN;
        self.v_pixValue = f64::NAN;
        self.v_starHue = f64::NAN;
        self.v_starSaturation = f64::NAN;
        self.v_xSlant = f64::NAN;
        let _ = ({
            self.pb.translate((-(0.5)), 0.0);
            f64::NAN
        });
        self.v_starHue = 0.15;
        self.v_starSaturation = 0.4;
        self.v_lightHue = 0.15;
        self.v_lightSaturation = 0.75;
        self.v_numStars = ((132.0) / (20.0));
        self.v_decay = 0.99;
        self.v_maxSpeed = 0.3;
        self.v_newThreshhold = 0.04;
        self.v_starValues = Buffer::zeros(self.v_numStars);
        self.v_starPixelPositions = Buffer::zeros(self.v_numStars);
        self.v_pixelValues = Buffer::zeros(132.0);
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
    fn f_beforeRender(&mut self, mut v_l1034_delta: f64) -> f64 {
        v_l1034_delta = ((v_l1034_delta) * (0.1));
        let _ = ({
            self.v_i = 0.0;
            self.v_i
        });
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
                if !pb::truth((if (self.v_i) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pixelValues.clone();
                    let key = self.v_i;
                    let val = (((self.v_pixelValues.clone()).get(self.v_i)) * (0.9));
                    buf.set(key, val)
                });
            }
        }
        let _ = ({
            self.v_i = 0.0;
            self.v_i
        });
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
                    (if (self.v_i) < (self.v_numStars) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    ({
                        let __lhs = (if ((self.v_starValues.clone()).get(self.v_i))
                            >= (-(self.v_newThreshhold))
                        {
                            1.0
                        } else {
                            0.0
                        });
                        if pb::truth(__lhs) {
                            (if ((self.v_starValues.clone()).get(self.v_i))
                                <= (self.v_newThreshhold)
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
                        let buf = self.v_starValues.clone();
                        let key = self.v_i;
                        let val = (((self.v_maxSpeed) / (2.0))
                            - ({
                                let (__arg0,) = (self.v_maxSpeed,);
                                self.pb.random(__arg0)
                            }));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_starPixelPositions.clone();
                        let key = self.v_i;
                        let val = self.pb.random(132.0);
                        buf.set(key, val)
                    });
                }
                let _ = ({
                    let buf = self.v_starValues.clone();
                    let key = self.v_i;
                    let val = ((buf.get(key)) * (self.v_decay));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_starPixelPositions.clone();
                    let key = self.v_i;
                    let val = ((buf.get(key))
                        + ((((self.v_starValues.clone()).get(self.v_i)) * (v_l1034_delta))
                            * (0.1)));
                    buf.set(key, val)
                });
                if pb::truth(
                    (if ((self.v_starPixelPositions.clone()).get(self.v_i)) >= (132.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_starPixelPositions.clone();
                        let key = self.v_i;
                        let val = 0.0;
                        buf.set(key, val)
                    });
                }
                if pb::truth(
                    (if ((self.v_starPixelPositions.clone()).get(self.v_i)) < (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_starPixelPositions.clone();
                        let key = self.v_i;
                        let val = ((132.0) - (1.0));
                        buf.set(key, val)
                    });
                }
                let _ = ({
                    let buf = self.v_pixelValues.clone();
                    let key = f64::floor((self.v_starPixelPositions.clone()).get(self.v_i));
                    let val = ((buf.get(key)) + ((self.v_starValues.clone()).get(self.v_i)));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l2152_index: f64,
        mut v_l2152_x: f64,
        mut v_l2152_y: f64,
    ) -> f64 {
        self.v_absX = f64::abs(v_l2152_x);
        self.v_xSlant = ((v_l2152_x) * (0.1));
        self.v_pixValue = (self.v_pixelValues.clone()).get(v_l2152_index);
        if pb::truth(
            ({
                let __lhs = ({
                    let __lhs = (if (self.v_absX) < (0.1) { 1.0 } else { 0.0 });
                    if pb::truth(__lhs) {
                        (if (v_l2152_y) > (0.1) { 1.0 } else { 0.0 })
                    } else {
                        __lhs
                    }
                });
                if pb::truth(__lhs) {
                    (if (v_l2152_y) < (0.3) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
            let _ = ({
                self.pb.hsv(0.15, 0.76, 1.0);
                f64::NAN
            });
            return f64::NAN;
        }
        if pb::truth(
            ({
                let __lhs = (if ((self.v_absX) - ((v_l2152_y) * (0.7))) < (0.0) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (v_l2152_y) < (0.85) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
            if pb::truth(
                (if ((f64::floor(((v_l2152_index) * (0.21)))) % (10.0)) == (0.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                let _ = ({
                    self.pb.hsv(((v_l2152_index) * (0.014)), 1.0, 1.0);
                    f64::NAN
                });
            } else {
                if pb::truth((if (self.v_pixValue) > (0.1) { 1.0 } else { 0.0 })) {
                    let _ = ({
                        let (__arg0, __arg1, __arg2) = (
                            self.v_lightHue,
                            self.v_lightSaturation,
                            (((self.v_pixValue) * (self.v_pixValue)) * (10.0)),
                        );
                        self.pb.hsv(__arg0, __arg1, __arg2);
                        f64::NAN
                    });
                } else {
                    if pb::truth(
                        ({
                            let __lhs = ({
                                let __lhs = (if ((v_l2152_y) - (self.v_xSlant)) > (0.4) {
                                    1.0
                                } else {
                                    0.0
                                });
                                if pb::truth(__lhs) {
                                    (if ((v_l2152_y) - (self.v_xSlant)) < (0.45) {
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
                                    let __lhs = (if ((v_l2152_y) - (self.v_xSlant)) > (0.65) {
                                        1.0
                                    } else {
                                        0.0
                                    });
                                    if pb::truth(__lhs) {
                                        (if ((v_l2152_y) - (self.v_xSlant)) < (0.7) {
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
                        }),
                    ) {
                        let _ = ({
                            self.pb.hsv(0.15, 0.2, 0.6);
                            f64::NAN
                        });
                    } else {
                        let _ = ({
                            self.pb.hsv(0.3, 1.0, 0.8);
                            f64::NAN
                        });
                    }
                }
            }
            return f64::NAN;
        }
        if pb::truth((if (v_l2152_y) > (0.85) { 1.0 } else { 0.0 })) {
            let _ = ({
                self.pb.hsv(0.07, 0.9, 0.42);
                f64::NAN
            });
            return f64::NAN;
        }
        if pb::truth((if (self.v_pixValue) > (0.1) { 1.0 } else { 0.0 })) {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (
                    self.v_starHue,
                    self.v_starSaturation,
                    (((self.v_pixValue) * (self.v_pixValue)) * (10.0)),
                );
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        } else {
            let _ = ({
                self.pb.hsv(0.66, 0.6, 0.56);
                f64::NAN
            });
        }
        f64::NAN
    }
    fn f_render3D(
        &mut self,
        mut v_l3397_index: f64,
        mut v_l3397_x: f64,
        mut v_l3397_y: f64,
        mut v_l3397_z: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l3397_index;
            let arg_1: f64 = v_l3397_x;
            let arg_2: f64 = v_l3397_y;
            self.f_render2D(arg_0, arg_1, arg_2)
        });
        f64::NAN
    }
}
