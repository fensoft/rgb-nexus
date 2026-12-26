// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/uDifoaigT7KzmgYWE
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: fed7978cc62c47591b8eba0c33f5b878bca54dd600d1855f96f6b56acb160eb0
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
    id: "pixelblaze:fed7978cc62c47591b8eba0c33f5b878bca54dd600d1855f96f6b56acb160eb0",
    name: "Bouncing RGB Balls - 2D",
    source: "Pixelblaze",
    sha256: Some("fed7978cc62c47591b8eba0c33f5b878bca54dd600d1855f96f6b56acb160eb0"),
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
    v_b: f64,
    v_g: f64,
    v_hb: f64,
    v_hg: f64,
    v_hr: f64,
    v_r: f64,
    v_rad_b: f64,
    v_rad_g: f64,
    v_rad_r: f64,
    v_speed: f64,
    v_txb: f64,
    v_txg: f64,
    v_txr: f64,
    v_tyb: f64,
    v_tyg: f64,
    v_tyr: f64,
    v_xb: f64,
    v_xg: f64,
    v_xr: f64,
    v_yb: f64,
    v_yg: f64,
    v_yr: f64,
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
        self.v_hb = f64::NAN;
        self.v_hg = f64::NAN;
        self.v_hr = f64::NAN;
        self.v_r = f64::NAN;
        self.v_rad_b = f64::NAN;
        self.v_rad_g = f64::NAN;
        self.v_rad_r = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_txb = f64::NAN;
        self.v_txg = f64::NAN;
        self.v_txr = f64::NAN;
        self.v_tyb = f64::NAN;
        self.v_tyg = f64::NAN;
        self.v_tyr = f64::NAN;
        self.v_xb = f64::NAN;
        self.v_xg = f64::NAN;
        self.v_xr = f64::NAN;
        self.v_yb = f64::NAN;
        self.v_yg = f64::NAN;
        self.v_yr = f64::NAN;
        self.v_speed = 5.0;
        self.v_txr = ((self.f_randomSpeed(0.1, 0.5)) / (self.v_speed));
        self.v_tyr = ((self.f_randomSpeed(0.1, 0.5)) / (self.v_speed));
        self.v_txg = ((self.f_randomSpeed(0.1, 0.5)) / (self.v_speed));
        self.v_tyg = ((self.f_randomSpeed(0.1, 0.5)) / (self.v_speed));
        self.v_txb = ((self.f_randomSpeed(0.1, 0.5)) / (self.v_speed));
        self.v_tyb = ((self.f_randomSpeed(0.1, 0.5)) / (self.v_speed));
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
    fn f_beforeRender(&mut self, mut v_l668_delta: f64) -> f64 {
        self.v_rad_r = ((0.3) + ((0.2) * (wave(self.pb.time(0.33)))));
        self.v_rad_g = ((0.3) + ((0.2) * (wave(self.pb.time(0.41)))));
        self.v_rad_b = ((0.3) + ((0.2) * (wave(self.pb.time(0.29)))));
        self.v_xr = wave(
            ({
                let (__arg0,) = (self.v_txr,);
                self.pb.time(__arg0)
            }),
        );
        self.v_yr = wave(
            ({
                let (__arg0,) = (self.v_tyr,);
                self.pb.time(__arg0)
            }),
        );
        self.v_xg = wave(
            ({
                let (__arg0,) = (self.v_txg,);
                self.pb.time(__arg0)
            }),
        );
        self.v_yg = wave(
            ({
                let (__arg0,) = (self.v_tyg,);
                self.pb.time(__arg0)
            }),
        );
        self.v_xb = wave(
            ({
                let (__arg0,) = (self.v_txb,);
                self.pb.time(__arg0)
            }),
        );
        self.v_yb = wave(
            ({
                let (__arg0,) = (self.v_tyb,);
                self.pb.time(__arg0)
            }),
        );
        f64::NAN
    }
    fn f_randomSpeed(&mut self, mut v_l246_min: f64, mut v_l246_range: f64) -> f64 {
        return ((v_l246_min) + (self.pb.random(v_l246_range)));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l1060_index: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l1060_index;
            let arg_1: f64 = ((v_l1060_index) / (132.0));
            self.f_render2D(arg_0, arg_1, 0.5)
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l1129_index: f64,
        mut v_l1129_x: f64,
        mut v_l1129_y: f64,
    ) -> f64 {
        self.v_r = 0.0;
        self.v_g = 0.0;
        self.v_b = 0.0;
        self.v_hr = hypot(((v_l1129_x) - (self.v_xr)), ((v_l1129_y) - (self.v_yr)));
        if pb::truth(
            (if (self.v_hr) < (self.v_rad_r) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_r = ((1.0) - ((self.v_hr) / (self.v_rad_r)));
        }
        self.v_hg = hypot(((v_l1129_x) - (self.v_xg)), ((v_l1129_y) - (self.v_yg)));
        if pb::truth(
            (if (self.v_hg) < (self.v_rad_g) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_g = ((1.0) - ((self.v_hg) / (self.v_rad_g)));
        }
        self.v_hb = hypot(((v_l1129_x) - (self.v_xb)), ((v_l1129_y) - (self.v_yb)));
        if pb::truth(
            (if (self.v_hb) < (self.v_rad_b) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_b = ((1.0)
                - ({
                    let (__x, __y): (f64, f64) = (((self.v_hb) / (self.v_rad_b)), 3.0);
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                }));
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_r, self.v_g, self.v_b);
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
