// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/BLoNqhSoqdumsvibM
// Git author: zranger1
// Git repository: https://github.com/zranger1/PixelblazePatterns
// Git commit: 837c8818ef09ef8080c0f9705a17c7880581dd90
// Source: https://github.com/zranger1/PixelblazePatterns/blob/837c8818ef09ef8080c0f9705a17c7880581dd90/spinwheel2d.js
// Source SHA-256: 8402a3e977420076f97d82ea51cf2e3ab34655582d08c91c16584ed7d1ceae02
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
    id: "pixelblaze:8402a3e977420076f97d82ea51cf2e3ab34655582d08c91c16584ed7d1ceae02",
    name: "Spinwheel 2D",
    source: "Pixelblaze",
    sha256: Some("8402a3e977420076f97d82ea51cf2e3ab34655582d08c91c16584ed7d1ceae02"),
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
    v_speed: f64,
    v_t1: f64,
    v_t2: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_speed = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_speed = 6.0;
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
    fn f_beforeRender(&mut self, mut v_l233_delta: f64) -> f64 {
        self.v_t1 = ((self.pb.time(0.2)) * ((-(PI)) * (wave(self.pb.time(0.1)))));
        self.v_t2 = ((wave(self.pb.time(0.2))) * (self.v_speed));
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l341_index: f64, mut v_l341_x: f64, mut v_l341_y: f64) -> f64 {
        let mut v_l341_arX: f64 = f64::NAN;
        let mut v_l341_arY: f64 = f64::NAN;
        let mut v_l341_h: f64 = f64::NAN;
        let mut v_l341_phi: f64 = f64::NAN;
        v_l341_x = ((v_l341_x) - (0.5));
        v_l341_y = ((v_l341_y) - (0.5));
        v_l341_arX = ((atan2(v_l341_x, v_l341_y)) + ((self.v_t1) * (30.0)));
        v_l341_arY = ((hypot(v_l341_x, v_l341_y)) + (self.v_t2));
        v_l341_phi = ((f64::floor(v_l341_arY)) / (TAU));
        v_l341_phi = ((v_l341_phi) + ((if (v_l341_phi) == (0.0) { 1.0 } else { 0.0 }) * (0.618)));
        v_l341_arX = pb::frac(v_l341_arX);
        v_l341_arY = pb::frac(v_l341_arY);
        v_l341_h = ((((0.1) / (((v_l341_arX) * (v_l341_arX)) + ((v_l341_arY) * (v_l341_arY))))
            * (0.1))
            * (v_l341_phi));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                (((self.v_t1) + ((v_l341_x) * (v_l341_y))) + (v_l341_h)),
                ((1.0) - (v_l341_h)),
                v_l341_h,
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
