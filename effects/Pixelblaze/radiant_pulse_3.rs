// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/TMdwmrwodDf6ad9XY
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 7b3efe5fa66679283940c208180b29f8b0041842be0e09926bf048a699474a91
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
    id: "pixelblaze:7b3efe5fa66679283940c208180b29f8b0041842be0e09926bf048a699474a91",
    name: "radiant pulse 3",
    source: "Pixelblaze",
    sha256: Some("7b3efe5fa66679283940c208180b29f8b0041842be0e09926bf048a699474a91"),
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
    v_r: f64,
    v_s: f64,
    v_t1: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_r = f64::NAN;
        self.v_s = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_v = f64::NAN;
        let _ = ({
            self.pb.translate((-(0.5)), (-(0.5)));
            f64::NAN
        });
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
    fn f_beforeRender(&mut self, mut v_l117_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(5.0);
        f64::NAN
    }
    fn f_render3D(
        &mut self,
        mut v_l166_index: f64,
        mut v_l166_x: f64,
        mut v_l166_y: f64,
        mut v_l166_a: f64,
    ) -> f64 {
        self.v_r = hypot(v_l166_x, v_l166_y);
        v_l166_a = atan2(v_l166_x, v_l166_y);
        self.v_v = pb::triangle(
            (((((20.0) * (wave(self.v_t1)))
                + (wave(((((v_l166_a) / (TAU)) * (3.0)) + ((wave(self.v_t1)) * (15.0))))))
                + (((self.v_r) * ((wave(self.v_t1)) - (0.5))) * (7.0)))
                % (1.0)),
        );
        self.v_v = ((self.v_v) * (self.v_v));
        self.v_s = ((1.5) - (self.v_v));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ((((pb::triangle(((v_l166_a) / (TAU)))) * (0.2)) + ((self.v_r) * (0.2)))
                    + (self.v_t1)),
                self.v_s,
                self.v_v,
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
