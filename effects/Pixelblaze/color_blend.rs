// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/vqP8NKjgXe8YSm8jP
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: c05bd57c9def469ff481d684e3cb26abe977235b0b2a2daa0cba53741f6536b6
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
    id: "pixelblaze:c05bd57c9def469ff481d684e3cb26abe977235b0b2a2daa0cba53741f6536b6",
    name: "Color Blend",
    source: "Pixelblaze",
    sha256: Some("c05bd57c9def469ff481d684e3cb26abe977235b0b2a2daa0cba53741f6536b6"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Spread", "number", 0, 100, 50),
        Parameter::new("pb1", "Red Speed", "number", 0, 100, 50),
        Parameter::new("pb2", "Green Speed", "number", 0, 100, 50),
        Parameter::new("pb3", "Blue Speed", "number", 0, 100, 50),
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
    v_SB: f64,
    v_b: f64,
    v_b_on: f64,
    v_b_speed: f64,
    v_bt: f64,
    v_g: f64,
    v_g_on: f64,
    v_g_speed: f64,
    v_gt: f64,
    v_idx: f64,
    v_m: f64,
    v_r: f64,
    v_r_on: f64,
    v_r_speed: f64,
    v_rt: f64,
    v_spread: f64,
    v_spreadMax: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_SB = f64::NAN;
        self.v_b = f64::NAN;
        self.v_b_on = f64::NAN;
        self.v_b_speed = f64::NAN;
        self.v_bt = f64::NAN;
        self.v_g = f64::NAN;
        self.v_g_on = f64::NAN;
        self.v_g_speed = f64::NAN;
        self.v_gt = f64::NAN;
        self.v_idx = f64::NAN;
        self.v_m = f64::NAN;
        self.v_r = f64::NAN;
        self.v_r_on = f64::NAN;
        self.v_r_speed = f64::NAN;
        self.v_rt = f64::NAN;
        self.v_spread = f64::NAN;
        self.v_spreadMax = f64::NAN;
        self.v_spreadMax = 50.0;
        self.v_SB = 50.0;
        self.v_spread = 9.0;
        self.v_r_on = 1.0;
        self.v_r_speed = (-(0.08));
        self.v_g_on = 1.0;
        self.v_g_speed = 0.08;
        self.v_b_on = 1.0;
        self.v_b_speed = (-(0.03));
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSpread(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderRedSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderGreenSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderBlueSpeed(arg_0)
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
    fn f__gamma(&mut self, mut v_l3435_v: f64) -> f64 {
        return ((v_l3435_v) * (v_l3435_v));
        f64::NAN
    }
    fn f__map(
        &mut self,
        mut v_l2896_x: f64,
        mut v_l2896_in_min: f64,
        mut v_l2896_in_max: f64,
        mut v_l2896_out_min: f64,
        mut v_l2896_out_max: f64,
    ) -> f64 {
        return (((((v_l2896_x) - (v_l2896_in_min)) * ((v_l2896_out_max) - (v_l2896_out_min)))
            / ((v_l2896_in_max) - (v_l2896_in_min)))
            + (v_l2896_out_min));
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l1968_delta: f64) -> f64 {
        self.v_rt = (({
            let (__arg0,) = (self.v_r_speed,);
            self.pb.time(__arg0)
        }) % (1.0));
        self.v_gt = (({
            let (__arg0,) = (self.v_g_speed,);
            self.pb.time(__arg0)
        }) % (1.0));
        self.v_bt = (({
            let (__arg0,) = (self.v_b_speed,);
            self.pb.time(__arg0)
        }) % (1.0));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l2108_index: f64) -> f64 {
        self.v_idx = (((v_l2108_index) / (132.0)) * (self.v_spread));
        self.v_r = ((wave(((self.v_idx) + (self.v_rt)))) * (self.v_r_on));
        self.v_g = ((wave(((self.v_idx) + (self.v_gt)))) * (self.v_g_on));
        self.v_b = ((wave(((self.v_idx) + (self.v_bt)))) * (self.v_b_on));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ({
                    let arg_0: f64 = self.v_r;
                    self.f__gamma(arg_0)
                }),
                ({
                    let arg_0: f64 = self.v_g;
                    self.f__gamma(arg_0)
                }),
                ({
                    let arg_0: f64 = self.v_b;
                    self.f__gamma(arg_0)
                }),
            );
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderBlueSpeed(&mut self, mut v_l1778_v: f64) -> f64 {
        self.v_m = ({
            let arg_0: f64 = v_l1778_v;
            let arg_3: f64 = self.v_SB;
            let arg_4: f64 = (-(self.v_SB));
            self.f__map(arg_0, 0.0, 1.0, arg_3, arg_4)
        });
        self.v_b_speed = (if pb::truth((if (self.v_m) != (0.0) { 1.0 } else { 0.0 })) {
            ((1.0) / (self.v_m))
        } else {
            0.0
        });
        f64::NAN
    }
    fn f_sliderGreenSpeed(&mut self, mut v_l1588_v: f64) -> f64 {
        self.v_m = ({
            let arg_0: f64 = v_l1588_v;
            let arg_3: f64 = self.v_SB;
            let arg_4: f64 = (-(self.v_SB));
            self.f__map(arg_0, 0.0, 1.0, arg_3, arg_4)
        });
        self.v_g_speed = (if pb::truth((if (self.v_m) != (0.0) { 1.0 } else { 0.0 })) {
            ((1.0) / (self.v_m))
        } else {
            0.0
        });
        f64::NAN
    }
    fn f_sliderRedSpeed(&mut self, mut v_l809_v: f64) -> f64 {
        self.v_m = ({
            let arg_0: f64 = v_l809_v;
            let arg_3: f64 = self.v_SB;
            let arg_4: f64 = (-(self.v_SB));
            self.f__map(arg_0, 0.0, 1.0, arg_3, arg_4)
        });
        self.v_r_speed = (if pb::truth((if (self.v_m) != (0.0) { 1.0 } else { 0.0 })) {
            ((1.0) / (self.v_m))
        } else {
            0.0
        });
        f64::NAN
    }
    fn f_sliderSpread(&mut self, mut v_l589_v: f64) -> f64 {
        self.v_spread = ({
            let arg_0: f64 = v_l589_v;
            let arg_3: f64 = self.v_spreadMax;
            self.f__map(arg_0, 0.0, 1.0, arg_3, 1.0)
        });
        f64::NAN
    }
    fn f_toggleBlue(&mut self, mut v_l1712_v: f64) -> f64 {
        self.v_b_on = v_l1712_v;
        f64::NAN
    }
    fn f_toggleGreen(&mut self, mut v_l1522_v: f64) -> f64 {
        self.v_g_on = v_l1522_v;
        f64::NAN
    }
    fn f_toggleRed(&mut self, mut v_l744_v: f64) -> f64 {
        self.v_r_on = v_l744_v;
        f64::NAN
    }
}
