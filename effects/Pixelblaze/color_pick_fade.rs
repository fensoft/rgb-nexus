// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/PtdJSnDyxy9nWejeM
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: bfe89721bf367eee791853b242fd4ccc0fbbc6e256fed3c72e5a6bb06ffcd46c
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
    id: "pixelblaze:bfe89721bf367eee791853b242fd4ccc0fbbc6e256fed3c72e5a6bb06ffcd46c",
    name: "Color Pick Fade",
    source: "Pixelblaze",
    sha256: Some("bfe89721bf367eee791853b242fd4ccc0fbbc6e256fed3c72e5a6bb06ffcd46c"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Hue", "number", 0, 100, 50),
        Parameter::new("pb1", "Sat", "number", 0, 100, 50),
        Parameter::new("pb2", "Speed", "number", 0, 100, 50),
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
    v_h: f64,
    v_hue: f64,
    v_s: f64,
    v_sat: f64,
    v_spd: f64,
    v_t3: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_h = f64::NAN;
        self.v_hue = f64::NAN;
        self.v_s = f64::NAN;
        self.v_sat = f64::NAN;
        self.v_spd = f64::NAN;
        self.v_t3 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_hue = 0.03;
        self.v_sat = 1.0;
        self.v_spd = 0.2;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderHue(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderSat(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderSpeed(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l1_delta: f64) -> f64 {
        self.v_t3 = ({
            let (__arg0,) = (self.v_spd,);
            self.pb.time(__arg0)
        });
        f64::NAN
    }
    fn f_render(&mut self, mut v_l206_index: f64) -> f64 {
        self.v_h = 0.03;
        self.v_s = 0.98;
        self.v_v = pb::triangle((((self.v_t3) + (((v_l206_index) / (132.0)) * (4.0))) % (1.0)));
        self.v_v = (((((self.v_v) * (self.v_v)) * (self.v_v)) * (self.v_v)) * (0.5));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_hue, self.v_sat, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderHue(&mut self, mut v_l93_h: f64) -> f64 {
        self.v_hue = v_l93_h;
        f64::NAN
    }
    fn f_sliderSat(&mut self, mut v_l130_s: f64) -> f64 {
        self.v_sat = v_l130_s;
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l167_z: f64) -> f64 {
        self.v_spd = v_l167_z;
        f64::NAN
    }
}
