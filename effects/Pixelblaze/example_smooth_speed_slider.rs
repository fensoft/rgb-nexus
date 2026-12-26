// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/wixQKX4HfCFzT85Bu
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 0d5394d25ec5a68920524db1fdb8f2a2a86d04714525857fdb0026d9ade57436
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
    id: "pixelblaze:0d5394d25ec5a68920524db1fdb8f2a2a86d04714525857fdb0026d9ade57436",
    name: "Example: Smooth Speed Slider",
    source: "Pixelblaze",
    sha256: Some("48bf17084fa7939ecfa009c955e556c1813fccd414c2b3f3085878a9e05b29ae"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Speed", "number", 0, 100, 50),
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
    v_livecount: f64,
    v_s: f64,
    v_secondcolor: f64,
    v_speed: f64,
    v_speedRange: f64,
    v_t1: f64,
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
        self.v_h = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_s = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_speedRange = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_speedRange = ((1.0) / (1000.0));
        self.v_speed = self.v_speedRange;
        self.v_t1 = 0.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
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
    fn f_beforeRender(&mut self, mut v_l625_delta: f64) -> f64 {
        self.v_t1 = (((self.v_t1) + ((v_l625_delta) * (self.v_speed))) % (1.0));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l771_index: f64) -> f64 {
        self.v_h = ((self.v_t1) + ((v_l771_index) / (132.0)));
        self.v_s = 1.0;
        self.v_v = 1.0;
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l493_s: f64) -> f64 {
        self.v_speed = (((v_l493_s) * (v_l493_s)) * (self.v_speedRange));
        f64::NAN
    }
}
