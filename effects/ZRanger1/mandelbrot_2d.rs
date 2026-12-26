// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/zt7EPKbLDtvowhLcT
// Git author: zranger1
// Git repository: https://github.com/zranger1/PixelblazePatterns
// Git commit: 6592eeaf4e4d9e269b7cd570bc64d9a6fe731cfd
// Source: https://github.com/zranger1/PixelblazePatterns/blob/6592eeaf4e4d9e269b7cd570bc64d9a6fe731cfd/2D_and_3D/mandelbrot2D.js
// Source SHA-256: ce547e5db73ef29546938f4581903898c38418c1b5609bb06fe984e7da3f01bc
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
    id: "pixelblaze:ce547e5db73ef29546938f4581903898c38418c1b5609bb06fe984e7da3f01bc",
    name: "Mandelbrot 2D",
    source: "Pixelblaze",
    sha256: Some("ce547e5db73ef29546938f4581903898c38418c1b5609bb06fe984e7da3f01bc"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Iterations", "number", 0, 100, 50),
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
    v_cI: f64,
    v_cR: f64,
    v_cX: f64,
    v_cY: f64,
    v_maxIterations: f64,
    v_t1: f64,
    v_t2: f64,
    v_x2: f64,
    v_y2: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_cI = f64::NAN;
        self.v_cR = f64::NAN;
        self.v_cX = f64::NAN;
        self.v_cY = f64::NAN;
        self.v_maxIterations = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_x2 = f64::NAN;
        self.v_y2 = f64::NAN;
        self.v_maxIterations = 15.0;
        self.v_cR = (-(0.94299));
        self.v_cI = 0.3162;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderIterations(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l1828_delta: f64) -> f64 {
        self.v_t1 = (((pb::triangle(self.pb.time(0.2))) - (0.5)) * (2.4));
        self.v_t2 = self.pb.time(0.05);
        self.v_cX = ((self.v_cR) + (self.v_t1));
        self.v_cY = ((self.v_cI) + ((self.v_t1) / (2.5)));
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l2285_index: f64,
        mut v_l2285_x: f64,
        mut v_l2285_y: f64,
    ) -> f64 {
        let mut v_l2285_fX: f64 = f64::NAN;
        let mut v_l2285_fY: f64 = f64::NAN;
        let mut v_l2285_iter: f64 = f64::NAN;
        v_l2285_x = ((v_l2285_x) - (0.5));
        v_l2285_y = ((v_l2285_y) - (0.5));
        v_l2285_iter = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2285_iter;
                        v_l2285_iter += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2285_iter) < (self.v_maxIterations) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_x2 = ((v_l2285_x) * (v_l2285_x));
                self.v_y2 = ((v_l2285_y) * (v_l2285_y));
                if pb::truth(
                    (if ((self.v_x2) + (self.v_y2)) > (4.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l2285_fX = (((self.v_x2) - (self.v_y2)) + (self.v_cX));
                v_l2285_fY = ((((2.0) * (v_l2285_x)) * (v_l2285_y)) + (self.v_cY));
                v_l2285_x = v_l2285_fX;
                v_l2285_y = v_l2285_fY;
            }
        }
        let _ = (if pb::truth(
            (if (v_l2285_iter) < (self.v_maxIterations) {
                1.0
            } else {
                0.0
            }),
        ) {
            ({
                let (__arg0, __arg1, __arg2) = (
                    ((self.v_t2) + ((v_l2285_iter) / (self.v_maxIterations))),
                    1.0,
                    1.0,
                );
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            })
        } else {
            ({
                self.pb.rgb(0.0, 0.0, 0.0);
                f64::NAN
            })
        });
        f64::NAN
    }
    fn f_sliderIterations(&mut self, mut v_l1607_v: f64) -> f64 {
        self.v_maxIterations = ((5.0) + (f64::floor(((v_l1607_v) * (12.0)))));
        f64::NAN
    }
}
