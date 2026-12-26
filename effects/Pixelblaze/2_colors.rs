// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/XSK4WeAxNKutchHro
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: f0cd2ef0966627bc030ab30cfb7a0c539b458da5953452c6c37ac3a68807be31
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
    id: "pixelblaze:f0cd2ef0966627bc030ab30cfb7a0c539b458da5953452c6c37ac3a68807be31",
    name: "2 Colors",
    source: "Pixelblaze",
    sha256: Some("f0cd2ef0966627bc030ab30cfb7a0c539b458da5953452c6c37ac3a68807be31"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Spacing", "number", 0, 100, 50),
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
    v_colors: Buffer,
    v_i: f64,
    v_spacing: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_i = f64::NAN;
        self.v_spacing = f64::NAN;
        self.v_colors = Buffer::zeros(9.0);
        let _ = ({
            let buf = self.v_colors.clone();
            let key = 1.0;
            let val = ((0.0) / (2.0));
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_colors.clone();
            let key = 2.0;
            let val = ((1.0) / (2.0));
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_colors.clone();
            let key = 1.0;
            let val = (self.v_colors.clone()).set(1.0, 1.0);
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_colors.clone();
            let key = 2.0;
            let val = (self.v_colors.clone()).set(2.0, 1.0);
            buf.set(key, val)
        });
        self.v_spacing = 3.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSpacing(arg_0)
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
    fn f_hsvPickerColor_1(
        &mut self,
        mut v_l186_h: f64,
        mut v_l186_s: f64,
        mut v_l186_v: f64,
    ) -> f64 {
        let _ = ({
            let buf = self.v_colors.clone();
            let key = 0.0;
            let val = v_l186_h;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_colors.clone();
            let key = 1.0;
            let val = v_l186_s;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_colors.clone();
            let key = 2.0;
            let val = v_l186_v;
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_hsvPickerColor_2(
        &mut self,
        mut v_l272_h: f64,
        mut v_l272_s: f64,
        mut v_l272_v: f64,
    ) -> f64 {
        let _ = ({
            let buf = self.v_colors.clone();
            let key = 3.0;
            let val = v_l272_h;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_colors.clone();
            let key = 4.0;
            let val = v_l272_s;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_colors.clone();
            let key = 5.0;
            let val = v_l272_v;
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_render(&mut self, mut v_l359_index: f64) -> f64 {
        self.v_i = (((f64::floor(((v_l359_index) / (self.v_spacing)))) % (2.0)) * (3.0));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                (self.v_colors.clone()).get(((0.0) + (self.v_i))),
                (self.v_colors.clone()).get(((1.0) + (self.v_i))),
                (self.v_colors.clone()).get(((2.0) + (self.v_i))),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderSpacing(&mut self, mut v_l125_v: f64) -> f64 {
        self.v_spacing = f64::ceil((((v_l125_v) * (15.0)) + (0.001)));
        f64::NAN
    }
}
