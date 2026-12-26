// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/ZRe9SSgZwo8neirBD
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: b76c8dab2c809d6b569cdf42d0af96d3c5264f052461e853898fabdba821ba8b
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
    id: "pixelblaze:b76c8dab2c809d6b569cdf42d0af96d3c5264f052461e853898fabdba821ba8b",
    name: "ChristmasStretch",
    source: "Pixelblaze",
    sha256: Some("469daac6cc6b943b123f01fd1cb59fe31b93df3ce31c397d6ecc303742fe7564"),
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
    v_blinkrate: f64,
    v_blocksize: f64,
    v_color: f64,
    v_del: f64,
    v_firstcolor: f64,
    v_livecount: f64,
    v_s: f64,
    v_secondcolor: f64,
    v_thirdcolor: f64,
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
        self.v_blinkrate = f64::NAN;
        self.v_blocksize = f64::NAN;
        self.v_color = f64::NAN;
        self.v_del = f64::NAN;
        self.v_firstcolor = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_s = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_thirdcolor = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_thirdcolor = 0.0;
        self.v_firstcolor = 1.0;
        self.v_timer = 0.0;
        self.v_blinkrate = 2000.0;
        self.v_blocksize = 20.0;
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
    fn f_beforeRender(&mut self, mut v_l259_delta: f64) -> f64 {
        self.v_timer = ((self.v_timer) + (v_l259_delta));
        if pb::truth(
            (if (self.v_timer) > (self.v_blinkrate) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_timer = 0.0;
            if pb::truth(
                (if (self.v_firstcolor) == (1.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_firstcolor = 1.3;
                self.v_secondcolor = 1.0;
                self.v_thirdcolor = 1.1;
            } else {
                if pb::truth(
                    (if (self.v_firstcolor) == (1.3) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    self.v_firstcolor = 1.1;
                    self.v_secondcolor = 1.3;
                    self.v_thirdcolor = 1.0;
                } else {
                    self.v_firstcolor = 1.0;
                    self.v_secondcolor = 1.1;
                    self.v_thirdcolor = 1.3;
                }
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l655_index: f64) -> f64 {
        self.v_del = ((self.v_timer) / (self.v_blinkrate));
        if pb::truth(
            (if ((((v_l655_index) / (self.v_blocksize)) + (self.v_del)) % (3.0))
                < ((1.0) - (self.v_del))
            {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_color = self.v_firstcolor;
        } else {
            if pb::truth(
                (if ((((v_l655_index) / (self.v_blocksize)) + (self.v_del)) % (3.0))
                    < ((2.0) - (self.v_del))
                {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_color = self.v_secondcolor;
            } else {
                self.v_color = self.v_thirdcolor;
            }
        }
        if pb::truth((if (self.v_color) == (1.1) { 1.0 } else { 0.0 })) {
            self.v_s = 0.0;
            self.v_v = 0.45;
        } else {
            self.v_s = 1.0;
            self.v_v = 1.0;
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_color, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
