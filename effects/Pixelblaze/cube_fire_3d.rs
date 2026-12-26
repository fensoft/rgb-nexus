// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/RXTXgjsj2usgsHApe
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 4583ffacae31d1bdea6989002ed9110cf402de190e1921ea4b002fc6429d0d05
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
    id: "pixelblaze:4583ffacae31d1bdea6989002ed9110cf402de190e1921ea4b002fc6429d0d05",
    name: "cube fire 3D",
    source: "Pixelblaze",
    sha256: Some("e4831b0faa7fe18f80aa1bc6c8af8079345fa0ccc1cf25a716094c58089759b5"),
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
    v_h: f64,
    v_s: f64,
    v_scale: f64,
    v_speed: f64,
    v_t1: f64,
    v_t2: f64,
    v_t3: f64,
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
        self.v_s = f64::NAN;
        self.v_scale = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_t3 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_speed = 1.0;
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
    fn f_beforeRender(&mut self, mut v_l48_delta: f64) -> f64 {
        self.v_t1 = ({
            let (__arg0,) = (((0.1) / (self.v_speed)),);
            self.pb.time(__arg0)
        });
        self.v_t2 = ({
            let (__arg0,) = (((0.13) / (self.v_speed)),);
            self.pb.time(__arg0)
        });
        self.v_t3 = ({
            let (__arg0,) = (((0.085) / (self.v_speed)),);
            self.pb.time(__arg0)
        });
        self.v_scale = (((0.5) + (wave(self.pb.time(0.1)))) / (2.0));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l185_index: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l185_index;
            let arg_1: f64 = ((v_l185_index) / (132.0));
            self.f_render3D(arg_0, arg_1, 0.0, 0.0)
        });
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l255_index: f64, mut v_l255_x: f64, mut v_l255_y: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l255_index;
            let arg_1: f64 = v_l255_x;
            let arg_2: f64 = v_l255_y;
            self.f_render3D(arg_0, arg_1, arg_2, 0.0)
        });
        f64::NAN
    }
    fn f_render3D(
        &mut self,
        mut v_l318_index: f64,
        mut v_l318_x: f64,
        mut v_l318_y: f64,
        mut v_l318_z: f64,
    ) -> f64 {
        self.v_h =
            ((((self.v_t1) + ((v_l318_x) * (0.2))) + ((v_l318_y) * (0.2))) + ((v_l318_z) * (0.2)));
        self.v_s = 1.0;
        self.v_v = ((((wave((((v_l318_z) * (self.v_scale)) + (wave(self.v_t1)))))
            * (wave((((v_l318_y) * (self.v_scale)) + (wave(self.v_t2))))))
            * (wave((((v_l318_x) * (self.v_scale)) + (wave(self.v_t3))))))
            * (10.0));
        self.v_s = ((self.v_v) - (1.0));
        self.v_v = (((self.v_v) * (self.v_v)) * (self.v_v));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
