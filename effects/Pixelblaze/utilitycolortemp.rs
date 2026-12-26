// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/ZLA9jgkdWzMvjc3ya
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 428fcc66d9a023fb21049d2cd5ea2d1be41ade52897ea29a24ba6021bd2806de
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
    id: "pixelblaze:428fcc66d9a023fb21049d2cd5ea2d1be41ade52897ea29a24ba6021bd2806de",
    name: "UtilityColorTemp",
    source: "Pixelblaze",
    sha256: Some("428fcc66d9a023fb21049d2cd5ea2d1be41ade52897ea29a24ba6021bd2806de"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Color Temperature", "number", 0, 100, 50),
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
    v_b: f64,
    v_colorTemp: f64,
    v_g: f64,
    v_r: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_b = f64::NAN;
        self.v_colorTemp = f64::NAN;
        self.v_g = f64::NAN;
        self.v_r = f64::NAN;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderColorTemperature(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l1396_delta: f64) -> f64 {
        let mut v_l1396_ct: f64 = f64::NAN;
        v_l1396_ct = (if pb::truth(
            (if (self.v_colorTemp) < (10.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            ({
                v_l1396_ct = ((10.0) + ((70.0) * (wave(self.pb.time(0.07)))));
                v_l1396_ct
            })
        } else {
            self.v_colorTemp
        });
        let _ = ({
            let arg_0: f64 = v_l1396_ct;
            self.f_ctToRGB(arg_0)
        });
        f64::NAN
    }
    fn f_ctToRGB(&mut self, mut v_l994_ct: f64) -> f64 {
        if pb::truth((if (v_l994_ct) < (67.0) { 1.0 } else { 0.0 })) {
            self.v_r = 1.0;
            self.v_g = (((0.5313) * (f64::ln(v_l994_ct))) - (1.2909));
            if pb::truth((if (v_l994_ct) <= (19.0) { 1.0 } else { 0.0 })) {
                self.v_b = 0.0;
            } else {
                self.v_b = (((0.0223) * (v_l994_ct)) - (0.5063));
            }
        } else {
            self.v_r = ((38.309)
                * ({
                    let (__x, __y): (f64, f64) = (v_l994_ct, (-(0.886)));
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                }));
            self.v_g = ((10.771)
                * ({
                    let (__x, __y): (f64, f64) = (v_l994_ct, (-(0.588)));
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
    fn f_render(&mut self, mut v_l1525_index: f64) -> f64 {
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_r, self.v_g, self.v_b);
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderColorTemperature(&mut self, mut v_l929_t: f64) -> f64 {
        self.v_colorTemp = ((v_l929_t) * (150.0));
        f64::NAN
    }
}
