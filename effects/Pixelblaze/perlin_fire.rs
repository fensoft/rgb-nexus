// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/nqTQrm9MMG5Ge3WSg
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: d6de4e767a8cdad8280524c5e11ed4832e0f3da151f126d0369c71985f0e6347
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
    id: "pixelblaze:d6de4e767a8cdad8280524c5e11ed4832e0f3da151f126d0369c71985f0e6347",
    name: "Perlin fire",
    source: "Pixelblaze",
    sha256: Some("a777a187016f10730793832906d4c71a04b13b7d3f3a895f8b084fb3db3ed761"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Mode", "number", 0, 100, 50),
        Parameter::new("pb1", "Scale", "number", 0, 100, 50),
        Parameter::new("pb2", "Rising Speed", "number", 0, 100, 50),
        Parameter::new("pb3", "Morph Speed", "number", 0, 100, 50),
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
    v_fireScale: f64,
    v_livecount: f64,
    v_mode: f64,
    v_modeFn: f64,
    v_modes: Buffer,
    v_morphSpeed: f64,
    v_morphTime: f64,
    v_rgbGradient: Buffer,
    v_risingSpeed: f64,
    v_secondcolor: f64,
    v_timer: f64,
    v_v: f64,
    v_yTime: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_fireScale = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_mode = f64::NAN;
        self.v_modeFn = f64::NAN;
        self.v_morphSpeed = f64::NAN;
        self.v_morphTime = f64::NAN;
        self.v_risingSpeed = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_yTime = f64::NAN;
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
        ({
            self.v_modes = Buffer::from_vec(vec![0.0, 1.0, 2.0, 3.0]);
            0.0
        });
        self.v_mode = 1.0;
        self.v_fireScale = 3.0;
        self.v_risingSpeed = 1.0;
        self.v_morphSpeed = 1.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderMode(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderScale(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderRisingSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderMorphSpeed(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l1218_delta: f64) -> f64 {
        self.v_morphTime = (({
            let (__arg0,) = (((6.0) * (self.v_morphSpeed)),);
            self.pb.time(__arg0)
        }) * (256.0));
        self.v_yTime = (({
            let (__arg0,) = (((1.3) * (self.v_risingSpeed)),);
            self.pb.time(__arg0)
        }) * (256.0));
        self.v_modeFn = (self.v_modes.clone()).get(self.v_mode);
        let _ = ({
            self.pb.reset_transform();
            f64::NAN
        });
        let _ = ({
            self.pb.translate((-(0.5)), 0.0);
            f64::NAN
        });
        let _ = ({
            let (__arg0, __arg1) = (self.v_fireScale, self.v_fireScale);
            self.pb.scale(__arg0, __arg1);
            f64::NAN
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l1692_index: f64,
        mut v_l1692_x: f64,
        mut v_l1692_y: f64,
    ) -> f64 {
        self.v_v = (match (self.v_modeFn) as usize {
            0 => {
                ({
                    let arg_0: f64 = v_l1692_x;
                    let arg_1: f64 = ((v_l1692_y) + (self.v_yTime));
                    let arg_2: f64 = self.v_morphTime;
                    self.f_table_modes_0(arg_0, arg_1, arg_2)
                })
            }
            1 => {
                ({
                    let arg_0: f64 = v_l1692_x;
                    let arg_1: f64 = ((v_l1692_y) + (self.v_yTime));
                    let arg_2: f64 = self.v_morphTime;
                    self.f_table_modes_1(arg_0, arg_1, arg_2)
                })
            }
            2 => {
                ({
                    let arg_0: f64 = v_l1692_x;
                    let arg_1: f64 = ((v_l1692_y) + (self.v_yTime));
                    let arg_2: f64 = self.v_morphTime;
                    self.f_table_modes_2(arg_0, arg_1, arg_2)
                })
            }
            3 => {
                ({
                    let arg_0: f64 = v_l1692_x;
                    let arg_1: f64 = ((v_l1692_y) + (self.v_yTime));
                    let arg_2: f64 = self.v_morphTime;
                    self.f_table_modes_3(arg_0, arg_1, arg_2)
                })
            }
            _ => f64::NAN,
        });
        self.v_v = (((self.v_v) * (2.0))
            * ((1.0) - (f64::abs((((v_l1692_x) / (self.v_fireScale)) * (1.8))))));
        self.v_v = (((self.v_v) * (v_l1692_y)) / (self.v_fireScale));
        self.v_v = min(self.v_v, 1.0);
        let _ = ({
            let (__arg0, __arg1) = (self.v_v, self.v_v);
            self.pb.paint(__arg0, __arg1);
            f64::NAN
        });
        f64::NAN
    }
    fn f_showNumberMode(&mut self) -> f64 {
        return ((self.v_mode) + (1.0));
        f64::NAN
    }
    fn f_sliderMode(&mut self, mut v_l903_v: f64) -> f64 {
        self.v_mode = pb::round(((v_l903_v) * (((self.v_modes.clone()).length()) - (1.0))));
        f64::NAN
    }
    fn f_sliderMorphSpeed(&mut self, mut v_l1143_v: f64) -> f64 {
        v_l1143_v = ((1.0) - (v_l1143_v));
        self.v_morphSpeed = ((0.2) + (((v_l1143_v) * (v_l1143_v)) * (5.0)));
        f64::NAN
    }
    fn f_sliderRisingSpeed(&mut self, mut v_l1067_v: f64) -> f64 {
        v_l1067_v = ((1.0) - (v_l1067_v));
        self.v_risingSpeed = ((0.2) + (((v_l1067_v) * (v_l1067_v)) * (5.0)));
        f64::NAN
    }
    fn f_sliderScale(&mut self, mut v_l1015_v: f64) -> f64 {
        self.v_fireScale = ((1.0) + ((v_l1015_v) * (10.0)));
        f64::NAN
    }
    fn f_table_modes_0(&mut self, mut v_l544_x: f64, mut v_l544_y: f64, mut v_l544_z: f64) -> f64 {
        ((({
            let (__arg0, __arg1, __arg2, __arg3) = (v_l544_x, v_l544_y, v_l544_z, 0.0);
            self.pb.perlin(__arg0, __arg1, __arg2)
        }) + (1.0))
            / (2.0))
    }
    fn f_table_modes_1(&mut self, mut v_l652_x: f64, mut v_l652_y: f64, mut v_l652_z: f64) -> f64 {
        self.pb
            .perlin_ridge(v_l652_x, v_l652_y, v_l652_z, 2.0, 0.5, 1.1, 3.0)
    }
    fn f_table_modes_2(&mut self, mut v_l702_x: f64, mut v_l702_y: f64, mut v_l702_z: f64) -> f64 {
        (((self
            .pb
            .perlin_fbm(v_l702_x, v_l702_y, v_l702_z, 2.0, 0.5, 3.0))
            + (1.0))
            / (2.0))
    }
    fn f_table_modes_3(&mut self, mut v_l792_x: f64, mut v_l792_y: f64, mut v_l792_z: f64) -> f64 {
        self.pb
            .perlin_turbulence(v_l792_x, v_l792_y, v_l792_z, 2.0, 0.5, 3.0)
    }
}
