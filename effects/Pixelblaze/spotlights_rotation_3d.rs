// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/Fvhhj7uo6xaDciS46
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: c5e2e29f2b9932df97faefefc9388d65d941cda18f47d07e90f1b47072ce6df1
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
    id: "pixelblaze:c5e2e29f2b9932df97faefefc9388d65d941cda18f47d07e90f1b47072ce6df1",
    name: "spotlights / rotation 3D",
    source: "Pixelblaze",
    sha256: Some("c5e2e29f2b9932df97faefefc9388d65d941cda18f47d07e90f1b47072ce6df1"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Scale Mod", "number", 0, 100, 50),
        Parameter::new("pb1", "Speed Mod", "number", 0, 100, 50),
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
    v_R: Grid,
    v_ccosa: f64,
    v_cosa: f64,
    v_dist: f64,
    v_i: f64,
    v_length: f64,
    v_rx: f64,
    v_ry: f64,
    v_rz: f64,
    v_scale: f64,
    v_scaleMod: f64,
    v_sina: f64,
    v_speed: f64,
    v_speedMod: f64,
    v_t1: f64,
    v_t2: f64,
    v_t3: f64,
    v_t4: f64,
    v_x: f64,
    v_xsina: f64,
    v_xyccosa: f64,
    v_xzccosa: f64,
    v_y: f64,
    v_ysina: f64,
    v_yzccosa: f64,
    v_z: f64,
    v_zsina: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_ccosa = f64::NAN;
        self.v_cosa = f64::NAN;
        self.v_dist = f64::NAN;
        self.v_i = f64::NAN;
        self.v_length = f64::NAN;
        self.v_rx = f64::NAN;
        self.v_ry = f64::NAN;
        self.v_rz = f64::NAN;
        self.v_scale = f64::NAN;
        self.v_scaleMod = f64::NAN;
        self.v_sina = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_speedMod = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_t3 = f64::NAN;
        self.v_t4 = f64::NAN;
        self.v_x = f64::NAN;
        self.v_xsina = f64::NAN;
        self.v_xyccosa = f64::NAN;
        self.v_xzccosa = f64::NAN;
        self.v_y = f64::NAN;
        self.v_ysina = f64::NAN;
        self.v_yzccosa = f64::NAN;
        self.v_z = f64::NAN;
        self.v_zsina = f64::NAN;
        self.v_scaleMod = 1.0;
        self.v_speedMod = 0.25;
        self.v_R = Grid::zeros(3.0);
        let _ = ({
            self.v_i = 0.0;
            self.v_i
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_i;
                        self.v_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (self.v_i) < (3.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_R.clone();
                    let key = self.v_i;
                    let val = Buffer::zeros(3.0);
                    buf.set(key, val)
                });
            }
        }
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderScaleMod(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderSpeedMod(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l554_delta: f64) -> f64 {
        self.v_scale = ((self.v_scaleMod) / ((PI) * (PI)));
        self.v_speed = self.v_speedMod;
        self.v_t1 = (((2.0)
            * (pb::triangle(
                ({
                    let (__arg0,) = (((0.03) / (self.v_speed)),);
                    self.pb.time(__arg0)
                }),
            )))
            - (1.0));
        self.v_t2 = (((2.0)
            * (pb::triangle(
                ({
                    let (__arg0,) = (((0.04) / (self.v_speed)),);
                    self.pb.time(__arg0)
                }),
            )))
            - (1.0));
        self.v_t3 = (((2.0)
            * (pb::triangle(
                ({
                    let (__arg0,) = (((0.05) / (self.v_speed)),);
                    self.pb.time(__arg0)
                }),
            )))
            - (1.0));
        self.v_t4 = ({
            let (__arg0,) = (((0.02) / (self.v_speed)),);
            self.pb.time(__arg0)
        });
        let _ = ({
            let arg_0: f64 = self.v_t1;
            let arg_1: f64 = self.v_t2;
            let arg_2: f64 = self.v_t3;
            let arg_3: f64 = ((self.v_t4) * (TAU));
            self.f_setupRotationMatrix(arg_0, arg_1, arg_2, arg_3)
        });
        f64::NAN
    }
    fn f_render(&mut self, mut v_l2357_index: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l2357_index;
            let arg_1: f64 = (((v_l2357_index) / (132.0)) * (2.0));
            self.f_render3D(arg_0, arg_1, 0.0, 0.0)
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l2253_index: f64,
        mut v_l2253_x: f64,
        mut v_l2253_y: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l2253_index;
            let arg_1: f64 = v_l2253_x;
            let arg_2: f64 = v_l2253_y;
            self.f_render3D(arg_0, arg_1, arg_2, 0.0)
        });
        f64::NAN
    }
    fn f_render3D(
        &mut self,
        mut v_l1126_index: f64,
        mut v_l1126__x: f64,
        mut v_l1126__y: f64,
        mut v_l1126__z: f64,
    ) -> f64 {
        self.v_x = ((v_l1126__x) - (0.5));
        self.v_y = ((v_l1126__y) - (0.5));
        self.v_z = ((v_l1126__z) - (0.5));
        let _ = ({
            let arg_0: f64 = self.v_x;
            let arg_1: f64 = self.v_y;
            let arg_2: f64 = self.v_z;
            self.f_rotate3D(arg_0, arg_1, arg_2)
        });
        self.v_dist = ((f64::abs(self.v_rz))
            - (f64::sqrt(
                ((((self.v_rx) * (self.v_rx)) / (self.v_scale))
                    + (((self.v_ry) * (self.v_ry)) / (self.v_scale))),
            )));
        self.v_dist = pb::clamp(self.v_dist, (-(1.0)), 1.0);
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                self.v_x,
                ((1.0) - (self.v_dist)),
                ({
                    let (__x, __y): (f64, f64) = (((1.0) + (self.v_dist)), 4.0);
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                }),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_rotate3D(&mut self, mut v_l3735_x: f64, mut v_l3735_y: f64, mut v_l3735_z: f64) -> f64 {
        self.v_rx = ((((((self.v_R.clone()).row(0.0)).get(0.0)) * (v_l3735_x))
            + ((((self.v_R.clone()).row(0.0)).get(1.0)) * (v_l3735_y)))
            + ((((self.v_R.clone()).row(0.0)).get(2.0)) * (v_l3735_z)));
        self.v_ry = ((((((self.v_R.clone()).row(1.0)).get(0.0)) * (v_l3735_x))
            + ((((self.v_R.clone()).row(1.0)).get(1.0)) * (v_l3735_y)))
            + ((((self.v_R.clone()).row(1.0)).get(2.0)) * (v_l3735_z)));
        self.v_rz = ((((((self.v_R.clone()).row(2.0)).get(0.0)) * (v_l3735_x))
            + ((((self.v_R.clone()).row(2.0)).get(1.0)) * (v_l3735_y)))
            + ((((self.v_R.clone()).row(2.0)).get(2.0)) * (v_l3735_z)));
        f64::NAN
    }
    fn f_setupRotationMatrix(
        &mut self,
        mut v_l2760_ux: f64,
        mut v_l2760_uy: f64,
        mut v_l2760_uz: f64,
        mut v_l2760_angle: f64,
    ) -> f64 {
        self.v_length = f64::sqrt(
            ((((v_l2760_ux) * (v_l2760_ux)) + ((v_l2760_uy) * (v_l2760_uy)))
                + ((v_l2760_uz) * (v_l2760_uz))),
        );
        v_l2760_ux = ((v_l2760_ux) / (self.v_length));
        v_l2760_uy = ((v_l2760_uy) / (self.v_length));
        v_l2760_uz = ((v_l2760_uz) / (self.v_length));
        self.v_cosa = f64::cos(v_l2760_angle);
        self.v_sina = f64::sin(v_l2760_angle);
        self.v_ccosa = ((1.0) - (self.v_cosa));
        self.v_xyccosa = (((v_l2760_ux) * (v_l2760_uy)) * (self.v_ccosa));
        self.v_xzccosa = (((v_l2760_ux) * (v_l2760_uz)) * (self.v_ccosa));
        self.v_yzccosa = (((v_l2760_uy) * (v_l2760_uz)) * (self.v_ccosa));
        self.v_xsina = ((v_l2760_ux) * (self.v_sina));
        self.v_ysina = ((v_l2760_uy) * (self.v_sina));
        self.v_zsina = ((v_l2760_uz) * (self.v_sina));
        let _ = ({
            let buf = (self.v_R.clone()).row(0.0);
            let key = 0.0;
            let val = ((self.v_cosa) + (((v_l2760_ux) * (v_l2760_ux)) * (self.v_ccosa)));
            buf.set(key, val)
        });
        let _ = ({
            let buf = (self.v_R.clone()).row(0.0);
            let key = 1.0;
            let val = ((self.v_xyccosa) - (self.v_zsina));
            buf.set(key, val)
        });
        let _ = ({
            let buf = (self.v_R.clone()).row(0.0);
            let key = 2.0;
            let val = ((self.v_xzccosa) + (self.v_ysina));
            buf.set(key, val)
        });
        let _ = ({
            let buf = (self.v_R.clone()).row(1.0);
            let key = 0.0;
            let val = ((self.v_xyccosa) + (self.v_zsina));
            buf.set(key, val)
        });
        let _ = ({
            let buf = (self.v_R.clone()).row(1.0);
            let key = 1.0;
            let val = ((self.v_cosa) + (((v_l2760_uy) * (v_l2760_uy)) * (self.v_ccosa)));
            buf.set(key, val)
        });
        let _ = ({
            let buf = (self.v_R.clone()).row(1.0);
            let key = 2.0;
            let val = ((self.v_yzccosa) - (self.v_xsina));
            buf.set(key, val)
        });
        let _ = ({
            let buf = (self.v_R.clone()).row(2.0);
            let key = 0.0;
            let val = ((self.v_xzccosa) - (self.v_ysina));
            buf.set(key, val)
        });
        let _ = ({
            let buf = (self.v_R.clone()).row(2.0);
            let key = 1.0;
            let val = ((self.v_yzccosa) + (self.v_xsina));
            buf.set(key, val)
        });
        let _ = ({
            let buf = (self.v_R.clone()).row(2.0);
            let key = 2.0;
            let val = ((self.v_cosa) + (((v_l2760_uz) * (v_l2760_uz)) * (self.v_ccosa)));
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_sliderScaleMod(&mut self, mut v_l425_v: f64) -> f64 {
        self.v_scaleMod = ((1.0) + (f64::floor(((v_l425_v) * (5.999)))));
        f64::NAN
    }
    fn f_sliderSpeedMod(&mut self, mut v_l488_v: f64) -> f64 {
        self.v_speedMod = ((0.15) + (f64::floor(((v_l488_v) * (1.999)))));
        f64::NAN
    }
}
