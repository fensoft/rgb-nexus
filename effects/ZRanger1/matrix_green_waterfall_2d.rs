// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/7M63KwCJafiLoMWFQ
// Git author: zranger1
// Git repository: https://github.com/zranger1/PixelblazePatterns
// Git commit: 6592eeaf4e4d9e269b7cd570bc64d9a6fe731cfd
// Source: https://github.com/zranger1/PixelblazePatterns/blob/6592eeaf4e4d9e269b7cd570bc64d9a6fe731cfd/2D_and_3D/matrixgreenwaterfall2d.js
// Source SHA-256: 277a8265ab6e30594d0820b4a2862c7abce820e494fb58c245b2115822a9870d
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
    id: "pixelblaze:277a8265ab6e30594d0820b4a2862c7abce820e494fb58c245b2115822a9870d",
    name: "Matrix Green Waterfall 2D",
    source: "Pixelblaze",
    sha256: Some("277a8265ab6e30594d0820b4a2862c7abce820e494fb58c245b2115822a9870d"),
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
    v_hue: f64,
    v_speed: f64,
    v_t1: f64,
    v_w: f64,
    v_waveBase: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_hue = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_w = f64::NAN;
        self.v_waveBase = f64::NAN;
        self.v_speed = 20.0;
        self.v_hue = 0.3333;
        self.v_waveBase = ((f64::sqrt(132.0)) / (2.0));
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
            let arg_1: f64 = x;
            let arg_2: f64 = y;
            self.f_render2D(arg_0, arg_1, arg_2)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l735_delta: f64) -> f64 {
        self.v_t1 = ((self.v_speed) * ((self.pb.time(0.25)) + (0.02)));
        self.v_w = ((self.v_waveBase) + ((0.5) * (self.pb.time(0.3))));
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l832_index: f64, mut v_l832_x: f64, mut v_l832_y: f64) -> f64 {
        let mut v_l832_v: f64 = f64::NAN;
        v_l832_v = pb::modulo(((v_l832_y) - (self.v_t1)), wave(((v_l832_x) * (self.v_w))));
        v_l832_v = ((v_l832_v) * (v_l832_v));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                self.v_hue,
                ((1.0) - ((if (v_l832_v) > (0.8) { 1.0 } else { 0.0 }) / (12.0))),
                v_l832_v,
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l681_v: f64) -> f64 {
        self.v_speed = f64::floor(((50.0) * (v_l681_v)));
        f64::NAN
    }
}
