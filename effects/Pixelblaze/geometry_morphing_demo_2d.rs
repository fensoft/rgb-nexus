// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/uqcF3zfyxBXz42Zmn
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Pattern author: ZRanger1
// Source SHA-256: 88c35b110e852af595de6f1fd3ed3b68a84b0b0eb931a79d3142bc4be7dd29ec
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
    id: "pixelblaze:88c35b110e852af595de6f1fd3ed3b68a84b0b0eb931a79d3142bc4be7dd29ec",
    name: "Geometry Morphing Demo 2D",
    source: "Pixelblaze",
    sha256: Some("176c505659c73ab4414933414d02b239d00c9864967c0fd55b021cae52f27d13"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Size", "number", 0, 100, 50),
        Parameter::new("pb1", "Filled", "number", 0, 100, 50),
        Parameter::new("pb2", "Line Width", "number", 0, 100, 50),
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
    v_d1: f64,
    v_d2: f64,
    v_dot: f64,
    v_dx: f64,
    v_dy: f64,
    v_filled: f64,
    v_h: f64,
    v_hue: f64,
    v_k: f64,
    v_lerpPct: f64,
    v_lineWidth: f64,
    v_livecount: f64,
    v_morphClock: f64,
    v_nextShape: f64,
    v_numShapes: f64,
    v_objectSize: f64,
    v_qx: f64,
    v_qy: f64,
    v_s: f64,
    v_secondcolor: f64,
    v_shape: f64,
    v_shapeCompare: Buffer,
    v_shapeSdf: Buffer,
    v_theta: f64,
    v_timer: f64,
    v_tmp: f64,
    v_wait: f64,
    v_wx: f64,
    v_wy: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_d1 = f64::NAN;
        self.v_d2 = f64::NAN;
        self.v_dot = f64::NAN;
        self.v_dx = f64::NAN;
        self.v_dy = f64::NAN;
        self.v_filled = f64::NAN;
        self.v_h = f64::NAN;
        self.v_hue = f64::NAN;
        self.v_k = f64::NAN;
        self.v_lerpPct = f64::NAN;
        self.v_lineWidth = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_morphClock = f64::NAN;
        self.v_nextShape = f64::NAN;
        self.v_numShapes = f64::NAN;
        self.v_objectSize = f64::NAN;
        self.v_qx = f64::NAN;
        self.v_qy = f64::NAN;
        self.v_s = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_shape = f64::NAN;
        self.v_theta = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_tmp = f64::NAN;
        self.v_wait = f64::NAN;
        self.v_wx = f64::NAN;
        self.v_wy = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_objectSize = 0.4;
        self.v_lineWidth = 0.05;
        self.v_filled = 1.0;
        self.v_numShapes = 6.0;
        self.v_shapeSdf = Buffer::zeros(self.v_numShapes);
        self.v_shapeCompare = Buffer::zeros(2.0);
        self.v_shape = 0.0;
        self.v_nextShape = 1.0;
        self.v_hue = 0.0;
        self.v_morphClock = 0.0;
        self.v_wait = 0.0;
        self.v_lerpPct = 0.0;
        let _ = (self.v_shapeCompare.clone()).set(0.0, 0.0);
        let _ = (self.v_shapeCompare.clone()).set(1.0, 1.0);
        let _ = (self.v_shapeSdf.clone()).set(0.0, 0.0);
        let _ = (self.v_shapeSdf.clone()).set(1.0, 1.0);
        let _ = (self.v_shapeSdf.clone()).set(2.0, 2.0);
        let _ = (self.v_shapeSdf.clone()).set(3.0, 3.0);
        let _ = (self.v_shapeSdf.clone()).set(4.0, 4.0);
        let _ = (self.v_shapeSdf.clone()).set(5.0, 5.0);
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSize(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderFilled(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderLineWidth(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l2909_delta: f64) -> f64 {
        self.v_morphClock = ((self.v_morphClock) + (v_l2909_delta));
        if pb::truth(
            (if (self.v_morphClock) > (1000.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            if pb::truth((if !pb::truth(self.v_wait) { 1.0 } else { 0.0 })) {
                self.v_shape = self.v_nextShape;
                self.v_nextShape = (((self.v_nextShape) + (1.0)) % (self.v_numShapes));
            }
            self.v_morphClock = 0.0;
            self.v_wait = (if !pb::truth(self.v_wait) { 1.0 } else { 0.0 });
        }
        self.v_lerpPct = ((self.v_morphClock) / (1000.0));
        self.v_theta = ((TAU) * (self.pb.time(0.1)));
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
        f64::NAN
    }
    fn f_callback_1113(&mut self, mut v_l1113_f: f64) -> f64 {
        (if (f64::abs(v_l1113_f)) > (self.v_lineWidth) {
            1.0
        } else {
            0.0
        })
    }
    fn f_callback_1191(&mut self, mut v_l1179_f: f64) -> f64 {
        (if (v_l1179_f) > (self.v_lineWidth) {
            1.0
        } else {
            0.0
        })
    }
    fn f_circle(&mut self, mut v_l1560_x: f64, mut v_l1560_y: f64, mut v_l1560_r: f64) -> f64 {
        return ((hypot(v_l1560_x, v_l1560_y)) - (v_l1560_r));
        f64::NAN
    }
    fn f_cross(&mut self, mut v_l2424_x: f64, mut v_l2424_y: f64, mut v_l2424_size: f64) -> f64 {
        v_l2424_x = f64::abs(v_l2424_x);
        v_l2424_y = f64::abs(v_l2424_y);
        if pb::truth((if (v_l2424_y) > (v_l2424_x) { 1.0 } else { 0.0 })) {
            self.v_tmp = v_l2424_x;
            v_l2424_x = v_l2424_y;
            v_l2424_y = self.v_tmp;
        }
        self.v_qx = ((v_l2424_x) - (v_l2424_size));
        self.v_qy = ((v_l2424_y) - ((v_l2424_size) / (5.0)));
        self.v_k = max(self.v_qy, self.v_qx);
        if pb::truth((if (self.v_k) > (0.0) { 1.0 } else { 0.0 })) {
            self.v_wx = max(self.v_qx, 0.0);
            self.v_wy = max(self.v_qy, 0.0);
            return hypot(self.v_wx, self.v_wy);
        } else {
            self.v_wx = max(((v_l2424_size) - (v_l2424_x)), 0.0);
            self.v_wy = max((-(self.v_k)), 0.0);
            return (-(hypot(self.v_wx, self.v_wy)));
        }
        f64::NAN
    }
    fn f_hexStar(&mut self, mut v_l1962_x: f64, mut v_l1962_y: f64, mut v_l1962_r: f64) -> f64 {
        v_l1962_x = f64::abs(((v_l1962_x) * (1.73205)));
        v_l1962_y = f64::abs(((v_l1962_y) * (1.73205)));
        self.v_dot = ((2.0) * (min((((-(0.5)) * (v_l1962_x)) + ((0.866025) * (v_l1962_y))), 0.0)));
        v_l1962_x = ((v_l1962_x) - ((self.v_dot) * (-(0.5))));
        v_l1962_y = ((v_l1962_y) - ((self.v_dot) * (0.866025)));
        self.v_dot = ((2.0) * (min((((0.866025) * (v_l1962_x)) + ((-(0.5)) * (v_l1962_y))), 0.0)));
        v_l1962_x = ((v_l1962_x) - ((self.v_dot) * (0.866025)));
        v_l1962_y = ((v_l1962_y) - ((self.v_dot) * (-(0.5))));
        v_l1962_x = ((v_l1962_x)
            - (pb::clamp(
                v_l1962_x,
                ((v_l1962_r) * (0.57735)),
                ((v_l1962_r) * (1.73205)),
            )));
        v_l1962_y = ((v_l1962_y) - (v_l1962_r));
        return ((({
            let arg_0: f64 = v_l1962_y;
            self.f_signum(arg_0)
        }) * (hypot(v_l1962_x, v_l1962_y)))
            / (1.73205));
        f64::NAN
    }
    fn f_hexagon(&mut self, mut v_l1855_x: f64, mut v_l1855_y: f64, mut v_l1855_r: f64) -> f64 {
        v_l1855_x = f64::abs(v_l1855_x);
        v_l1855_y = f64::abs(v_l1855_y);
        return ((max(
            (((v_l1855_x) * (0.5)) + ((v_l1855_y) * (0.866025))),
            v_l1855_x,
        )) - (v_l1855_r));
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l3370_index: f64,
        mut v_l3370_x: f64,
        mut v_l3370_y: f64,
    ) -> f64 {
        let mut v_l3370_d: f64 = f64::NAN;
        let mut v_l3370_v: f64 = f64::NAN;
        v_l3370_d = 0.0;
        v_l3370_v = 0.0;
        if pb::truth(self.v_wait) {
            v_l3370_d = (match ((self.v_shapeSdf.clone()).get(f64::trunc(self.v_shape))) as usize {
                0 => {
                    ({
                        let arg_0: f64 = v_l3370_x;
                        let arg_1: f64 = v_l3370_y;
                        let arg_2: f64 = self.v_objectSize;
                        self.f_circle(arg_0, arg_1, arg_2)
                    })
                }
                1 => {
                    ({
                        let arg_0: f64 = v_l3370_x;
                        let arg_1: f64 = v_l3370_y;
                        let arg_2: f64 = self.v_objectSize;
                        self.f_cross(arg_0, arg_1, arg_2)
                    })
                }
                2 => {
                    ({
                        let arg_0: f64 = v_l3370_x;
                        let arg_1: f64 = v_l3370_y;
                        let arg_2: f64 = self.v_objectSize;
                        self.f_hexStar(arg_0, arg_1, arg_2)
                    })
                }
                3 => {
                    ({
                        let arg_0: f64 = v_l3370_x;
                        let arg_1: f64 = v_l3370_y;
                        let arg_2: f64 = self.v_objectSize;
                        self.f_square(arg_0, arg_1, arg_2)
                    })
                }
                4 => {
                    ({
                        let arg_0: f64 = v_l3370_x;
                        let arg_1: f64 = v_l3370_y;
                        let arg_2: f64 = self.v_objectSize;
                        self.f_triangle(arg_0, arg_1, arg_2)
                    })
                }
                5 => {
                    ({
                        let arg_0: f64 = v_l3370_x;
                        let arg_1: f64 = v_l3370_y;
                        let arg_2: f64 = self.v_objectSize;
                        self.f_hexagon(arg_0, arg_1, arg_2)
                    })
                }
                _ => f64::NAN,
            });
        } else {
            v_l3370_d = (((match ((self.v_shapeSdf.clone()).get(f64::trunc(self.v_shape))) as usize
            {
                0 => {
                    ({
                        let arg_0: f64 = v_l3370_x;
                        let arg_1: f64 = v_l3370_y;
                        let arg_2: f64 = self.v_objectSize;
                        self.f_circle(arg_0, arg_1, arg_2)
                    })
                }
                1 => {
                    ({
                        let arg_0: f64 = v_l3370_x;
                        let arg_1: f64 = v_l3370_y;
                        let arg_2: f64 = self.v_objectSize;
                        self.f_cross(arg_0, arg_1, arg_2)
                    })
                }
                2 => {
                    ({
                        let arg_0: f64 = v_l3370_x;
                        let arg_1: f64 = v_l3370_y;
                        let arg_2: f64 = self.v_objectSize;
                        self.f_hexStar(arg_0, arg_1, arg_2)
                    })
                }
                3 => {
                    ({
                        let arg_0: f64 = v_l3370_x;
                        let arg_1: f64 = v_l3370_y;
                        let arg_2: f64 = self.v_objectSize;
                        self.f_square(arg_0, arg_1, arg_2)
                    })
                }
                4 => {
                    ({
                        let arg_0: f64 = v_l3370_x;
                        let arg_1: f64 = v_l3370_y;
                        let arg_2: f64 = self.v_objectSize;
                        self.f_triangle(arg_0, arg_1, arg_2)
                    })
                }
                5 => {
                    ({
                        let arg_0: f64 = v_l3370_x;
                        let arg_1: f64 = v_l3370_y;
                        let arg_2: f64 = self.v_objectSize;
                        self.f_hexagon(arg_0, arg_1, arg_2)
                    })
                }
                _ => f64::NAN,
            }) * ((1.0) - (self.v_lerpPct)))
                + ((match ((self.v_shapeSdf.clone()).get(f64::trunc(self.v_nextShape))) as usize {
                    0 => {
                        ({
                            let arg_0: f64 = v_l3370_x;
                            let arg_1: f64 = v_l3370_y;
                            let arg_2: f64 = self.v_objectSize;
                            self.f_circle(arg_0, arg_1, arg_2)
                        })
                    }
                    1 => {
                        ({
                            let arg_0: f64 = v_l3370_x;
                            let arg_1: f64 = v_l3370_y;
                            let arg_2: f64 = self.v_objectSize;
                            self.f_cross(arg_0, arg_1, arg_2)
                        })
                    }
                    2 => {
                        ({
                            let arg_0: f64 = v_l3370_x;
                            let arg_1: f64 = v_l3370_y;
                            let arg_2: f64 = self.v_objectSize;
                            self.f_hexStar(arg_0, arg_1, arg_2)
                        })
                    }
                    3 => {
                        ({
                            let arg_0: f64 = v_l3370_x;
                            let arg_1: f64 = v_l3370_y;
                            let arg_2: f64 = self.v_objectSize;
                            self.f_square(arg_0, arg_1, arg_2)
                        })
                    }
                    4 => {
                        ({
                            let arg_0: f64 = v_l3370_x;
                            let arg_1: f64 = v_l3370_y;
                            let arg_2: f64 = self.v_objectSize;
                            self.f_triangle(arg_0, arg_1, arg_2)
                        })
                    }
                    5 => {
                        ({
                            let arg_0: f64 = v_l3370_x;
                            let arg_1: f64 = v_l3370_y;
                            let arg_2: f64 = self.v_objectSize;
                            self.f_hexagon(arg_0, arg_1, arg_2)
                        })
                    }
                    _ => f64::NAN,
                }) * (self.v_lerpPct)));
        }
        if pb::truth(
            (if !pb::truth(
                (match ((self.v_shapeCompare.clone()).get(f64::trunc(self.v_filled))) as usize {
                    0 => {
                        ({
                            let arg_0: f64 = v_l3370_d;
                            self.f_callback_1113(arg_0)
                        })
                    }
                    1 => {
                        ({
                            let arg_0: f64 = v_l3370_d;
                            self.f_callback_1191(arg_0)
                        })
                    }
                    _ => f64::NAN,
                }),
            ) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l3370_v = ((1.0) - ((v_l3370_d) / (self.v_lineWidth)));
            self.v_s = ((1.5) - ((f64::abs(v_l3370_d)) / (self.v_objectSize)));
            self.v_h = ((v_l3370_d) + (self.pb.time(0.1)));
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, ((v_l3370_v) * (v_l3370_v)));
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_signum(&mut self, mut v_l1362_a: f64) -> f64 {
        return ((if (v_l1362_a) > (0.0) { 1.0 } else { 0.0 })
            - (if (v_l1362_a) < (0.0) { 1.0 } else { 0.0 }));
        f64::NAN
    }
    fn f_sliderFilled(&mut self, mut v_l2796_v: f64) -> f64 {
        self.v_filled = (if (v_l2796_v) >= (0.5) { 1.0 } else { 0.0 });
        f64::NAN
    }
    fn f_sliderLineWidth(&mut self, mut v_l2849_v: f64) -> f64 {
        self.v_lineWidth = (((0.25) * (v_l2849_v)) * (v_l2849_v));
        f64::NAN
    }
    fn f_sliderSize(&mut self, mut v_l2744_v: f64) -> f64 {
        self.v_objectSize = ((0.4) * (v_l2744_v));
        f64::NAN
    }
    fn f_square(&mut self, mut v_l1613_x: f64, mut v_l1613_y: f64, mut v_l1613_size: f64) -> f64 {
        self.v_dx = ((f64::abs(v_l1613_x)) - (v_l1613_size));
        self.v_d1 = max(self.v_dx, 0.0);
        self.v_dy = ((f64::abs(v_l1613_y)) - (v_l1613_size));
        self.v_d2 = max(self.v_dy, 0.0);
        return ((min(max(self.v_dx, self.v_dy), 0.0)) + (hypot(self.v_d1, self.v_d2)));
        f64::NAN
    }
    fn f_triangle(&mut self, mut v_l1768_x: f64, mut v_l1768_y: f64, mut v_l1768_r: f64) -> f64 {
        return ((max(
            (((f64::abs(v_l1768_x)) * (0.866025)) - ((v_l1768_y) * (0.5))),
            v_l1768_y,
        )) - ((v_l1768_r) / (2.0)));
        f64::NAN
    }
}
