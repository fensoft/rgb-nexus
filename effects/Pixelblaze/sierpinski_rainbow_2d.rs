// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/P3sWiAgjzRh3Djnjf
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 3cddc2b7caffbd9fab13cd33399e40f6f8eac6ff6858133eb2b91cff06c9c305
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
    id: "pixelblaze:3cddc2b7caffbd9fab13cd33399e40f6f8eac6ff6858133eb2b91cff06c9c305",
    name: "Sierpinski Rainbow 2D",
    source: "Pixelblaze",
    sha256: Some("3cddc2b7caffbd9fab13cd33399e40f6f8eac6ff6858133eb2b91cff06c9c305"),
    audio: false,
    clock: false,
    parameters: &[Parameter::new(
        "hubTempo",
        "Tempo (%)",
        "number",
        1,
        300,
        100,
    )],
    create: || Box::new(Pattern::<Kernel>::new(false)),
};

#[derive(Default)]
struct Kernel {
    pb: pb::Runtime,
    palette: Option<Buffer>,
    clock: [f64; 4],
    fuel: u32,
    depth: u8,
    v_c1: f64,
    v_c2: f64,
    v_c3: f64,
    v_hl: f64,
    v_hw: f64,
    v_t1: f64,
    v_t2: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_c1 = f64::NAN;
        self.v_c2 = f64::NAN;
        self.v_c3 = f64::NAN;
        self.v_hl = f64::NAN;
        self.v_hw = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_hl = ((132.0) / (2.0));
        self.v_hw = f64::sqrt(132.0);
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
    fn f_beforeRender(&mut self, mut v_l40_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(0.1);
        self.v_t2 = self.pb.time(0.13);
        f64::NAN
    }
    fn f_render(&mut self, mut v_l109_index: f64) -> f64 {
        self.v_c1 = ((1.0) - ((f64::abs(((v_l109_index) - (self.v_hl)))) / (self.v_hl)));
        self.v_c2 = wave(self.v_c1);
        self.v_c3 = wave(((self.v_c2) + (self.v_t1)));
        self.v_v = wave(((self.v_c3) + (self.v_t1)));
        self.v_v = ((self.v_v) * (self.v_v));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (((self.v_c1) + (self.v_t2)), 1.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l251_index: f64, mut v_l251_x: f64, mut v_l251_y: f64) -> f64 {
        self.v_c1 = f64::from(pb::int(v_l251_y) & pb::int(v_l251_x));
        self.v_c2 = wave(self.v_c1);
        self.v_c3 = wave(((self.v_c2) + (self.v_t1)));
        self.v_v = wave(((self.v_c3) + (self.v_t1)));
        self.v_v = ((self.v_v) * (self.v_v));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (((self.v_c1) + (self.v_t2)), 1.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
