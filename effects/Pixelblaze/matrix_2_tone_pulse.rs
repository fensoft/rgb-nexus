// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/5PeeJNhpnTDsgvCpT
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 3721e692b4e83ca8c30a1c474cb25583057a6df33c50ed8d27a615c76145b420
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
    id: "pixelblaze:3721e692b4e83ca8c30a1c474cb25583057a6df33c50ed8d27a615c76145b420",
    name: "Matrix 2 tone pulse",
    source: "Pixelblaze",
    sha256: Some("3721e692b4e83ca8c30a1c474cb25583057a6df33c50ed8d27a615c76145b420"),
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
    v_color1: f64,
    v_fadeThroughBlack: f64,
    v_h: f64,
    v_t1: f64,
    v_t2: f64,
    v_t3: f64,
    v_v: f64,
    v_w: f64,
    v_width: f64,
    v_x: f64,
    v_y: f64,
    v_z: f64,
    v_zigzag: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_color1 = f64::NAN;
        self.v_fadeThroughBlack = f64::NAN;
        self.v_h = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_t3 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_w = f64::NAN;
        self.v_width = f64::NAN;
        self.v_x = f64::NAN;
        self.v_y = f64::NAN;
        self.v_z = f64::NAN;
        self.v_zigzag = f64::NAN;
        self.v_w = 8.0;
        self.v_zigzag = 0.0;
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
    fn f_beforeRender(&mut self, mut v_l288_delta: f64) -> f64 {
        self.v_t1 = ((self.pb.time(0.04)) * (TAU));
        self.v_t2 = ((self.pb.time(0.07)) * (TAU));
        self.v_z = ((1.0) + ((wave(self.pb.time(0.2))) * (5.0)));
        self.v_t3 = self.pb.time(0.1);
        f64::NAN
    }
    fn f_easeInSine(&mut self, mut v_l404_x: f64) -> f64 {
        return ((1.0) - (f64::cos((((v_l404_x) * (PI)) / (2.0)))));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l470_index: f64) -> f64 {
        self.v_y = ((v_l470_index) / (3.0));
        self.v_x = ((v_l470_index) % (self.v_z));
        if pb::truth(self.v_zigzag) {
            self.v_x = (if pb::truth(
                (if ((self.v_y) % (2.0)) == (0.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_x
            } else {
                (((self.v_w) - (1.0)) - (self.v_x))
            });
        }
        self.v_h = ((((1.0)
            + (f64::sin(((((self.v_x) / (self.v_w)) * (self.v_z)) + (self.v_t1)))))
            + (f64::cos(((((self.v_y) / (self.v_w)) * (self.v_z)) + (self.v_t2)))))
            * (0.5));
        self.v_h = ({
            self.v_v = ((self.v_h) % (0.999));
            self.v_v
        });
        self.v_v = (((self.v_v) * (self.v_v)) * (self.v_v));
        self.v_h = (((self.v_h) % (1.0)) + (if (self.v_h) < (0.0) { 1.0 } else { 0.0 }));
        self.v_fadeThroughBlack = pb::triangle(((2.0) * (self.v_h)));
        self.v_color1 = 0.3;
        self.v_width = 0.1;
        self.v_h = (((self.v_color1)
            + ((self.v_width) * (((4.0) * ((self.v_h) % (0.75))) - (1.0))))
            + ((if (self.v_h) >= (0.5) { 1.0 } else { 0.0 }) / (2.0)));
        let _ = (({
            let (__arg0, __arg1, __arg2) =
                (self.v_h, 1.0, ((self.v_v) * (self.v_fadeThroughBlack)));
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        }) % (self.v_color1));
        f64::NAN
    }
}
