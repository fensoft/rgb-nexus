// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/vkpGsR88dcJmXfevp
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 407dd2334fee59c1526da8e1730b4e84bcd85fc21315ebda243b847f487e0715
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
    id: "pixelblaze:407dd2334fee59c1526da8e1730b4e84bcd85fc21315ebda243b847f487e0715",
    name: "An Intro to Pixelblaze Code",
    source: "Pixelblaze",
    sha256: Some("407dd2334fee59c1526da8e1730b4e84bcd85fc21315ebda243b847f487e0715"),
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
    v_blue: f64,
    v_green: f64,
    v_leadPosition: f64,
    v_red: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_blue = f64::NAN;
        self.v_green = f64::NAN;
        self.v_leadPosition = f64::NAN;
        self.v_red = f64::NAN;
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
            self.f_render(arg_0)
        });
    }
}
impl Kernel {
    fn f_render(&mut self, mut v_l1551_index: f64) -> f64 {
        self.v_red = ({
            self.v_green = ({
                self.v_blue = 0.0;
                self.v_blue
            });
            self.v_green
        });
        self.v_leadPosition = ((self.pb.time(0.08)) * (132.0));
        self.v_red = (if (f64::abs((((self.v_leadPosition) - (v_l1551_index)) - (0.0)))) < (1.0) {
            1.0
        } else {
            0.0
        });
        self.v_green = (if (f64::abs((((self.v_leadPosition) - (v_l1551_index)) - (4.0)))) < (1.0) {
            1.0
        } else {
            0.0
        });
        self.v_blue = (if (f64::abs((((self.v_leadPosition) - (v_l1551_index)) - (8.0)))) < (1.0) {
            1.0
        } else {
            0.0
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_red, self.v_green, self.v_blue);
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
