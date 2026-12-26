// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/qzpL3CLaMP3cqae2R
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 73f4763acd174c33081417ffa0710d2eb8e119dd08720508f5bd49d83420936f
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
    id: "pixelblaze:73f4763acd174c33081417ffa0710d2eb8e119dd08720508f5bd49d83420936f",
    name: "Single Color Picker - wide or spot",
    source: "Pixelblaze",
    sha256: Some("73f4763acd174c33081417ffa0710d2eb8e119dd08720508f5bd49d83420936f"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Sharpness", "number", 0, 100, 50),
        Parameter::new("pb1", "Location", "number", 0, 100, 50),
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
    v_hue: f64,
    v_location: f64,
    v_saturation: f64,
    v_sharpness: f64,
    v_value: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_hue = f64::NAN;
        self.v_location = f64::NAN;
        self.v_saturation = f64::NAN;
        self.v_sharpness = f64::NAN;
        self.v_value = f64::NAN;
        self.v_hue = 0.77;
        self.v_saturation = 1.0;
        self.v_value = 1.0;
        self.v_sharpness = 5.0;
        self.v_location = 0.5;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSharpness(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderLocation(arg_0)
        });
    }
    fn advance(&mut self, dt: f64, ctx: &Context, clock: [f64; 4]) {
        self.fuel = 1000000;
        self.clock = clock;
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
    fn f_hsvPickerColor(&mut self, mut v_l441_h: f64, mut v_l441_s: f64, mut v_l441_v: f64) -> f64 {
        self.v_hue = v_l441_h;
        self.v_saturation = v_l441_s;
        self.v_value = v_l441_v;
        f64::NAN
    }
    fn f_render(&mut self, mut v_l853_index: f64) -> f64 {
        let mut v_l853_v: f64 = f64::NAN;
        v_l853_v = ((self.v_value)
            * ({
                let (__x, __y): (f64, f64) = (
                    ((1.0) - (f64::abs(((self.v_location) - ((v_l853_index) / (132.0)))))),
                    self.v_sharpness,
                );
                if __x.abs() == 1.0 && !__y.is_finite() {
                    f64::NAN
                } else {
                    pow(__x, __y)
                }
            }));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_hue, self.v_saturation, v_l853_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderLocation(&mut self, mut v_l806_v: f64) -> f64 {
        self.v_location = v_l806_v;
        f64::NAN
    }
    fn f_sliderSharpness(&mut self, mut v_l660_v: f64) -> f64 {
        self.v_sharpness = (((v_l660_v) * (v_l660_v)) * (100.0));
        f64::NAN
    }
}
