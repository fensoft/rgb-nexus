// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/dPtrN7Qk2bC3LSa7L
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 39ebe9c8328bdf83f9d43b5ddf7cf2cfc5b17a0373f03494cd3dfdbf77757b65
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
    id: "pixelblaze:39ebe9c8328bdf83f9d43b5ddf7cf2cfc5b17a0373f03494cd3dfdbf77757b65",
    name: "Angry Xmass 3D",
    source: "Pixelblaze",
    sha256: Some("39ebe9c8328bdf83f9d43b5ddf7cf2cfc5b17a0373f03494cd3dfdbf77757b65"),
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
    v_selector: f64,
    v_t1: f64,
    v_t2: f64,
    v_t3: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_selector = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_t3 = f64::NAN;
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
            let arg_3: f64 = z;
            self.f_render3D(arg_0, arg_1, arg_2, arg_3)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l0_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(0.05);
        self.v_t2 = self.pb.time(0.005);
        self.v_t3 = self.pb.time(0.0005);
        self.v_selector = self.pb.random(1.0);
        f64::NAN
    }
    fn f_render3D(
        &mut self,
        mut v_l111_index: f64,
        mut v_l111_x: f64,
        mut v_l111_y: f64,
        mut v_l111_z: f64,
    ) -> f64 {
        if pb::truth(
            (if (self.v_selector) < (0.333) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (
                    max(pb::square(((v_l111_z) + (self.v_t2)), 0.5), 0.33),
                    pb::square(((v_l111_z) + (self.v_t3)), 0.9),
                    pb::triangle(((((v_l111_z) * (v_l111_y)) * (v_l111_x)) + (self.v_t2))),
                );
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        } else {
            if pb::truth(
                ({
                    let __lhs = (if (self.v_selector) > (0.333) {
                        1.0
                    } else {
                        0.0
                    });
                    if pb::truth(__lhs) {
                        (if (self.v_selector) < (0.666) {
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
                    let (__arg0, __arg1, __arg2) = (
                        max(pb::square(((v_l111_x) + (self.v_t2)), 0.5), 0.33),
                        pb::square(((v_l111_x) + (self.v_t3)), 0.9),
                        pb::triangle(((((v_l111_z) * (v_l111_y)) * (v_l111_x)) + (self.v_t2))),
                    );
                    self.pb.hsv(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            } else {
                if pb::truth(
                    (if (self.v_selector) > (0.666) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let (__arg0, __arg1, __arg2) = (
                            max(pb::square(((v_l111_z) + (self.v_t2)), 0.5), 0.33),
                            pb::square(((v_l111_y) + (self.v_t3)), 0.9),
                            pb::triangle(((((v_l111_z) * (v_l111_y)) * (v_l111_x)) + (self.v_t2))),
                        );
                        self.pb.hsv(__arg0, __arg1, __arg2);
                        f64::NAN
                    });
                }
            }
        }
        f64::NAN
    }
}
