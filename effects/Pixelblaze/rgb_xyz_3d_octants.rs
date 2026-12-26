// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/Dtyz7dXictnHp8yAf
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 57483486f54b3942c6a6fdd8bbf3ad0aa328e9bcd8e3f81d0d62f59afe7d8276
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
    id: "pixelblaze:57483486f54b3942c6a6fdd8bbf3ad0aa328e9bcd8e3f81d0d62f59afe7d8276",
    name: "RGB-XYZ 3D Octants",
    source: "Pixelblaze",
    sha256: Some("57483486f54b3942c6a6fdd8bbf3ad0aa328e9bcd8e3f81d0d62f59afe7d8276"),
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
    v_b: f64,
    v_bright: f64,
    v_dark: f64,
    v_g: f64,
    v_r: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_b = f64::NAN;
        self.v_bright = f64::NAN;
        self.v_dark = f64::NAN;
        self.v_g = f64::NAN;
        self.v_r = f64::NAN;
        self.v_bright = 1.0;
        self.v_dark = 0.0;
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
            let arg_1: f64 = x;
            let arg_2: f64 = y;
            let arg_3: f64 = z;
            self.f_render3D(arg_0, arg_1, arg_2, arg_3)
        });
    }
}
impl Kernel {
    fn f_render3D(
        &mut self,
        mut v_l1406_index: f64,
        mut v_l1406_x: f64,
        mut v_l1406_y: f64,
        mut v_l1406_z: f64,
    ) -> f64 {
        self.v_r = self.v_dark;
        self.v_g = self.v_dark;
        self.v_b = self.v_dark;
        if pb::truth((if (v_l1406_x) > (0.5) { 1.0 } else { 0.0 })) {
            self.v_r = self.v_bright;
        }
        if pb::truth((if (v_l1406_y) > (0.5) { 1.0 } else { 0.0 })) {
            self.v_g = self.v_bright;
        }
        if pb::truth((if (v_l1406_z) > (0.5) { 1.0 } else { 0.0 })) {
            self.v_b = self.v_bright;
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_r, self.v_g, self.v_b);
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
