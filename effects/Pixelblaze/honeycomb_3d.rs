// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/PhuGPsCTDASAJpbDo
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 91b9b5db1c9dd9256d0093d517e0fac172342811bc8829a1f43e6c9fdf20fb68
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
    id: "pixelblaze:91b9b5db1c9dd9256d0093d517e0fac172342811bc8829a1f43e6c9fdf20fb68",
    name: "honeycomb 3D",
    source: "Pixelblaze",
    sha256: Some("91b9b5db1c9dd9256d0093d517e0fac172342811bc8829a1f43e6c9fdf20fb68"),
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
    v_t1: f64,
    v_t2: f64,
    v_t3: f64,
    v_t4: f64,
    v_tf: f64,
    v_v: f64,
    v_zoom: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_h = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_t3 = f64::NAN;
        self.v_t4 = f64::NAN;
        self.v_tf = f64::NAN;
        self.v_v = f64::NAN;
        self.v_zoom = f64::NAN;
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
            self.f_render2D(arg_0, arg_1, arg_2, arg_3)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l1_delta: f64) -> f64 {
        self.v_tf = 5.0;
        self.v_t1 = ((wave(
            ({
                let (__arg0,) = (((0.15) * (self.v_tf)),);
                self.pb.time(__arg0)
            }),
        )) * (TAU));
        self.v_t2 = ((wave(
            ({
                let (__arg0,) = (((0.19) * (self.v_tf)),);
                self.pb.time(__arg0)
            }),
        )) * (TAU));
        self.v_zoom = ((2.0)
            + ((wave(
                ({
                    let (__arg0,) = (((0.1) * (self.v_tf)),);
                    self.pb.time(__arg0)
                }),
            )) * (5.0)));
        self.v_t3 = wave(
            ({
                let (__arg0,) = (((0.13) * (self.v_tf)),);
                self.pb.time(__arg0)
            }),
        );
        self.v_t4 = ({
            let (__arg0,) = (((0.01) * (self.v_tf)),);
            self.pb.time(__arg0)
        });
        f64::NAN
    }
    fn f_render(&mut self, mut v_l183_index: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l183_index;
            let arg_1: f64 = ((v_l183_index) / (132.0));
            self.f_render3D(arg_0, arg_1, 0.0, 0.0)
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l253_index: f64,
        mut v_l253_x: f64,
        mut v_l253_y: f64,
        mut v_l253_z: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l253_index;
            let arg_1: f64 = v_l253_x;
            let arg_2: f64 = v_l253_y;
            self.f_render3D(arg_0, arg_1, arg_2, 0.0)
        });
        f64::NAN
    }
    fn f_render3D(
        &mut self,
        mut v_l319_index: f64,
        mut v_l319_x: f64,
        mut v_l319_y: f64,
        mut v_l319_z: f64,
    ) -> f64 {
        self.v_h = (((((1.0) + (f64::sin((((v_l319_x) * (self.v_zoom)) + (self.v_t1)))))
            + (f64::cos((((v_l319_y) * (self.v_zoom)) + (self.v_t2)))))
            + (f64::cos(((((v_l319_z) * (self.v_zoom)) + (self.v_t2)) + (0.3)))))
            * (0.5));
        self.v_v = wave(((self.v_h) + (self.v_t4)));
        self.v_v = (((self.v_v) * (self.v_v)) * (self.v_v));
        self.v_h = (((pb::triangle(((self.v_h) % (1.0)))) / (2.0)) + (self.v_t3));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
