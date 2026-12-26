// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/ymFxCE3QLKB9hcxLb
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 600b48ba4fa8c0b12b5410b74075914eee078e71707ae9036ec45a64b607e32e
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
    id: "pixelblaze:600b48ba4fa8c0b12b5410b74075914eee078e71707ae9036ec45a64b607e32e",
    name: "M5Stack Hex panels",
    source: "Pixelblaze",
    sha256: Some("fe89666fa36e0e985f1b11500ee9435a12f34251c9fa13b781d4fa9480893dee"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Mode", "number", 0, 100, 50),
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
    v_i: f64,
    v_irisCenterX: f64,
    v_irisCenterY: f64,
    v_livecount: f64,
    v_mode: f64,
    v_modeCount: f64,
    v_modes: Buffer,
    v_phi: f64,
    v_radius: f64,
    v_secondcolor: f64,
    v_t1: f64,
    v_t1e: f64,
    v_t2: f64,
    v_timer: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_i = f64::NAN;
        self.v_irisCenterX = f64::NAN;
        self.v_irisCenterY = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_mode = f64::NAN;
        self.v_modeCount = f64::NAN;
        self.v_phi = f64::NAN;
        self.v_radius = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t1e = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_modeCount = 6.0;
        self.v_modes = Buffer::zeros(self.v_modeCount);
        let _ = (self.v_modes.clone()).set(0.0, 0.0);
        let _ = (self.v_modes.clone()).set(1.0, 1.0);
        let _ = (self.v_modes.clone()).set(2.0, 2.0);
        let _ = (self.v_modes.clone()).set(3.0, 3.0);
        let _ = (self.v_modes.clone()).set(4.0, 4.0);
        let _ = (self.v_modes.clone()).set(5.0, 5.0);
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderMode(arg_0)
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
            let arg_3: f64 = z;
            self.f_render3D(arg_0, arg_1, arg_2, arg_3)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l1501_delta: f64) -> f64 {
        let _ = ({
            self.pb.reset_transform();
            f64::NAN
        });
        let _ = ({
            self.pb.translate3d((-(0.5)), (-(0.5)), 0.0);
            f64::NAN
        });
        if pb::truth((if (self.v_mode) == (1.0) { 1.0 } else { 0.0 })) {
            let _ = ({
                let (__arg0,) = (((self.v_t1) * (TAU)),);
                self.pb.rotate(__arg0);
                f64::NAN
            });
        }
        self.v_t1 = self.pb.time(0.05);
        self.v_t1e = (((1.5) * (self.v_t1)) - (0.25));
        self.v_t2 = self.pb.time(0.1);
        f64::NAN
    }
    fn f_callback_1153(
        &mut self,
        mut v_l1003_index: f64,
        mut v_l1003_x: f64,
        mut v_l1003_y: f64,
        mut v_l1003_z: f64,
    ) -> f64 {
        let mut v_l1003_s1: f64 = f64::NAN;
        let mut v_l1003_s2: f64 = f64::NAN;
        let mut v_l1003_s3: f64 = f64::NAN;
        self.v_i = ((v_l1003_index) % (37.0));
        v_l1003_s1 = ({
            let __lhs = ({
                let __lhs = ({
                    let __lhs = (if (self.v_i) == (6.0) { 1.0 } else { 0.0 });
                    if !pb::truth(__lhs) {
                        (if (self.v_i) == (5.0) { 1.0 } else { 0.0 })
                    } else {
                        __lhs
                    }
                });
                if !pb::truth(__lhs) {
                    (if (self.v_i) == (10.0) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            });
            if !pb::truth(__lhs) {
                (if (self.v_i) == (11.0) { 1.0 } else { 0.0 })
            } else {
                __lhs
            }
        });
        v_l1003_s2 = ({
            let __lhs = ({
                let __lhs = ({
                    let __lhs = (if (self.v_i) == (13.0) { 1.0 } else { 0.0 });
                    if !pb::truth(__lhs) {
                        (if (self.v_i) == (19.0) { 1.0 } else { 0.0 })
                    } else {
                        __lhs
                    }
                });
                if !pb::truth(__lhs) {
                    (if (self.v_i) == (20.0) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            });
            if !pb::truth(__lhs) {
                (if (self.v_i) == (26.0) { 1.0 } else { 0.0 })
            } else {
                __lhs
            }
        });
        v_l1003_s3 = ({
            let __lhs = ({
                let __lhs = ({
                    let __lhs = (if (self.v_i) == (23.0) { 1.0 } else { 0.0 });
                    if !pb::truth(__lhs) {
                        (if (self.v_i) == (24.0) { 1.0 } else { 0.0 })
                    } else {
                        __lhs
                    }
                });
                if !pb::truth(__lhs) {
                    (if (self.v_i) == (29.0) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            });
            if !pb::truth(__lhs) {
                (if (self.v_i) == (30.0) { 1.0 } else { 0.0 })
            } else {
                __lhs
            }
        });
        self.v_v = ({
            let __lhs = ({
                let __lhs = v_l1003_s1;
                if !pb::truth(__lhs) {
                    v_l1003_s2
                } else {
                    __lhs
                }
            });
            if !pb::truth(__lhs) {
                v_l1003_s3
            } else {
                __lhs
            }
        });
        let _ = ({
            self.pb.hsv(0.0, 0.0, 0.0);
            f64::NAN
        });
        if pb::truth(v_l1003_s1) {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (
                    0.0,
                    1.0,
                    ((0.051) * (if (self.v_t1) < (0.5) { 1.0 } else { 0.0 })),
                );
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        }
        if pb::truth(v_l1003_s2) {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (
                    0.66,
                    1.0,
                    ((0.051)
                        * (if (((self.v_t1) + (0.2)) % (1.0)) < (0.8) {
                            1.0
                        } else {
                            0.0
                        })),
                );
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        }
        if pb::truth((if !pb::truth(self.v_v) { 1.0 } else { 0.0 })) {
            let _ = ({
                self.pb.hsv(0.98, 1.0, 0.9);
                f64::NAN
            });
        }
        f64::NAN
    }
    fn f_callback_401(
        &mut self,
        mut v_l391_i: f64,
        mut v_l391_x: f64,
        mut v_l391_y: f64,
        mut v_l391_z: f64,
    ) -> f64 {
        ({
            let (__arg0, __arg1, __arg2) = (
                (((self.v_radius) + (self.v_t2)) / (2.0)),
                1.0,
                ({
                    let arg_0: f64 = self.v_radius;
                    let arg_1: f64 = ((self.v_t1e) * (1.2));
                    self.f_near(arg_0, arg_1, 0.45)
                }),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        })
    }
    fn f_callback_521(
        &mut self,
        mut v_l491_i: f64,
        mut v_l491_x: f64,
        mut v_l491_y: f64,
        mut v_l491_z: f64,
    ) -> f64 {
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                (((self.v_radius) / (3.0)) + (self.v_t2)),
                1.0,
                ({
                    let arg_0: f64 = ((((v_l491_x) + (v_l491_y)) / (2.0)) + (0.5));
                    self.f_near(arg_0, 0.6, 0.15)
                }),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_callback_636(
        &mut self,
        mut v_l576_i: f64,
        mut v_l576_x: f64,
        mut v_l576_y: f64,
        mut v_l576_z: f64,
    ) -> f64 {
        ({
            let (__arg0, __arg1, __arg2) = (
                ((self.v_t2) / (2.0)),
                1.0,
                (({
                    let arg_0: f64 = self.v_radius;
                    let arg_1: f64 = self.v_t1e;
                    self.f_near(arg_0, arg_1, 0.6)
                }) * ({
                    let arg_0: f64 = self.v_phi;
                    let arg_1: f64 = (((((self.v_t1e) * (8.0)) * (PI)) % (TAU)) - (PI));
                    self.f_near(arg_0, arg_1, 0.6)
                })),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        })
    }
    fn f_callback_763(
        &mut self,
        mut v_l683_index: f64,
        mut v_l683_x: f64,
        mut v_l683_y: f64,
        mut v_l683_z: f64,
    ) -> f64 {
        v_l683_x = ((v_l683_x) + (((v_l683_z) * (4.0)) + (0.5)));
        self.v_v = ({
            let arg_0: f64 = (((v_l683_x) + (v_l683_y)) / (6.6));
            let arg_1: f64 = ((self.v_t1e) * (1.2));
            let arg_2: f64 = ((42.0) / (222.0));
            self.f_near(arg_0, arg_1, arg_2)
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (0.04, 0.9, (((self.v_v) * (self.v_v)) * (self.v_v)));
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_callback_931(
        &mut self,
        mut v_l811_index: f64,
        mut v_l811_x: f64,
        mut v_l811_y: f64,
        mut v_l811_z: f64,
    ) -> f64 {
        self.v_irisCenterX = ((f64::cos(((self.v_t1) * (TAU)))) / (4.0));
        self.v_irisCenterY = ((f64::sin(((self.v_t1) * (TAU)))) / (4.0));
        self.v_v = (((2.0)
            * ({
                let arg_0: f64 = self.v_irisCenterX;
                let arg_1: f64 = v_l811_x;
                self.f_near(arg_0, arg_1, 0.7)
            }))
            * ({
                let arg_0: f64 = self.v_irisCenterY;
                let arg_1: f64 = v_l811_y;
                self.f_near(arg_0, arg_1, 0.7)
            }));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (0.6, 0.7, ((1.0) - (self.v_v)));
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_near(
        &mut self,
        mut v_l1980_a: f64,
        mut v_l1980_b: f64,
        mut v_l1980_halfwidth: f64,
    ) -> f64 {
        let mut v_l1980_v: f64 = f64::NAN;
        if pb::truth(
            (if (v_l1980_halfwidth) == (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l1980_halfwidth = 0.125;
        }
        v_l1980_v = pb::clamp(
            ((1.0) - ((f64::abs(((v_l1980_a) - (v_l1980_b)))) / (v_l1980_halfwidth))),
            0.0,
            1.0,
        );
        return ((v_l1980_v) * (v_l1980_v));
        f64::NAN
    }
    fn f_render3D(
        &mut self,
        mut v_l1695_index: f64,
        mut v_l1695_x: f64,
        mut v_l1695_y: f64,
        mut v_l1695_z: f64,
    ) -> f64 {
        self.v_phi = atan2(v_l1695_y, v_l1695_x);
        self.v_radius = ((hypot(v_l1695_x, v_l1695_y)) / (0.5586));
        let _ = (match ((self.v_modes.clone()).get(self.v_mode)) as usize {
            0 => {
                ({
                    let arg_0: f64 = v_l1695_index;
                    let arg_1: f64 = v_l1695_x;
                    let arg_2: f64 = v_l1695_y;
                    let arg_3: f64 = v_l1695_z;
                    self.f_callback_401(arg_0, arg_1, arg_2, arg_3)
                })
            }
            1 => {
                ({
                    let arg_0: f64 = v_l1695_index;
                    let arg_1: f64 = v_l1695_x;
                    let arg_2: f64 = v_l1695_y;
                    let arg_3: f64 = v_l1695_z;
                    self.f_callback_521(arg_0, arg_1, arg_2, arg_3)
                })
            }
            2 => {
                ({
                    let arg_0: f64 = v_l1695_index;
                    let arg_1: f64 = v_l1695_x;
                    let arg_2: f64 = v_l1695_y;
                    let arg_3: f64 = v_l1695_z;
                    self.f_callback_636(arg_0, arg_1, arg_2, arg_3)
                })
            }
            3 => {
                ({
                    let arg_0: f64 = v_l1695_index;
                    let arg_1: f64 = v_l1695_x;
                    let arg_2: f64 = v_l1695_y;
                    let arg_3: f64 = v_l1695_z;
                    self.f_callback_763(arg_0, arg_1, arg_2, arg_3)
                })
            }
            4 => {
                ({
                    let arg_0: f64 = v_l1695_index;
                    let arg_1: f64 = v_l1695_x;
                    let arg_2: f64 = v_l1695_y;
                    let arg_3: f64 = v_l1695_z;
                    self.f_callback_931(arg_0, arg_1, arg_2, arg_3)
                })
            }
            5 => {
                ({
                    let arg_0: f64 = v_l1695_index;
                    let arg_1: f64 = v_l1695_x;
                    let arg_2: f64 = v_l1695_y;
                    let arg_3: f64 = v_l1695_z;
                    self.f_callback_1153(arg_0, arg_1, arg_2, arg_3)
                })
            }
            _ => f64::NAN,
        });
        f64::NAN
    }
    fn f_sliderMode(&mut self, mut v_l282__v: f64) -> f64 {
        self.v_mode = f64::floor((((v_l282__v) * (0.999)) * (self.v_modeCount)));
        f64::NAN
    }
}
