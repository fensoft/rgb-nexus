// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/X4S9zmtj3YaTuGixJ
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: cac3b2aef41a9de2a3f1d8e81dbebac2f201b7f3fb54c334cbdd0f2a32f1c7fc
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
    id: "pixelblaze:cac3b2aef41a9de2a3f1d8e81dbebac2f201b7f3fb54c334cbdd0f2a32f1c7fc",
    name: "spiral twirls star 2D",
    source: "Pixelblaze",
    sha256: Some("cac3b2aef41a9de2a3f1d8e81dbebac2f201b7f3fb54c334cbdd0f2a32f1c7fc"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Size", "number", 0, 100, 50),
        Parameter::new("pb1", "Line Width", "number", 0, 100, 50),
        Parameter::new("pb2", "Twist Speed", "number", 0, 100, 50),
        Parameter::new("pb3", "Rotation Speed", "number", 0, 100, 50),
        Parameter::new("pb4", "Initial Color", "number", 0, 100, 50),
        Parameter::new("pb5", "Color Speed", "number", 0, 100, 50),
        Parameter::new("pb6", "Arms", "number", 0, 100, 50),
        Parameter::new("pb7", "Star Rotation", "number", 0, 100, 50),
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
    v_dot: f64,
    v_h: f64,
    v_lineWidth: f64,
    v_objectSize: f64,
    v_pct: f64,
    v_px: f64,
    v_py: f64,
    v_rotateSpeed: f64,
    v_rotation: f64,
    v_starRotateSpeed: f64,
    v_starRotationTimer: Buffer,
    v_startingColor: f64,
    v_twist: f64,
    v_twistSpeed: f64,
    v_v: f64,
    v_x: f64,
    v_y: f64,
    v_z: f64,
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
        self.v_dot = f64::NAN;
        self.v_h = f64::NAN;
        self.v_lineWidth = f64::NAN;
        self.v_objectSize = f64::NAN;
        self.v_pct = f64::NAN;
        self.v_px = f64::NAN;
        self.v_py = f64::NAN;
        self.v_rotateSpeed = f64::NAN;
        self.v_rotation = f64::NAN;
        self.v_starRotateSpeed = f64::NAN;
        self.v_startingColor = f64::NAN;
        self.v_twist = f64::NAN;
        self.v_twistSpeed = f64::NAN;
        self.v_v = f64::NAN;
        self.v_x = f64::NAN;
        self.v_y = f64::NAN;
        self.v_z = f64::NAN;
        self.v_objectSize = 0.4;
        self.v_lineWidth = 0.05;
        self.v_twistSpeed = 0.015;
        self.v_rotateSpeed = 0.002;
        self.v_startingColor = 0.3;
        self.v_colorSpeed = 0.015;
        self.v_starRotateSpeed = 0.002;
        self.v_starRotationTimer = ({
            let arg_0: f64 = self.v_starRotateSpeed;
            self.f_timer(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSize(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderLineWidth(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderTwistSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderRotationSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[4]) / (100.0));
            self.f_sliderInitialColor(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[5]) / (100.0));
            self.f_sliderColorSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[6]) / (100.0));
            self.f_sliderArms(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[7]) / (100.0));
            self.f_sliderStarRotation(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l1654_delta: f64) -> f64 {
        let mut v_l1654_theta: f64 = f64::NAN;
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
        let _ = ({
            self.pb.reset_transform();
            f64::NAN
        });
        let _ = ({
            self.pb.translate((-(0.5)), (-(0.5)));
            f64::NAN
        });
        let _ = ({
            self.pb.scale(2.0, 2.0);
            f64::NAN
        });
        v_l1654_theta = ((TAU)
            * ({
                let arg_0: Buffer = self.v_starRotationTimer.clone();
                self.f_timerNow(arg_0)
            }));
        let _ = ({
            self.pb.rotate(v_l1654_theta);
            f64::NAN
        });
        f64::NAN
    }
    fn f_hexStar(&mut self, mut v_l2748_x: f64, mut v_l2748_y: f64, mut v_l2748_r: f64) -> f64 {
        v_l2748_x = f64::abs(((v_l2748_x) * (1.73205)));
        v_l2748_y = f64::abs(((v_l2748_y) * (1.73205)));
        self.v_dot = ((2.0) * (min((((-(0.5)) * (v_l2748_x)) + ((0.866025) * (v_l2748_y))), 0.0)));
        v_l2748_x = ((v_l2748_x) - ((self.v_dot) * (-(0.5))));
        v_l2748_y = ((v_l2748_y) - ((self.v_dot) * (0.866025)));
        self.v_dot = ((2.0) * (min((((0.866025) * (v_l2748_x)) + ((-(0.5)) * (v_l2748_y))), 0.0)));
        v_l2748_x = ((v_l2748_x) - ((self.v_dot) * (0.866025)));
        v_l2748_y = ((v_l2748_y) - ((self.v_dot) * (-(0.5))));
        v_l2748_x = ((v_l2748_x)
            - (pb::clamp(
                v_l2748_x,
                ((v_l2748_r) * (0.57735)),
                ((v_l2748_r) * (1.73205)),
            )));
        v_l2748_y = ((v_l2748_y) - (v_l2748_r));
        return ((({
            let arg_0: f64 = v_l2748_y;
            self.f_signum(arg_0)
        }) * (hypot(v_l2748_x, v_l2748_y)))
            / (1.73205));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l2583_index: f64) -> f64 {
        self.v_pct = ((v_l2583_index) / (132.0));
        let _ = ({
            let arg_0: f64 = v_l2583_index;
            let arg_1: f64 = self.v_pct;
            self.f_render2D(arg_0, arg_1, 0.5)
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l1945_index: f64,
        mut v_l1945_x: f64,
        mut v_l1945_y: f64,
    ) -> f64 {
        if pb::truth(
            (if ({
                let arg_0: f64 = v_l1945_x;
                let arg_1: f64 = v_l1945_y;
                let arg_2: f64 = self.v_objectSize;
                self.f_hexStar(arg_0, arg_1, arg_2)
            }) > (self.v_lineWidth)
            {
                1.0
            } else {
                0.0
            }),
        ) {
            return f64::NAN;
        }
        self.v_dist = hypot(v_l1945_x, v_l1945_y);
        self.v_angle = ((((atan2(v_l1945_y, v_l1945_x)) + (PI)) / (PI)) / (2.0));
        self.v_angle = ((self.v_angle) + (((self.v_dist) * (self.v_twist)) / (2.0)));
        self.v_h = ((((self.v_angle) * (self.v_arms)) - (self.v_rotation)) + (10.0));
        self.v_h = ((self.v_h) - (f64::floor(self.v_h)));
        self.v_v = (((1.01) - (self.v_dist))
            * (if pb::truth((if (self.v_h) < (0.5) { 1.0 } else { 0.0 })) {
                (((self.v_h) * (self.v_h)) * (self.v_h))
            } else {
                self.v_h
            }));
        self.v_h = ((((self.v_h) + (self.v_startingColor)) / (2.0)) + (self.v_colorShift));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_render3D(
        &mut self,
        mut v_l2345_index: f64,
        mut v_l2345_x0: f64,
        mut v_l2345_y0: f64,
        mut v_l2345_z0: f64,
    ) -> f64 {
        self.v_x = ((v_l2345_x0) / (3.0));
        self.v_y = (((v_l2345_y0) / (3.0)) + (0.68));
        self.v_z = (((v_l2345_z0) / (3.0)) - (0.75));
        self.v_px = ((0.4) * (((1.71) * (self.v_x)) - ((1.71) * (self.v_z))));
        self.v_py = ((0.4) * (((self.v_x) + ((2.0) * (self.v_y))) + (self.v_z)));
        let _ = ({
            let arg_0: f64 = v_l2345_index;
            let arg_1: f64 = self.v_px;
            let arg_2: f64 = self.v_py;
            self.f_render2D(arg_0, arg_1, arg_2)
        });
        f64::NAN
    }
    fn f_signum(&mut self, mut v_l2697_a: f64) -> f64 {
        return ((if (v_l2697_a) > (0.0) { 1.0 } else { 0.0 })
            - (if (v_l2697_a) < (0.0) { 1.0 } else { 0.0 }));
        f64::NAN
    }
    fn f_sliderArms(&mut self, mut v_l1317_v: f64) -> f64 {
        self.v_arms = ((1.0) + (f64::floor(((v_l1317_v) * (2.999)))));
        f64::NAN
    }
    fn f_sliderColorSpeed(&mut self, mut v_l1190_v: f64) -> f64 {
        self.v_colorSpeed = ({
            v_l1190_v = (if pb::truth(0.0) {
                0.0
            } else {
                ((0.015) / (v_l1190_v))
            });
            v_l1190_v
        });
        f64::NAN
    }
    fn f_sliderInitialColor(&mut self, mut v_l1077_v: f64) -> f64 {
        self.v_startingColor = ((v_l1077_v) * (2.0));
        f64::NAN
    }
    fn f_sliderLineWidth(&mut self, mut v_l442_v: f64) -> f64 {
        self.v_lineWidth = (((0.25) * (v_l442_v)) * (v_l442_v));
        f64::NAN
    }
    fn f_sliderRotationSpeed(&mut self, mut v_l907_v: f64) -> f64 {
        self.v_rotateSpeed = ({
            v_l907_v = (if pb::truth(0.0) {
                0.0
            } else {
                ((0.005) / (v_l907_v))
            });
            v_l907_v
        });
        f64::NAN
    }
    fn f_sliderSize(&mut self, mut v_l392_v: f64) -> f64 {
        self.v_objectSize = ((0.9) * (v_l392_v));
        f64::NAN
    }
    fn f_sliderStarRotation(&mut self, mut v_l1408_v: f64) -> f64 {
        self.v_starRotateSpeed = pb::triangle(v_l1408_v);
        self.v_starRotateSpeed = ({
            let (__x, __y): (f64, f64) = (
                10.0,
                ((((self.v_starRotateSpeed) * (self.v_starRotateSpeed)) - (0.5)) * (4.0)),
            );
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        });
        if pb::truth((if (v_l1408_v) < (0.5) { 1.0 } else { 0.0 })) {
            self.v_starRotateSpeed = (-(self.v_starRotateSpeed));
        }
        let _ = ({
            let arg_0: Buffer = self.v_starRotationTimer.clone();
            let arg_1: f64 = self.v_starRotateSpeed;
            self.f_timerSetInterval(arg_0, arg_1)
        });
        f64::NAN
    }
    fn f_sliderTwistSpeed(&mut self, mut v_l791_v: f64) -> f64 {
        self.v_twistSpeed = ({
            v_l791_v = (if pb::truth(0.0) {
                0.0
            } else {
                ((0.015) / (v_l791_v))
            });
            v_l791_v
        });
        f64::NAN
    }
    fn f_timer(&mut self, mut v_l3178_interval: f64) -> Buffer {
        return Buffer::from_vec(vec![0.0, v_l3178_interval]);
        Default::default()
    }
    fn f_timerNow(&mut self, mut v_l3516_timer: Buffer) -> f64 {
        return (((self.pb.time((v_l3516_timer.clone()).get(1.0)))
            + ((v_l3516_timer.clone()).get(0.0)))
            % (1.0));
        f64::NAN
    }
    fn f_timerSetInterval(&mut self, mut v_l3231_timer: Buffer, mut v_l3231_interval: f64) -> f64 {
        let mut v_l3231_p1: f64 = f64::NAN;
        let mut v_l3231_p2: f64 = f64::NAN;
        v_l3231_p1 = self.pb.time((v_l3231_timer.clone()).get(1.0));
        v_l3231_p2 = self.pb.time(v_l3231_interval);
        let _ = ({
            let buf = v_l3231_timer.clone();
            let key = 0.0;
            let val = pb::modulo(
                ((((v_l3231_timer.clone()).get(0.0)) + (v_l3231_p1)) - (v_l3231_p2)),
                1.0,
            );
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l3231_timer.clone();
            let key = 1.0;
            let val = v_l3231_interval;
            buf.set(key, val)
        });
        f64::NAN
    }
}
