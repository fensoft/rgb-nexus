// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/b6QB2wwGTmxrDJMBd
// Git author: zranger1
// Git repository: https://github.com/zranger1/PixelblazePatterns
// Git commit: 7bc93b37ceca33ba5c575a201e93210d3dd21d1c
// Source: https://github.com/zranger1/PixelblazePatterns/blob/7bc93b37ceca33ba5c575a201e93210d3dd21d1c/2D_and_3D/linedancer2D.js
// Source SHA-256: 5dccbd1d0ed23d32e476b49f96b604c30a63a5e8416343c007dbe0c4f691fcda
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
    id: "pixelblaze:5dccbd1d0ed23d32e476b49f96b604c30a63a5e8416343c007dbe0c4f691fcda",
    name: "Line Dancer 2D",
    source: "Pixelblaze",
    sha256: Some("5dccbd1d0ed23d32e476b49f96b604c30a63a5e8416343c007dbe0c4f691fcda"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Speed", "number", 0, 100, 50),
        Parameter::new("pb1", "Twist", "number", 0, 100, 50),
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
    v_nSides: f64,
    v_outx: f64,
    v_outy: f64,
    v_slice: f64,
    v_speed: f64,
    v_t1: f64,
    v_timebase: f64,
    v_twist: f64,
    v_zoom: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_nSides = f64::NAN;
        self.v_outx = f64::NAN;
        self.v_outy = f64::NAN;
        self.v_slice = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_timebase = f64::NAN;
        self.v_twist = f64::NAN;
        self.v_zoom = f64::NAN;
        self.v_timebase = 0.0;
        self.v_speed = 4.6;
        self.v_twist = 1.75;
        self.v_nSides = 1.0;
        self.v_slice = ((PI) / (self.v_nSides));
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
            self.f_sliderTwist(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l1077_delta: f64) -> f64 {
        self.v_timebase = (((self.v_timebase) + ((v_l1077_delta) / (1000.0))) % (1000.0));
        self.v_t1 = ((self.v_timebase) * (self.v_speed));
        self.v_zoom = wave(self.pb.time(0.075));
        f64::NAN
    }
    fn f_kal(&mut self, mut v_l679_x: f64, mut v_l679_y: f64, mut v_l679_t1: f64) -> f64 {
        let mut v_l679_angle: f64 = f64::NAN;
        let mut v_l679_d: f64 = f64::NAN;
        v_l679_angle = atan2(v_l679_y, v_l679_x);
        v_l679_angle = pb::modulo(v_l679_angle, ((2.0) * (self.v_slice)));
        v_l679_angle = ((v_l679_angle) + ((PI) * (self.v_timebase)));
        v_l679_d = hypot(v_l679_x, v_l679_y);
        self.v_outx = ((v_l679_d) * (f64::cos(v_l679_angle)));
        self.v_outy = ((v_l679_d) * (f64::sin(v_l679_angle)));
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l1209_index: f64,
        mut v_l1209_x: f64,
        mut v_l1209_y: f64,
    ) -> f64 {
        let mut v_l1209_b: f64 = f64::NAN;
        let mut v_l1209_h: f64 = f64::NAN;
        let mut v_l1209_radius: f64 = f64::NAN;
        let mut v_l1209_theta: f64 = f64::NAN;
        if pb::truth((if (self.v_nSides) > (1.0) { 1.0 } else { 0.0 })) {
            let _ = ({
                let arg_0: f64 = v_l1209_x;
                let arg_1: f64 = v_l1209_y;
                let arg_2: f64 = self.v_t1;
                self.f_kal(arg_0, arg_1, arg_2)
            });
            v_l1209_x = self.v_outx;
            v_l1209_y = self.v_outy;
        }
        v_l1209_radius = ((self.v_twist) - ((hypot(v_l1209_x, v_l1209_y)) * (2.4)));
        v_l1209_theta =
            (((v_l1209_radius) * (v_l1209_radius)) * (f64::sin(((v_l1209_radius) + (self.v_t1)))));
        v_l1209_x =
            (((f64::cos(v_l1209_theta)) * (v_l1209_x)) - ((f64::sin(v_l1209_theta)) * (v_l1209_y)));
        v_l1209_b = ((1.0) - (wave((((v_l1209_x) * (4.6)) * (self.v_zoom)))));
        v_l1209_h = ((((v_l1209_x) * (self.v_zoom)) + (self.v_zoom)) + ((v_l1209_theta) / (TAU)));
        let _ = ({
            self.pb.hsv(v_l1209_h, 1.0, ((v_l1209_b) * (v_l1209_b)));
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderReflections(&mut self, mut v_l464_v: f64) -> f64 {
        self.v_nSides = ((1.0) + (f64::floor(((6.0) * (v_l464_v)))));
        self.v_slice = ((PI) / (self.v_nSides));
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l362_v: f64) -> f64 {
        self.v_speed = ((1.0) + ((9.0) * (v_l362_v)));
        f64::NAN
    }
    fn f_sliderTwist(&mut self, mut v_l410_v: f64) -> f64 {
        self.v_twist = ((1.25) + ((0.75) * (v_l410_v)));
        f64::NAN
    }
}
