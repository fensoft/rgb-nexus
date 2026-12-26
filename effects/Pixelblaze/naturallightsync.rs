// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/kRdHmgPMZBDSoh2zT
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 8c557991a535d1de5af27f2186fa63ec3fd9b0e82a1b47ad844b8c7759217a12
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
    id: "pixelblaze:8c557991a535d1de5af27f2186fa63ec3fd9b0e82a1b47ad844b8c7759217a12",
    name: "NaturalLightSync",
    source: "Pixelblaze",
    sha256: Some("8c557991a535d1de5af27f2186fa63ec3fd9b0e82a1b47ad844b8c7759217a12"),
    audio: false,
    clock: true,
    parameters: &[Parameter::new(
        "hubTempo",
        "Tempo (%)",
        "number",
        1,
        300,
        100,
    )],
    create: || Box::new(Pattern::<Kernel>::new(true)),
};

#[derive(Default)]
struct Kernel {
    pb: pb::Runtime,
    palette: Option<Buffer>,
    clock: [f64; 4],
    fuel: u32,
    depth: u8,
    v_b: f64,
    v_ct: f64,
    v_g: f64,
    v_maxTemp: f64,
    v_minTemp: f64,
    v_r: f64,
    v_sunrise: f64,
    v_sunset: f64,
    v_timeOfDay: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_b = f64::NAN;
        self.v_ct = f64::NAN;
        self.v_g = f64::NAN;
        self.v_maxTemp = f64::NAN;
        self.v_minTemp = f64::NAN;
        self.v_r = f64::NAN;
        self.v_sunrise = f64::NAN;
        self.v_sunset = f64::NAN;
        self.v_timeOfDay = f64::NAN;
        self.v_sunrise = 7.0;
        self.v_sunset = 20.0;
        self.v_maxTemp = ((5700.0) / (100.0));
        self.v_minTemp = ((2500.0) / (100.0));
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
    fn f_beforeRender(&mut self, mut v_l1004_delta: f64) -> f64 {
        let mut v_l1004_a: f64 = f64::NAN;
        let mut v_l1004_peak: f64 = f64::NAN;
        self.v_timeOfDay = (((self.clock[0]) + ((self.clock[1]) / (60.0)))
            + (((self.clock[2]) / (60.0)) / (60.0)));
        if pb::truth(
            ({
                let __lhs = (if (self.v_timeOfDay) >= (self.v_sunrise) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_timeOfDay) <= (self.v_sunset) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            v_l1004_peak = ((((self.v_sunset) - (self.v_sunrise)) / (2.0)) + (self.v_sunrise));
            v_l1004_a = (((self.v_minTemp) - (self.v_maxTemp))
                / ({
                    let (__x, __y): (f64, f64) = (((self.v_sunrise) - (v_l1004_peak)), 2.0);
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                }));
            self.v_ct = (((v_l1004_a)
                * ({
                    let (__x, __y): (f64, f64) = (((self.v_timeOfDay) - (v_l1004_peak)), 2.0);
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                }))
                + (self.v_maxTemp));
        } else {
            self.v_ct = self.v_minTemp;
        }
        let _ = ({
            let arg_0: f64 = self.v_ct;
            self.f_ctToRGB(arg_0)
        });
        f64::NAN
    }
    fn f_ctToRGB(&mut self, mut v_l578_ct: f64) -> f64 {
        if pb::truth((if (v_l578_ct) < (67.0) { 1.0 } else { 0.0 })) {
            self.v_r = 1.0;
            self.v_g = (((0.5313) * (f64::ln(v_l578_ct))) - (1.2909));
            if pb::truth((if (v_l578_ct) <= (19.0) { 1.0 } else { 0.0 })) {
                self.v_b = 0.0;
            } else {
                self.v_b = (((0.0223) * (v_l578_ct)) - (0.5063));
            }
        } else {
            self.v_r = ((38.309)
                * ({
                    let (__x, __y): (f64, f64) = (v_l578_ct, (-(0.886)));
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                }));
            self.v_g = ((10.771)
                * ({
                    let (__x, __y): (f64, f64) = (v_l578_ct, (-(0.588)));
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                }));
            self.v_b = 1.0;
        }
        self.v_r = pb::clamp(self.v_r, 0.0, 1.0);
        self.v_g = pb::clamp(self.v_g, 0.0, 1.0);
        self.v_b = pb::clamp(self.v_b, 0.0, 1.0);
        f64::NAN
    }
    fn f_render(&mut self, mut v_l1361_index: f64) -> f64 {
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_r, self.v_g, self.v_b);
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
