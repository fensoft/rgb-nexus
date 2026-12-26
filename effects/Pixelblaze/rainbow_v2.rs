// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/2rrBGNEDKi9xM3Gwb
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 4d8fddcf48e501c422c3b191e6ebf4fe830f245d02b6a05f748671f76e1fd48a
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
    id: "pixelblaze:4d8fddcf48e501c422c3b191e6ebf4fe830f245d02b6a05f748671f76e1fd48a",
    name: "Rainbow v2",
    source: "Pixelblaze",
    sha256: Some("4d8fddcf48e501c422c3b191e6ebf4fe830f245d02b6a05f748671f76e1fd48a"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Color Mod", "number", 0, 100, 50),
        Parameter::new("pb1", "Speed", "number", 0, 100, 50),
        Parameter::new("pb2", "Direction", "number", 0, 100, 50),
        Parameter::new("pb3", "Saturation", "number", 0, 100, 50),
        Parameter::new("pb4", "Lightness", "number", 0, 100, 50),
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
    v_colorMod: f64,
    v_direction: f64,
    v_h: f64,
    v_lightness: f64,
    v_s: f64,
    v_saturation: f64,
    v_speed: f64,
    v_t1: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_colorMod = f64::NAN;
        self.v_direction = f64::NAN;
        self.v_h = f64::NAN;
        self.v_lightness = f64::NAN;
        self.v_s = f64::NAN;
        self.v_saturation = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_colorMod = 1.0;
        self.v_speed = 1.0;
        self.v_direction = 1.0;
        self.v_saturation = 1.0;
        self.v_lightness = 1.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderColorMod(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderDirection(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderSaturation(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[4]) / (100.0));
            self.f_sliderLightness(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l370_delta: f64) -> f64 {
        self.v_t1 = ({
            let (__arg0,) = ((((0.1) * (self.v_speed)) * (self.v_direction)),);
            self.pb.time(__arg0)
        });
        f64::NAN
    }
    fn f_render(&mut self, mut v_l440_index: f64) -> f64 {
        self.v_h = ((self.v_t1) + (((v_l440_index) / (132.0)) * (self.v_colorMod)));
        self.v_s = self.v_saturation;
        self.v_v = self.v_lightness;
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderColorMod(&mut self, mut v_l87_v: f64) -> f64 {
        self.v_colorMod = ((v_l87_v) - (1.0));
        f64::NAN
    }
    fn f_sliderDirection(&mut self, mut v_l173_v: f64) -> f64 {
        if pb::truth((if (v_l173_v) < (0.5) { 1.0 } else { 0.0 })) {
            self.v_direction = (-(1.0));
        } else {
            self.v_direction = 1.0;
        }
        f64::NAN
    }
    fn f_sliderLightness(&mut self, mut v_l323_v: f64) -> f64 {
        self.v_lightness = v_l323_v;
        f64::NAN
    }
    fn f_sliderSaturation(&mut self, mut v_l275_v: f64) -> f64 {
        self.v_saturation = v_l275_v;
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l135_v: f64) -> f64 {
        self.v_speed = v_l135_v;
        f64::NAN
    }
}
