// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/bPNT39LCkskbosCH7
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: d95f23cea2b3809c94b68a6a633fbad057eb3d3bc3a7429480cf3a114b3258d1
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
    id: "pixelblaze:d95f23cea2b3809c94b68a6a633fbad057eb3d3bc3a7429480cf3a114b3258d1",
    name: "xorcery 2D/3D",
    source: "Pixelblaze",
    sha256: Some("d95f23cea2b3809c94b68a6a633fbad057eb3d3bc3a7429480cf3a114b3258d1"),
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
    v_m: f64,
    v_s: f64,
    v_t1: f64,
    v_t2: f64,
    v_t3: f64,
    v_t4: f64,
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
        self.v_m = f64::NAN;
        self.v_s = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_t3 = f64::NAN;
        self.v_t4 = f64::NAN;
        self.v_v = f64::NAN;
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
    fn f_beforeRender(&mut self, mut v_l53_delta: f64) -> f64 {
        self.v_t2 = ((self.pb.time(0.1)) * (TAU));
        self.v_t1 = self.pb.time(0.1);
        self.v_t3 = self.pb.time(0.5);
        self.v_t4 = ((self.pb.time(0.2)) * (TAU));
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l165_index: f64, mut v_l165_x: f64, mut v_l165_y: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l165_index;
            let arg_1: f64 = v_l165_x;
            let arg_2: f64 = v_l165_y;
            self.f_render3D(arg_0, arg_1, arg_2, 0.0)
        });
        f64::NAN
    }
    fn f_render3D(
        &mut self,
        mut v_l228_index: f64,
        mut v_l228_x: f64,
        mut v_l228_y: f64,
        mut v_l228_z: f64,
    ) -> f64 {
        self.v_h = f64::sin(self.v_t2);
        self.v_m = ((0.3) + ((pb::triangle(self.v_t1)) * (0.2)));
        self.v_h = ((self.v_h)
            + (wave(
                ((((f64::from(
                    pb::int(f64::from(
                        pb::int(((5.0) * ((v_l228_x) - (0.5))))
                            ^ pb::int(((5.0) * ((v_l228_y) - (0.5)))),
                    )) ^ pb::int(((5.0) * ((v_l228_z) - (0.5)))),
                )) / (50.0))
                    * (((pb::triangle(self.v_t3)) * (10.0)) + ((4.0) * (f64::sin(self.v_t4)))))
                    % (self.v_m)),
            )));
        self.v_s = 1.0;
        self.v_v = ((((f64::abs(self.v_h)) + (f64::abs(self.v_m))) + (self.v_t1)) % (1.0));
        self.v_v = pb::triangle(((self.v_v) * (self.v_v)));
        self.v_h = ((((pb::triangle(self.v_h)) / (5.0))
            + ((((v_l228_x) + (v_l228_y)) + (v_l228_z)) / (3.0)))
            + (self.v_t1));
        self.v_v = (((self.v_v) * (self.v_v)) * (self.v_v));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
