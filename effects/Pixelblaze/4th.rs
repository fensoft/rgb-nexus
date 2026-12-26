// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/ghv6KpRCcSGQ6YcFy
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 0ce81a0f05d8d8f1b257a42c33dbd3f67fad006e5b16e3c090c7b3fceac68b18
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
    id: "pixelblaze:0ce81a0f05d8d8f1b257a42c33dbd3f67fad006e5b16e3c090c7b3fceac68b18",
    name: "4th",
    source: "Pixelblaze",
    sha256: Some("0ce81a0f05d8d8f1b257a42c33dbd3f67fad006e5b16e3c090c7b3fceac68b18"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Spacing", "number", 0, 100, 50),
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
    v_ISEM: f64,
    v_ISER: f64,
    v_b: f64,
    v_ci: f64,
    v_colors: Grid,
    v_friction: f64,
    v_g: f64,
    v_i: f64,
    v_numSparks: f64,
    v_pixels: Buffer,
    v_pixels2: Buffer,
    v_r: f64,
    v_s: f64,
    v_spacing: f64,
    v_sparkX: Buffer,
    v_sparks: Buffer,
    v_t1: f64,
    v_x: f64,
    v_x1: f64,
    v_x2: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_ISEM = f64::NAN;
        self.v_ISER = f64::NAN;
        self.v_b = f64::NAN;
        self.v_ci = f64::NAN;
        self.v_friction = f64::NAN;
        self.v_g = f64::NAN;
        self.v_i = f64::NAN;
        self.v_numSparks = f64::NAN;
        self.v_r = f64::NAN;
        self.v_s = f64::NAN;
        self.v_spacing = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_x = f64::NAN;
        self.v_x1 = f64::NAN;
        self.v_x2 = f64::NAN;
        self.v_colors = Grid::zeros(3.0);
        let _ = ({
            let buf = self.v_colors.clone();
            let key = 0.0;
            let val = Buffer::zeros(3.0);
            buf.set(key, val)
        });
        let _ = ((self.v_colors.clone()).row(0.0)).set(0.0, 0.15);
        let _ = ({
            let buf = self.v_colors.clone();
            let key = 1.0;
            let val = Buffer::zeros(3.0);
            buf.set(key, val)
        });
        let _ = ({
            let buf = (self.v_colors.clone()).row(1.0);
            let key = 0.0;
            let val = ({
                let buf = (self.v_colors.clone()).row(1.0);
                let key = 1.0;
                let val = ((self.v_colors.clone()).row(1.0)).set(2.0, 0.07);
                buf.set(key, val)
            });
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_colors.clone();
            let key = 2.0;
            let val = Buffer::zeros(3.0);
            buf.set(key, val)
        });
        let _ = ((self.v_colors.clone()).row(2.0)).set(2.0, 0.1);
        self.v_numSparks = 2.0;
        self.v_ISEM = 0.45;
        self.v_ISER = ((0.26) * (self.v_ISEM));
        self.v_friction = (((1.0) / (132.0)) / (2.0));
        self.v_sparks = Buffer::zeros(self.v_numSparks);
        self.v_sparkX = Buffer::zeros(self.v_numSparks);
        self.v_pixels = Buffer::zeros(132.0);
        self.v_pixels2 = Buffer::zeros(132.0);
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSpacing(arg_0)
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
            self.f_render(arg_0)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l736_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(0.1);
        v_l736_delta = ((v_l736_delta) * (0.1));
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
                    let val = ((buf.get(key)) * (0.9));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_pixels2.clone();
                    let key = self.v_i;
                    let val = ((buf.get(key)) * (0.98));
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
                    (if (f64::abs((self.v_sparks.clone()).get(self.v_i))) < (0.001) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_sparks.clone();
                        let key = self.v_i;
                        let val = ((self.v_ISEM)
                            + ({
                                let (__arg0,) = (self.v_ISER,);
                                self.pb.random(__arg0)
                            }));
                        buf.set(key, val)
                    });
                    if pb::truth(
                        (if (self.pb.random(1.0)) > (0.5) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        let _ = ({
                            let buf = self.v_sparks.clone();
                            let key = self.v_i;
                            let val = ((buf.get(key)) * (-(1.0)));
                            buf.set(key, val)
                        });
                    }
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
                    let val = ((buf.get(key))
                        - (((self.v_friction) * (v_l736_delta))
                            * (if pb::truth(
                                (if ((self.v_sparks.clone()).get(self.v_i)) > (0.0) {
                                    1.0
                                } else {
                                    0.0
                                }),
                            ) {
                                1.0
                            } else {
                                (-(1.0))
                            })));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_sparkX.clone();
                    let key = self.v_i;
                    let val = pb::modulo(
                        (((self.v_sparkX.clone()).get(self.v_i))
                            + (((self.v_sparks.clone()).get(self.v_i)) * (v_l736_delta))),
                        132.0,
                    );
                    buf.set(key, val)
                });
                self.v_s = (self.v_sparks.clone()).get(self.v_i);
                self.v_x = (self.v_sparkX.clone()).get(self.v_i);
                if pb::truth(
                    (if (f64::abs(self.v_s)) > (0.05) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_pixels.clone();
                        let key = self.v_x;
                        let val = 1.0;
                        buf.set(key, val)
                    });
                } else {
                    if pb::truth(
                        (if (f64::abs(self.v_s)) > (0.0001) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        self.v_x1 = pb::modulo(
                            ((self.v_x) - (((f64::abs(self.v_s)) / (0.01)) - (5.0))),
                            132.0,
                        );
                        self.v_x2 = pb::modulo(
                            ((self.v_x) + (((f64::abs(self.v_s)) / (0.01)) - (5.0))),
                            132.0,
                        );
                        let _ = ({
                            let buf = self.v_pixels2.clone();
                            let key = self.v_x1;
                            let val = self.pb.random(2.0);
                            buf.set(key, val)
                        });
                        let _ = ({
                            let buf = self.v_pixels2.clone();
                            let key = self.v_x2;
                            let val = self.pb.random(2.0);
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l2404_index: f64) -> f64 {
        self.v_ci = ((f64::floor((((v_l2404_index) / (self.v_spacing)) / (3.0)))) % (3.0));
        self.v_r = ((self.v_colors.clone()).row(self.v_ci)).get(0.0);
        self.v_g = ((self.v_colors.clone()).row(self.v_ci)).get(1.0);
        self.v_b = ((self.v_colors.clone()).row(self.v_ci)).get(2.0);
        self.v_s = (self.v_pixels.clone()).get(v_l2404_index);
        self.v_r = ((self.v_r) + (self.v_s));
        self.v_g = ((self.v_g) + ((self.v_s) / (3.0)));
        if pb::truth(
            (if ((self.v_pixels2.clone()).get(v_l2404_index)) > (self.pb.random(1.0)) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_r = ({
                self.v_g = ({
                    self.v_b = 1.0;
                    self.v_b
                });
                self.v_g
            });
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_r, self.v_g, self.v_b);
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderSpacing(&mut self, mut v_l678_v: f64) -> f64 {
        self.v_spacing = ((1.0) + (f64::floor(((v_l678_v) * (5.0)))));
        f64::NAN
    }
}
