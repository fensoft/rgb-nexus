// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/dueoKmMJLRwQb6ZN3
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: ddc2f16200f0d550bfa6025d350267a584441e10576d57f1693919d7e94ff3d4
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
    id: "pixelblaze:ddc2f16200f0d550bfa6025d350267a584441e10576d57f1693919d7e94ff3d4",
    name: "Coronal Mass Ejection",
    source: "Pixelblaze",
    sha256: Some("18f27b06670d8cc023257636c85e011092882bbb9f7e14dcccbd634a3b595b98"),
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
    v_c2: f64,
    v_coreSize: f64,
    v_livecount: f64,
    v_noiseTime: f64,
    v_noiseYTime: f64,
    v_secondcolor: f64,
    v_t1: f64,
    v_timer: f64,
    v_tmp: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_c2 = f64::NAN;
        self.v_coreSize = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_noiseTime = f64::NAN;
        self.v_noiseYTime = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_tmp = f64::NAN;
        self.v_v = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_coreSize = 0.1;
        self.v_c2 = ((self.v_coreSize) / (4.0));
        let _ = ({
            self.pb.translate((-(0.5)), (-(0.5)));
            f64::NAN
        });
        let _ = ({
            self.pb.set_perlin_wrap(3.0, 256.0, 256.0);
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
            self.f_render2D(arg_0, arg_1, arg_2)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l220_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(0.2);
        self.v_noiseTime = ((self.pb.time(10.0)) * (256.0));
        self.v_noiseYTime = ((self.pb.time(8.0)) * (256.0));
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l366_index: f64, mut v_l366_x: f64, mut v_l366_y: f64) -> f64 {
        self.v_tmp = hypot(v_l366_x, v_l366_y);
        v_l366_x = atan2(v_l366_y, v_l366_x);
        v_l366_y = self.v_tmp;
        self.v_v = ((1.0)
            - ({
                let (__arg0, __arg1, __arg2, __arg3, __arg4, __arg5) = (
                    v_l366_x,
                    ((v_l366_y) - (self.v_noiseYTime)),
                    self.v_noiseTime,
                    1.5,
                    0.25,
                    3.0,
                );
                self.pb
                    .perlin_turbulence(__arg0, __arg1, __arg2, __arg3, __arg4, __arg5)
            }));
        self.v_v = max(
            pb::smoothstep(0.675, 1.0, self.v_v),
            ((1.0) - ((((v_l366_y) * (self.v_v)) - (self.v_c2)) / (self.v_coreSize))),
        );
        self.v_v = (((self.v_v) * (self.v_v)) * (self.v_v));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ((self.v_t1) - ((0.125) * (self.v_v))),
                (((6.5) * (v_l366_y)) - (self.v_v)),
                self.v_v,
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
