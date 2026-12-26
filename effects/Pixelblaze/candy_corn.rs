// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/FJGY7KA4RmW3J5Ets
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 877ce1069c40deb1265241cbd54dda071a269e07c3af4088e73dc54c6287fc1c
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
    id: "pixelblaze:877ce1069c40deb1265241cbd54dda071a269e07c3af4088e73dc54c6287fc1c",
    name: "Candy Corn",
    source: "Pixelblaze",
    sha256: Some("877ce1069c40deb1265241cbd54dda071a269e07c3af4088e73dc54c6287fc1c"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Speed", "number", 0, 100, 50),
        Parameter::new("pb1", "Brightness", "number", 0, 100, 50),
        Parameter::new("pb2", "Spookiness", "number", 0, 100, 50),
        Parameter::new("pb3", "Flashing", "number", 0, 100, 50),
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
    v_brightness: f64,
    v_clock: f64,
    v_flashing: f64,
    v_lightning: f64,
    v_speed: f64,
    v_spookyLevel: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_brightness = f64::NAN;
        self.v_clock = f64::NAN;
        self.v_flashing = f64::NAN;
        self.v_lightning = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_spookyLevel = f64::NAN;
        self.v_speed = 0.5;
        self.v_brightness = 0.8;
        self.v_spookyLevel = 0.6;
        self.v_flashing = 0.0;
        self.v_lightning = 0.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderBrightness(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderSpookiness(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderFlashing(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l508_delta: f64) -> f64 {
        self.v_clock = ({
            let (__arg0,) = (((0.08) / (self.v_speed)),);
            self.pb.time(__arg0)
        });
        if pb::truth((if (self.v_flashing) == (1.0) { 1.0 } else { 0.0 })) {
            if pb::truth(
                (if (self.pb.random(1.0)) < ((0.004) * (self.v_spookyLevel)) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_lightning = 1.0;
            }
            self.v_lightning = ((self.v_lightning) * (0.82));
        } else {
            self.v_lightning = 0.0;
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l756_index: f64) -> f64 {
        let mut v_l756_flame: f64 = f64::NAN;
        let mut v_l756_fog: f64 = f64::NAN;
        let mut v_l756_ghost: f64 = f64::NAN;
        let mut v_l756_h: f64 = f64::NAN;
        let mut v_l756_s: f64 = f64::NAN;
        let mut v_l756_v: f64 = f64::NAN;
        let mut v_l756_x: f64 = f64::NAN;
        v_l756_x = ((v_l756_index) / (132.0));
        v_l756_flame = wave((((v_l756_x) * (5.0)) + ((self.v_clock) * (3.0))));
        v_l756_flame =
            ((v_l756_flame) + ((wave((((v_l756_x) * (11.0)) - ((self.v_clock) * (7.0))))) * (0.3)));
        v_l756_flame = pb::clamp(v_l756_flame, 0.0, 1.0);
        v_l756_fog = wave((((v_l756_x) * (2.0)) - (self.v_clock)));
        v_l756_fog = ({
            let (__x, __y): (f64, f64) = (v_l756_fog, 3.0);
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        });
        v_l756_ghost = wave((((v_l756_x) * (3.0)) + ((self.v_clock) * (2.0))));
        v_l756_ghost = (({
            let (__x, __y): (f64, f64) = (v_l756_ghost, 12.0);
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        }) * (self.v_spookyLevel));
        v_l756_h = 0.055;
        v_l756_s = 1.0;
        v_l756_v = ((0.25) + ((v_l756_flame) * (0.65)));
        if pb::truth((if (v_l756_fog) > (0.65) { 1.0 } else { 0.0 })) {
            v_l756_h = 0.78;
            v_l756_v = ((v_l756_fog) * (0.65));
        }
        if pb::truth((if (v_l756_ghost) > (0.5) { 1.0 } else { 0.0 })) {
            v_l756_h = 0.33;
            v_l756_s = 0.85;
            v_l756_v = v_l756_ghost;
        }
        if pb::truth(
            ({
                let __lhs = (if (self.v_flashing) == (1.0) { 1.0 } else { 0.0 });
                if pb::truth(__lhs) {
                    (if (self.v_lightning) > (0.1) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l756_h = 0.72;
            v_l756_s = 0.15;
            v_l756_v = max(v_l756_v, self.v_lightning);
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (v_l756_h, v_l756_s, ((v_l756_v) * (self.v_brightness)));
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderBrightness(&mut self, mut v_l254_v: f64) -> f64 {
        self.v_brightness = v_l254_v;
        f64::NAN
    }
    fn f_sliderFlashing(&mut self, mut v_l378_v: f64) -> f64 {
        self.v_flashing = (if pb::truth((if (v_l378_v) >= (0.5) { 1.0 } else { 0.0 })) {
            1.0
        } else {
            0.0
        });
        if pb::truth((if (self.v_flashing) == (0.0) { 1.0 } else { 0.0 })) {
            self.v_lightning = 0.0;
        }
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l200_v: f64) -> f64 {
        self.v_speed = ((0.1) + ((v_l200_v) * (1.5)));
        f64::NAN
    }
    fn f_sliderSpookiness(&mut self, mut v_l306_v: f64) -> f64 {
        self.v_spookyLevel = v_l306_v;
        f64::NAN
    }
}
