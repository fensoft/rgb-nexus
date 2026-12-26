// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/zX935L9nsMdpug27m
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: e249ebb093344a691b9caef2e88c18cc8f89fa94ae22b0f1971408036b3f2749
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
    id: "pixelblaze:e249ebb093344a691b9caef2e88c18cc8f89fa94ae22b0f1971408036b3f2749",
    name: "Thunderstorm",
    source: "Pixelblaze",
    sha256: Some("e249ebb093344a691b9caef2e88c18cc8f89fa94ae22b0f1971408036b3f2749"),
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
    v_cloud: f64,
    v_lightning: f64,
    v_loop: f64,
    v_loop2: f64,
    v_speed: f64,
    v_t1: f64,
    v_v: f64,
    v_who: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_cloud = f64::NAN;
        self.v_lightning = f64::NAN;
        self.v_loop = f64::NAN;
        self.v_loop2 = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_who = f64::NAN;
        self.v_speed = 1.0;
        self.v_cloud = 10.0;
        self.v_loop = 0.0;
        self.v_loop2 = 0.0;
        self.v_lightning = 0.0;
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
            self.f_render(arg_0)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l149_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(0.1);
        self.v_loop = ((self.v_loop) + (1.0));
        if pb::truth((if (self.v_loop) > (20.0) { 1.0 } else { 0.0 })) {
            self.v_loop = 0.0;
            self.v_cloud = ((7.0) + (self.pb.random(6.0)));
            let _ = ({
                let old = self.v_loop2;
                self.v_loop2 += 1.0;
                old
            });
        }
        if pb::truth((if (self.v_loop2) == (21.0) { 1.0 } else { 0.0 })) {
            self.v_lightning = 1.0;
        }
        if pb::truth((if (self.v_loop2) == (22.0) { 1.0 } else { 0.0 })) {
            self.v_lightning = 0.0;
            self.v_loop2 = pb::round(self.pb.random(20.0));
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l417_index: f64) -> f64 {
        self.v_who = pb::round(((self.pb.time(0.1)) * (132.0)));
        self.v_v = (if (pb::modulo(((v_l417_index) + (self.v_who)), self.v_speed)) == (1.0) {
            1.0
        } else {
            0.0
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (0.63, 1.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        if pb::truth(
            (if (pb::round(self.pb.random(50.0))) == (10.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                self.pb.hsv(0.1, 1.0, 1.0);
                f64::NAN
            });
        }
        if pb::truth(self.v_lightning) {
            let _ = ({
                self.pb.hsv(0.1, 1.0, 1.0);
                f64::NAN
            });
        }
        if pb::truth(
            (if (v_l417_index) > ((60.0) - (self.v_cloud)) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (1.0, 0.0, ((0.5) + (self.pb.time(0.1))));
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        }
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l78_where: f64) -> f64 {
        self.v_speed = ((pb::round(((v_l78_where) * (132.0)))) + (2.0));
        f64::NAN
    }
}
