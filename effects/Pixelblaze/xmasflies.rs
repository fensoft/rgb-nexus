// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/ms7LJhzhWFgDTcc2J
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: c64f747c1c5b9e668afa42d525b3b02a9d01f4144c5e20f2d9a461e07abaca86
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
    id: "pixelblaze:c64f747c1c5b9e668afa42d525b3b02a9d01f4144c5e20f2d9a461e07abaca86",
    name: "XmasFlies",
    source: "Pixelblaze",
    sha256: Some("c64f747c1c5b9e668afa42d525b3b02a9d01f4144c5e20f2d9a461e07abaca86"),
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
    v_decay: f64,
    v_hue: f64,
    v_i: f64,
    v_maxSpeed: f64,
    v_newThreshhold: f64,
    v_numSparks: f64,
    v_pixelDecay: f64,
    v_pixels: Buffer,
    v_pixels2: Buffer,
    v_pixels3: Buffer,
    v_pixels4: Buffer,
    v_sparkHue: f64,
    v_sparkHue2: f64,
    v_sparkHue3: f64,
    v_sparkHue4: f64,
    v_sparkSaturation: f64,
    v_sparkX: Buffer,
    v_sparks: Buffer,
    v_v: f64,
    v_v2: f64,
    v_v3: f64,
    v_v4: f64,
    v_value: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_decay = f64::NAN;
        self.v_hue = f64::NAN;
        self.v_i = f64::NAN;
        self.v_maxSpeed = f64::NAN;
        self.v_newThreshhold = f64::NAN;
        self.v_numSparks = f64::NAN;
        self.v_pixelDecay = f64::NAN;
        self.v_sparkHue = f64::NAN;
        self.v_sparkHue2 = f64::NAN;
        self.v_sparkHue3 = f64::NAN;
        self.v_sparkHue4 = f64::NAN;
        self.v_sparkSaturation = f64::NAN;
        self.v_v = f64::NAN;
        self.v_v2 = f64::NAN;
        self.v_v3 = f64::NAN;
        self.v_v4 = f64::NAN;
        self.v_value = f64::NAN;
        self.v_sparkHue = 0.0;
        self.v_sparkHue2 = 0.3;
        self.v_sparkHue3 = 0.6;
        self.v_sparkHue4 = 0.1;
        self.v_sparkSaturation = 1.0;
        self.v_numSparks = ((1.0) + ((132.0) / (5.0)));
        self.v_decay = 0.98;
        self.v_pixelDecay = 0.9;
        self.v_maxSpeed = 0.4;
        self.v_newThreshhold = 0.01;
        self.v_sparks = Buffer::zeros(self.v_numSparks);
        self.v_sparkX = Buffer::zeros(self.v_numSparks);
        self.v_pixels = Buffer::zeros(132.0);
        self.v_pixels2 = Buffer::zeros(132.0);
        self.v_pixels3 = Buffer::zeros(132.0);
        self.v_pixels4 = Buffer::zeros(132.0);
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
    fn f_beforeRender(&mut self, mut v_l514_delta: f64) -> f64 {
        v_l514_delta = ((v_l514_delta) * (0.13));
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
                    let buf = self.v_pixels.clone();
                    let key = self.v_i;
                    let val = (((self.v_pixels.clone()).get(self.v_i)) * (self.v_pixelDecay));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_pixels2.clone();
                    let key = self.v_i;
                    let val = (((self.v_pixels2.clone()).get(self.v_i)) * (self.v_pixelDecay));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_pixels3.clone();
                    let key = self.v_i;
                    let val = (((self.v_pixels3.clone()).get(self.v_i)) * (self.v_pixelDecay));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_pixels4.clone();
                    let key = self.v_i;
                    let val = (((self.v_pixels4.clone()).get(self.v_i)) * (self.v_pixelDecay));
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
                    (if (self.v_i) < (self.v_numSparks) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    ({
                        let __lhs = (if ((self.v_sparks.clone()).get(self.v_i))
                            >= (-(self.v_newThreshhold))
                        {
                            1.0
                        } else {
                            0.0
                        });
                        if pb::truth(__lhs) {
                            (if ((self.v_sparks.clone()).get(self.v_i)) <= (self.v_newThreshhold) {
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
                        let buf = self.v_sparks.clone();
                        let key = self.v_i;
                        let val = (((self.v_maxSpeed) / (2.0))
                            - ({
                                let (__arg0,) = (self.v_maxSpeed,);
                                self.pb.random(__arg0)
                            }));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_sparkX.clone();
                        let key = self.v_i;
                        let val = self.pb.random(132.0);
                        buf.set(key, val)
                    });
                }
                let _ = ({
                    let buf = self.v_sparks.clone();
                    let key = self.v_i;
                    let val = ((buf.get(key)) * (self.v_decay));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_sparkX.clone();
                    let key = self.v_i;
                    let val = ((buf.get(key))
                        + (((self.v_sparks.clone()).get(self.v_i)) * (v_l514_delta)));
                    buf.set(key, val)
                });
                if pb::truth(
                    (if ((self.v_sparkX.clone()).get(self.v_i)) >= (132.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_sparkX.clone();
                        let key = self.v_i;
                        let val = 0.0;
                        buf.set(key, val)
                    });
                }
                if pb::truth(
                    (if ((self.v_sparkX.clone()).get(self.v_i)) < (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_sparkX.clone();
                        let key = self.v_i;
                        let val = ((132.0) - (1.0));
                        buf.set(key, val)
                    });
                }
                if pb::truth(
                    (if ((self.v_i) % (4.0)) == (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_pixels.clone();
                        let key = f64::floor((self.v_sparkX.clone()).get(self.v_i));
                        let val = ((buf.get(key)) + ((self.v_sparks.clone()).get(self.v_i)));
                        buf.set(key, val)
                    });
                } else {
                    if pb::truth(
                        (if ((self.v_i) % (4.0)) == (1.0) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        let _ = ({
                            let buf = self.v_pixels2.clone();
                            let key = f64::floor((self.v_sparkX.clone()).get(self.v_i));
                            let val = ((buf.get(key)) + ((self.v_sparks.clone()).get(self.v_i)));
                            buf.set(key, val)
                        });
                    } else {
                        if pb::truth(
                            (if ((self.v_i) % (4.0)) == (2.0) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            let _ = ({
                                let buf = self.v_pixels3.clone();
                                let key = f64::floor((self.v_sparkX.clone()).get(self.v_i));
                                let val =
                                    ((buf.get(key)) + ((self.v_sparks.clone()).get(self.v_i)));
                                buf.set(key, val)
                            });
                        } else {
                            let _ = ({
                                let buf = self.v_pixels4.clone();
                                let key = f64::floor((self.v_sparkX.clone()).get(self.v_i));
                                let val =
                                    ((buf.get(key)) + ((self.v_sparks.clone()).get(self.v_i)));
                                buf.set(key, val)
                            });
                        }
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l1466_index: f64) -> f64 {
        self.v_v = (self.v_pixels.clone()).get(v_l1466_index);
        self.v_v2 = (self.v_pixels2.clone()).get(v_l1466_index);
        self.v_v3 = (self.v_pixels3.clone()).get(v_l1466_index);
        self.v_v4 = (self.v_pixels4.clone()).get(v_l1466_index);
        if pb::truth(
            (if (max(max(max(self.v_v, self.v_v2), self.v_v3), self.v_v4)) == (self.v_v) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_hue = self.v_sparkHue;
            self.v_value = ((self.v_v) * (self.v_v));
        } else {
            if pb::truth(
                (if (max(max(max(self.v_v, self.v_v2), self.v_v3), self.v_v4)) == (self.v_v2) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_hue = self.v_sparkHue2;
                self.v_value = ((self.v_v2) * (self.v_v2));
            } else {
                if pb::truth(
                    (if (max(max(max(self.v_v, self.v_v2), self.v_v3), self.v_v4)) == (self.v_v3) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    self.v_hue = self.v_sparkHue3;
                    self.v_value = ((self.v_v3) * (self.v_v3));
                } else {
                    self.v_hue = self.v_sparkHue4;
                    self.v_value = ((self.v_v4) * (self.v_v4));
                }
            }
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                self.v_hue,
                self.v_sparkSaturation,
                ((((self.v_v) * (self.v_v)) + ((self.v_v2) * (self.v_v2))) * (128.0)),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
