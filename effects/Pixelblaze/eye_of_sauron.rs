// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/rYGzPKSFYTpESDKzu
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 3782a85260348486268a43848aec10da5a1217e00de6e8c064127dbc3ade7020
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
    id: "pixelblaze:3782a85260348486268a43848aec10da5a1217e00de6e8c064127dbc3ade7020",
    name: "Eye of Sauron",
    source: "Pixelblaze",
    sha256: Some("203d70d9691a9e3ba77e7b7641362be441a44dc6def1bfb1bb9ab3a3efdb567c"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Angular Density", "number", 0, 100, 50),
        Parameter::new("pb1", "Radial Density", "number", 0, 100, 50),
        Parameter::new("pb2", "Dialation", "number", 0, 100, 50),
        Parameter::new("pb3", "Slitness", "number", 0, 100, 50),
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
    v_a: f64,
    v_aDensity: f64,
    v_dilation: f64,
    v_livecount: f64,
    v_morphTime: f64,
    v_r: f64,
    v_r2: f64,
    v_rDensity: f64,
    v_rTime: f64,
    v_rgbGradient: Buffer,
    v_s: f64,
    v_secondcolor: f64,
    v_slitness: f64,
    v_timer: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_a = f64::NAN;
        self.v_aDensity = f64::NAN;
        self.v_dilation = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_morphTime = f64::NAN;
        self.v_r = f64::NAN;
        self.v_r2 = f64::NAN;
        self.v_rDensity = f64::NAN;
        self.v_rTime = f64::NAN;
        self.v_s = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_slitness = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_rgbGradient = Buffer::from_vec(vec![
            0.0, 0.0, 0.0, 0.0, 0.2, 1.0, 0.0, 0.0, 0.8, 1.0, 1.0, 0.0, 1.0, 1.0, 1.0, 1.0,
        ]);
        let _ = ({
            self.palette = Some(self.v_rgbGradient.clone());
            f64::NAN
        });
        self.v_aDensity = 7.0;
        self.v_rDensity = 1.0;
        self.v_dilation = 1.1;
        self.v_slitness = 4.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderAngularDensity(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderRadialDensity(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderDialation(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderSlitness(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l512_delta: f64) -> f64 {
        self.v_morphTime = ((self.pb.time(7.0)) * (256.0));
        self.v_rTime = ((self.pb.time(3.0)) * (256.0));
        let _ = ({
            self.pb.reset_transform();
            f64::NAN
        });
        self.v_s = 3.0;
        let _ = ({
            self.pb.translate((-(0.5)), (-(0.5)));
            f64::NAN
        });
        let _ = ({
            let (__arg0, __arg1) = (self.v_s, ((self.v_s) * (1.4)));
            self.pb.scale(__arg0, __arg1);
            f64::NAN
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_aDensity, 0.0, 0.0);
            self.pb.set_perlin_wrap(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l950_index: f64, mut v_l950_x: f64, mut v_l950_y: f64) -> f64 {
        self.v_r = hypot(v_l950_x, v_l950_y);
        self.v_a = (((atan2(v_l950_y, v_l950_x)) + (PI)) / (TAU));
        self.v_v = ({
            let (__arg0, __arg1, __arg2, __arg3, __arg4, __arg5, __arg6) = (
                ((self.v_a) * (self.v_aDensity)),
                (((self.v_r) * (self.v_rDensity)) - (self.v_rTime)),
                self.v_morphTime,
                2.0,
                0.5,
                1.1,
                3.0,
            );
            self.pb
                .perlin_ridge(__arg0, __arg1, __arg2, __arg3, __arg4, __arg5, __arg6)
        });
        self.v_r2 = pb::clamp((((self.v_s) - (1.0)) - (self.v_r)), 0.0, 1.0);
        self.v_r2 = ((2.0) - ((self.v_r2) * (self.v_r2)));
        self.v_v = ((self.v_v) * (min(((2.0) - (self.v_r2)), 1.0)));
        self.v_v = ((self.v_v)
            - (max(
                0.0,
                ((self.v_dilation) - (hypot(((v_l950_x) * (self.v_slitness)), v_l950_y))),
            )));
        self.v_v = min(self.v_v, 1.0);
        let _ = ({
            let (__arg0, __arg1) = (self.v_v, self.v_v);
            self.pb.paint(__arg0, __arg1);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderAngularDensity(&mut self, mut v_l272_v: f64) -> f64 {
        self.v_aDensity = ((2.0) + (pb::round(((v_l272_v) * (16.0)))));
        f64::NAN
    }
    fn f_sliderDialation(&mut self, mut v_l404_v: f64) -> f64 {
        self.v_dilation = ((0.7) + (v_l404_v));
        f64::NAN
    }
    fn f_sliderRadialDensity(&mut self, mut v_l341_v: f64) -> f64 {
        self.v_rDensity = ((0.1) + ((v_l341_v) * (2.0)));
        f64::NAN
    }
    fn f_sliderSlitness(&mut self, mut v_l459_v: f64) -> f64 {
        self.v_slitness = ((1.0) + ((v_l459_v) * (4.0)));
        f64::NAN
    }
}
