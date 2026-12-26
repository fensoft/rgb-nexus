// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/jgwzRXPmfyPz8jYJa
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 1b6ce9d6a60fbfe9eeea76c9d58dd99a07b2b2ba47f937eadb26fa3f0f894806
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
    id: "pixelblaze:1b6ce9d6a60fbfe9eeea76c9d58dd99a07b2b2ba47f937eadb26fa3f0f894806",
    name: "Stacker",
    source: "Pixelblaze",
    sha256: Some("6157a69677d1ad543392cf70e3915dae22917fd5e3866b2a2d1baf59d302195e"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Speed", "number", 0, 100, 50),
        Parameter::new("pb1", "Size", "number", 0, 100, 50),
        Parameter::new("pb2", "Segments", "number", 0, 100, 50),
        Parameter::new("pb3", "Color Mode", "number", 0, 100, 50),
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
    v_center: f64,
    v_colorMode: f64,
    v_colorModes: Buffer,
    v_count: f64,
    v_counter: f64,
    v_divisions: f64,
    v_frameTime: f64,
    v_h1: f64,
    v_h2: f64,
    v_halfSize: f64,
    v_livecount: f64,
    v_msPerFrame: f64,
    v_nColorModes: f64,
    v_pos: f64,
    v_s1: f64,
    v_s2: f64,
    v_secondcolor: f64,
    v_size: f64,
    v_t1: f64,
    v_timer: f64,
    v_v1: f64,
    v_v2: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_center = f64::NAN;
        self.v_colorMode = f64::NAN;
        self.v_count = f64::NAN;
        self.v_counter = f64::NAN;
        self.v_divisions = f64::NAN;
        self.v_frameTime = f64::NAN;
        self.v_h1 = f64::NAN;
        self.v_h2 = f64::NAN;
        self.v_halfSize = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_msPerFrame = f64::NAN;
        self.v_nColorModes = f64::NAN;
        self.v_pos = f64::NAN;
        self.v_s1 = f64::NAN;
        self.v_s2 = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_size = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v1 = f64::NAN;
        self.v_v2 = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_h1 = 0.3333;
        self.v_s1 = 1.0;
        self.v_v1 = 1.0;
        self.v_h2 = 0.9;
        self.v_s2 = 1.0;
        self.v_v2 = 1.0;
        self.v_divisions = 3.0;
        self.v_count = 0.0;
        self.v_center = 0.0;
        self.v_pos = 0.0;
        self.v_counter = 0.0;
        self.v_t1 = 0.0;
        self.v_colorMode = 1.0;
        self.v_nColorModes = 3.0;
        self.v_colorModes = Buffer::zeros(self.v_nColorModes);
        let _ = (self.v_colorModes.clone()).set(0.0, 0.0);
        let _ = (self.v_colorModes.clone()).set(1.0, 1.0);
        let _ = (self.v_colorModes.clone()).set(2.0, 2.0);
        self.v_size = 4.0;
        self.v_halfSize = ((self.v_size) / (2.0));
        self.v_frameTime = 0.0;
        self.v_msPerFrame = 10.0;
        let _ = self.f_initSegments();
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderSize(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderSegments(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderColorMode(arg_0)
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
            self.f_render(arg_0)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l2390_delta: f64) -> f64 {
        self.v_frameTime = ((self.v_frameTime) + (v_l2390_delta));
        self.v_t1 = self.pb.time(0.03);
        if pb::truth(
            (if (self.v_frameTime) >= (self.v_msPerFrame) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let old = self.v_pos;
                self.v_pos += 1.0;
                old
            });
            if pb::truth(
                (if (self.v_pos) > ((self.v_center) - (self.v_counter)) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_counter = ((self.v_counter) + (self.v_size));
                if pb::truth(
                    (if (self.v_counter) >= (self.v_center) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    self.v_counter = 0.0;
                }
                self.v_pos = 0.0;
            }
            self.v_frameTime = 0.0;
        }
        f64::NAN
    }
    fn f_callback_1318(&mut self, mut v_l1318_f: f64) -> f64 {
        self.v_h1
    }
    fn f_callback_1363(&mut self, mut v_l1357_f: f64) -> f64 {
        (((self.v_h1) + (self.v_t1)) + ((v_l1357_f) / (self.v_center)))
    }
    fn f_callback_1414(&mut self, mut v_l1396_f: f64) -> f64 {
        ((0.618) * (pb::round(((v_l1396_f) / (self.v_size)))))
    }
    fn f_hsvPickerColor1(
        &mut self,
        mut v_l1633_h: f64,
        mut v_l1633_s: f64,
        mut v_l1633_v: f64,
    ) -> f64 {
        self.v_h1 = v_l1633_h;
        self.v_s1 = v_l1633_s;
        self.v_v1 = v_l1633_v;
        f64::NAN
    }
    fn f_hsvPickerColor2(
        &mut self,
        mut v_l1696_h: f64,
        mut v_l1696_s: f64,
        mut v_l1696_v: f64,
    ) -> f64 {
        self.v_h2 = v_l1696_h;
        self.v_s2 = v_l1696_s;
        self.v_v2 = v_l1696_v;
        f64::NAN
    }
    fn f_initSegments(&mut self) -> f64 {
        self.v_count = f64::floor(((132.0) / (self.v_divisions)));
        self.v_center = f64::floor(((self.v_count) / (2.0)));
        self.v_pos = 0.0;
        self.v_counter = 0.0;
        f64::NAN
    }
    fn f_render(&mut self, mut v_l3077_index: f64) -> f64 {
        v_l3077_index = ((v_l3077_index) % (self.v_count));
        v_l3077_index = ((self.v_center) - (f64::abs(((v_l3077_index) - (self.v_center)))));
        if pb::truth(
            (if (v_l3077_index) > ((self.v_center) - (self.v_counter)) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (
                    (match ((self.v_colorModes.clone()).get(f64::trunc(self.v_colorMode))) as usize
                    {
                        0 => {
                            ({
                                let arg_0: f64 = v_l3077_index;
                                self.f_callback_1318(arg_0)
                            })
                        }
                        1 => {
                            ({
                                let arg_0: f64 = v_l3077_index;
                                self.f_callback_1363(arg_0)
                            })
                        }
                        2 => {
                            ({
                                let arg_0: f64 = v_l3077_index;
                                self.f_callback_1414(arg_0)
                            })
                        }
                        _ => f64::NAN,
                    }),
                    self.v_s1,
                    self.v_v1,
                );
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        } else {
            if pb::truth(
                (if (f64::abs(((v_l3077_index) - (self.v_pos)))) < (self.v_halfSize) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                let _ = ({
                    let (__arg0, __arg1, __arg2) = (self.v_h2, self.v_s2, self.v_v2);
                    self.pb.hsv(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            } else {
                let _ = ({
                    self.pb.rgb(0.0, 0.0, 0.0);
                    f64::NAN
                });
            }
        }
        f64::NAN
    }
    fn f_sliderColorMode(&mut self, mut v_l2014_v: f64) -> f64 {
        self.v_colorMode = pb::clamp(
            ((v_l2014_v) * (self.v_nColorModes)),
            0.0,
            ((self.v_nColorModes) - (1.0)),
        );
        f64::NAN
    }
    fn f_sliderSegments(&mut self, mut v_l1891_v: f64) -> f64 {
        let mut v_l1891_n: f64 = f64::NAN;
        v_l1891_n = ((1.0) + (f64::floor(((v_l1891_v) * (5.0)))));
        if pb::truth(
            (if (self.v_divisions) != (v_l1891_n) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_divisions = v_l1891_n;
            let _ = self.f_initSegments();
        }
        f64::NAN
    }
    fn f_sliderSize(&mut self, mut v_l1816_v: f64) -> f64 {
        self.v_size = ((1.0) + (f64::floor(((10.0) * (v_l1816_v)))));
        self.v_halfSize = ((self.v_size) / (2.0));
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l1759_v: f64) -> f64 {
        self.v_msPerFrame = ((250.0) * ((1.0) - (v_l1759_v)));
        f64::NAN
    }
}
