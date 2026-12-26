// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/u4Le9smNwsS8dCSAt
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 4ab67ef0f5f2d8b7b9ed58fb74ec5154b3c15f8a00f898802538fc8621354a96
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
    id: "pixelblaze:4ab67ef0f5f2d8b7b9ed58fb74ec5154b3c15f8a00f898802538fc8621354a96",
    name: "plasma 3D",
    source: "Pixelblaze",
    sha256: Some("4ab67ef0f5f2d8b7b9ed58fb74ec5154b3c15f8a00f898802538fc8621354a96"),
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
    v_r1: f64,
    v_r2: f64,
    v_r3: f64,
    v_s: f64,
    v_t1: f64,
    v_v: f64,
    v_v2: f64,
    v_v3: f64,
    v_xc: f64,
    v_yc: f64,
    v_zc: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_r1 = f64::NAN;
        self.v_r2 = f64::NAN;
        self.v_r3 = f64::NAN;
        self.v_s = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_v2 = f64::NAN;
        self.v_v3 = f64::NAN;
        self.v_xc = f64::NAN;
        self.v_yc = f64::NAN;
        self.v_zc = f64::NAN;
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
        self.v_r1 = f64::sin(((self.pb.time(0.1)) * (TAU)));
        self.v_r2 = f64::sin(((self.pb.time(0.05)) * (TAU)));
        self.v_r3 = f64::sin(((self.pb.time(0.07)) * (TAU)));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l127_index: f64) -> f64 {
        self.v_v =
            pb::triangle(((((2.0) * (wave(self.v_t1))) + ((v_l127_index) / (132.0))) % (1.0)));
        self.v_v = (((((self.v_v) * (self.v_v)) * (self.v_v)) * (self.v_v)) * (self.v_v));
        self.v_s = (if (self.v_v) < (0.9) { 1.0 } else { 0.0 });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_t1, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l249_index: f64, mut v_l249_x: f64, mut v_l249_y: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l249_index;
            let arg_1: f64 = v_l249_x;
            let arg_2: f64 = v_l249_y;
            self.f_render3D(arg_0, arg_1, arg_2, 0.0)
        });
        f64::NAN
    }
    fn f_render3D(
        &mut self,
        mut v_l312_index: f64,
        mut v_l312_x: f64,
        mut v_l312_y: f64,
        mut v_l312_z: f64,
    ) -> f64 {
        self.v_v = wave(
            (((((wave(self.v_t1)) + ((v_l312_x) * (self.v_r1))) + ((v_l312_y) * (self.v_r2)))
                + ((v_l312_z) * (self.v_r3)))
                % (1.0)),
        );
        self.v_v2 =
            pb::triangle((((((self.v_t1) * (5.0)) + (v_l312_y)) + (v_l312_z)) + (v_l312_x)));
        self.v_xc = ((((v_l312_x) - (0.5)) * (3.0)) + (self.v_r1));
        self.v_yc = ((((v_l312_y) - (0.5)) * (3.0)) + (self.v_r2));
        self.v_zc = ((((v_l312_z) - (0.5)) * (3.0)) + (self.v_r3));
        self.v_v3 = wave(f64::sqrt(
            ((((self.v_xc) * (self.v_xc)) + ((self.v_yc) * (self.v_yc)))
                + ((self.v_zc) * (self.v_zc))),
        ));
        self.v_v = ((((self.v_v) + (self.v_v2)) + (self.v_v3)) / (3.0));
        self.v_v = (((self.v_v) * (self.v_v)) * (self.v_v));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                (((self.v_v) / (5.0)) + ((wave(self.v_t1)) / (3.0))),
                1.0,
                self.v_v,
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
