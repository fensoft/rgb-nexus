// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/CFkpPy9cxyAQjtzuN
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 0a0aedf3abe4141e34f377caef9fc8c1c6b5259d4620da91b2c58487f46a2795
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
    id: "pixelblaze:0a0aedf3abe4141e34f377caef9fc8c1c6b5259d4620da91b2c58487f46a2795",
    name: "All Lasers Fire",
    source: "Pixelblaze",
    sha256: Some("0a0aedf3abe4141e34f377caef9fc8c1c6b5259d4620da91b2c58487f46a2795"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Speed", "number", 0, 100, 50),
        Parameter::new("pb1", "Blast Scale", "number", 0, 100, 50),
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
    v_blastScale: f64,
    v_colorSpacing: f64,
    v_dHyp: f64,
    v_dT: f64,
    v_speed: f64,
    v_time2: f64,
    v_timebase: f64,
    v_wb: f64,
    v_wg: f64,
    v_wr: f64,
    v_xdim: f64,
    v_z: f64,
    v_zap: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_blastScale = f64::NAN;
        self.v_colorSpacing = f64::NAN;
        self.v_dHyp = f64::NAN;
        self.v_dT = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_time2 = f64::NAN;
        self.v_timebase = f64::NAN;
        self.v_wb = f64::NAN;
        self.v_wg = f64::NAN;
        self.v_wr = f64::NAN;
        self.v_xdim = f64::NAN;
        self.v_z = f64::NAN;
        self.v_zap = f64::NAN;
        self.v_blastScale = 5.0;
        self.v_speed = 0.3;
        self.v_colorSpacing = 0.0002;
        self.v_dHyp = hypot(self.v_colorSpacing, self.v_colorSpacing);
        self.v_dT = 0.04;
        self.v_xdim = ((f64::sqrt(132.0)) * (4.0));
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderBlastScale(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l963_delta: f64) -> f64 {
        self.v_timebase = ({
            let (__arg0,) = (self.v_speed,);
            self.pb.time(__arg0)
        });
        self.v_time2 = ((self.v_timebase) * (TAU));
        self.v_zap = (((1.0) - (self.v_timebase)) * (0.03));
        self.v_wr = ((self.v_blastScale) + (wave(self.v_timebase)));
        self.v_wg = ((self.v_blastScale) + (wave(((self.v_timebase) + (self.v_dT)))));
        self.v_wb =
            ((self.v_blastScale) + (wave((((self.v_timebase) + (self.v_dT)) + (self.v_dT)))));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l2106_index: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l2106_index;
            let arg_1: f64 = ((v_l2106_index) / (self.v_xdim));
            self.f_render2D(arg_0, arg_1, 0.0)
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l1192_index: f64,
        mut v_l1192_x: f64,
        mut v_l1192_y: f64,
    ) -> f64 {
        let mut v_l1192_b: f64 = f64::NAN;
        let mut v_l1192_g: f64 = f64::NAN;
        let mut v_l1192_len: f64 = f64::NAN;
        let mut v_l1192_px: f64 = f64::NAN;
        let mut v_l1192_py: f64 = f64::NAN;
        let mut v_l1192_r: f64 = f64::NAN;
        let mut v_l1192_tmp: f64 = f64::NAN;
        let mut v_l1192_u: f64 = f64::NAN;
        let mut v_l1192_v: f64 = f64::NAN;
        v_l1192_y = ((1.0) - (v_l1192_y));
        v_l1192_len = hypot(v_l1192_x, v_l1192_y);
        v_l1192_px = v_l1192_x;
        v_l1192_py = v_l1192_y;
        self.v_z = self.v_time2;
        v_l1192_tmp = (((v_l1192_len) * (self.v_wr))
            * (f64::tan((((v_l1192_len) * (self.v_zap)) - (self.v_z)))));
        v_l1192_r = (((0.075)
            / (hypot(
                ((pb::modulo(((v_l1192_px) / (v_l1192_tmp)), 1.0)) - (0.55)),
                ((pb::modulo(((v_l1192_py) / (v_l1192_tmp)), 1.0)) - (0.55)),
            )))
            / (v_l1192_len));
        v_l1192_r = (((v_l1192_r) * (v_l1192_r)) * (v_l1192_r));
        v_l1192_px = ((v_l1192_px) - (self.v_colorSpacing));
        v_l1192_py = ((v_l1192_py) - (self.v_colorSpacing));
        v_l1192_len = ((v_l1192_len) - (self.v_dHyp));
        self.v_z = ((self.v_z) + (self.v_dT));
        v_l1192_tmp = (((v_l1192_len) * (self.v_wg))
            * (f64::tan((((v_l1192_len) * (self.v_zap)) - (self.v_z)))));
        v_l1192_g = (((0.075)
            / (hypot(
                ((pb::modulo(((v_l1192_px) / (v_l1192_tmp)), 1.0)) - (0.55)),
                ((pb::modulo(((v_l1192_py) / (v_l1192_tmp)), 1.0)) - (0.55)),
            )))
            / (v_l1192_len));
        v_l1192_g = (((v_l1192_g) * (v_l1192_g)) * (v_l1192_g));
        v_l1192_px = ((v_l1192_px) - (self.v_colorSpacing));
        v_l1192_py = ((v_l1192_py) - (self.v_colorSpacing));
        v_l1192_len = ((v_l1192_len) - (self.v_dHyp));
        self.v_z = ((self.v_z) + (self.v_dT));
        v_l1192_tmp = (((v_l1192_len) * (self.v_wb))
            * (f64::tan((((v_l1192_len) * (self.v_zap)) - (self.v_z)))));
        v_l1192_b = (((0.075)
            / (hypot(
                ((pb::modulo(((v_l1192_px) / (v_l1192_tmp)), 1.0)) - (0.55)),
                ((pb::modulo(((v_l1192_py) / (v_l1192_tmp)), 1.0)) - (0.55)),
            )))
            / (v_l1192_len));
        v_l1192_b = (((v_l1192_b) * (v_l1192_b)) * (v_l1192_b));
        let _ = ({
            self.pb.rgb(v_l1192_r, v_l1192_g, v_l1192_b);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderBlastScale(&mut self, mut v_l905_v: f64) -> f64 {
        self.v_blastScale = ((0.1) + ((10.0) * (v_l905_v)));
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l838_v: f64) -> f64 {
        v_l838_v = ((1.0) - (v_l838_v));
        self.v_speed = ((0.0001) + (((v_l838_v) * (v_l838_v)) * (v_l838_v)));
        f64::NAN
    }
}
