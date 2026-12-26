// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/6aQStYh4ATmw7473d
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: b401b68ef23b5c055616c528e360a05a59fe38dec451a9acbee5f507bb50d4b6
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
    id: "pixelblaze:b401b68ef23b5c055616c528e360a05a59fe38dec451a9acbee5f507bb50d4b6",
    name: "Polar mapping helper 2D / 3D",
    source: "Pixelblaze",
    sha256: Some("b401b68ef23b5c055616c528e360a05a59fe38dec451a9acbee5f507bb50d4b6"),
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
    v_halfwidthDefault: f64,
    v_longTail: f64,
    v_mode: f64,
    v_modeCount: f64,
    v_modes: Buffer,
    v_secPerMode: f64,
    v_t1: f64,
    v_tBlink: f64,
    v_tMode: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_halfwidthDefault = f64::NAN;
        self.v_longTail = f64::NAN;
        self.v_mode = f64::NAN;
        self.v_modeCount = f64::NAN;
        self.v_secPerMode = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_tBlink = f64::NAN;
        self.v_tMode = f64::NAN;
        self.v_modeCount = 4.0;
        self.v_modes = Buffer::zeros(self.v_modeCount);
        self.v_secPerMode = 6.0;
        let _ = (self.v_modes.clone()).set(0.0, 0.0);
        let _ = (self.v_modes.clone()).set(1.0, 1.0);
        let _ = (self.v_modes.clone()).set(2.0, 2.0);
        let _ = (self.v_modes.clone()).set(3.0, 3.0);
        self.v_halfwidthDefault = 0.125;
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
    fn f_axesAndRadius(
        &mut self,
        mut v_l1923_index: f64,
        mut v_l1923_r: f64,
        mut v_l1923_phi: f64,
        mut v_l1923_theta: f64,
    ) -> f64 {
        let mut v_l1923_v: f64 = f64::NAN;
        let mut v_l1923_x: f64 = f64::NAN;
        let mut v_l1923_y: f64 = f64::NAN;
        let mut v_l1923_z: f64 = f64::NAN;
        let _ = ({
            self.pb.rgb(0.0, 0.0, 0.0);
            f64::NAN
        });
        v_l1923_x = (({
            let arg_0: f64 = ((v_l1923_phi) * (2.0));
            let arg_2: f64 = f64::NAN;
            self.f_wrappedNear(arg_0, 0.0, arg_2)
        }) * ({
            let arg_0: f64 = v_l1923_theta;
            let arg_2: f64 = f64::NAN;
            self.f_near(arg_0, 0.5, arg_2)
        }));
        v_l1923_y = (({
            let arg_0: f64 = ((v_l1923_phi) * (2.0));
            let arg_2: f64 = f64::NAN;
            self.f_wrappedNear(arg_0, 0.5, arg_2)
        }) * ({
            let arg_0: f64 = v_l1923_theta;
            let arg_2: f64 = f64::NAN;
            self.f_near(arg_0, 0.5, arg_2)
        }));
        v_l1923_z = ({
            let arg_0: f64 = v_l1923_theta;
            let arg_2: f64 = f64::NAN;
            self.f_wrappedNear(arg_0, 0.0, arg_2)
        });
        if pb::truth(
            (if (((v_l1923_x) + (v_l1923_y)) + (v_l1923_z)) > (0.01) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                self.pb.rgb(v_l1923_x, v_l1923_y, v_l1923_z);
                f64::NAN
            });
        }
        v_l1923_v = ({
            let arg_0: f64 = self.v_t1;
            let arg_1: f64 = v_l1923_r;
            let arg_2: f64 = f64::NAN;
            self.f_near(arg_0, arg_1, arg_2)
        });
        v_l1923_x = ({
            let arg_0: f64 = ((v_l1923_phi) * (2.0));
            self.f_wrappedNear(arg_0, 0.0, 0.5)
        });
        v_l1923_y = ({
            let arg_0: f64 = ((v_l1923_phi) * (2.0));
            self.f_wrappedNear(arg_0, 0.5, 0.5)
        });
        v_l1923_z = ({
            let arg_0: f64 = v_l1923_theta;
            self.f_wrappedNear(arg_0, 0.0, 0.5)
        });
        if pb::truth((if (v_l1923_v) > (0.1) { 1.0 } else { 0.0 })) {
            let _ = ({
                self.pb.rgb(
                    ((v_l1923_v) * (v_l1923_x)),
                    ((v_l1923_v) * (v_l1923_y)),
                    ((v_l1923_v) * (v_l1923_z)),
                );
                f64::NAN
            });
        }
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l1048_delta: f64) -> f64 {
        self.v_tBlink = self.pb.time(((2.0) / (65.536)));
        self.v_t1 = ({
            let (__arg0,) = (((self.v_secPerMode) / (65.536)),);
            self.pb.time(__arg0)
        });
        self.v_tMode = ({
            let (__arg0,) = ((((self.v_secPerMode) * (self.v_modeCount)) / (65.536)),);
            self.pb.time(__arg0)
        });
        self.v_mode = f64::floor(((self.v_modeCount) * (self.v_tMode)));
        f64::NAN
    }
    fn f_blinkWRGB(&mut self) -> f64 {
        let mut v_l4896_h: f64 = f64::NAN;
        let mut v_l4896_step: f64 = f64::NAN;
        let mut v_l4896_v: f64 = f64::NAN;
        v_l4896_step = f64::floor(((16.0) * (self.v_tBlink)));
        v_l4896_h = ((f64::floor((((v_l4896_step) % (8.0)) / (2.0)))) / (3.0));
        v_l4896_v = ({
            let __lhs = (if (v_l4896_step) < (6.0) { 1.0 } else { 0.0 });
            if !pb::truth(__lhs) {
                ({
                    let __lhs = (if (v_l4896_step) < (13.0) { 1.0 } else { 0.0 });
                    if pb::truth(__lhs) {
                        (if (((v_l4896_step) - (7.0)) % (2.0)) == (1.0) {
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
        });
        let _ = ({
            self.pb.hsv(
                v_l4896_h,
                (if (v_l4896_step) > (6.0) { 1.0 } else { 0.0 }),
                v_l4896_v,
            );
            f64::NAN
        });
        f64::NAN
    }
    fn f_chaseIndex(&mut self, mut v_l3478_index: f64) -> f64 {
        let mut v_l3478_on: f64 = f64::NAN;
        let mut v_l3478_v: f64 = f64::NAN;
        self.v_longTail = 0.0;
        if pb::truth(self.v_longTail) {
            v_l3478_v = ({
                let arg_0: f64 = ((v_l3478_index) / (132.0));
                let arg_1: f64 = self.v_t1;
                let arg_2: f64 = f64::NAN;
                self.f_near(arg_0, arg_1, arg_2)
            });
            v_l3478_on = ({
                let __lhs = (if ((self.v_t1) - ((v_l3478_index) / (132.0))) > (0.0) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (v_l3478_v) > (0.0) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            });
            if pb::truth(v_l3478_on) {
                let _ = ({
                    self.pb.hsv(0.0, 0.0, v_l3478_v);
                    f64::NAN
                });
            }
        } else {
            if pb::truth(
                (if (v_l3478_index) == (f64::floor(((self.v_t1) * (132.0)))) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                let _ = ({
                    self.pb.hsv(0.0, 0.0, 1.0);
                    f64::NAN
                });
            }
        }
        f64::NAN
    }
    fn f_mapperAnim(
        &mut self,
        mut v_l2600_index: f64,
        mut v_l2600_x: f64,
        mut v_l2600_y: f64,
        mut v_l2600_z: f64,
    ) -> f64 {
        let mut v_l2600_h: f64 = f64::NAN;
        let mut v_l2600_v: f64 = f64::NAN;
        v_l2600_h = (((v_l2600_index) / (132.0)) + (self.v_t1));
        v_l2600_v = ((0.2)
            + ((0.7)
                * (if ({
                    let arg_0: f64 = ((v_l2600_index) / (132.0));
                    let arg_1: f64 = self.v_t1;
                    let arg_2: f64 = f64::NAN;
                    self.f_near(arg_0, arg_1, arg_2)
                }) > (0.5)
                {
                    1.0
                } else {
                    0.0
                })));
        let _ = ({
            self.pb.hsv(v_l2600_h, 1.0, ((v_l2600_v) * (v_l2600_v)));
            f64::NAN
        });
        f64::NAN
    }
    fn f_near(
        &mut self,
        mut v_l4129_a: f64,
        mut v_l4129_b: f64,
        mut v_l4129_halfwidth: f64,
    ) -> f64 {
        let mut v_l4129_v: f64 = f64::NAN;
        if pb::truth(
            (if (v_l4129_halfwidth) == (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l4129_halfwidth = self.v_halfwidthDefault;
        }
        v_l4129_v = pb::clamp(
            ((1.0) - ((f64::abs(((v_l4129_a) - (v_l4129_b)))) / (v_l4129_halfwidth))),
            0.0,
            1.0,
        );
        return ((v_l4129_v) * (v_l4129_v));
        f64::NAN
    }
    fn f_octants(
        &mut self,
        mut v_l2950_index: f64,
        mut v_l2950_r: f64,
        mut v_l2950_phi: f64,
        mut v_l2950_theta: f64,
    ) -> f64 {
        let mut v_l2950_b: f64 = f64::NAN;
        let mut v_l2950_g: f64 = f64::NAN;
        let mut v_l2950_oB: f64 = f64::NAN;
        v_l2950_oB = 0.3;
        v_l2950_r = ((if (v_l2950_phi) > (0.5) { 1.0 } else { 0.0 }) * (v_l2950_oB));
        v_l2950_g = (({
            let __lhs = (if (v_l2950_phi) > (0.25) { 1.0 } else { 0.0 });
            if pb::truth(__lhs) {
                (if (v_l2950_phi) < (0.75) { 1.0 } else { 0.0 })
            } else {
                __lhs
            }
        }) * (v_l2950_oB));
        v_l2950_b = ((if (v_l2950_theta) > (0.5) { 1.0 } else { 0.0 }) * (v_l2950_oB));
        let _ = ({
            self.pb.rgb(v_l2950_r, v_l2950_g, v_l2950_b);
            f64::NAN
        });
        f64::NAN
    }
    fn f_pulseRed(&mut self) -> f64 {
        let _ = ({
            let (__arg0, __arg1, __arg2) = (0.0, 1.0, pb::triangle(((self.v_tBlink) * (4.0))));
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_radar(
        &mut self,
        mut v_l1701_index: f64,
        mut v_l1701_r: f64,
        mut v_l1701_phi: f64,
        mut v_l1701_theta: f64,
    ) -> f64 {
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ({
                    let arg_0: f64 = v_l1701_phi;
                    let arg_1: f64 = self.v_t1;
                    let arg_2: f64 = f64::NAN;
                    self.f_wrappedNear(arg_0, arg_1, arg_2)
                }),
                0.0,
                0.0,
            );
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_render(&mut self, mut v_l1600_index: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l1600_index;
            let arg_1: f64 = ((v_l1600_index) / (132.0));
            self.f_render2D(arg_0, arg_1, 0.0)
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l1532_index: f64,
        mut v_l1532_r: f64,
        mut v_l1532_phi: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l1532_index;
            let arg_1: f64 = v_l1532_r;
            let arg_2: f64 = v_l1532_phi;
            self.f_render3D(arg_0, arg_1, arg_2, 0.5)
        });
        f64::NAN
    }
    fn f_render3D(
        &mut self,
        mut v_l1285_index: f64,
        mut v_l1285_r: f64,
        mut v_l1285_phi: f64,
        mut v_l1285_theta: f64,
    ) -> f64 {
        let _ = (match ((self.v_modes.clone()).get(self.v_mode)) as usize {
            0 => {
                ({
                    let arg_0: f64 = v_l1285_index;
                    let arg_1: f64 = v_l1285_r;
                    let arg_2: f64 = v_l1285_phi;
                    let arg_3: f64 = v_l1285_theta;
                    self.f_radar(arg_0, arg_1, arg_2, arg_3)
                })
            }
            1 => {
                ({
                    let arg_0: f64 = v_l1285_index;
                    let arg_1: f64 = v_l1285_r;
                    let arg_2: f64 = v_l1285_phi;
                    let arg_3: f64 = v_l1285_theta;
                    self.f_axesAndRadius(arg_0, arg_1, arg_2, arg_3)
                })
            }
            2 => {
                ({
                    let arg_0: f64 = v_l1285_index;
                    let arg_1: f64 = v_l1285_r;
                    let arg_2: f64 = v_l1285_phi;
                    let arg_3: f64 = v_l1285_theta;
                    self.f_mapperAnim(arg_0, arg_1, arg_2, arg_3)
                })
            }
            3 => {
                ({
                    let arg_0: f64 = v_l1285_index;
                    let arg_1: f64 = v_l1285_r;
                    let arg_2: f64 = v_l1285_phi;
                    let arg_3: f64 = v_l1285_theta;
                    self.f_octants(arg_0, arg_1, arg_2, arg_3)
                })
            }
            _ => f64::NAN,
        });
        let _ = ({
            let arg_0: f64 = v_l1285_index;
            self.f_chaseIndex(arg_0)
        });
        if pb::truth((if (v_l1285_index) == (0.0) { 1.0 } else { 0.0 })) {
            let _ = self.f_blinkWRGB();
        }
        if pb::truth(
            (if (v_l1285_index) == ((132.0) - (1.0)) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = self.f_pulseRed();
        }
        f64::NAN
    }
    fn f_wrappedNear(
        &mut self,
        mut v_l4605_a: f64,
        mut v_l4605_b: f64,
        mut v_l4605_halfwidth: f64,
    ) -> f64 {
        let mut v_l4605_v: f64 = f64::NAN;
        if pb::truth(
            (if (v_l4605_halfwidth) == (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l4605_halfwidth = self.v_halfwidthDefault;
        }
        v_l4605_v = pb::clamp(
            ((1.0) - (((pb::triangle(((v_l4605_a) - (v_l4605_b)))) / (v_l4605_halfwidth)) / (2.0))),
            0.0,
            1.0,
        );
        return ((v_l4605_v) * (v_l4605_v));
        f64::NAN
    }
}
