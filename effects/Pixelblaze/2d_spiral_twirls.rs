// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/4NSkQiZFaDbwGwgsT
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 9002a952f80bf970865f3bbf1fbf8a1167817c97fc26b0a847c5ffb8f17aae61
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
    id: "pixelblaze:9002a952f80bf970865f3bbf1fbf8a1167817c97fc26b0a847c5ffb8f17aae61",
    name: "2D Spiral Twirls",
    source: "Pixelblaze",
    sha256: Some("9002a952f80bf970865f3bbf1fbf8a1167817c97fc26b0a847c5ffb8f17aae61"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Twist Speed", "number", 0, 100, 50),
        Parameter::new("pb1", "Rotation Speed", "number", 0, 100, 50),
        Parameter::new("pb2", "Initial Color", "number", 0, 100, 50),
        Parameter::new("pb3", "Color Speed", "number", 0, 100, 50),
        Parameter::new("pb4", "Arms", "number", 0, 100, 50),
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
    v_angle: f64,
    v_arms: f64,
    v_colorShift: f64,
    v_colorSpeed: f64,
    v_dist: f64,
    v_h: f64,
    v_rotateSpeed: f64,
    v_rotation: f64,
    v_s: f64,
    v_startingColor: f64,
    v_t: f64,
    v_twist: f64,
    v_twistSpeed: f64,
    v_v: f64,
    v_xNorm: f64,
    v_yNorm: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_angle = f64::NAN;
        self.v_arms = f64::NAN;
        self.v_colorShift = f64::NAN;
        self.v_colorSpeed = f64::NAN;
        self.v_dist = f64::NAN;
        self.v_h = f64::NAN;
        self.v_rotateSpeed = f64::NAN;
        self.v_rotation = f64::NAN;
        self.v_s = f64::NAN;
        self.v_startingColor = f64::NAN;
        self.v_t = f64::NAN;
        self.v_twist = f64::NAN;
        self.v_twistSpeed = f64::NAN;
        self.v_v = f64::NAN;
        self.v_xNorm = f64::NAN;
        self.v_yNorm = f64::NAN;
        self.v_twistSpeed = 0.015;
        self.v_rotateSpeed = 0.002;
        self.v_startingColor = 0.3;
        self.v_colorSpeed = 0.015;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderTwistSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderRotationSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderInitialColor(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderColorSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[4]) / (100.0));
            self.f_sliderArms(arg_0)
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
    fn f_arctan2(&mut self, mut v_l2015_y: f64, mut v_l2015_x: f64) -> f64 {
        if pb::truth((if (v_l2015_x) > (0.0) { 1.0 } else { 0.0 })) {
            return f64::atan(((v_l2015_y) / (v_l2015_x)));
        }
        if pb::truth((if (v_l2015_y) > (0.0) { 1.0 } else { 0.0 })) {
            return (((PI) / (2.0)) - (f64::atan(((v_l2015_x) / (v_l2015_y)))));
        }
        if pb::truth((if (v_l2015_y) < (0.0) { 1.0 } else { 0.0 })) {
            return (((-(PI)) / (2.0)) - (f64::atan(((v_l2015_x) / (v_l2015_y)))));
        }
        if pb::truth((if (v_l2015_x) < (0.0) { 1.0 } else { 0.0 })) {
            return ((PI) + (f64::atan(((v_l2015_y) / (v_l2015_x)))));
        }
        return 1.0;
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l1304_delta: f64) -> f64 {
        self.v_twist = (((wave(
            ({
                let (__arg0,) = (self.v_twistSpeed,);
                self.pb.time(__arg0)
            }),
        )) * (2.0))
            - (1.0));
        self.v_rotation = ({
            let (__arg0,) = (self.v_rotateSpeed,);
            self.pb.time(__arg0)
        });
        self.v_colorShift = ({
            let (__arg0,) = (self.v_colorSpeed,);
            self.pb.time(__arg0)
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l1448_index: f64,
        mut v_l1448_x: f64,
        mut v_l1448_y: f64,
    ) -> f64 {
        self.v_xNorm = (((v_l1448_x) - (0.5)) * (2.0));
        self.v_yNorm = (((v_l1448_y) - (0.5)) * (2.0));
        self.v_dist =
            f64::sqrt((((self.v_xNorm) * (self.v_xNorm)) + ((self.v_yNorm) * (self.v_yNorm))));
        self.v_angle = (((({
            let arg_0: f64 = self.v_yNorm;
            let arg_1: f64 = self.v_xNorm;
            self.f_arctan2(arg_0, arg_1)
        }) + (PI))
            / (PI))
            / (2.0));
        self.v_t = (if pb::truth((if (self.v_twist) < (0.0) { 1.0 } else { 0.0 })) {
            ((self.v_dist) * (self.v_twist))
        } else {
            ((self.v_dist) * (self.v_twist))
        });
        self.v_angle = ((self.v_angle) + ((self.v_t) / (2.0)));
        let _ = ({
            let arg_0: f64 = self.v_angle;
            let arg_1: f64 = self.v_rotation;
            let arg_2: f64 = self.v_dist;
            self.f_setColor(arg_0, arg_1, arg_2)
        });
        f64::NAN
    }
    fn f_setColor(
        &mut self,
        mut v_l1736_angle: f64,
        mut v_l1736_rotation: f64,
        mut v_l1736_dist: f64,
    ) -> f64 {
        self.v_h = ((((v_l1736_angle) * (self.v_arms)) - (v_l1736_rotation)) + (10.0));
        self.v_h = ((self.v_h) - (f64::floor(self.v_h)));
        self.v_s = 1.0;
        self.v_v = (((1.01) - (v_l1736_dist))
            * (if pb::truth((if (self.v_h) < (0.5) { 1.0 } else { 0.0 })) {
                (((self.v_h) * (self.v_h)) * (self.v_h))
            } else {
                self.v_h
            }));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ((((self.v_h) + (self.v_startingColor)) / (2.0)) + (self.v_colorShift)),
                self.v_s,
                self.v_v,
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderArms(&mut self, mut v_l1221_v: f64) -> f64 {
        self.v_arms = (((v_l1221_v) * (2.0)) + (1.0));
        self.v_arms = ((self.v_arms) - ((self.v_arms) - (f64::floor(self.v_arms))));
        f64::NAN
    }
    fn f_sliderColorSpeed(&mut self, mut v_l1096_v: f64) -> f64 {
        self.v_colorSpeed = ({
            v_l1096_v = (if pb::truth(0.0) {
                0.0
            } else {
                ((0.015) / (v_l1096_v))
            });
            v_l1096_v
        });
        f64::NAN
    }
    fn f_sliderInitialColor(&mut self, mut v_l980_v: f64) -> f64 {
        self.v_startingColor = ((v_l980_v) * (2.0));
        f64::NAN
    }
    fn f_sliderRotationSpeed(&mut self, mut v_l805_v: f64) -> f64 {
        self.v_rotateSpeed = ({
            v_l805_v = (if pb::truth(0.0) {
                0.0
            } else {
                ((0.005) / (v_l805_v))
            });
            v_l805_v
        });
        f64::NAN
    }
    fn f_sliderTwistSpeed(&mut self, mut v_l685_v: f64) -> f64 {
        self.v_twistSpeed = ({
            v_l685_v = (if pb::truth(0.0) {
                0.0
            } else {
                ((0.015) / (v_l685_v))
            });
            v_l685_v
        });
        f64::NAN
    }
}
