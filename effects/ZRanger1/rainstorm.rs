// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/3RHd7JN2E9Se8nSB8
// Git author: ZRanger1
// Git repository: https://github.com/zranger1/PixelblazePatterns
// Git commit: 93403acae765bc876e8db21426d6631a169fc43d
// Source: https://github.com/zranger1/PixelblazePatterns/blob/93403acae765bc876e8db21426d6631a169fc43d/2D_and_3D/rainstorm2d.js
// Source SHA-256: a331c3ab36ced0f8c24ced036785bc2fa95c73bb374c09990d38c6ee129ea933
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
    id: "pixelblaze:a331c3ab36ced0f8c24ced036785bc2fa95c73bb374c09990d38c6ee129ea933",
    name: "Rainstorm",
    source: "Pixelblaze",
    sha256: Some("cbdd37bb111610a851ca61231a8f168c5b789c204644af5b9160e8e7ec22ed74"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Speed", "number", 0, 100, 50),
        Parameter::new("pb1", "Angle", "number", 0, 100, 50),
        Parameter::new("pb2", "Scale", "number", 0, 100, 50),
        Parameter::new("pb3", "Lightning", "number", 0, 100, 50),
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
    v_c: f64,
    v_flash: f64,
    v_flashGate: f64,
    v_h: f64,
    v_l: f64,
    v_livecount: f64,
    v_r: f64,
    v_secondcolor: f64,
    v_speed: f64,
    v_streakWidth: f64,
    v_t1: f64,
    v_theta: f64,
    v_timebase: f64,
    v_timer: f64,
    v_v: f64,
    v_z: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_b = f64::NAN;
        self.v_c = f64::NAN;
        self.v_flash = f64::NAN;
        self.v_flashGate = f64::NAN;
        self.v_h = f64::NAN;
        self.v_l = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_r = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_streakWidth = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_theta = f64::NAN;
        self.v_timebase = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_z = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_timebase = 0.0;
        self.v_theta = 0.4;
        self.v_speed = ((1.0) / (1000.0));
        self.v_flash = 0.0;
        self.v_streakWidth = 8.0;
        self.v_flashGate = 5.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderAngle(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderScale(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderLightning(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l490_delta: f64) -> f64 {
        self.v_timebase = (((self.v_timebase) + ((v_l490_delta) * (self.v_speed))) % (3600.0));
        self.v_t1 = ((self.v_timebase) * (10.0));
        self.v_flash = pb::clamp(
            ((2.0)
                * ({
                    let (__arg0, __arg1, __arg2, __arg3) = (
                        ((self.v_timebase) * (8.0)),
                        ((self.v_timebase) / (2.0)),
                        PI,
                        TAU,
                    );
                    self.pb.perlin(__arg0, __arg1, __arg2)
                })),
            0.0,
            1.0,
        );
        self.v_flash = ((((self.v_flash) * (self.v_flash)) * (self.v_flash))
            * (if ((self.v_timebase) % (TAU)) > (self.v_flashGate) {
                1.0
            } else {
                0.0
            }));
        let _ = ({
            self.pb.reset_transform();
            f64::NAN
        });
        let _ = ({
            self.pb.translate((-(0.5)), (-(0.5)));
            f64::NAN
        });
        let _ = ({
            self.pb.scale(2.0, (-(2.0)));
            f64::NAN
        });
        let _ = ({
            let (__arg0,) = (self.v_theta,);
            self.pb.rotate(__arg0);
            f64::NAN
        });
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l921_index: f64, mut v_l921_x: f64, mut v_l921_y: f64) -> f64 {
        self.v_r = (((1.414) * (self.v_flash)) - (hypot(v_l921_x, v_l921_y)));
        self.v_l = (((hypot(v_l921_x, ((v_l921_y) + (2.1)))) * (0.05)) + (1.0));
        v_l921_x = ((v_l921_x) * (self.v_l));
        v_l921_y = ((v_l921_y) * (self.v_l));
        let _ = ({
            let (__arg0,) = (f64::floor(((v_l921_x) * (self.v_streakWidth))),);
            self.pb.prng_seed(__arg0);
            f64::NAN
        });
        self.v_v = ((1.0) - (f64::sin(self.pb.prng(2.0))));
        self.v_z = ((5.0) / ((4.0) + (self.v_v)));
        self.v_b = pb::clamp(
            f64::abs(f64::sin(
                (((self.v_t1) * (self.v_v)) + ((v_l921_y) * (self.v_z))),
            )),
            0.0,
            1.0,
        );
        self.v_c = ((self.v_v) * (self.v_b));
        self.v_h = 0.6667;
        self.v_c = ((((self.v_c) * (self.v_c)) * (self.v_c)) * (self.v_c));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                self.v_h,
                (((1.0) - (self.v_flash)) - ((self.v_c) / (20.0))),
                ((self.v_c) + ((((self.v_flash) * (self.v_r)) * (self.v_r)) * (self.v_r))),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderAngle(&mut self, mut v_l321_v: f64) -> f64 {
        self.v_theta = ((TAU) * (v_l321_v));
        f64::NAN
    }
    fn f_sliderLightning(&mut self, mut v_l429_v: f64) -> f64 {
        self.v_flashGate = ((TAU) * ((1.0) - (v_l429_v)));
        f64::NAN
    }
    fn f_sliderScale(&mut self, mut v_l368_v: f64) -> f64 {
        self.v_streakWidth = pb::mix(3.0, 11.0, ((1.0) - (v_l368_v)));
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l260_v: f64) -> f64 {
        self.v_speed = ((pb::mix(0.2, 1.5, v_l260_v)) / (1000.0));
        f64::NAN
    }
}
