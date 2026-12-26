// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/ypByS8HkerBZD74J8
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 93d577a677d0e7be396b1d9f28217bd60b68f24c82d74eef334df4f1fc5f5c2f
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
    id: "pixelblaze:93d577a677d0e7be396b1d9f28217bd60b68f24c82d74eef334df4f1fc5f5c2f",
    name: "Rainbow Flag",
    source: "Pixelblaze",
    sha256: Some("93d577a677d0e7be396b1d9f28217bd60b68f24c82d74eef334df4f1fc5f5c2f"),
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
    v_stripe: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_stripe = f64::NAN;
    }
    fn advance(&mut self, dt: f64, ctx: &Context, clock: [f64; 4]) {
        self.fuel = 1000000;
        self.clock = clock;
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
    fn f_render(&mut self, mut v_l0_index: f64) -> f64 {
        self.v_stripe = ((132.0) / (6.0));
        if pb::truth(
            (if (v_l0_index) < (self.v_stripe) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                self.pb.rgb(0.46, 0.03, 0.53);
                f64::NAN
            });
        } else {
            if pb::truth(
                ({
                    let __lhs = (if (v_l0_index) > (self.v_stripe) {
                        1.0
                    } else {
                        0.0
                    });
                    if pb::truth(__lhs) {
                        (if (v_l0_index) < ((2.0) * (self.v_stripe)) {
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
                    self.pb.rgb(0.0, 0.3, 1.0);
                    f64::NAN
                });
            } else {
                if pb::truth(
                    ({
                        let __lhs = (if (v_l0_index) > ((2.0) * (self.v_stripe)) {
                            1.0
                        } else {
                            0.0
                        });
                        if pb::truth(__lhs) {
                            (if (v_l0_index) < ((3.0) * (self.v_stripe)) {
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
                        self.pb.rgb(0.0, 0.5, 0.14);
                        f64::NAN
                    });
                } else {
                    if pb::truth(
                        ({
                            let __lhs = (if (v_l0_index) > ((3.0) * (self.v_stripe)) {
                                1.0
                            } else {
                                0.0
                            });
                            if pb::truth(__lhs) {
                                (if (v_l0_index) < ((4.0) * (self.v_stripe)) {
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
                            self.pb.rgb(1.0, 0.93, 0.0);
                            f64::NAN
                        });
                    } else {
                        if pb::truth(
                            ({
                                let __lhs = (if (v_l0_index) > ((4.0) * (self.v_stripe)) {
                                    1.0
                                } else {
                                    0.0
                                });
                                if pb::truth(__lhs) {
                                    (if (v_l0_index) < ((5.0) * (self.v_stripe)) {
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
                                self.pb.rgb(1.0, 0.55, 0.0);
                                f64::NAN
                            });
                        } else {
                            if pb::truth(
                                ({
                                    let __lhs = (if (v_l0_index) > ((5.0) * (self.v_stripe)) {
                                        1.0
                                    } else {
                                        0.0
                                    });
                                    if pb::truth(__lhs) {
                                        (if (v_l0_index) < ((6.0) * (self.v_stripe)) {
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
                                    self.pb.rgb(0.89, 0.011, 0.011);
                                    f64::NAN
                                });
                            }
                        }
                    }
                }
            }
        }
        f64::NAN
    }
}
