// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/dvm3pc4JxfBqXyzhy
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 472a0b5e44a8ad656ea15594bbcda7dd311ab0bfc4969b0c1716f684afbbb79c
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
    id: "pixelblaze:472a0b5e44a8ad656ea15594bbcda7dd311ab0bfc4969b0c1716f684afbbb79c",
    name: "Map - Concentric",
    source: "Pixelblaze",
    sha256: Some("472a0b5e44a8ad656ea15594bbcda7dd311ab0bfc4969b0c1716f684afbbb79c"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Radius", "number", 0, 100, 50),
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
    v_radius: f64,
    v_s: f64,
    v_t1: f64,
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
        self.v_radius = f64::NAN;
        self.v_s = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_v = f64::NAN;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderRadius(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l0_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(0.1);
        f64::NAN
    }
    fn f_render(&mut self, mut v_l101_index: f64) -> f64 {
        self.v_h = ((self.v_t1) + ((v_l101_index) / (132.0)));
        self.v_s = 1.0;
        self.v_v = 1.0;
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l190_index: f64, mut v_l190_x: f64, mut v_l190_y: f64) -> f64 {
        if pb::truth(
            (if ((((v_l190_x) - (0.5)) * ((v_l190_x) - (0.5)))
                + (((v_l190_y) - (0.5)) * ((v_l190_y) - (0.5))))
                < ((self.v_radius) * (self.v_radius))
            {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (self.v_t1, 1.0, 0.3);
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        } else {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (((self.v_t1) + (0.4)), 1.0, 0.7);
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        }
        f64::NAN
    }
    fn f_sliderRadius(&mut self, mut v_l51__r: f64) -> f64 {
        self.v_radius = ((v_l51__r) * (0.4));
        f64::NAN
    }
}
