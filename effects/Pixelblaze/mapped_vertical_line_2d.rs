// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/NaTA5tfncXjkJDn4u
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 62a893b54cd11789daa5dc24c003beeb72f15f87bdc6f8dab667c1be1bb1802b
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
    id: "pixelblaze:62a893b54cd11789daa5dc24c003beeb72f15f87bdc6f8dab667c1be1bb1802b",
    name: "mapped vertical line 2D",
    source: "Pixelblaze",
    sha256: Some("62a893b54cd11789daa5dc24c003beeb72f15f87bdc6f8dab667c1be1bb1802b"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "line Speed", "number", 0, 100, 50),
        Parameter::new("pb1", "line Width", "number", 0, 100, 50),
        Parameter::new("pb2", "line Color", "number", 0, 100, 50),
        Parameter::new("pb3", "Background Color", "number", 0, 100, 50),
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
    v_backgndHue: f64,
    v_hue: f64,
    v_lineSpeed: f64,
    v_t1: f64,
    v_xCenter: f64,
    v_xWidth: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_backgndHue = f64::NAN;
        self.v_hue = f64::NAN;
        self.v_lineSpeed = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_xCenter = f64::NAN;
        self.v_xWidth = f64::NAN;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderlineSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderlineWidth(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderlineColor(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderBackgroundColor(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l64_delta: f64) -> f64 {
        self.v_t1 = ({
            let (__arg0,) = (self.v_lineSpeed,);
            self.pb.time(__arg0)
        });
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l385_index: f64, mut v_l385_x: f64, mut v_l385_y: f64) -> f64 {
        self.v_xCenter = self.v_t1;
        if pb::truth(
            ({
                let __lhs = (if (v_l385_x) > ((self.v_xCenter) - (self.v_xWidth)) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (v_l385_x) < ((self.v_xCenter) + (self.v_xWidth)) {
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
                let (__arg0, __arg1, __arg2) = (self.v_hue, 1.0, 1.0);
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        } else {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (self.v_backgndHue, 1.0, 0.1);
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        }
        f64::NAN
    }
    fn f_sliderBackgroundColor(&mut self, mut v_l232__b: f64) -> f64 {
        self.v_backgndHue = v_l232__b;
        f64::NAN
    }
    fn f_sliderlineColor(&mut self, mut v_l187__h: f64) -> f64 {
        self.v_hue = v_l187__h;
        f64::NAN
    }
    fn f_sliderlineSpeed(&mut self, mut v_l2__s: f64) -> f64 {
        self.v_lineSpeed = (((v_l2__s) + (0.1)) / (10.0));
        f64::NAN
    }
    fn f_sliderlineWidth(&mut self, mut v_l124__w: f64) -> f64 {
        self.v_xWidth = (((v_l124__w) + (0.02)) / (4.0));
        f64::NAN
    }
}
