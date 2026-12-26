// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/3BLyowkuhmGXkQdRr
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: dda44aac5d7ed8d20b9057d2bf92bb5057a69ed3c9b16be21f6f65f3b43983e9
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
    id: "pixelblaze:dda44aac5d7ed8d20b9057d2bf92bb5057a69ed3c9b16be21f6f65f3b43983e9",
    name: "Carrie's Holiday Star 2D",
    source: "Pixelblaze",
    sha256: Some("5d3c840af81d4858c8104b0c4f437a682e5c60a2ad629ab34c3198d0eba111e7"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Speed", "number", 0, 100, 50),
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
    v_c: f64,
    v_cosT: f64,
    v_h: f64,
    v_livecount: f64,
    v_n: f64,
    v_outX: f64,
    v_outY: f64,
    v_secondcolor: f64,
    v_sinT: f64,
    v_speed: f64,
    v_t1: f64,
    v_t2: f64,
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
        self.v_c = f64::NAN;
        self.v_cosT = f64::NAN;
        self.v_h = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_n = f64::NAN;
        self.v_outX = f64::NAN;
        self.v_outY = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_sinT = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_timebase = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_h = 0.0;
        self.v_speed = 1000.0;
        self.v_timebase = 0.0;
        self.v_t1 = 0.0;
        self.v_t2 = 0.0;
        self.v_cosT = 0.0;
        self.v_sinT = 0.0;
        self.v_outX = 0.0;
        self.v_outY = 0.0;
        let _ = ({
            let arg_0: f64 = ((PI) / (4.0));
            self.f_setRotationAngle(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSpeed(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l708_delta: f64) -> f64 {
        self.v_h = ((self.v_h) + (0.001));
        self.v_timebase = (((self.v_timebase) + ((v_l708_delta) / (self.v_speed))) % (3600.0));
        let _ = ({
            self.pb.reset_transform();
            f64::NAN
        });
        let _ = ({
            self.pb.translate((-(0.5)), (-(0.5)));
            f64::NAN
        });
        let _ = ({
            let (__arg0,) = ((((self.v_timebase) / (8.0)) % (PI)),);
            self.pb.rotate(__arg0);
            f64::NAN
        });
        self.v_n = ({
            let (__arg0, __arg1, __arg2, __arg3) = (self.v_timebase, 0.333, 0.666, TAU);
            self.pb.perlin(__arg0, __arg1, __arg2)
        });
        self.v_t1 = ((0.25) * (self.v_n));
        self.v_t2 = ((0.4) * (self.v_n));
        f64::NAN
    }
    fn f_minkowskiDistance(
        &mut self,
        mut v_l1601_x1: f64,
        mut v_l1601_y1: f64,
        mut v_l1601_p: f64,
    ) -> f64 {
        return ({
            let (__x, __y): (f64, f64) = (
                (({
                    let (__x, __y): (f64, f64) = (f64::abs(v_l1601_x1), v_l1601_p);
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                }) + ({
                    let (__x, __y): (f64, f64) = (f64::abs(v_l1601_y1), v_l1601_p);
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                })),
                ((1.0) / (v_l1601_p)),
            );
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l1699_index: f64,
        mut v_l1699_x: f64,
        mut v_l1699_y: f64,
    ) -> f64 {
        let mut v_l1699_b: f64 = f64::NAN;
        v_l1699_b = min(
            1.0,
            (((0.4) + (self.v_t1))
                / ({
                    let arg_0: f64 = v_l1699_x;
                    let arg_1: f64 = v_l1699_y;
                    self.f_minkowskiDistance(arg_0, arg_1, 0.535)
                })),
        );
        v_l1699_b = (((((v_l1699_b) * (v_l1699_b)) * (v_l1699_b)) * (v_l1699_b)) * (v_l1699_b));
        let _ = ({
            let arg_0: f64 = v_l1699_x;
            let arg_1: f64 = v_l1699_y;
            self.f_rotate2D(arg_0, arg_1)
        });
        self.v_c = min(
            1.0,
            ((0.345)
                / ({
                    let arg_0: f64 = self.v_outX;
                    let arg_1: f64 = self.v_outY;
                    let arg_2: f64 = ((0.35) - (self.v_t2));
                    self.f_minkowskiDistance(arg_0, arg_1, arg_2)
                })),
        );
        self.v_c = ((((self.v_c) * (self.v_c)) * (self.v_c)) * (self.v_c));
        v_l1699_b = (((v_l1699_b) + (self.v_c)) / (2.0));
        if pb::truth(
            ({
                let __lhs = (if ((132.0) % (2.0)) == (1.0) { 1.0 } else { 0.0 });
                if pb::truth(__lhs) {
                    (if (v_l1699_index) == (f64::floor(((132.0) / (2.0)))) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l1699_b = 0.95;
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, ((1.9) - (v_l1699_b)), v_l1699_b);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_rotate2D(&mut self, mut v_l608_x: f64, mut v_l608_y: f64) -> f64 {
        self.v_outX = (((self.v_cosT) * (v_l608_x)) - ((self.v_sinT) * (v_l608_y)));
        self.v_outY = (((self.v_sinT) * (v_l608_x)) + ((self.v_cosT) * (v_l608_y)));
        f64::NAN
    }
    fn f_setRotationAngle(&mut self, mut v_l486_angle: f64) -> f64 {
        self.v_cosT = f64::cos(v_l486_angle);
        self.v_sinT = f64::sin(v_l486_angle);
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l376_v: f64) -> f64 {
        self.v_speed = ((2000.0) * (max(0.005, ((1.0) - (v_l376_v)))));
        f64::NAN
    }
}
