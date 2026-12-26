// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/mYLx94kRyXN3hGtkq
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: d41fd76e29ee5a7e0695e680bab837661bd928183fd828251999809bb4bcc569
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
    id: "pixelblaze:d41fd76e29ee5a7e0695e680bab837661bd928183fd828251999809bb4bcc569",
    name: "Sunset",
    source: "Pixelblaze",
    sha256: Some("d41fd76e29ee5a7e0695e680bab837661bd928183fd828251999809bb4bcc569"),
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
    v_d: f64,
    v_h: f64,
    v_t1: f64,
    v_t2: f64,
    v_t3: f64,
    v_t4: f64,
    v_tf: f64,
    v_v: f64,
    v_w: f64,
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
        self.v_b = f64::NAN;
        self.v_d = f64::NAN;
        self.v_h = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_t3 = f64::NAN;
        self.v_t4 = f64::NAN;
        self.v_tf = f64::NAN;
        self.v_v = f64::NAN;
        self.v_w = f64::NAN;
        self.v_x = f64::NAN;
        self.v_y = f64::NAN;
        self.v_z = f64::NAN;
        self.v_zigzag = f64::NAN;
        self.v_w = 40.0;
        self.v_zigzag = 1.0;
        self.v_b = ((1.0) / (1.0));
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
    fn f_beforeRender(&mut self, mut v_l286_delta: f64) -> f64 {
        self.v_tf = 5.0;
        self.v_t1 = ((wave(
            ({
                let (__arg0,) = (((0.4) * (self.v_tf)),);
                self.pb.time(__arg0)
            }),
        )) * (TAU));
        self.v_t2 = ((wave(
            ({
                let (__arg0,) = (((0.5) * (self.v_tf)),);
                self.pb.time(__arg0)
            }),
        )) * (TAU));
        self.v_z = ((2.0)
            + ((wave(
                ({
                    let (__arg0,) = (((5.0) * (self.v_tf)),);
                    self.pb.time(__arg0)
                }),
            )) * (5.0)));
        self.v_t3 = wave(
            ({
                let (__arg0,) = (((4.0) * (self.v_tf)),);
                self.pb.time(__arg0)
            }),
        );
        self.v_t4 = ({
            let (__arg0,) = (((5.0) * (self.v_tf)),);
            self.pb.time(__arg0)
        });
        f64::NAN
    }
    fn f_render(&mut self, mut v_l458_index: f64) -> f64 {
        self.v_y = f64::floor(((v_l458_index) / (self.v_w)));
        self.v_x = ((v_l458_index) % (self.v_w));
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
        self.v_v = wave(((self.v_h) + (self.v_t4)));
        self.v_v = (((self.v_v) * (self.v_v)) * (self.v_v));
        self.v_h = (((pb::triangle(((self.v_h) % (1.0)))) / (2.0)) + (self.v_t3));
        self.v_d = 2.0;
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ((((self.v_h) + (self.v_v)) / (self.v_d)) - (self.pb.time(0.2))),
                1.0,
                self.v_b,
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
