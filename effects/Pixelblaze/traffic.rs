// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/bGouHYhqSp5pnBhr2
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: e85035a3994f685d891ed7e6316c6553c057274b14adb75fb4ab870dff8a4115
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
    id: "pixelblaze:e85035a3994f685d891ed7e6316c6553c057274b14adb75fb4ab870dff8a4115",
    name: "Traffic",
    source: "Pixelblaze",
    sha256: Some("e85035a3994f685d891ed7e6316c6553c057274b14adb75fb4ab870dff8a4115"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Line Width", "number", 0, 100, 50),
        Parameter::new("pb1", "Speed", "number", 0, 100, 50),
        Parameter::new("pb2", "Repeats", "number", 0, 100, 50),
        Parameter::new("pb3", "Scale", "number", 0, 100, 50),
        Parameter::new("pb4", "Mode", "number", 0, 100, 50),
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
    v_c: f64,
    v_calcMode: f64,
    v_lineWidth: f64,
    v_modes: Buffer,
    v_moveSpeed: f64,
    v_numModes: f64,
    v_repeats: f64,
    v_s: f64,
    v_speed: f64,
    v_t1: f64,
    v_timebase: f64,
    v_xWeight: f64,
    v_yWeight: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_c = f64::NAN;
        self.v_calcMode = f64::NAN;
        self.v_lineWidth = f64::NAN;
        self.v_moveSpeed = f64::NAN;
        self.v_numModes = f64::NAN;
        self.v_repeats = f64::NAN;
        self.v_s = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_timebase = f64::NAN;
        self.v_xWeight = f64::NAN;
        self.v_yWeight = f64::NAN;
        self.v_repeats = 4.0;
        self.v_speed = 2.25;
        self.v_lineWidth = 0.0775;
        self.v_s = 1.0;
        self.v_calcMode = 0.0;
        self.v_numModes = 4.0;
        self.v_modes = Buffer::zeros(self.v_numModes);
        let _ = (self.v_modes.clone()).set(0.0, 0.0);
        let _ = (self.v_modes.clone()).set(1.0, 1.0);
        let _ = (self.v_modes.clone()).set(2.0, 2.0);
        let _ = (self.v_modes.clone()).set(3.0, 3.0);
        self.v_timebase = 0.0;
        self.v_t1 = 0.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderLineWidth(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderRepeats(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderScale(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[4]) / (100.0));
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
            self.f_render2D(arg_0, arg_1, arg_2)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l1172_delta: f64) -> f64 {
        v_l1172_delta = ((v_l1172_delta) / ((1000.0) * (self.v_speed)));
        self.v_timebase = (((self.v_timebase) + (v_l1172_delta)) % (3600.0));
        self.v_t1 = ((0.4) + (((self.v_timebase) / (3.0)) % (16.0)));
        self.v_yWeight = ((0.005) * (f64::sin(self.v_timebase)));
        self.v_xWeight = ((1.0) - (self.v_yWeight));
        let _ = ({
            self.pb.reset_transform();
            f64::NAN
        });
        let _ = ({
            self.pb.translate((-(0.5)), (-(0.5)));
            f64::NAN
        });
        let _ = ({
            let (__arg0, __arg1) = (self.v_s, self.v_s);
            self.pb.scale(__arg0, __arg1);
            f64::NAN
        });
        f64::NAN
    }
    fn f_callback_679(&mut self, mut v_l679_x: f64, mut v_l679_y: f64) -> f64 {
        ((v_l679_x) + (v_l679_y))
    }
    fn f_callback_727(&mut self, mut v_l707_x: f64, mut v_l707_y: f64) -> f64 {
        max(v_l707_x, v_l707_y)
    }
    fn f_callback_776(&mut self, mut v_l736_x: f64, mut v_l736_y: f64) -> f64 {
        ((v_l736_x) * (v_l736_y))
    }
    fn f_callback_822(&mut self, mut v_l762_x: f64, mut v_l762_y: f64) -> f64 {
        hypot(v_l762_x, v_l762_y)
    }
    fn f_render2D(
        &mut self,
        mut v_l1628_index: f64,
        mut v_l1628_x: f64,
        mut v_l1628_y: f64,
    ) -> f64 {
        v_l1628_x = (((v_l1628_x) * (self.v_xWeight)) + ((v_l1628_y) * (self.v_yWeight)));
        v_l1628_y = (((v_l1628_y) * (self.v_xWeight)) - ((v_l1628_x) * (self.v_yWeight)));
        v_l1628_x =
            ((f64::abs(((pb::modulo(((v_l1628_x) * (self.v_repeats)), 2.0)) - (1.0)))) * (4.0));
        v_l1628_y =
            ((f64::abs(((pb::modulo(((v_l1628_y) * (self.v_repeats)), 2.0)) - (1.0)))) * (4.0));
        self.v_c = ((self.v_lineWidth)
            / ((self.v_lineWidth)
                + (f64::abs(f64::sin(
                    ((self.v_t1)
                        * (match ((self.v_modes.clone()).get(self.v_calcMode)) as usize {
                            0 => {
                                ({
                                    let arg_0: f64 = v_l1628_x;
                                    let arg_1: f64 = v_l1628_y;
                                    self.f_callback_679(arg_0, arg_1)
                                })
                            }
                            1 => {
                                ({
                                    let arg_0: f64 = v_l1628_x;
                                    let arg_1: f64 = v_l1628_y;
                                    self.f_callback_727(arg_0, arg_1)
                                })
                            }
                            2 => {
                                ({
                                    let arg_0: f64 = v_l1628_x;
                                    let arg_1: f64 = v_l1628_y;
                                    self.f_callback_776(arg_0, arg_1)
                                })
                            }
                            3 => {
                                ({
                                    let arg_0: f64 = v_l1628_x;
                                    let arg_1: f64 = v_l1628_y;
                                    self.f_callback_822(arg_0, arg_1)
                                })
                            }
                            _ => f64::NAN,
                        })),
                )))));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ((self.v_timebase) + ((self.v_c) * (0.25))),
                ((1.5) - (self.v_c)),
                ((self.v_c) * (self.v_c)),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderLineWidth(&mut self, mut v_l817_v: f64) -> f64 {
        self.v_lineWidth = pb::mix(0.05, 0.2, ((v_l817_v) * (v_l817_v)));
        f64::NAN
    }
    fn f_sliderMode(&mut self, mut v_l1075_v: f64) -> f64 {
        self.v_calcMode = f64::floor(((v_l1075_v) * ((self.v_numModes) - (1.0))));
        f64::NAN
    }
    fn f_sliderRepeats(&mut self, mut v_l967_v: f64) -> f64 {
        self.v_repeats = ((1.0) + (f64::floor(((v_l967_v) * (5.0)))));
        f64::NAN
    }
    fn f_sliderScale(&mut self, mut v_l1026_v: f64) -> f64 {
        self.v_s = pb::mix(0.75, 2.0, v_l1026_v);
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l883_v: f64) -> f64 {
        self.v_speed = ((1.0) + ((2.0) * ((1.0) - (v_l883_v))));
        self.v_moveSpeed = (((4.0) * (3.0)) - (self.v_speed));
        f64::NAN
    }
}
