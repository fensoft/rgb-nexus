// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/MfbKaxpjBR7B6x73k
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 31529810142cffcacec66d45b9becdbab78e6b4aeaf453b21d2f740db09009d2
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
    id: "pixelblaze:31529810142cffcacec66d45b9becdbab78e6b4aeaf453b21d2f740db09009d2",
    name: "Christmas Candy Cane",
    source: "Pixelblaze",
    sha256: Some("31529810142cffcacec66d45b9becdbab78e6b4aeaf453b21d2f740db09009d2"),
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
    v_blockLength: f64,
    v_speed: f64,
    v_startingPoint: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_blockLength = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_startingPoint = f64::NAN;
        self.v_blockLength = ((132.0) / (8.0));
        self.v_startingPoint = 0.0;
        self.v_speed = 0.2;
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
    fn f_beforeRender(&mut self, mut v_l60_delta: f64) -> f64 {
        if pb::truth(
            (if (self.v_startingPoint) > (132.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_startingPoint = 0.0;
        }
        self.v_startingPoint = ((self.v_startingPoint) + (self.v_speed));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l196_index: f64) -> f64 {
        v_l196_index = (((v_l196_index) + (self.v_startingPoint)) % (132.0));
        if pb::truth(
            (if (v_l196_index) < (self.v_blockLength) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                self.pb.hsv(0.0, 1.0, 0.5);
                f64::NAN
            });
        } else {
            if pb::truth(
                ({
                    let __lhs = (if (v_l196_index) >= (self.v_blockLength) {
                        1.0
                    } else {
                        0.0
                    });
                    if pb::truth(__lhs) {
                        (if (v_l196_index) < ((2.0) * (self.v_blockLength)) {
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
                    self.pb.hsv(((30.0) / (360.0)), 0.0, 1.0);
                    f64::NAN
                });
            } else {
                if pb::truth(
                    ({
                        let __lhs = (if (v_l196_index) > ((2.0) * (self.v_blockLength)) {
                            1.0
                        } else {
                            0.0
                        });
                        if pb::truth(__lhs) {
                            (if (v_l196_index) < ((3.0) * (self.v_blockLength)) {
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
                        self.pb.hsv(0.0, 1.0, 0.5);
                        f64::NAN
                    });
                } else {
                    if pb::truth(
                        ({
                            let __lhs = (if (v_l196_index) >= ((3.0) * (self.v_blockLength)) {
                                1.0
                            } else {
                                0.0
                            });
                            if pb::truth(__lhs) {
                                (if (v_l196_index) < ((4.0) * (self.v_blockLength)) {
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
                            self.pb.hsv(((30.0) / (360.0)), 0.0, 1.0);
                            f64::NAN
                        });
                    } else {
                        if pb::truth(
                            ({
                                let __lhs = (if (v_l196_index) > ((4.0) * (self.v_blockLength)) {
                                    1.0
                                } else {
                                    0.0
                                });
                                if pb::truth(__lhs) {
                                    (if (v_l196_index) < ((5.0) * (self.v_blockLength)) {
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
                                self.pb.hsv(0.0, 1.0, 0.5);
                                f64::NAN
                            });
                        } else {
                            if pb::truth(
                                ({
                                    let __lhs = (if (v_l196_index) >= ((5.0) * (self.v_blockLength))
                                    {
                                        1.0
                                    } else {
                                        0.0
                                    });
                                    if pb::truth(__lhs) {
                                        (if (v_l196_index) < ((6.0) * (self.v_blockLength)) {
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
                                    self.pb.hsv(((30.0) / (360.0)), 0.0, 1.0);
                                    f64::NAN
                                });
                            } else {
                                if pb::truth(
                                    ({
                                        let __lhs =
                                            (if (v_l196_index) > ((6.0) * (self.v_blockLength)) {
                                                1.0
                                            } else {
                                                0.0
                                            });
                                        if pb::truth(__lhs) {
                                            (if (v_l196_index) < ((7.0) * (self.v_blockLength)) {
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
                                        self.pb.hsv(0.0, 1.0, 0.5);
                                        f64::NAN
                                    });
                                } else {
                                    if pb::truth(
                                        ({
                                            let __lhs = (if (v_l196_index)
                                                >= ((7.0) * (self.v_blockLength))
                                            {
                                                1.0
                                            } else {
                                                0.0
                                            });
                                            if pb::truth(__lhs) {
                                                (if (v_l196_index) < ((8.0) * (self.v_blockLength))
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
                                            self.pb.hsv(((30.0) / (360.0)), 0.0, 1.0);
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
        f64::NAN
    }
}
