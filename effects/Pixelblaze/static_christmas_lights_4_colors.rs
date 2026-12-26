// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/RGZGNin9LF6e9ByDB
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 21b6477742d8beed7f44d206e90921b4ab5fc46bbede9aa25f02efe5440a37d2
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
    id: "pixelblaze:21b6477742d8beed7f44d206e90921b4ab5fc46bbede9aa25f02efe5440a37d2",
    name: "Static Christmas Lights - 4 Colors",
    source: "Pixelblaze",
    sha256: Some("21b6477742d8beed7f44d206e90921b4ab5fc46bbede9aa25f02efe5440a37d2"),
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
    v_color: f64,
    v_color1: f64,
    v_color2: f64,
    v_color3: f64,
    v_color4: f64,
    v_pixels: f64,
    v_s: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_color = f64::NAN;
        self.v_color1 = f64::NAN;
        self.v_color2 = f64::NAN;
        self.v_color3 = f64::NAN;
        self.v_color4 = f64::NAN;
        self.v_pixels = f64::NAN;
        self.v_s = f64::NAN;
        self.v_v = f64::NAN;
        self.v_color1 = 0.0;
        self.v_color2 = 0.333;
        self.v_color3 = 0.667;
        self.v_color4 = 0.167;
        self.v_s = 1.0;
        self.v_v = 1.0;
        self.v_pixels = 1.0;
    }
    fn advance(&mut self, dt: f64, ctx: &Context, clock: [f64; 4]) {
        self.fuel = 1000000;
        self.clock = clock;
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
    fn f_render(&mut self, mut v_l244_index: f64) -> f64 {
        if pb::truth(
            (if (((v_l244_index) / (self.v_pixels)) % (4.0)) < (1.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_color = self.v_color1;
        } else {
            if pb::truth(
                (if (((v_l244_index) / (self.v_pixels)) % (4.0)) < (2.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_color = self.v_color2;
            } else {
                if pb::truth(
                    (if (((v_l244_index) / (self.v_pixels)) % (4.0)) < (3.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    self.v_color = self.v_color3;
                } else {
                    self.v_color = self.v_color4;
                }
            }
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_color, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
