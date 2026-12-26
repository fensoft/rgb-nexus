// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/Z5EW5hegBqqfFCXhr
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: e911af21b6d0bf094c3a3b22fe3abfa36a31eac97e6b919c22c0fcce740f7daa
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
    id: "pixelblaze:e911af21b6d0bf094c3a3b22fe3abfa36a31eac97e6b919c22c0fcce740f7daa",
    name: "fractal flower",
    source: "Pixelblaze",
    sha256: Some("c9d23ecd34980a1204b7263b2e7bcf2f02a6b0d2230adcbb6b52952151917cac"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Iterations", "number", 0, 100, 50),
        Parameter::new("pb1", "Draw Levels", "number", 0, 100, 50),
        Parameter::new("pb2", "Scale", "number", 0, 100, 50),
        Parameter::new("pb3", "Speed", "number", 0, 100, 50),
        Parameter::new("pb4", "Angle Range1", "number", 0, 100, 50),
        Parameter::new("pb5", "Angle Range2", "number", 0, 100, 50),
        Parameter::new("pb6", "Trails", "number", 0, 100, 50),
        Parameter::new("pb7", "Replicas", "number", 0, 100, 50),
        Parameter::new("pb8", "Spacing", "number", 0, 100, 50),
        Parameter::new("pb9", "White Mode", "number", 0, 100, 50),
        Parameter::new("pb10", "Pinwheel Mode", "number", 0, 100, 50),
        Parameter::new("pb11", "Wrap Mode", "number", 0, 100, 50),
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
    v_angleRange1: f64,
    v_angleRange2: f64,
    v_branchAngle1: f64,
    v_branchAngle2: f64,
    v_color: f64,
    v_drawLevels: f64,
    v_fade: f64,
    v_h: f64,
    v_height: f64,
    v_hues: Buffer,
    v_iter: f64,
    v_iterations: f64,
    v_livecount: f64,
    v_maxValue: f64,
    v_pixels: Buffer,
    v_replicas: f64,
    v_s: f64,
    v_scale: f64,
    v_secondcolor: f64,
    v_spacing: f64,
    v_speed: f64,
    v_timer: f64,
    v_usePinwheel: f64,
    v_useWhite: f64,
    v_v: f64,
    v_valueFactor: f64,
    v_width: f64,
    v_wrapWorld: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_angleRange1 = f64::NAN;
        self.v_angleRange2 = f64::NAN;
        self.v_branchAngle1 = f64::NAN;
        self.v_branchAngle2 = f64::NAN;
        self.v_color = f64::NAN;
        self.v_drawLevels = f64::NAN;
        self.v_fade = f64::NAN;
        self.v_h = f64::NAN;
        self.v_height = f64::NAN;
        self.v_iter = f64::NAN;
        self.v_iterations = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_maxValue = f64::NAN;
        self.v_replicas = f64::NAN;
        self.v_s = f64::NAN;
        self.v_scale = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_spacing = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_usePinwheel = f64::NAN;
        self.v_useWhite = f64::NAN;
        self.v_v = f64::NAN;
        self.v_valueFactor = f64::NAN;
        self.v_width = f64::NAN;
        self.v_wrapWorld = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_width = 24.0;
        self.v_height = 24.0;
        self.v_iterations = 5.0;
        self.v_drawLevels = 4.0;
        self.v_scale = 0.035;
        self.v_speed = 7.0;
        self.v_fade = 0.9;
        self.v_angleRange1 = 1.0;
        self.v_angleRange2 = 1.0;
        self.v_replicas = 5.0;
        self.v_spacing = 0.2;
        self.v_useWhite = 1.0;
        self.v_usePinwheel = 1.0;
        self.v_wrapWorld = 0.0;
        self.v_pixels = Buffer::zeros(((self.v_width) * (self.v_height)));
        self.v_hues = Buffer::zeros(((self.v_width) * (self.v_height)));
        self.v_color = 0.0;
        self.v_branchAngle1 = 0.0;
        self.v_branchAngle2 = 0.0;
        self.v_h = 0.0;
        self.v_v = 0.0;
        self.v_iter = 0.0;
        self.v_maxValue = 0.0;
        self.v_valueFactor = 20.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderIterations(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderDrawLevels(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderScale(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[4]) / (100.0));
            self.f_sliderAngleRange1(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[5]) / (100.0));
            self.f_sliderAngleRange2(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[6]) / (100.0));
            self.f_sliderTrails(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[7]) / (100.0));
            self.f_sliderReplicas(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[8]) / (100.0));
            self.f_sliderSpacing(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[9]) / (100.0));
            self.f_sliderWhiteMode(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[10]) / (100.0));
            self.f_sliderPinwheelMode(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[11]) / (100.0));
            self.f_sliderWrapMode(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l3184_delta: f64) -> f64 {
        let mut v_l3184_i: f64 = f64::NAN;
        let mut v_l3184_startingAngle: f64 = f64::NAN;
        v_l3184_startingAngle = 0.0;
        v_l3184_i = 0.0;
        self.v_color = ({
            let (__arg0,) = (((1.0) / (self.v_speed)),);
            self.pb.time(__arg0)
        });
        self.v_branchAngle1 = ((-(1.0))
            + (((f64::sin(
                ((wave(
                    ({
                        let (__arg0,) = (((4.4) / (self.v_speed)),);
                        self.pb.time(__arg0)
                    }),
                )) * (TAU)),
            )) * (PI))
                * (self.v_angleRange1)));
        self.v_branchAngle2 = ((0.5)
            + (((f64::sin(
                ((wave(
                    (-({
                        let (__arg0,) = (((11.0) / (self.v_speed)),);
                        self.pb.time(__arg0)
                    })),
                )) * (TAU)),
            )) * (PI))
                * (self.v_angleRange2)));
        v_l3184_startingAngle = ((f64::sin(
            (({
                let (__arg0,) = (((3.0) / (self.v_speed)),);
                self.pb.time(__arg0)
            }) * (TAU)),
        )) * (PI));
        let _ = ({
            let items = self.v_pixels.clone();
            let dest = items.clone();
            for ix in 0..items.length() as usize {
                let mut v_l3554_p = items.get(ix as f64);
                let next = ((v_l3554_p) * (self.v_fade));
                dest.set(ix as f64, next);
            }
            f64::NAN
        });
        self.v_iter = 0.0;
        if pb::truth((if (self.v_replicas) > (1.0) { 1.0 } else { 0.0 })) {
            let _ = ({
                v_l3184_i = 0.0;
                v_l3184_i
            });
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !initial {
                        let _ = ({
                            let old = v_l3184_i;
                            v_l3184_i += 1.0;
                            old
                        });
                    }
                    initial = false;
                    if !pb::truth(
                        (if (v_l3184_i) < (self.v_replicas) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        break;
                    }
                    if pb::truth(self.v_usePinwheel) {
                        let _ = ({
                            let arg_0: f64 = ((0.5)
                                + ((self.v_spacing)
                                    * (f64::sin((((v_l3184_i) / (self.v_replicas)) * (TAU))))));
                            let arg_1: f64 = ((0.5)
                                + ((self.v_spacing)
                                    * (f64::cos((((v_l3184_i) / (self.v_replicas)) * (TAU))))));
                            let arg_2: f64 = ((v_l3184_startingAngle)
                                + (((v_l3184_i) / (self.v_replicas)) * (TAU)));
                            let arg_3: f64 = self.v_iterations;
                            self.f_fractal(arg_0, arg_1, arg_2, arg_3)
                        });
                    } else {
                        let _ = ({
                            let arg_0: f64 = ((0.5)
                                + ((self.v_spacing)
                                    * (f64::sin(
                                        ((((v_l3184_i) / (self.v_replicas)) * (TAU))
                                            + (v_l3184_startingAngle)),
                                    ))));
                            let arg_1: f64 = ((0.5)
                                + ((self.v_spacing)
                                    * (f64::cos(
                                        ((((v_l3184_i) / (self.v_replicas)) * (TAU))
                                            + (v_l3184_startingAngle)),
                                    ))));
                            let arg_2: f64 = (((0.0) * (v_l3184_startingAngle))
                                + (((v_l3184_i) / (self.v_replicas)) * (TAU)));
                            let arg_3: f64 = self.v_iterations;
                            self.f_fractal(arg_0, arg_1, arg_2, arg_3)
                        });
                    }
                }
            }
        } else {
            let _ = ({
                let arg_2: f64 = v_l3184_startingAngle;
                let arg_3: f64 = self.v_iterations;
                self.f_fractal(0.5, 0.5, arg_2, arg_3)
            });
        }
        self.v_valueFactor = pb::clamp(
            (((self.v_valueFactor) * (0.95)) + ((self.v_maxValue) * (0.05))),
            1.0,
            100.0,
        );
        self.v_maxValue = 0.0;
        f64::NAN
    }
    fn f_blendHue(
        &mut self,
        mut v_l1773_h1: f64,
        mut v_l1773_v1: f64,
        mut v_l1773_h2: f64,
        mut v_l1773_v2: f64,
    ) -> f64 {
        self.v_v = ((v_l1773_v1) + (v_l1773_v2));
        if pb::truth(
            (if ((v_l1773_h2) - (v_l1773_h1)) > (0.5) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l1773_h2 = ((v_l1773_h2) - (1.0));
        }
        if pb::truth(
            (if ((v_l1773_h1) - (v_l1773_h2)) > (0.5) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l1773_h1 = ((v_l1773_h1) - (1.0));
        }
        self.v_h = ((((v_l1773_h1) * (v_l1773_v1)) + ((v_l1773_h2) * (v_l1773_v2))) / (self.v_v));
        f64::NAN
    }
    fn f_fractal(
        &mut self,
        mut v_l2065_x: f64,
        mut v_l2065_y: f64,
        mut v_l2065_a: f64,
        mut v_l2065_i: f64,
    ) -> f64 {
        if self.depth >= 16 || self.fuel == 0 {
            return f64::NAN;
        }
        self.fuel -= 1;
        self.depth += 1;
        let value = (|| {
            let mut v_l2065_index: f64 = f64::NAN;
            let mut v_l2065_l: f64 = f64::NAN;
            v_l2065_index = 0.0;
            v_l2065_l = 0.0;
            let _ = ({
                let old = self.v_iter;
                self.v_iter += 1.0;
                old
            });
            if pb::truth(
                (if (v_l2065_i) < (self.v_iterations) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                v_l2065_l = (((v_l2065_i) * (self.v_scale)) + (self.v_scale));
                v_l2065_x = ((v_l2065_x) + ((f64::sin(v_l2065_a)) * (v_l2065_l)));
                v_l2065_y = ((v_l2065_y) + ((f64::cos(v_l2065_a)) * (v_l2065_l)));
            }
            if pb::truth(self.v_wrapWorld) {
                v_l2065_x = pb::modulo(v_l2065_x, 0.99999);
                v_l2065_y = pb::modulo(v_l2065_y, 0.99999);
            }
            if pb::truth(
                ({
                    let __lhs = ({
                        let __lhs = ({
                            let __lhs = ({
                                let __lhs = (if (v_l2065_i) <= (self.v_drawLevels) {
                                    1.0
                                } else {
                                    0.0
                                });
                                if pb::truth(__lhs) {
                                    (if (v_l2065_x) >= (0.0) { 1.0 } else { 0.0 })
                                } else {
                                    __lhs
                                }
                            });
                            if pb::truth(__lhs) {
                                (if (v_l2065_x) <= (0.99999) { 1.0 } else { 0.0 })
                            } else {
                                __lhs
                            }
                        });
                        if pb::truth(__lhs) {
                            (if (v_l2065_y) >= (0.0) { 1.0 } else { 0.0 })
                        } else {
                            __lhs
                        }
                    });
                    if pb::truth(__lhs) {
                        (if (v_l2065_y) <= (0.999999) { 1.0 } else { 0.0 })
                    } else {
                        __lhs
                    }
                }),
            ) {
                v_l2065_index = ({
                    let arg_0: f64 = v_l2065_x;
                    let arg_1: f64 = v_l2065_y;
                    self.f_getIndex(arg_0, arg_1)
                });
                let _ = ({
                    let arg_0: f64 = (self.v_hues.clone()).get(f64::trunc(v_l2065_index));
                    let arg_1: f64 = (self.v_pixels.clone()).get(f64::trunc(v_l2065_index));
                    let arg_2: f64 = (((v_l2065_i) * (0.1)) + (self.v_color));
                    self.f_blendHue(arg_0, arg_1, arg_2, 1.0)
                });
                let _ = ({
                    let buf = self.v_hues.clone();
                    let key = f64::trunc(v_l2065_index);
                    let val = self.v_h;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_pixels.clone();
                    let key = f64::trunc(v_l2065_index);
                    let val = self.v_v;
                    buf.set(key, val)
                });
            }
            if pb::truth(
                (if ({
                    let old = v_l2065_i;
                    v_l2065_i -= 1.0;
                    v_l2065_i
                }) > (0.0)
                {
                    1.0
                } else {
                    0.0
                }),
            ) {
                let _ = ({
                    let arg_0: f64 = v_l2065_x;
                    let arg_1: f64 = v_l2065_y;
                    let arg_2: f64 = ((v_l2065_a) + (self.v_branchAngle1));
                    let arg_3: f64 = v_l2065_i;
                    self.f_fractal(arg_0, arg_1, arg_2, arg_3)
                });
                let _ = ({
                    let arg_0: f64 = v_l2065_x;
                    let arg_1: f64 = v_l2065_y;
                    let arg_2: f64 = ((v_l2065_a) + (self.v_branchAngle2));
                    let arg_3: f64 = v_l2065_i;
                    self.f_fractal(arg_0, arg_1, arg_2, arg_3)
                });
            }
            f64::NAN
        })();
        self.depth -= 1;
        value
    }
    fn f_getIndex(&mut self, mut v_l1680_x: f64, mut v_l1680_y: f64) -> f64 {
        let mut v_l1680_res: f64 = f64::NAN;
        v_l1680_res = ((f64::floor(((v_l1680_x) * (self.v_width))))
            + ((f64::floor(((v_l1680_y) * (self.v_height)))) * (self.v_width)));
        return v_l1680_res;
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l4523_index: f64,
        mut v_l4523_x: f64,
        mut v_l4523_y: f64,
    ) -> f64 {
        v_l4523_index = ({
            let arg_0: f64 = v_l4523_x;
            let arg_1: f64 = v_l4523_y;
            self.f_getIndex(arg_0, arg_1)
        });
        self.v_v = (self.v_pixels.clone()).get(f64::trunc(v_l4523_index));
        self.v_maxValue = max(self.v_maxValue, self.v_v);
        self.v_v = ((self.v_v) / (self.v_valueFactor));
        self.v_v = ((self.v_v) * (self.v_v));
        if pb::truth(self.v_useWhite) {
            self.v_s = ((1.0) - (self.v_v));
        } else {
            self.v_s = 1.0;
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                (self.v_hues.clone()).get(f64::trunc(v_l4523_index)),
                self.v_s,
                self.v_v,
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderAngleRange1(&mut self, mut v_l1196_v: f64) -> f64 {
        self.v_angleRange1 = ((v_l1196_v) * (2.0));
        f64::NAN
    }
    fn f_sliderAngleRange2(&mut self, mut v_l1248_v: f64) -> f64 {
        self.v_angleRange2 = ((v_l1248_v) * (2.0));
        f64::NAN
    }
    fn f_sliderDrawLevels(&mut self, mut v_l1037_v: f64) -> f64 {
        self.v_drawLevels = ((1.0) + (f64::floor(((v_l1037_v) * (8.0)))));
        f64::NAN
    }
    fn f_sliderIterations(&mut self, mut v_l978_v: f64) -> f64 {
        self.v_iterations = ((1.0) + (f64::floor(((v_l978_v) * (8.0)))));
        f64::NAN
    }
    fn f_sliderPinwheelMode(&mut self, mut v_l1499_v: f64) -> f64 {
        self.v_usePinwheel = (if (v_l1499_v) > (0.5) { 1.0 } else { 0.0 });
        f64::NAN
    }
    fn f_sliderReplicas(&mut self, mut v_l1353_v: f64) -> f64 {
        self.v_replicas = ((1.0) + (f64::floor(((v_l1353_v) * (12.0)))));
        f64::NAN
    }
    fn f_sliderScale(&mut self, mut v_l1096_v: f64) -> f64 {
        self.v_scale = (((v_l1096_v) * (v_l1096_v)) * (0.1));
        f64::NAN
    }
    fn f_sliderSpacing(&mut self, mut v_l1409_v: f64) -> f64 {
        self.v_spacing = ((v_l1409_v) / (2.0));
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l1141_v: f64) -> f64 {
        self.v_speed = ((1.0) + ((f64::ceil(((v_l1141_v) * (10.0)))) * (3.0)));
        f64::NAN
    }
    fn f_sliderTrails(&mut self, mut v_l1300_v: f64) -> f64 {
        self.v_fade = ({
            let __lhs = v_l1300_v;
            if pb::truth(__lhs) {
                (((v_l1300_v) * (0.5)) + (0.5))
            } else {
                __lhs
            }
        });
        f64::NAN
    }
    fn f_sliderWhiteMode(&mut self, mut v_l1451_v: f64) -> f64 {
        self.v_useWhite = (if (v_l1451_v) > (0.5) { 1.0 } else { 0.0 });
        f64::NAN
    }
    fn f_sliderWrapMode(&mut self, mut v_l1553_v: f64) -> f64 {
        self.v_wrapWorld = (if (v_l1553_v) > (0.5) { 1.0 } else { 0.0 });
        f64::NAN
    }
}
