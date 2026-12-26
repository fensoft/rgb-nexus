// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/DCSAhmhRewGYKo2Ci
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 430f16a4dd9281d19344658fe4f81aa9d155da43bf73f168174ee3ccb6da8e84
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
    id: "pixelblaze:430f16a4dd9281d19344658fe4f81aa9d155da43bf73f168174ee3ccb6da8e84",
    name: "Swirlpool 2D",
    source: "Pixelblaze",
    sha256: Some("222ce7b6a29e0e6f9268d79ad28f7daf04b74f4d3f67beaedd35af1c8ff1f66d"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Num Arcs", "number", 0, 100, 50),
        Parameter::new("pb1", "Color Speed", "number", 0, 100, 50),
        Parameter::new("pb2", "Animate Swirl", "number", 0, 100, 50),
        Parameter::new("pb3", "Swirl Speed", "number", 0, 100, 50),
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
    v_animateSwirl: f64,
    v_arc: f64,
    v_canvasHues: Buffer,
    v_canvasValues: Buffer,
    v_colorSpeed: f64,
    v_fade: f64,
    v_h: f64,
    v_height: f64,
    v_livecount: f64,
    v_numArcs: f64,
    v_numPixels: f64,
    v_secondcolor: f64,
    v_swirlSpeed: f64,
    v_swirlWave: f64,
    v_timer: f64,
    v_v: f64,
    v_width: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_animateSwirl = f64::NAN;
        self.v_arc = f64::NAN;
        self.v_colorSpeed = f64::NAN;
        self.v_fade = f64::NAN;
        self.v_h = f64::NAN;
        self.v_height = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_numArcs = f64::NAN;
        self.v_numPixels = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_swirlSpeed = f64::NAN;
        self.v_swirlWave = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_width = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_width = f64::sqrt(132.0);
        self.v_height = ((132.0) / (self.v_width));
        self.v_numPixels = ((self.v_width) * (self.v_height));
        self.v_canvasValues = Buffer::zeros(self.v_numPixels);
        self.v_canvasHues = Buffer::zeros(self.v_numPixels);
        self.v_fade = 0.985;
        self.v_numArcs = 8.0;
        self.v_colorSpeed = 1.0;
        self.v_animateSwirl = 1.0;
        self.v_swirlSpeed = 1.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderNumArcs(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderColorSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderAnimateSwirl(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderSwirlSpeed(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l1028_delta: f64) -> f64 {
        let mut v_l1028_angle: f64 = f64::NAN;
        let mut v_l1028_index: f64 = f64::NAN;
        let mut v_l1028_polarOffset: f64 = f64::NAN;
        let mut v_l1028_radius: f64 = f64::NAN;
        let mut v_l1028_x: f64 = f64::NAN;
        let mut v_l1028_y: f64 = f64::NAN;
        self.v_swirlWave = ((self.v_animateSwirl)
            * (pb::triangle(
                ({
                    let (__arg0,) = (self.v_swirlSpeed,);
                    self.pb.time(__arg0)
                }),
            )));
        let _ = ({
            let items = self.v_canvasValues.clone();
            let dest = items.clone();
            for ix in 0..items.length() as usize {
                let mut v_l1198_p = items.get(ix as f64);
                let next = ((v_l1198_p) * (self.v_fade));
                dest.set(ix as f64, next);
            }
            f64::NAN
        });
        let _ = ({
            self.v_arc = 0.0;
            self.v_arc
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_arc;
                        self.v_arc += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_arc) < (self.v_numArcs) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l1028_polarOffset = (((self.v_arc) * (TAU)) / (self.v_numArcs));
                v_l1028_angle = (((self.pb.time(0.02)) * (TAU)) + (v_l1028_polarOffset));
                v_l1028_radius = ((1.0) / (4.0));
                v_l1028_x = ((0.5)
                    + ((v_l1028_radius)
                        * ((pb::clamp(f64::sin(v_l1028_angle), (-(1.0)), 1.0))
                            + ((pb::clamp(f64::sin(v_l1028_polarOffset), (-(1.0)), 1.0))
                                * ((1.0) - ((self.v_swirlWave) * (f64::sqrt(2.0))))))));
                v_l1028_y = ((0.5)
                    + ((v_l1028_radius)
                        * ((pb::clamp(f64::cos(v_l1028_angle), (-(1.0)), 1.0))
                            + ((pb::clamp(f64::cos(v_l1028_polarOffset), (-(1.0)), 1.0))
                                * ((1.0) - ((self.v_swirlWave) * (f64::sqrt(2.0))))))));
                v_l1028_index = ({
                    let arg_0: f64 = v_l1028_x;
                    let arg_1: f64 = v_l1028_y;
                    self.f_getIndex(arg_0, arg_1)
                });
                if pb::truth(
                    ({
                        let arg_0: f64 = v_l1028_index;
                        self.f_isIndexValid(arg_0)
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_canvasValues.clone();
                        let key = v_l1028_index;
                        let val = 1.0;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_canvasHues.clone();
                        let key = v_l1028_index;
                        let val = (((self.v_arc) / (self.v_numArcs))
                            * ({
                                let (__arg0,) = (((self.v_colorSpeed)
                                    + ((0.5) * (pb::triangle(self.pb.time(2.0))))),);
                                self.pb.time(__arg0)
                            }));
                        buf.set(key, val)
                    });
                }
            }
        }
        f64::NAN
    }
    fn f_getIndex(&mut self, mut v_l824_x: f64, mut v_l824_y: f64) -> f64 {
        return ((f64::floor(((v_l824_x) * (self.v_width))))
            + ((f64::floor(((v_l824_y) * (self.v_height)))) * (self.v_width)));
        f64::NAN
    }
    fn f_isIndexValid(&mut self, mut v_l899_index: f64) -> f64 {
        return ({
            let __lhs = (if (v_l899_index) >= (0.0) { 1.0 } else { 0.0 });
            if pb::truth(__lhs) {
                (if (v_l899_index) < (self.v_numPixels) {
                    1.0
                } else {
                    0.0
                })
            } else {
                __lhs
            }
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l1956_index: f64,
        mut v_l1956_x: f64,
        mut v_l1956_y: f64,
    ) -> f64 {
        v_l1956_index = ({
            let arg_0: f64 = v_l1956_x;
            let arg_1: f64 = v_l1956_y;
            self.f_getIndex(arg_0, arg_1)
        });
        self.v_h = (self.v_canvasHues.clone()).get(v_l1956_index);
        self.v_v = (self.v_canvasValues.clone()).get(v_l1956_index);
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, ((self.v_v) * (self.v_v)));
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_scaleBetween(
        &mut self,
        mut v_l745_low: f64,
        mut v_l745_high: f64,
        mut v_l745_value: f64,
    ) -> f64 {
        return ((v_l745_low) + ((v_l745_value) * ((v_l745_high) - (v_l745_low))));
        f64::NAN
    }
    fn f_sliderAnimateSwirl(&mut self, mut v_l526_v: f64) -> f64 {
        self.v_animateSwirl = f64::floor(((1.0) - (v_l526_v)));
        f64::NAN
    }
    fn f_sliderColorSpeed(&mut self, mut v_l419_v: f64) -> f64 {
        self.v_colorSpeed = ({
            let arg_1: f64 = f64::sqrt(132.0);
            let arg_2: f64 = v_l419_v;
            self.f_scaleBetween(1.0, arg_1, arg_2)
        });
        f64::NAN
    }
    fn f_sliderNumArcs(&mut self, mut v_l313_v: f64) -> f64 {
        self.v_numArcs = f64::floor(
            ({
                let arg_1: f64 = f64::sqrt(132.0);
                let arg_2: f64 = v_l313_v;
                self.f_scaleBetween(2.0, arg_1, arg_2)
            }),
        );
        f64::NAN
    }
    fn f_sliderSwirlSpeed(&mut self, mut v_l609_v: f64) -> f64 {
        self.v_swirlSpeed = ({
            let arg_2: f64 = ((1.0) - (v_l609_v));
            self.f_scaleBetween(1.0, 6.0, arg_2)
        });
        f64::NAN
    }
}
