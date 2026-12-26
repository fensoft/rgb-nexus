// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/tjRYAHpNQgyp8Bfck
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 224eaec3d13a2e1a8bd39da5eb2d913adda011a74700475f14e0391776d62c4a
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
    id: "pixelblaze:224eaec3d13a2e1a8bd39da5eb2d913adda011a74700475f14e0391776d62c4a",
    name: "Butterfly 2D",
    source: "Pixelblaze",
    sha256: Some("c7760685a85767ca548ca2058e90b17c3fb598abe99d8bd11c3385b2beefbd9d"),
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
    v_bri: f64,
    v_c: f64,
    v_flap: f64,
    v_flapSpeed: f64,
    v_hue: f64,
    v_livecount: f64,
    v_p: f64,
    v_r: f64,
    v_secondcolor: f64,
    v_t: f64,
    v_textureFlapScale: f64,
    v_theta: f64,
    v_timebase: f64,
    v_timer: f64,
    v_wing: f64,
    v_wingColorSeed: f64,
    v_wingNoiseScale: f64,
    v_wingShapeSeed: f64,
    v_wingTextureSeed: f64,
    v_xp: f64,
    v_yOffs: f64,
    v_yp: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_bri = f64::NAN;
        self.v_c = f64::NAN;
        self.v_flap = f64::NAN;
        self.v_flapSpeed = f64::NAN;
        self.v_hue = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_p = f64::NAN;
        self.v_r = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_t = f64::NAN;
        self.v_textureFlapScale = f64::NAN;
        self.v_theta = f64::NAN;
        self.v_timebase = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_wing = f64::NAN;
        self.v_wingColorSeed = f64::NAN;
        self.v_wingNoiseScale = f64::NAN;
        self.v_wingShapeSeed = f64::NAN;
        self.v_wingTextureSeed = f64::NAN;
        self.v_xp = f64::NAN;
        self.v_yOffs = f64::NAN;
        self.v_yp = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_wingColorSeed = 0.0;
        self.v_wingShapeSeed = 0.0;
        self.v_wingTextureSeed = 0.0;
        self.v_wingNoiseScale = 100.0;
        self.v_textureFlapScale = 0.0;
        self.v_timebase = 0.0;
        self.v_flap = 0.0;
        self.v_flapSpeed = 0.0;
        self.v_yOffs = 0.0;
        self.v_theta = 0.0;
        self.v_hue = self.pb.random(1.0);
        self.v_t = 0.0;
        self.v_r = 0.0;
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
    fn f_beforeRender(&mut self, mut v_l1195_delta: f64) -> f64 {
        self.v_timebase = (((self.v_timebase) + ((v_l1195_delta) / (1000.0))) % (3600.0));
        self.v_flapSpeed = ({
            let arg_0: f64 = self.v_timebase;
            self.f_frequencyAtTime(arg_0, 6.0, 0.0, 11.0)
        });
        self.v_flap = ((0.65) + ((1.42) * (wave(self.v_flapSpeed))));
        if pb::truth(
            (if (self.v_flapSpeed) <= (0.0004) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_wingShapeSeed = self.pb.random(255.0);
            self.v_wingColorSeed = self.pb.random(255.0);
            self.v_yOffs = 0.0;
            self.v_theta = ((0.675) * ((self.pb.random(PI)) - ((PI) / (2.0))));
            self.v_hue = ((self.v_hue) + (0.618));
        } else {
            if pb::truth(
                (if (self.v_flapSpeed) >= (6.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_yOffs = ((self.v_yOffs) + (0.01));
            }
        }
        let _ = ({
            self.pb.reset_transform();
            f64::NAN
        });
        let _ = ({
            self.pb.translate((-(0.5)), (-(0.5)));
            f64::NAN
        });
        let _ = ({
            let (__arg0,) = (self.v_theta,);
            self.pb.rotate(__arg0);
            f64::NAN
        });
        f64::NAN
    }
    fn f_butterfly(&mut self, mut v_l628_x: f64, mut v_l628_y: f64) -> f64 {
        v_l628_y = ((v_l628_y) * (-(1.5)));
        v_l628_x = ((v_l628_x) * ((2.25) * ((1.0) - ((f64::sin(((4.0) * (v_l628_y)))) * (0.1)))));
        self.v_xp = ((v_l628_x) * (20.0));
        self.v_yp = ((v_l628_y) * (20.0));
        self.v_t = atan2(self.v_yp, self.v_xp);
        self.v_r = hypot(self.v_xp, self.v_yp);
        self.v_wing = (((((((((11.0) - ((0.5) * (f64::sin(((1.0) * (self.v_t))))))
            + ((2.5) * (f64::sin(((3.0) * (self.v_t))))))
            + ((2.0) * (f64::sin(((5.0) * (self.v_t))))))
            - ((1.7) * (f64::sin(((7.0) * (self.v_t))))))
            + ((3.0) * (f64::cos(((2.0) * (self.v_t))))))
            - ((2.0) * (f64::cos(((4.0) * (self.v_t))))))
            - ((0.4) * (f64::cos(((16.0) * (self.v_t))))))
            - (self.v_r));
        self.v_wing = ((self.v_wing)
            + ((3.5)
                * ({
                    let (__arg0, __arg1, __arg2, __arg3) = (
                        self.v_xp,
                        self.v_yp,
                        self.v_wingShapeSeed,
                        self.v_wingTextureSeed,
                    );
                    self.pb.perlin(__arg0, __arg1, __arg2)
                })));
        return pb::smoothstep((-(2.0)), 0.0, self.v_wing);
        f64::NAN
    }
    fn f_frequencyAtTime(
        &mut self,
        mut v_l423_t: f64,
        mut v_l423_period: f64,
        mut v_l423_fmin: f64,
        mut v_l423_fmax: f64,
    ) -> f64 {
        return ((v_l423_fmin)
            + ((((v_l423_fmax) - (v_l423_fmin)) / (2.0))
                * ((1.0) + (f64::sin((((TAU) / (v_l423_period)) * (v_l423_t)))))));
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l1830_index: f64,
        mut v_l1830_x: f64,
        mut v_l1830_y: f64,
    ) -> f64 {
        v_l1830_x = f64::abs(v_l1830_x);
        v_l1830_y = ((v_l1830_y) + (self.v_yOffs));
        self.v_bri = ({
            let arg_0: f64 = ((v_l1830_x) * (self.v_flap));
            let arg_1: f64 = v_l1830_y;
            self.f_butterfly(arg_0, arg_1)
        });
        self.v_p = ((0.5)
            * ((1.0)
                + ({
                    let (__arg0, __arg1, __arg2, __arg3) = (
                        (((self.v_flap) * (v_l1830_x)) * (6.0)),
                        ((v_l1830_y) * (6.0)),
                        PI,
                        self.v_wingColorSeed,
                    );
                    self.pb.perlin(__arg0, __arg1, __arg2)
                })));
        self.v_c = ((self.v_hue) + (((0.618) * (f64::floor(((self.v_p) / (0.2))))) * (0.2)));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                self.v_c,
                ((1.55) - (self.v_p)),
                ((self.v_bri) * (max(0.025, (((self.v_p) * (self.v_p)) * (self.v_p))))),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
