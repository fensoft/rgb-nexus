// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/Ksyp3sf2v4L8HRZZq
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: eec5b4c724c44dfcb001014f4f19a071a980b84e6ce9269907116a5d589d996e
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
    id: "pixelblaze:eec5b4c724c44dfcb001014f4f19a071a980b84e6ce9269907116a5d589d996e",
    name: "Three Red Pixels (mathy)",
    source: "Pixelblaze",
    sha256: Some("eec5b4c724c44dfcb001014f4f19a071a980b84e6ce9269907116a5d589d996e"),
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
    v_blueHue: f64,
    v_h: f64,
    v_numRedPixels: f64,
    v_pixels: Buffer,
    v_position: f64,
    v_redHue: f64,
    v_s: f64,
    v_speed: f64,
    v_v: f64,
    v_wrapDistance: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_blueHue = f64::NAN;
        self.v_h = f64::NAN;
        self.v_numRedPixels = f64::NAN;
        self.v_position = f64::NAN;
        self.v_redHue = f64::NAN;
        self.v_s = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_v = f64::NAN;
        self.v_wrapDistance = f64::NAN;
        self.v_pixels = Buffer::zeros(132.0);
        self.v_position = 0.0;
        self.v_speed = 10.0;
        self.v_blueHue = ((2.0) / (3.0));
        self.v_redHue = ((0.0) / (3.0));
        self.v_numRedPixels = 3.0;
        self.v_wrapDistance = f64::floor(((132.0) / (self.v_numRedPixels)));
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
    fn f_beforeRender(&mut self, mut v_l394_delta: f64) -> f64 {
        self.v_position = ((self.v_position) + (((self.v_speed) * (v_l394_delta)) / (1000.0)));
        self.v_position = ((self.v_position) % (132.0));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l946_index: f64) -> f64 {
        if pb::truth(
            (if (f64::floor(
                ((((132.0) + (v_l946_index)) - (self.v_position)) % (self.v_wrapDistance)),
            )) == (0.0)
            {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_h = self.v_redHue;
        } else {
            self.v_h = self.v_blueHue;
        }
        self.v_s = 1.0;
        self.v_v = 1.0;
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
