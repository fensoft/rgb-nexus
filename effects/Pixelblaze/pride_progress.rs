// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/p8gaewjSwJsXt68Ky
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: e3873baef71f28888b46cfc5a529d6e7aa373b7ba477a05c687924cff72251cf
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
    id: "pixelblaze:e3873baef71f28888b46cfc5a529d6e7aa373b7ba477a05c687924cff72251cf",
    name: "Pride Progress",
    source: "Pixelblaze",
    sha256: Some("e3873baef71f28888b46cfc5a529d6e7aa373b7ba477a05c687924cff72251cf"),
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
    v_colors: f64,
    v_incr: f64,
    v_pct: f64,
    v_t1: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_colors = f64::NAN;
        self.v_incr = f64::NAN;
        self.v_pct = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_colors = 11.0;
        self.v_incr = ((1.0) / (self.v_colors));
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
    fn f_beforeRender(&mut self, mut v_l160_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(0.1);
        f64::NAN
    }
    fn f_render(&mut self, mut v_l210_index: f64) -> f64 {
        self.v_pct = ((((2.0) - (self.v_t1)) - (pb::triangle(((v_l210_index) / (132.0))))) % (1.0));
        if pb::truth(
            (if (self.v_pct) < ((self.v_incr) * (1.0)) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                self.pb.hsv(0.05, 1.0, 0.0);
                f64::NAN
            });
        } else {
            if pb::truth(
                (if (self.v_pct) < ((self.v_incr) * (2.0)) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                let _ = ({
                    self.pb.hsv(0.05, 1.0, 0.005);
                    f64::NAN
                });
            } else {
                if pb::truth(
                    (if (self.v_pct) < ((self.v_incr) * (3.0)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        self.pb.hsv(0.6, 0.81, 0.04);
                        f64::NAN
                    });
                } else {
                    if pb::truth(
                        (if (self.v_pct) < ((self.v_incr) * (4.0)) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        let _ = ({
                            self.pb.hsv(0.93, 0.95, 0.15);
                            f64::NAN
                        });
                    } else {
                        if pb::truth(
                            (if (self.v_pct) < ((self.v_incr) * (5.0)) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            let _ = ({
                                self.pb.hsv(0.1, 0.3, 0.01);
                                f64::NAN
                            });
                        } else {
                            if pb::truth(
                                (if (self.v_pct) < ((self.v_incr) * (6.0)) {
                                    1.0
                                } else {
                                    0.0
                                }),
                            ) {
                                let _ = ({
                                    self.pb.hsv(0.0, 1.0, 0.1);
                                    f64::NAN
                                });
                            } else {
                                if pb::truth(
                                    (if (self.v_pct) < ((self.v_incr) * (7.0)) {
                                        1.0
                                    } else {
                                        0.0
                                    }),
                                ) {
                                    let _ = ({
                                        self.pb.hsv(0.03, 1.0, 0.3);
                                        f64::NAN
                                    });
                                } else {
                                    if pb::truth(
                                        (if (self.v_pct) < ((self.v_incr) * (8.0)) {
                                            1.0
                                        } else {
                                            0.0
                                        }),
                                    ) {
                                        let _ = ({
                                            self.pb.hsv(0.1, 1.0, 0.1);
                                            f64::NAN
                                        });
                                    } else {
                                        if pb::truth(
                                            (if (self.v_pct) < ((self.v_incr) * (9.0)) {
                                                1.0
                                            } else {
                                                0.0
                                            }),
                                        ) {
                                            let _ = ({
                                                self.pb.hsv(0.3333, 1.0, 0.01);
                                                f64::NAN
                                            });
                                        } else {
                                            if pb::truth(
                                                (if (self.v_pct) < ((self.v_incr) * (10.0)) {
                                                    1.0
                                                } else {
                                                    0.0
                                                }),
                                            ) {
                                                let _ = ({
                                                    self.pb.hsv(0.6666, 1.0, 0.01);
                                                    f64::NAN
                                                });
                                            } else {
                                                if pb::truth(
                                                    (if (self.v_pct) < ((self.v_incr) * (11.0)) {
                                                        1.0
                                                    } else {
                                                        0.0
                                                    }),
                                                ) {
                                                    let _ = ({
                                                        self.pb.hsv(0.75, 1.0, 0.01);
                                                        f64::NAN
                                                    });
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        f64::NAN
    }
}
