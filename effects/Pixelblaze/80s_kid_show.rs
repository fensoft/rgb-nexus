// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/YNbYB5x6h6BTAPexk
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 41b23f955396fcc4271b44dc05a0dd9fe24315d87d00d581fbafd2d0822bd1fc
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
    id: "pixelblaze:41b23f955396fcc4271b44dc05a0dd9fe24315d87d00d581fbafd2d0822bd1fc",
    name: "80s kid show",
    source: "Pixelblaze",
    sha256: Some("51a768b54bcdb64e682667c6be7723ee064c9733867383a6b76f931568f2f23f"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Floaters", "number", 0, 100, 50),
        Parameter::new("pb1", "Type", "number", 0, 100, 50),
        Parameter::new("pb2", "Size", "number", 0, 100, 50),
        Parameter::new("pb3", "Speed", "number", 0, 100, 50),
        Parameter::new("pb4", "Filled", "number", 0, 100, 50),
        Parameter::new("pb5", "Line", "number", 0, 100, 50),
        Parameter::new("pb6", "Cutoff", "number", 0, 100, 50),
        Parameter::new("pb7", "Spin", "number", 0, 100, 50),
        Parameter::new("pb8", "Flat", "number", 0, 100, 50),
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
    v_bounds: f64,
    v_cosshape: f64,
    v_d1: f64,
    v_d2: f64,
    v_dot: f64,
    v_dx: f64,
    v_dy: f64,
    v_filled: f64,
    v_flat: f64,
    v_i: f64,
    v_lineWidth: f64,
    v_livecount: f64,
    v_maxObjects: f64,
    v_numObjects: f64,
    v_numShapes: f64,
    v_objectProperties: f64,
    v_objectSize: f64,
    v_objects: Grid,
    v_old: f64,
    v_px: f64,
    v_py: f64,
    v_result: f64,
    v_s1: f64,
    v_s2: f64,
    v_secondcolor: f64,
    v_shapeCompare: Buffer,
    v_shapeSdf: Buffer,
    v_shapesize: f64,
    v_shapetheta: f64,
    v_sinshape: f64,
    v_speed: f64,
    v_spin: f64,
    v_swap: f64,
    v_sx: f64,
    v_sy: f64,
    v_theta: f64,
    v_timer: f64,
    v_whichShapes: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_bounds = f64::NAN;
        self.v_cosshape = f64::NAN;
        self.v_d1 = f64::NAN;
        self.v_d2 = f64::NAN;
        self.v_dot = f64::NAN;
        self.v_dx = f64::NAN;
        self.v_dy = f64::NAN;
        self.v_filled = f64::NAN;
        self.v_flat = f64::NAN;
        self.v_i = f64::NAN;
        self.v_lineWidth = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_maxObjects = f64::NAN;
        self.v_numObjects = f64::NAN;
        self.v_numShapes = f64::NAN;
        self.v_objectProperties = f64::NAN;
        self.v_objectSize = f64::NAN;
        self.v_old = f64::NAN;
        self.v_px = f64::NAN;
        self.v_py = f64::NAN;
        self.v_result = f64::NAN;
        self.v_s1 = f64::NAN;
        self.v_s2 = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_shapesize = f64::NAN;
        self.v_shapetheta = f64::NAN;
        self.v_sinshape = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_spin = f64::NAN;
        self.v_swap = f64::NAN;
        self.v_sx = f64::NAN;
        self.v_sy = f64::NAN;
        self.v_theta = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_whichShapes = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_maxObjects = 16.0;
        self.v_objectProperties = 12.0;
        self.v_numObjects = 10.0;
        self.v_objectSize = 0.21;
        self.v_speed = 0.18;
        self.v_filled = 1.0;
        self.v_lineWidth = 0.04;
        self.v_bounds = 1.0;
        self.v_spin = 1.0;
        self.v_flat = 1.0;
        self.v_whichShapes = 2.0;
        self.v_old = 2.0;
        self.v_theta = 0.0;
        self.v_numShapes = 5.0;
        self.v_shapeSdf = Buffer::zeros(self.v_numShapes);
        self.v_shapeCompare = Buffer::zeros(2.0);
        let _ = (self.v_shapeCompare.clone()).set(0.0, 0.0);
        let _ = (self.v_shapeCompare.clone()).set(1.0, 1.0);
        let _ = (self.v_shapeSdf.clone()).set(0.0, 0.0);
        let _ = (self.v_shapeSdf.clone()).set(1.0, 1.0);
        let _ = (self.v_shapeSdf.clone()).set(2.0, 2.0);
        let _ = (self.v_shapeSdf.clone()).set(3.0, 3.0);
        let _ = (self.v_shapeSdf.clone()).set(4.0, 4.0);
        self.v_objects = Grid::zeros(self.v_maxObjects);
        let _ = self.f_createObjects();
        let _ = self.f_initObjects();
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderFloaters(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderType(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderSize(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[4]) / (100.0));
            self.f_sliderFilled(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[5]) / (100.0));
            self.f_sliderLine(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[6]) / (100.0));
            self.f_sliderCutoff(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[7]) / (100.0));
            self.f_sliderSpin(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[8]) / (100.0));
            self.f_sliderFlat(arg_0)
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
            self.f_render2D(arg_0, arg_1, arg_2)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l4522_delta: f64) -> f64 {
        let mut v_l4522_i: f64 = f64::NAN;
        let _ = self.f_bounce();
        self.v_theta = ((TAU) * (self.pb.time(0.1)));
        v_l4522_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l4522_i;
                        v_l4522_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l4522_i) < (self.v_numObjects) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_shapetheta = ((self.v_theta)
                    + (((self.v_objects.clone()).row(f64::trunc(v_l4522_i))).get(6.0)));
                let _ = ({
                    let buf = (self.v_objects.clone()).row(f64::trunc(v_l4522_i));
                    let key = 7.0;
                    let val = f64::sin(self.v_shapetheta);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = (self.v_objects.clone()).row(f64::trunc(v_l4522_i));
                    let key = 8.0;
                    let val = f64::cos(self.v_shapetheta);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = (self.v_objects.clone()).row(f64::trunc(v_l4522_i));
                    let key = 11.0;
                    let val = (((((self.v_objects.clone()).row(f64::trunc(v_l4522_i))).get(9.0))
                        * (self.v_objectSize))
                        * ((0.5)
                            + (wave(
                                ({
                                    let (__arg0,) = (((self.v_objects.clone())
                                        .row(f64::trunc(v_l4522_i)))
                                    .get(10.0),);
                                    self.pb.time(__arg0)
                                }),
                            ))));
                    buf.set(key, val)
                });
            }
        }
        if pb::truth(
            (if (self.pb.random(1.0)) > (0.98) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = self.f_swaptwo();
        }
        if pb::truth(self.v_spin) {
            let _ = ({
                self.pb.reset_transform();
                f64::NAN
            });
            let _ = ({
                self.pb.translate((-(0.5)), (-(0.5)));
                f64::NAN
            });
            let _ = ({
                let (__arg0,) = (self.v_theta,);
                self.pb.rotate(__arg0);
                f64::NAN
            });
            let _ = ({
                self.pb.translate(0.5, 0.5);
                f64::NAN
            });
        }
        f64::NAN
    }
    fn f_bounce(&mut self) -> f64 {
        let mut v_l3703_b: Buffer = Default::default();
        let mut v_l3703_i: f64 = f64::NAN;
        v_l3703_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l3703_i;
                        v_l3703_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l3703_i) < (self.v_numObjects) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l3703_b = (self.v_objects.clone()).row(f64::trunc(v_l3703_i));
                let _ = ({
                    let buf = v_l3703_b.clone();
                    let key = 0.0;
                    let val = ((buf.get(key)) + (((v_l3703_b.clone()).get(2.0)) * (self.v_speed)));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l3703_b.clone();
                    let key = 1.0;
                    let val = ((buf.get(key)) + (((v_l3703_b.clone()).get(3.0)) * (self.v_speed)));
                    buf.set(key, val)
                });
                if pb::truth(
                    (if ((v_l3703_b.clone()).get(0.0)) < (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = (v_l3703_b.clone()).set(0.0, 0.0);
                    let _ = ({
                        let buf = v_l3703_b.clone();
                        let key = 2.0;
                        let val = (-((v_l3703_b.clone()).get(2.0)));
                        buf.set(key, val)
                    });
                    continue;
                }
                if pb::truth(
                    (if ((v_l3703_b.clone()).get(1.0)) < (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = (v_l3703_b.clone()).set(1.0, 0.0);
                    let _ = ({
                        let buf = v_l3703_b.clone();
                        let key = 3.0;
                        let val = (-((v_l3703_b.clone()).get(3.0)));
                        buf.set(key, val)
                    });
                    continue;
                }
                if pb::truth(
                    (if ((v_l3703_b.clone()).get(0.0)) > (1.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = (v_l3703_b.clone()).set(0.0, 1.0);
                    let _ = ({
                        let buf = v_l3703_b.clone();
                        let key = 2.0;
                        let val = (-((v_l3703_b.clone()).get(2.0)));
                        buf.set(key, val)
                    });
                    continue;
                }
                if pb::truth(
                    (if ((v_l3703_b.clone()).get(1.0)) > (1.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = (v_l3703_b.clone()).set(1.0, 1.0);
                    let _ = ({
                        let buf = v_l3703_b.clone();
                        let key = 3.0;
                        let val = (-((v_l3703_b.clone()).get(3.0)));
                        buf.set(key, val)
                    });
                    continue;
                }
            }
        }
        f64::NAN
    }
    fn f_callback_483(&mut self, mut v_l483_f: f64) -> f64 {
        (if (f64::abs(v_l483_f)) > (self.v_lineWidth) {
            1.0
        } else {
            0.0
        })
    }
    fn f_callback_559(&mut self, mut v_l549_f: f64) -> f64 {
        (if (v_l549_f) > (self.v_lineWidth) {
            1.0
        } else {
            0.0
        })
    }
    fn f_circle(&mut self, mut v_l858_x: f64, mut v_l858_y: f64, mut v_l858_r: f64) -> f64 {
        return ((hypot(v_l858_x, v_l858_y)) - (v_l858_r));
        f64::NAN
    }
    fn f_createObjects(&mut self) -> f64 {
        let mut v_l2695_i: f64 = f64::NAN;
        v_l2695_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2695_i;
                        v_l2695_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2695_i) < (self.v_maxObjects) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_objects.clone();
                    let key = f64::trunc(v_l2695_i);
                    let val = Buffer::zeros(self.v_objectProperties);
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_hexagon(&mut self, mut v_l1155_x: f64, mut v_l1155_y: f64, mut v_l1155_r: f64) -> f64 {
        v_l1155_x = f64::abs(v_l1155_x);
        v_l1155_y = f64::abs(v_l1155_y);
        return ((max(
            (((v_l1155_x) * (0.5)) + ((v_l1155_y) * (0.866025))),
            v_l1155_x,
        )) - (v_l1155_r));
        f64::NAN
    }
    fn f_hexstar(&mut self, mut v_l1262_x: f64, mut v_l1262_y: f64, mut v_l1262_r: f64) -> f64 {
        v_l1262_x = f64::abs(v_l1262_x);
        v_l1262_y = f64::abs(v_l1262_y);
        self.v_dot = ((2.0) * (min((((-(0.5)) * (v_l1262_x)) + ((0.866025) * (v_l1262_y))), 0.0)));
        v_l1262_x = ((v_l1262_x) - ((self.v_dot) * (-(0.5))));
        v_l1262_y = ((v_l1262_y) - ((self.v_dot) * (0.866025)));
        self.v_dot = ((2.0) * (min((((0.866025) * (v_l1262_x)) + ((-(0.5)) * (v_l1262_y))), 0.0)));
        v_l1262_x = ((v_l1262_x) - ((self.v_dot) * (0.866025)));
        v_l1262_y = ((v_l1262_y) - ((self.v_dot) * (-(0.5))));
        v_l1262_x = ((v_l1262_x)
            - (pb::clamp(
                v_l1262_x,
                ((v_l1262_r) * (0.5773502692)),
                ((v_l1262_r) * (1.7320508076)),
            )));
        v_l1262_y = ((v_l1262_y) - (v_l1262_r));
        self.v_result = hypot(v_l1262_x, v_l1262_y);
        return (if pb::truth((if (v_l1262_y) > (0.0) { 1.0 } else { 0.0 })) {
            self.v_result
        } else {
            (-(self.v_result))
        });
        f64::NAN
    }
    fn f_initObjects(&mut self) -> f64 {
        let mut v_l2903_b: Buffer = Default::default();
        let mut v_l2903_hue: f64 = f64::NAN;
        let mut v_l2903_i: f64 = f64::NAN;
        v_l2903_hue = self.pb.random(1.0);
        v_l2903_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2903_i;
                        v_l2903_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2903_i) < (self.v_maxObjects) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l2903_b = (self.v_objects.clone()).row(f64::trunc(v_l2903_i));
                let _ = ({
                    let buf = v_l2903_b.clone();
                    let key = 0.0;
                    let val = self.pb.random(1.0);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l2903_b.clone();
                    let key = 1.0;
                    let val = self.pb.random(1.0);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l2903_b.clone();
                    let key = 2.0;
                    let val = self.pb.random(0.2);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l2903_b.clone();
                    let key = 3.0;
                    let val = self.pb.random(0.2);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l2903_b.clone();
                    let key = 4.0;
                    let val = v_l2903_hue;
                    buf.set(key, val)
                });
                if pb::truth(
                    (if (self.v_whichShapes) == (self.v_numShapes) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = v_l2903_b.clone();
                        let key = 5.0;
                        let val = f64::floor(
                            ({
                                let (__arg0,) = (self.v_numShapes,);
                                self.pb.random(__arg0)
                            }),
                        );
                        buf.set(key, val)
                    });
                } else {
                    let _ = ({
                        let buf = v_l2903_b.clone();
                        let key = 5.0;
                        let val = self.v_whichShapes;
                        buf.set(key, val)
                    });
                }
                let _ = ({
                    let buf = v_l2903_b.clone();
                    let key = 6.0;
                    let val = ((self.pb.random(1.0)) * (TAU));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l2903_b.clone();
                    let key = 7.0;
                    let val = f64::sin((v_l2903_b.clone()).get(6.0));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l2903_b.clone();
                    let key = 8.0;
                    let val = f64::cos((v_l2903_b.clone()).get(6.0));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l2903_b.clone();
                    let key = 9.0;
                    let val = ((self.pb.random(2.0)) + (1.0));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l2903_b.clone();
                    let key = 10.0;
                    let val = self.pb.random(1.0);
                    buf.set(key, val)
                });
                let _ = (v_l2903_b.clone()).set(11.0, 1.0);
                v_l2903_hue = ((v_l2903_hue) + (0.4));
            }
        }
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l5155_index: f64,
        mut v_l5155_x: f64,
        mut v_l5155_y: f64,
    ) -> f64 {
        let mut v_l5155_d: f64 = f64::NAN;
        let mut v_l5155_h: f64 = f64::NAN;
        let mut v_l5155_i: f64 = f64::NAN;
        let mut v_l5155_s: f64 = f64::NAN;
        let mut v_l5155_v: f64 = f64::NAN;
        v_l5155_d = 0.0;
        v_l5155_h = 0.0;
        v_l5155_s = 0.0;
        v_l5155_v = 0.0;
        v_l5155_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l5155_i;
                        v_l5155_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l5155_i) < (self.v_numObjects) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_shapesize = ((self.v_objects.clone()).row(f64::trunc(v_l5155_i))).get(11.0);
                self.v_sx = ((v_l5155_x)
                    - (((self.v_objects.clone()).row(f64::trunc(v_l5155_i))).get(0.0)));
                self.v_sy = ((v_l5155_y)
                    - (((self.v_objects.clone()).row(f64::trunc(v_l5155_i))).get(1.0)));
                if pb::truth(
                    ({
                        let __lhs =
                            (if (f64::abs(self.v_sx)) > ((self.v_shapesize) * (self.v_bounds)) {
                                1.0
                            } else {
                                0.0
                            });
                        if !pb::truth(__lhs) {
                            (if (f64::abs(self.v_sy)) > ((self.v_shapesize) * (self.v_bounds)) {
                                1.0
                            } else {
                                0.0
                            })
                        } else {
                            __lhs
                        }
                    }),
                ) {
                    continue;
                }
                self.v_sinshape = ((self.v_objects.clone()).row(f64::trunc(v_l5155_i))).get(7.0);
                self.v_cosshape = ((self.v_objects.clone()).row(f64::trunc(v_l5155_i))).get(8.0);
                self.v_px = (((self.v_cosshape) * (self.v_sx)) - ((self.v_sinshape) * (self.v_sy)));
                self.v_py = (((self.v_sinshape) * (self.v_sx)) + ((self.v_cosshape) * (self.v_sy)));
                v_l5155_d = (match ((self.v_shapeSdf.clone()).get(f64::trunc(
                    ((self.v_objects.clone()).row(f64::trunc(v_l5155_i))).get(5.0),
                ))) as usize
                {
                    0 => {
                        ({
                            let arg_0: f64 = self.v_px;
                            let arg_1: f64 = self.v_py;
                            let arg_2: f64 = self.v_shapesize;
                            self.f_circle(arg_0, arg_1, arg_2)
                        })
                    }
                    1 => {
                        ({
                            let arg_0: f64 = self.v_px;
                            let arg_1: f64 = self.v_py;
                            let arg_2: f64 = self.v_shapesize;
                            self.f_square(arg_0, arg_1, arg_2)
                        })
                    }
                    2 => {
                        ({
                            let arg_0: f64 = self.v_px;
                            let arg_1: f64 = self.v_py;
                            let arg_2: f64 = self.v_shapesize;
                            self.f_triangle(arg_0, arg_1, arg_2)
                        })
                    }
                    3 => {
                        ({
                            let arg_0: f64 = self.v_px;
                            let arg_1: f64 = self.v_py;
                            let arg_2: f64 = self.v_shapesize;
                            self.f_hexagon(arg_0, arg_1, arg_2)
                        })
                    }
                    4 => {
                        ({
                            let arg_0: f64 = self.v_px;
                            let arg_1: f64 = self.v_py;
                            let arg_2: f64 = self.v_shapesize;
                            self.f_hexstar(arg_0, arg_1, arg_2)
                        })
                    }
                    _ => f64::NAN,
                });
                if pb::truth(
                    (match ((self.v_shapeCompare.clone()).get(f64::trunc(self.v_filled))) as usize {
                        0 => {
                            ({
                                let arg_0: f64 = v_l5155_d;
                                self.f_callback_483(arg_0)
                            })
                        }
                        1 => {
                            ({
                                let arg_0: f64 = v_l5155_d;
                                self.f_callback_559(arg_0)
                            })
                        }
                        _ => f64::NAN,
                    }),
                ) {
                    continue;
                }
                if pb::truth(self.v_flat) {
                    v_l5155_v = 1.0;
                    v_l5155_s = 1.0;
                } else {
                    v_l5155_v = ((1.0) - (((1.3) * (v_l5155_d)) / (self.v_lineWidth)));
                    v_l5155_s =
                        ((1.5) - (((f64::abs(v_l5155_d)) / (self.v_shapesize)) * (self.v_bounds)));
                }
                v_l5155_h = ((self.v_objects.clone()).row(f64::trunc(v_l5155_i))).get(4.0);
                break;
            }
        }
        let _ = ({
            self.pb
                .hsv(v_l5155_h, v_l5155_s, ((v_l5155_v) * (v_l5155_v)));
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderCutoff(&mut self, mut v_l2512_v: f64) -> f64 {
        self.v_bounds = ((1.0) + (v_l2512_v));
        f64::NAN
    }
    fn f_sliderFilled(&mut self, mut v_l2402_v: f64) -> f64 {
        self.v_filled = (if (v_l2402_v) >= (0.5) { 1.0 } else { 0.0 });
        f64::NAN
    }
    fn f_sliderFlat(&mut self, mut v_l2608_v: f64) -> f64 {
        self.v_flat = (if (v_l2608_v) <= (0.5) { 1.0 } else { 0.0 });
        f64::NAN
    }
    fn f_sliderFloaters(&mut self, mut v_l2106_v: f64) -> f64 {
        self.v_numObjects = f64::floor(((self.v_maxObjects) * (v_l2106_v)));
        f64::NAN
    }
    fn f_sliderLine(&mut self, mut v_l2455_v: f64) -> f64 {
        self.v_lineWidth = ((0.04) + ((0.05) * (v_l2455_v)));
        f64::NAN
    }
    fn f_sliderSize(&mut self, mut v_l2308_v: f64) -> f64 {
        self.v_objectSize = ((0.4) * (v_l2308_v));
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l2360_v: f64) -> f64 {
        self.v_speed = v_l2360_v;
        f64::NAN
    }
    fn f_sliderSpin(&mut self, mut v_l2559_v: f64) -> f64 {
        self.v_spin = (if (v_l2559_v) >= (0.5) { 1.0 } else { 0.0 });
        f64::NAN
    }
    fn f_sliderType(&mut self, mut v_l2176_v: f64) -> f64 {
        self.v_old = self.v_whichShapes;
        self.v_whichShapes = f64::floor(((self.v_numShapes) * (v_l2176_v)));
        if pb::truth(
            (if (self.v_old) != (self.v_whichShapes) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = self.f_initObjects();
        }
        f64::NAN
    }
    fn f_square(&mut self, mut v_l911_x: f64, mut v_l911_y: f64, mut v_l911_size: f64) -> f64 {
        self.v_dx = ((f64::abs(v_l911_x)) - (v_l911_size));
        self.v_d1 = max(self.v_dx, 0.0);
        self.v_dy = ((f64::abs(v_l911_y)) - (v_l911_size));
        self.v_d2 = max(self.v_dy, 0.0);
        return ((min(max(self.v_dx, self.v_dy), 0.0)) + (hypot(self.v_d1, self.v_d2)));
        f64::NAN
    }
    fn f_swaptwo(&mut self) -> f64 {
        self.v_s1 = f64::floor(
            ({
                let (__arg0,) = (self.v_numObjects,);
                self.pb.random(__arg0)
            }),
        );
        self.v_s2 = f64::floor(
            ({
                let (__arg0,) = (self.v_numObjects,);
                self.pb.random(__arg0)
            }),
        );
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
                    (if (self.v_i) < (self.v_objectProperties) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_swap =
                    ((self.v_objects.clone()).row(f64::trunc(self.v_s1))).get(f64::trunc(self.v_i));
                let _ = ({
                    let buf = (self.v_objects.clone()).row(f64::trunc(self.v_s1));
                    let key = f64::trunc(self.v_i);
                    let val = ((self.v_objects.clone()).row(f64::trunc(self.v_s2)))
                        .get(f64::trunc(self.v_i));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = (self.v_objects.clone()).row(f64::trunc(self.v_s2));
                    let key = f64::trunc(self.v_i);
                    let val = self.v_swap;
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_triangle(&mut self, mut v_l1066_x: f64, mut v_l1066_y: f64, mut v_l1066_r: f64) -> f64 {
        return ((max(
            (((f64::abs(v_l1066_x)) * (0.866025)) - ((v_l1066_y) * (0.5))),
            v_l1066_y,
        )) - ((v_l1066_r) / (2.0)));
        f64::NAN
    }
}
