// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/bG3g3fjrxqxPtqi9d
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 6beb78e4a0ea8b5bf5a186c4979f3c1345d94f2ee52367a02ed2803f4140601e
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
    id: "pixelblaze:6beb78e4a0ea8b5bf5a186c4979f3c1345d94f2ee52367a02ed2803f4140601e",
    name: "Wavy Bands",
    source: "Pixelblaze",
    sha256: Some("6beb78e4a0ea8b5bf5a186c4979f3c1345d94f2ee52367a02ed2803f4140601e"),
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
    v_nColumns: f64,
    v_timebase: f64,
    v_tx: f64,
    v_ty: f64,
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
        self.v_nColumns = f64::NAN;
        self.v_timebase = f64::NAN;
        self.v_tx = f64::NAN;
        self.v_ty = f64::NAN;
        self.v_v = f64::NAN;
        self.v_nColumns = 4.0;
        self.v_timebase = 0.0;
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
    fn f_beforeRender(&mut self, mut v_l286_delta: f64) -> f64 {
        self.v_timebase = (((self.v_timebase) + ((v_l286_delta) / (1000.0))) % (3600.0));
        self.v_tx = ((-(self.v_timebase)) / (4.0));
        self.v_ty = ((self.v_timebase) / (2.0));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l1163_index: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l1163_index;
            let arg_1: f64 = ((v_l1163_index) / (132.0));
            self.f_render2D(arg_0, arg_1, 0.25)
        });
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l472_index: f64, mut v_l472_x: f64, mut v_l472_y: f64) -> f64 {
        v_l472_y = ((v_l472_y)
            - ((0.3)
                * ({
                    let (__arg0, __arg1, __arg2, __arg3) =
                        (((v_l472_x) * (2.0)), ((v_l472_y) * (2.0)), self.v_ty, 1.618);
                    self.pb.perlin(__arg0, __arg1, __arg2)
                })));
        v_l472_x = ((v_l472_x) + ((0.1752) * (f64::sin(((4.0) * ((self.v_tx) + (v_l472_y)))))));
        self.v_h = f64::floor(((v_l472_x) * (self.v_nColumns)));
        self.v_v = (((v_l472_x) * (self.v_nColumns)) - (0.5));
        self.v_v = ((1.0) - ((2.0) * (f64::abs(((self.v_v) - (self.v_h))))));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ((self.v_h) / (self.v_nColumns)),
                0.9,
                ({
                    let (__x, __y): (f64, f64) = (self.v_v, 1.25);
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                }),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
