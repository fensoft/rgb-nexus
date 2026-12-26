// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/S6u3qPhozw43c7Af9
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: d40de425eeab0ea20614affb8bc884dc9a8c191ad7a05379577ef10df30560aa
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
    id: "pixelblaze:d40de425eeab0ea20614affb8bc884dc9a8c191ad7a05379577ef10df30560aa",
    name: "Lightning clouds",
    source: "Pixelblaze",
    sha256: Some("57a3dbb0e91a8762e3cff48d32708c847a579d3a694558644dd650ffab0a35e7"),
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
    v_cloudAmbient: f64,
    v_gain: f64,
    v_lacunarity: f64,
    v_lightningDuration: f64,
    v_lightningTime: f64,
    v_lightningX: f64,
    v_lightningY: f64,
    v_livecount: f64,
    v_octaves: f64,
    v_secondcolor: f64,
    v_skyHue: f64,
    v_t1: f64,
    v_t2: f64,
    v_timer: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_cloudAmbient = f64::NAN;
        self.v_gain = f64::NAN;
        self.v_lacunarity = f64::NAN;
        self.v_lightningDuration = f64::NAN;
        self.v_lightningTime = f64::NAN;
        self.v_lightningX = f64::NAN;
        self.v_lightningY = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_octaves = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_skyHue = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_lacunarity = 2.0;
        self.v_gain = 0.9;
        self.v_octaves = 2.0;
        self.v_cloudAmbient = 0.03;
        self.v_lightningDuration = 500.0;
        self.v_skyHue = 0.64;
        self.v_lightningTime = 0.0;
        let _ = ({
            self.pb.translate((-(0.5)), (-(0.5)));
            f64::NAN
        });
        let _ = ({
            self.pb.scale(4.0, 4.0);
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
    fn f_beforeRender(&mut self, mut v_l296_delta: f64) -> f64 {
        self.v_lightningTime = ((self.v_lightningTime) - (v_l296_delta));
        if pb::truth(
            ({
                let __lhs = (if (self.v_lightningTime) <= (0.0) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.pb.random(1.0)) < (0.03) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            self.v_lightningTime = self.v_lightningDuration;
            self.v_lightningX = ((self.pb.random(3.0)) - (1.5));
            self.v_lightningY = ((self.pb.random(3.0)) - (1.5));
        }
        self.v_lightningTime = max(0.0, self.v_lightningTime);
        self.v_t1 = ((self.pb.time(50.0)) * (256.0));
        self.v_t2 = ((self.pb.time(30.0)) * (256.0));
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l627_index: f64, mut v_l627_x: f64, mut v_l627_y: f64) -> f64 {
        let mut v_l627_cloudEffect: f64 = f64::NAN;
        let mut v_l627_cloudLightning: f64 = f64::NAN;
        let mut v_l627_distance: f64 = f64::NAN;
        let mut v_l627_lightning: f64 = f64::NAN;
        let mut v_l627_visibility: f64 = f64::NAN;
        v_l627_distance = hypot(
            ((v_l627_x) - (self.v_lightningX)),
            ((v_l627_y) - (self.v_lightningY)),
        );
        v_l627_lightning = (if pb::truth(
            (if (self.v_lightningTime) > (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            (((1.5) - (v_l627_distance)) * ((self.v_lightningTime) / (self.v_lightningDuration)))
        } else {
            0.0
        });
        v_l627_cloudEffect = ({
            let (__arg0, __arg1, __arg2, __arg3, __arg4, __arg5) = (
                ((v_l627_x) + (self.v_t2)),
                v_l627_y,
                self.v_t1,
                self.v_lacunarity,
                self.v_gain,
                self.v_octaves,
            );
            self.pb
                .perlin_turbulence(__arg0, __arg1, __arg2, __arg3, __arg4, __arg5)
        });
        v_l627_cloudLightning =
            ((((v_l627_cloudEffect) * (v_l627_cloudEffect)) * (v_l627_lightning)) * (2.0));
        v_l627_visibility = ((v_l627_cloudEffect)
            * (max(
                self.v_cloudAmbient,
                (((self.v_lightningTime) / (self.v_lightningDuration)) * (0.1)),
            )));
        v_l627_visibility = max(v_l627_visibility, v_l627_cloudLightning);
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                self.v_skyHue,
                ((0.5) - (max(0.0, v_l627_cloudLightning))),
                v_l627_visibility,
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
