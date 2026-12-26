// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/bEdTMdnYZvoHonkmm
// Git author: ZRanger1
// Git repository: https://github.com/zranger1/PixelblazePatterns
// Git commit: c16cfdc174fca081d84a31d674bb9c0e7737a74a
// Source: https://github.com/zranger1/PixelblazePatterns/blob/c16cfdc174fca081d84a31d674bb9c0e7737a74a/LuxLavalier/perlin-kaleidoscope-2d.js
// Source SHA-256: f885527a946c142e62bbbf0a4274de2bd29c4f8e369a7c62dac3e589967746e6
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
    id: "pixelblaze:f885527a946c142e62bbbf0a4274de2bd29c4f8e369a7c62dac3e589967746e6",
    name: "Perlin Kaleidoscope 2D",
    source: "Pixelblaze",
    sha256: Some("f599cf37b81cd89d8c300d9fc239d23ec86449ed122a4555091ff45e01237199"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Speed", "number", 0, 100, 50),
        Parameter::new("pb1", "Line Width", "number", 0, 100, 50),
        Parameter::new("pb2", "Reflections", "number", 0, 100, 50),
    ],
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
    v_g: f64,
    v_lb: f64,
    v_lg: f64,
    v_lineWidth: f64,
    v_livecount: f64,
    v_lr: f64,
    v_nSides: f64,
    v_outx: f64,
    v_outy: f64,
    v_r: f64,
    v_secondcolor: f64,
    v_slice: f64,
    v_speed: f64,
    v_t1: f64,
    v_theta: f64,
    v_timebase: f64,
    v_timer: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_b = f64::NAN;
        self.v_g = f64::NAN;
        self.v_lb = f64::NAN;
        self.v_lg = f64::NAN;
        self.v_lineWidth = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_lr = f64::NAN;
        self.v_nSides = f64::NAN;
        self.v_outx = f64::NAN;
        self.v_outy = f64::NAN;
        self.v_r = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_slice = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_theta = f64::NAN;
        self.v_timebase = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_lineWidth = 0.075;
        self.v_speed = 0.5;
        self.v_nSides = 3.0;
        self.v_slice = ((PI) / (self.v_nSides));
        self.v_timebase = 0.0;
        let _ = ({
            self.pb.translate((-(0.5)), (-(0.5)));
            f64::NAN
        });
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderLineWidth(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderReflections(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l1167_delta: f64) -> f64 {
        self.v_timebase = (((self.v_timebase) + ((v_l1167_delta) / (1000.0))) % (3600.0));
        self.v_t1 = ((self.v_timebase) * (self.v_speed));
        self.v_theta = ((PI) * (self.v_t1));
        f64::NAN
    }
    fn f_kal(
        &mut self,
        mut v_l828_x: f64,
        mut v_l828_y: f64,
        mut v_l828_r: f64,
        mut v_l828_theta: f64,
    ) -> f64 {
        let mut v_l828_angle: f64 = f64::NAN;
        v_l828_angle = f64::abs(
            (((v_l828_theta) + (pb::modulo(atan2(v_l828_y, v_l828_x), self.v_slice)))
                - (self.v_slice)),
        );
        self.v_outx = ((v_l828_r) * (f64::cos(v_l828_angle)));
        self.v_outy = ((v_l828_r) * (f64::sin(v_l828_angle)));
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l1315_index: f64,
        mut v_l1315_x: f64,
        mut v_l1315_y: f64,
    ) -> f64 {
        self.v_r = hypot(v_l1315_x, v_l1315_y);
        if pb::truth((if (self.v_nSides) > (1.0) { 1.0 } else { 0.0 })) {
            let _ = ({
                let arg_0: f64 = v_l1315_x;
                let arg_1: f64 = v_l1315_y;
                let arg_2: f64 = self.v_r;
                let arg_3: f64 = self.v_theta;
                self.f_kal(arg_0, arg_1, arg_2, arg_3)
            });
            v_l1315_x = self.v_outx;
            v_l1315_y = self.v_outy;
        }
        self.v_lr = ({
            let (__arg0, __arg1, __arg2, __arg3, __arg4, __arg5) =
                (v_l1315_x, v_l1315_y, self.v_t1, 1.15, 0.15, 3.0);
            self.pb
                .perlin_fbm(__arg0, __arg1, __arg2, __arg3, __arg4, __arg5)
        });
        self.v_lg = ({
            let (__arg0, __arg1, __arg2, __arg3, __arg4, __arg5) =
                (v_l1315_y, v_l1315_x, self.v_t1, 0.5, 0.1, 3.0);
            self.pb
                .perlin_fbm(__arg0, __arg1, __arg2, __arg3, __arg4, __arg5)
        });
        self.v_lb = ({
            let (__arg0, __arg1, __arg2, __arg3, __arg4, __arg5) =
                (self.v_t1, v_l1315_x, v_l1315_y, 0.25, 0.15, 3.0);
            self.pb
                .perlin_fbm(__arg0, __arg1, __arg2, __arg3, __arg4, __arg5)
        });
        self.v_r = ((2.0) - ((f64::abs(((v_l1315_y) - (self.v_lr)))) / (self.v_lineWidth)));
        self.v_g = ((2.0) - ((f64::abs(((v_l1315_y) - (self.v_lg)))) / (self.v_lineWidth)));
        self.v_b = ((2.0) - ((f64::abs(((v_l1315_y) - (self.v_lb)))) / (self.v_lineWidth)));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_r, self.v_g, self.v_b);
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderLineWidth(&mut self, mut v_l528_v: f64) -> f64 {
        self.v_lineWidth = ((0.02) + ((v_l528_v) * (0.3)));
        f64::NAN
    }
    fn f_sliderReflections(&mut self, mut v_l628_v: f64) -> f64 {
        self.v_nSides = ((1.0) + (f64::floor(((6.0) * (v_l628_v)))));
        self.v_slice = ((TAU) / (self.v_nSides));
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l440_v: f64) -> f64 {
        self.v_speed = ((0.25) + (((2.0) * (v_l440_v)) * (v_l440_v)));
        f64::NAN
    }
}
