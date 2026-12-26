// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/2g6JZPLpq8XPFeP2s
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: b1c79a8ba89512b5d424ab0c1a62d6945236db64ed6b49d87ffcaf0dee664de0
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
    id: "pixelblaze:b1c79a8ba89512b5d424ab0c1a62d6945236db64ed6b49d87ffcaf0dee664de0",
    name: "tree setup pattern",
    source: "Pixelblaze",
    sha256: Some("6887a44b54ffae6914010fdcb3a380ec08f5431a0ef940e999eeb6c56cfb0ad2"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Stripyness", "number", 0, 100, 50),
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
    v_h: f64,
    v_livecount: f64,
    v_secondcolor: f64,
    v_stripyness: f64,
    v_timer: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_h = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_stripyness = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_stripyness = 0.5;
        let _ = ({
            self.pb.reset_transform();
            f64::NAN
        });
        let _ = ({
            self.pb.translate3d((-(0.5)), (-(0.5)), (-(0.5)));
            f64::NAN
        });
        let _ = ({
            self.pb.rotate(((PI) / (4.0)));
            f64::NAN
        });
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderStripyness(arg_0)
        });
    }
    fn advance(&mut self, dt: f64, ctx: &Context, clock: [f64; 4]) {
        self.fuel = 1000000;
        self.clock = clock;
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
    fn f_render3D(
        &mut self,
        mut v_l321_index: f64,
        mut v_l321_x: f64,
        mut v_l321_y: f64,
        mut v_l321_z: f64,
    ) -> f64 {
        let mut v_l321_angle: f64 = f64::NAN;
        v_l321_angle = (((atan2(v_l321_y, v_l321_x)) + (PI)) / (TAU));
        self.v_h = ((f64::floor(((v_l321_angle) * (4.0)))) / (4.0));
        self.v_v = pb::triangle(((v_l321_angle) * (4.0)));
        self.v_v = (if (self.v_v) > (self.v_stripyness) {
            1.0
        } else {
            0.0
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderStripyness(&mut self, mut v_l154_v: f64) -> f64 {
        self.v_stripyness = v_l154_v;
        f64::NAN
    }
}
