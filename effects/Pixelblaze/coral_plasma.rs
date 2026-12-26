// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/TnnAcAX9a5Xze4YqF
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 3d68e41b70b7488616e6f72e3d33d4502f1a51880d7b5465b11e65cc41bbf0af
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
    id: "pixelblaze:3d68e41b70b7488616e6f72e3d33d4502f1a51880d7b5465b11e65cc41bbf0af",
    name: "Coral Plasma",
    source: "Pixelblaze",
    sha256: Some("1c0761051ae6a1080b12171cb7ede2e691745f0c801dff7731f98daf6b946813"),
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
    v_livecount: f64,
    v_s: f64,
    v_s1: f64,
    v_secondcolor: f64,
    v_t1: f64,
    v_timer: f64,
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
        self.v_livecount = f64::NAN;
        self.v_s = f64::NAN;
        self.v_s1 = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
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
            let arg_3: f64 = z;
            self.f_render3D(arg_0, arg_1, arg_2, arg_3)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l1_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(0.4);
        let _ = ({
            self.pb.reset_transform();
            f64::NAN
        });
        let _ = ({
            self.pb.translate3d((-(0.5)), (-(0.5)), (-(0.5)));
            f64::NAN
        });
        self.v_s1 = ((0.15) + ((0.15) * (pb::triangle(self.pb.time(1.0)))));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_s1, self.v_s1, self.v_s1);
            self.pb.scale3d(__arg0, __arg1, __arg2);
            f64::NAN
        });
        let _ = ({
            let (__arg0,) = (((wave(self.pb.time(0.416))) * (TAU)),);
            self.pb.rotate(__arg0);
            f64::NAN
        });
        let _ = ({
            let (__arg0,) = (((wave(self.pb.time(0.515))) * (TAU)),);
            self.pb.rotate_y(__arg0)
        });
        let _ = ({
            let (__arg0,) = (((wave(self.pb.time(0.359))) * (TAU)),);
            self.pb.rotate_x(__arg0)
        });
        f64::NAN
    }
    fn f_render3D(
        &mut self,
        mut v_l263_index: f64,
        mut v_l263_x: f64,
        mut v_l263_y: f64,
        mut v_l263_z: f64,
    ) -> f64 {
        let mut v_l263_p: f64 = f64::NAN;
        v_l263_p = self
            .pb
            .perlin_ridge(v_l263_x, v_l263_y, v_l263_z, 2.0, 1.3, 0.75, 5.0);
        v_l263_p = ((v_l263_p) * (v_l263_p));
        self.v_h = ((((pb::triangle(((((v_l263_p) + (v_l263_x)) + (v_l263_y)) + (v_l263_z))))
            * (0.3))
            + ((pb::triangle(self.v_t1)) * (0.2)))
            + (0.3));
        self.v_s = ((1.0) - ((v_l263_p) * (0.5)));
        self.v_v = pb::smoothstep(0.1, 1.0, v_l263_p);
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, ((self.v_v) * (self.v_v)));
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
