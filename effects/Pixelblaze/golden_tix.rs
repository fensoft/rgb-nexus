// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/b8SpTe9QJtgXscdZK
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: a43abdf3dfc0ebdb3759f55666250024ce6b6d54cbc75fe7401014af4aaed741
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
    id: "pixelblaze:a43abdf3dfc0ebdb3759f55666250024ce6b6d54cbc75fe7401014af4aaed741",
    name: "Golden Tix",
    source: "Pixelblaze",
    sha256: Some("a43abdf3dfc0ebdb3759f55666250024ce6b6d54cbc75fe7401014af4aaed741"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Speed Shift", "number", 0, 100, 50),
        Parameter::new("pb1", "Slide Right To Reset", "number", 0, 100, 50),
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
    v_Negative: f64,
    v_Positive: f64,
    v_SpeedShift: f64,
    v_h: f64,
    v_i: f64,
    v_reset: f64,
    v_result: f64,
    v_t: f64,
    v_timeelapsed: f64,
    v_v: f64,
    v_x: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_Negative = f64::NAN;
        self.v_Positive = f64::NAN;
        self.v_SpeedShift = f64::NAN;
        self.v_h = f64::NAN;
        self.v_i = f64::NAN;
        self.v_reset = f64::NAN;
        self.v_result = f64::NAN;
        self.v_t = f64::NAN;
        self.v_timeelapsed = f64::NAN;
        self.v_v = f64::NAN;
        self.v_x = f64::NAN;
        self.v_timeelapsed = 0.0;
        self.v_Positive = 1.0;
        self.v_Negative = 0.5;
        self.v_SpeedShift = 0.0;
        self.v_reset = 1.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSpeedShift(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderSlideRightToReset(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l550_delta: f64) -> f64 {
        if pb::truth((if (self.v_reset) == (1.0) { 1.0 } else { 0.0 })) {
            self.v_reset = 0.0;
            self.v_timeelapsed = 0.0;
        }
        self.v_timeelapsed = ((self.v_timeelapsed) + ((v_l550_delta) / (1000.0)));
        self.v_t = ((self.v_timeelapsed) / ((self.v_SpeedShift) * (1000.0)));
        f64::NAN
    }
    fn f_hsvPickerNegativeColor(
        &mut self,
        mut v_l346_h: f64,
        mut v_l346_s: f64,
        mut v_l346_v: f64,
    ) -> f64 {
        self.v_Negative = v_l346_h;
        f64::NAN
    }
    fn f_hsvPickerPositiveColor(
        &mut self,
        mut v_l267_h: f64,
        mut v_l267_s: f64,
        mut v_l267_v: f64,
    ) -> f64 {
        self.v_Positive = v_l267_h;
        f64::NAN
    }
    fn f_render(&mut self, mut v_l706_index: f64) -> f64 {
        self.v_i = v_l706_index;
        self.v_x = ((v_l706_index) / (132.0));
        self.v_v = ({
            let arg_0: f64 = self.v_t;
            let arg_1: f64 = v_l706_index;
            let arg_2: f64 = self.v_x;
            self.f_tix(arg_0, arg_1, arg_2)
        });
        self.v_h = self.v_Positive;
        if pb::truth((if (self.v_v) < (0.0) { 1.0 } else { 0.0 })) {
            self.v_v = f64::abs(self.v_v);
            self.v_h = self.v_Negative;
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, ((self.v_v) * (self.v_v)));
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderSlideRightToReset(&mut self, mut v_l495_q: f64) -> f64 {
        self.v_reset = v_l495_q;
        f64::NAN
    }
    fn f_sliderSpeedShift(&mut self, mut v_l428_q: f64) -> f64 {
        self.v_SpeedShift = v_l428_q;
        f64::NAN
    }
    fn f_tix(&mut self, mut v_l128_t: f64, mut v_l128_i: f64, mut v_l128_x: f64) -> f64 {
        self.v_result = f64::sin(((v_l128_i) * (v_l128_t)));
        return self.v_result;
        f64::NAN
    }
}
