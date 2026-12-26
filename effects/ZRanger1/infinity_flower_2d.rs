// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/WFPiYhECcWdrBng6z
// Git author: zranger1
// Git repository: https://github.com/zranger1/PixelblazePatterns
// Git commit: 6592eeaf4e4d9e269b7cd570bc64d9a6fe731cfd
// Source: https://github.com/zranger1/PixelblazePatterns/blob/6592eeaf4e4d9e269b7cd570bc64d9a6fe731cfd/2D_and_3D/infinityflower.js
// Source SHA-256: 44da2bd544c10ed61c380493d1f61260b96479e8b4d34ddd876d57bab669a70e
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
    id: "pixelblaze:44da2bd544c10ed61c380493d1f61260b96479e8b4d34ddd876d57bab669a70e",
    name: "Infinity Flower 2D",
    source: "Pixelblaze",
    sha256: Some("44da2bd544c10ed61c380493d1f61260b96479e8b4d34ddd876d57bab669a70e"),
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
    v_angle: Buffer,
    v_centerBri: f64,
    v_centerHue: f64,
    v_centerSize: f64,
    v_colorVariant: f64,
    v_cosT: f64,
    v_drawFrame: f64,
    v_i: f64,
    v_lifespan: f64,
    v_maxPetals: f64,
    v_numPetals: f64,
    v_p1: Buffer,
    v_petalHue: f64,
    v_petalLength: f64,
    v_petalShape: f64,
    v_petals: Grid,
    v_prerender: f64,
    v_radius: Buffer,
    v_sinT: f64,
    v_speciesTimer: f64,
    v_tolerance: f64,
    v_transitionLength: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_centerBri = f64::NAN;
        self.v_centerHue = f64::NAN;
        self.v_centerSize = f64::NAN;
        self.v_colorVariant = f64::NAN;
        self.v_cosT = f64::NAN;
        self.v_drawFrame = f64::NAN;
        self.v_i = f64::NAN;
        self.v_lifespan = f64::NAN;
        self.v_maxPetals = f64::NAN;
        self.v_numPetals = f64::NAN;
        self.v_petalHue = f64::NAN;
        self.v_petalLength = f64::NAN;
        self.v_petalShape = f64::NAN;
        self.v_prerender = f64::NAN;
        self.v_sinT = f64::NAN;
        self.v_speciesTimer = f64::NAN;
        self.v_tolerance = f64::NAN;
        self.v_transitionLength = f64::NAN;
        self.v_radius = Buffer::zeros(132.0);
        self.v_angle = Buffer::zeros(132.0);
        self.v_lifespan = 1500.0;
        self.v_transitionLength = 1000.0;
        self.v_speciesTimer = 9999.0;
        self.v_drawFrame = 1.0;
        self.v_prerender = 1.0;
        self.v_maxPetals = 12.0;
        self.v_petals = Grid::zeros(self.v_maxPetals);
        self.v_p1 = Buffer::zeros(2.0);
        self.v_cosT = 0.0;
        self.v_sinT = 0.0;
        let _ = self.f_allocate();
        let _ = self.f_initialize();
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
    fn f_allocate(&mut self) -> f64 {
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
                    (if (self.v_i) < (self.v_maxPetals) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_petals.clone();
                    let key = self.v_i;
                    let val = Buffer::zeros(4.0);
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_beforeNormal(&mut self, mut v_l4758_delta: f64) -> f64 {
        self.v_speciesTimer = ((self.v_speciesTimer) + (v_l4758_delta));
        if pb::truth(
            (if (self.v_speciesTimer) >= (self.v_lifespan) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_prerender = 3.0;
            let _ = ({
                let arg_0: f64 = (if pb::truth(
                    (if (self.pb.random(1.0)) < (50.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    1.0
                } else {
                    (-(1.0))
                });
                self.f_setRotationAngle(arg_0)
            });
            self.v_speciesTimer = 0.0;
        }
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l5170_delta: f64) -> f64 {
        let _ = (match (self.v_prerender) as usize {
            1 => {
                ({
                    let arg_0: f64 = v_l5170_delta;
                    self.f_beforeNormal(arg_0)
                })
            }
            2 => {
                ({
                    let arg_0: f64 = v_l5170_delta;
                    self.f_beforeNormal(arg_0)
                })
            }
            3 => {
                ({
                    let arg_0: f64 = v_l5170_delta;
                    self.f_beforeTransition(arg_0)
                })
            }
            _ => f64::NAN,
        });
        f64::NAN
    }
    fn f_beforeTransition(&mut self, mut v_l4172_delta: f64) -> f64 {
        self.v_speciesTimer = ((self.v_speciesTimer) + (v_l4172_delta));
        if pb::truth(
            (if (self.v_speciesTimer) >= (self.v_transitionLength) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = self.f_initialize();
            self.v_speciesTimer = 0.0;
            self.v_centerBri = 1.0;
            self.v_prerender = 2.0;
        }
        self.v_centerBri = ((1.0) - ((self.v_speciesTimer) / (self.v_transitionLength)));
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
                    (if (self.v_i) < (self.v_numPetals) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let arg_0: Buffer = (self.v_petals.clone()).row(self.v_i);
                    let arg_1: Buffer = (self.v_petals.clone()).row(self.v_i);
                    self.f_rotateVector2D(arg_0, arg_1)
                });
                let _ = ({
                    let buf = (self.v_petals.clone()).row(self.v_i);
                    let key = 2.0;
                    let val = ({
                        let arg_0: f64 =
                            ((((self.v_petals.clone()).row(self.v_i)).get(0.0)) - (0.5));
                        let arg_1: f64 =
                            ((((self.v_petals.clone()).row(self.v_i)).get(1.0)) - (0.5));
                        self.f_positiveAtan2(arg_0, arg_1)
                    });
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_initialize(&mut self) -> f64 {
        let mut v_l1710_hueVariance: f64 = f64::NAN;
        let mut v_l1710_petalAngle: f64 = f64::NAN;
        self.v_numPetals = max(
            2.0,
            f64::floor(
                ({
                    let (__arg0,) = (self.v_maxPetals,);
                    self.pb.random(__arg0)
                }),
            ),
        );
        self.v_petalLength = ((0.35) + (self.pb.random(0.3)));
        self.v_petalShape = ((3.0) + (self.pb.random(4.0)));
        self.v_petalHue = self.pb.random(1.0);
        self.v_centerHue = ((self.v_petalHue) + (0.61803));
        self.v_centerSize = (if pb::truth(
            (if (self.pb.random(1.0)) < (0.7) {
                1.0
            } else {
                0.0
            }),
        ) {
            0.11
        } else {
            0.1
        });
        self.v_colorVariant = (if (self.pb.random(1.0)) > (0.5) {
            1.0
        } else {
            0.0
        });
        v_l1710_hueVariance = ((0.1) * ((-(0.5)) + (self.pb.random(1.0))));
        v_l1710_petalAngle = 2.39996;
        let _ = (self.v_p1.clone()).set(0.0, 0.5);
        let _ = ({
            let buf = self.v_p1.clone();
            let key = 1.0;
            let val = ((self.v_petalLength) + (0.5));
            buf.set(key, val)
        });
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
                    (if (self.v_i) < (self.v_numPetals) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = (self.v_petals.clone()).row(self.v_i);
                    let key = 3.0;
                    let val = ((self.v_petalHue) + (((self.v_i) % (2.0)) * (v_l1710_hueVariance)));
                    buf.set(key, val)
                });
                let _ = ({
                    let arg_0: f64 = v_l1710_petalAngle;
                    self.f_setRotationAngle(arg_0)
                });
                let _ = ({
                    let arg_0: Buffer = self.v_p1.clone();
                    let arg_1: Buffer = (self.v_petals.clone()).row(self.v_i);
                    self.f_rotateVector2D(arg_0, arg_1)
                });
                let _ = ({
                    let buf = (self.v_petals.clone()).row(self.v_i);
                    let key = 2.0;
                    let val = v_l1710_petalAngle;
                    buf.set(key, val)
                });
                v_l1710_petalAngle = ((v_l1710_petalAngle) + (2.39996));
            }
        }
        let _ = self.f_setRotationAngle(0.0);
        f64::NAN
    }
    fn f_positiveAtan2(&mut self, mut v_l2529_x: f64, mut v_l2529_y: f64) -> f64 {
        let mut v_l2529_rad: f64 = f64::NAN;
        v_l2529_rad = atan2(v_l2529_x, v_l2529_y);
        return (if pb::truth((if (v_l2529_rad) >= (0.0) { 1.0 } else { 0.0 })) {
            v_l2529_rad
        } else {
            ((v_l2529_rad) + (TAU))
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l5224_index: f64,
        mut v_l5224_x: f64,
        mut v_l5224_y: f64,
    ) -> f64 {
        let _ = (match (self.v_drawFrame) as usize {
            1 => {
                ({
                    let arg_0: f64 = v_l5224_index;
                    let arg_1: f64 = v_l5224_x;
                    let arg_2: f64 = v_l5224_y;
                    self.f_renderFirstPass(arg_0, arg_1, arg_2)
                })
            }
            2 => {
                ({
                    let arg_0: f64 = v_l5224_index;
                    let arg_1: f64 = v_l5224_x;
                    let arg_2: f64 = v_l5224_y;
                    self.f_renderNormal(arg_0, arg_1, arg_2)
                })
            }
            _ => f64::NAN,
        });
        f64::NAN
    }
    fn f_renderFirstPass(
        &mut self,
        mut v_l2957_index: f64,
        mut v_l2957_x: f64,
        mut v_l2957_y: f64,
    ) -> f64 {
        v_l2957_x = ((v_l2957_x) - (0.5));
        v_l2957_y = ((v_l2957_y) - (0.5));
        let _ = ({
            let buf = self.v_radius.clone();
            let key = v_l2957_index;
            let val = hypot(v_l2957_x, v_l2957_y);
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_angle.clone();
            let key = v_l2957_index;
            let val = ({
                let arg_0: f64 = v_l2957_x;
                let arg_1: f64 = v_l2957_y;
                self.f_positiveAtan2(arg_0, arg_1)
            });
            buf.set(key, val)
        });
        if pb::truth(
            (if (v_l2957_index) == ((132.0) - (1.0)) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_drawFrame = 2.0;
        }
        f64::NAN
    }
    fn f_renderNormal(
        &mut self,
        mut v_l3151_index: f64,
        mut v_l3151_x: f64,
        mut v_l3151_y: f64,
    ) -> f64 {
        let mut v_l3151_h: f64 = f64::NAN;
        let mut v_l3151_pWidth: f64 = f64::NAN;
        let mut v_l3151_v: f64 = f64::NAN;
        if pb::truth(
            (if ((self.v_radius.clone()).get(v_l3151_index)) > (self.v_petalLength) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                self.pb.rgb(0.0, 0.0, 0.0);
                f64::NAN
            });
            return f64::NAN;
        }
        if pb::truth(
            (if ((self.v_radius.clone()).get(v_l3151_index)) < (self.v_centerSize) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (
                    self.v_centerHue,
                    1.0,
                    ((self.v_centerBri)
                        * (wave(
                            ((-(0.25))
                                + ((((self.v_radius.clone()).get(v_l3151_index))
                                    / (self.v_centerSize))
                                    * (0.9))),
                        ))),
                );
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
            return f64::NAN;
        }
        self.v_tolerance = ((0.06) * ((0.707) / ((self.v_radius.clone()).get(v_l3151_index))));
        v_l3151_pWidth = (((self.v_tolerance) * (self.v_petalShape))
            * (wave(
                ((-(0.25)) + (((self.v_radius.clone()).get(v_l3151_index)) / (self.v_petalLength))),
            )));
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
                    (if (self.v_i) < (self.v_numPetals) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l3151_v = ((PI)
                    - (f64::abs(
                        ((PI)
                            - (f64::abs(
                                (((self.v_angle.clone()).get(v_l3151_index))
                                    - (((self.v_petals.clone()).row(self.v_i)).get(2.0))),
                            ))),
                    )));
                v_l3151_v = (if pb::truth(
                    (if (v_l3151_v) <= (v_l3151_pWidth) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    max(0.01, v_l3151_v)
                } else {
                    0.0
                });
                if pb::truth((if (v_l3151_v) > (0.0) { 1.0 } else { 0.0 })) {
                    v_l3151_h = ((((self.v_petals.clone()).row(self.v_i)).get(3.0))
                        + (((self.v_colorVariant) * ((self.v_radius.clone()).get(v_l3151_index)))
                            * (0.7)));
                    break;
                }
            }
        }
        let _ = ({
            self.pb
                .hsv(v_l3151_h, ((1.0) - ((v_l3151_v) * (0.33))), v_l3151_v);
            f64::NAN
        });
        f64::NAN
    }
    fn f_rotateVector2D(&mut self, mut v_l2778_vIn: Buffer, mut v_l2778_vOut: Buffer) -> f64 {
        let mut v_l2778_x: f64 = f64::NAN;
        let mut v_l2778_y: f64 = f64::NAN;
        v_l2778_x = (((v_l2778_vIn.clone()).get(0.0)) - (0.5));
        v_l2778_y = (((v_l2778_vIn.clone()).get(1.0)) - (0.5));
        let _ = ({
            let buf = v_l2778_vOut.clone();
            let key = 0.0;
            let val = ((((self.v_cosT) * (v_l2778_x)) - ((self.v_sinT) * (v_l2778_y))) + (0.5));
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l2778_vOut.clone();
            let key = 1.0;
            let val = ((((self.v_sinT) * (v_l2778_x)) + ((self.v_cosT) * (v_l2778_y))) + (0.5));
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_setRotationAngle(&mut self, mut v_l2671_angle: f64) -> f64 {
        self.v_cosT = f64::cos(v_l2671_angle);
        self.v_sinT = f64::sin(v_l2671_angle);
        f64::NAN
    }
}
