// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/eYrAmto2qZbDJ8zuG
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 10f697a2d099f2892186d6ed12afba912f693a0800994cfbab850c8160ae3f6a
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
    id: "pixelblaze:10f697a2d099f2892186d6ed12afba912f693a0800994cfbab850c8160ae3f6a",
    name: "Christmas string lights",
    source: "Pixelblaze",
    sha256: Some("10f697a2d099f2892186d6ed12afba912f693a0800994cfbab850c8160ae3f6a"),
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
    v_brightCenter: f64,
    v_bulbs: f64,
    v_hue: f64,
    v_hues: Buffer,
    v_isBulb: f64,
    v_numHues: f64,
    v_period: f64,
    v_pixBetweenBulbs: f64,
    v_pixPerBulb: f64,
    v_twinkle: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_brightCenter = f64::NAN;
        self.v_bulbs = f64::NAN;
        self.v_hue = f64::NAN;
        self.v_isBulb = f64::NAN;
        self.v_numHues = f64::NAN;
        self.v_period = f64::NAN;
        self.v_pixBetweenBulbs = f64::NAN;
        self.v_pixPerBulb = f64::NAN;
        self.v_twinkle = f64::NAN;
        self.v_numHues = 5.0;
        self.v_hues = Buffer::zeros(self.v_numHues);
        let _ = (self.v_hues.clone()).set(0.0, 0.995);
        let _ = (self.v_hues.clone()).set(1.0, 0.6);
        let _ = (self.v_hues.clone()).set(2.0, 0.35);
        let _ = (self.v_hues.clone()).set(3.0, 0.02);
        let _ = (self.v_hues.clone()).set(4.0, 0.77);
        self.v_pixPerBulb = 3.0;
        self.v_pixBetweenBulbs = 15.0;
        self.v_period = ((self.v_pixPerBulb) + (self.v_pixBetweenBulbs));
        self.v_bulbs = f64::floor(((132.0) / (self.v_period)));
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
    fn f_render(&mut self, mut v_l430_index: f64) -> f64 {
        self.v_hue =
            (self.v_hues.clone()).get((((v_l430_index) / (self.v_period)) % (self.v_numHues)));
        self.v_isBulb = (if ((v_l430_index) % (self.v_period)) < (self.v_pixPerBulb) {
            1.0
        } else {
            0.0
        });
        self.v_brightCenter = ((0.1)
            + ((0.9)
                * (pb::triangle(
                    ((((v_l430_index) % (self.v_period)) + (0.5)) / (self.v_pixPerBulb)),
                ))));
        self.v_brightCenter = ({
            let (__x, __y): (f64, f64) = (self.v_brightCenter, 3.0);
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        });
        self.v_twinkle = (if (self.pb.random(1.0)) < (0.999) {
            1.0
        } else {
            0.0
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                self.v_hue,
                1.0,
                (((self.v_isBulb) * (self.v_brightCenter)) * (self.v_twinkle)),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
