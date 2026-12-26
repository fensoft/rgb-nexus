// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/3iTX69rZvzx39SA5r
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: d1304a44b5a78493bb8e9a1cf304d8773a4a73981165a1e28fd3fc3eb7202574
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
    id: "pixelblaze:d1304a44b5a78493bb8e9a1cf304d8773a4a73981165a1e28fd3fc3eb7202574",
    name: "Holiday_Diagonal_Stripes",
    source: "Pixelblaze",
    sha256: Some("d1304a44b5a78493bb8e9a1cf304d8773a4a73981165a1e28fd3fc3eb7202574"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Slope", "number", 0, 100, 50),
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
    v_slope: f64,
    v_time1: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_slope = f64::NAN;
        self.v_time1 = f64::NAN;
        self.v_slope = 0.4;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSlope(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l228_delta: f64) -> f64 {
        self.v_time1 = self.pb.time(0.1);
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l312_index: f64, mut v_l312_x: f64, mut v_l312_y: f64) -> f64 {
        let mut v_l312_pattern: f64 = f64::NAN;
        let mut v_l312_position: f64 = f64::NAN;
        let mut v_l312_tricolor: f64 = f64::NAN;
        v_l312_position = ((v_l312_x) + (((v_l312_y) * (self.v_slope)) * (2.0)));
        v_l312_position = ((v_l312_position) + (self.v_time1));
        v_l312_pattern = wave(((v_l312_position) * (6.0)));
        v_l312_tricolor = ((v_l312_pattern) * (3.0));
        if pb::truth((if (v_l312_tricolor) < (1.0) { 1.0 } else { 0.0 })) {
            return ({
                self.pb.rgb(1.0, 0.0, 0.0);
                f64::NAN
            });
        } else {
            if pb::truth((if (v_l312_tricolor) < (2.0) { 1.0 } else { 0.0 })) {
                return ({
                    self.pb.rgb(1.0, 1.0, 1.0);
                    f64::NAN
                });
            } else {
                return ({
                    self.pb.rgb(0.0, 1.0, 0.0);
                    f64::NAN
                });
            }
        }
        f64::NAN
    }
    fn f_sliderSlope(&mut self, mut v_l177_v: f64) -> f64 {
        self.v_slope = v_l177_v;
        f64::NAN
    }
}
