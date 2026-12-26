// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/pHgJjpwd2XwzHrzqm
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Pattern author: ZRanger1
// Source SHA-256: daabd3c29a2d9f9af559e5d0fecac3373ccb75162ac21a1c46aea590725811bc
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
    id: "pixelblaze:daabd3c29a2d9f9af559e5d0fecac3373ccb75162ac21a1c46aea590725811bc",
    name: "Doom Fire",
    source: "Pixelblaze",
    sha256: Some("78c8ab52f319482093bf97e5542a03aa3c320e867ec21b940dfffa2b4571b85d"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Flame Height", "number", 0, 100, 50),
        Parameter::new("pb1", "Dragon Mode", "number", 0, 100, 50),
        Parameter::new("pb2", "Speed", "number", 0, 100, 50),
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
    v_arrayHeight: f64,
    v_arrayWidth: f64,
    v_baseBri: f64,
    v_baseHue: f64,
    v_breathTimer: f64,
    v_bri: f64,
    v_buffer1: Grid,
    v_buffer2: Grid,
    v_c: f64,
    v_dragonMode: f64,
    v_frameTimer: f64,
    v_height: f64,
    v_lastCol: f64,
    v_lastRow: f64,
    v_livecount: f64,
    v_maxCooling: f64,
    v_pb1: Grid,
    v_pb2: Grid,
    v_perturb: f64,
    v_secondcolor: f64,
    v_simulationSpeed: f64,
    v_timer: f64,
    v_width: f64,
    v_wind: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_arrayHeight = f64::NAN;
        self.v_arrayWidth = f64::NAN;
        self.v_baseBri = f64::NAN;
        self.v_baseHue = f64::NAN;
        self.v_breathTimer = f64::NAN;
        self.v_bri = f64::NAN;
        self.v_c = f64::NAN;
        self.v_dragonMode = f64::NAN;
        self.v_frameTimer = f64::NAN;
        self.v_height = f64::NAN;
        self.v_lastCol = f64::NAN;
        self.v_lastRow = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_maxCooling = f64::NAN;
        self.v_perturb = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_simulationSpeed = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_width = f64::NAN;
        self.v_wind = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_width = 16.0;
        self.v_height = 16.0;
        self.v_arrayWidth = ((self.v_width) + (2.0));
        self.v_arrayHeight = ((self.v_height) + (1.0));
        self.v_lastRow = ((self.v_arrayHeight) - (1.0));
        self.v_lastCol = ((self.v_width) + (1.0));
        self.v_buffer1 = Grid::zeros(self.v_arrayWidth);
        self.v_buffer2 = Grid::zeros(self.v_arrayWidth);
        self.v_baseHue = 0.0;
        self.v_baseBri = 0.6;
        self.v_maxCooling = 0.34;
        self.v_dragonMode = 0.0;
        self.v_breathTimer = 0.0;
        self.v_wind = 0.0;
        self.v_frameTimer = 9999.0;
        self.v_simulationSpeed = 60.0;
        self.v_perturb = 1.0;
        self.v_c = 0.0;
        let _ = self.f_allocateFrameBuffers();
        let _ = self.f_initBuffers();
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderFlameHeight(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderDragonMode(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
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
            let arg_1: f64 = x;
            let arg_2: f64 = y;
            self.f_render2D(arg_0, arg_1, arg_2)
        });
    }
}
impl Kernel {
    fn f_allocateFrameBuffers(&mut self) -> f64 {
        let mut v_l2043_i: f64 = f64::NAN;
        v_l2043_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2043_i;
                        v_l2043_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2043_i) < (self.v_arrayWidth) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_buffer1.clone();
                    let key = f64::trunc(v_l2043_i);
                    let val = Buffer::zeros(self.v_arrayHeight);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_buffer2.clone();
                    let key = f64::trunc(v_l2043_i);
                    let val = Buffer::zeros(self.v_arrayHeight);
                    buf.set(key, val)
                });
            }
        }
        self.v_pb1 = self.v_buffer1.clone();
        self.v_pb2 = self.v_buffer2.clone();
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l4001_delta: f64) -> f64 {
        self.v_frameTimer = ((self.v_frameTimer) + (v_l4001_delta));
        if pb::truth(
            (if (self.v_frameTimer) > (self.v_simulationSpeed) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_breathTimer = wave(self.pb.time(0.1));
            let _ = self.f_doFire();
            let _ = (match (self.v_perturb) as usize {
                1 => self.f_perturbNormal(),
                2 => self.f_perturbDragonBreath(),
                3 => self.f_perturbNormal(),
                _ => f64::NAN,
            });
            self.v_frameTimer = 0.0;
        }
        f64::NAN
    }
    fn f_doFire(&mut self) -> f64 {
        let mut v_l3368_r: f64 = f64::NAN;
        let mut v_l3368_x: f64 = f64::NAN;
        let mut v_l3368_y: f64 = f64::NAN;
        let _ = self.f_swapBuffers();
        self.v_wind = ({
            let arg_0: f64 = self.v_wind;
            self.f_getWindDirection(arg_0)
        });
        v_l3368_x = 1.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l3368_x;
                        v_l3368_x += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l3368_x) < (self.v_lastCol) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_c = (((1.0) - (f64::abs((((v_l3368_x) / (self.v_lastCol)) - (0.5)))))
                    * (self.v_wind));
                v_l3368_y = 1.0;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l3368_y;
                                v_l3368_y += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l3368_y) < (self.v_lastRow) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        v_l3368_r = (((self.v_maxCooling) * (self.pb.random(1.0)))
                            * ((v_l3368_y) / (self.v_lastRow)));
                        let _ = ({
                            let buf = (self.v_pb2.clone()).row(f64::trunc(v_l3368_x));
                            let key = f64::trunc(v_l3368_y);
                            let val = max(
                                0.0,
                                ((((self.v_pb1.clone())
                                    .row(f64::trunc(((v_l3368_x) + (self.v_c)))))
                                .get(f64::trunc(((v_l3368_y) + (1.0)))))
                                    - (v_l3368_r)),
                            );
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_getWindDirection(&mut self, mut v_l3003_w: f64) -> f64 {
        if pb::truth(
            (if (self.pb.random(1.0)) < (0.15) {
                1.0
            } else {
                0.0
            }),
        ) {
            return (if pb::truth((if (v_l3003_w) != (0.0) { 1.0 } else { 0.0 })) {
                0.0
            } else {
                ((self.pb.random(3.0)) - (1.0))
            });
        }
        return 0.0;
        f64::NAN
    }
    fn f_hsvPickerHue(
        &mut self,
        mut v_l1561_h: f64,
        mut v_l1561_s: f64,
        mut v_l1561_v: f64,
    ) -> f64 {
        self.v_baseHue = v_l1561_h;
        self.v_baseBri = v_l1561_v;
        f64::NAN
    }
    fn f_initBuffers(&mut self) -> f64 {
        let mut v_l2318_i: f64 = f64::NAN;
        v_l2318_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2318_i;
                        v_l2318_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2318_i) < (self.v_arrayWidth) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = (self.v_pb1.clone()).row(f64::trunc(v_l2318_i));
                    let key = f64::trunc(self.v_lastRow);
                    let val = 1.0;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = (self.v_pb2.clone()).row(f64::trunc(v_l2318_i));
                    let key = f64::trunc(self.v_lastRow);
                    let val = 1.0;
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_perturbDragonBreath(&mut self) -> f64 {
        let mut v_l2494_i: f64 = f64::NAN;
        v_l2494_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2494_i;
                        v_l2494_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2494_i) < (self.v_arrayWidth) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = (self.v_pb2.clone()).row(f64::trunc(v_l2494_i));
                    let key = f64::trunc(self.v_lastRow);
                    let val = ((self.v_breathTimer)
                        + (wave(((-(0.21)) + ((v_l2494_i) / (self.v_arrayWidth))))));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_perturbNormal(&mut self) -> f64 {
        let mut v_l2698_i: f64 = f64::NAN;
        v_l2698_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2698_i;
                        v_l2698_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2698_i) < (self.v_arrayWidth) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = (self.v_pb2.clone()).row(f64::trunc(v_l2698_i));
                    let key = f64::trunc(self.v_lastRow);
                    let val = ((0.8)
                        + ((wave(
                            ((pb::triangle(self.pb.time(0.3)))
                                + ((v_l2698_i) / (self.v_arrayWidth))),
                        )) / (3.0)));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l4192_index: f64,
        mut v_l4192_x: f64,
        mut v_l4192_y: f64,
    ) -> f64 {
        v_l4192_x = ((1.0) + ((v_l4192_x) * (self.v_width)));
        v_l4192_y = ((v_l4192_y) * (self.v_height));
        self.v_bri = ((self.v_pb2.clone()).row(f64::trunc(v_l4192_x))).get(f64::trunc(v_l4192_y));
        self.v_bri = (((self.v_bri) * (self.v_bri)) * (self.v_bri));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ((self.v_baseHue) + ((0.05) * (self.v_bri))),
                ((1.3) - ((self.v_bri) / (4.0))),
                ((self.v_bri) * (self.v_baseBri)),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderDragonMode(&mut self, mut v_l1694_v: f64) -> f64 {
        self.v_dragonMode = (if (v_l1694_v) > (0.5) { 1.0 } else { 0.0 });
        if pb::truth(self.v_dragonMode) {
            self.v_perturb = 2.0;
        } else {
            let _ = self.f_initBuffers();
            self.v_perturb = 3.0;
        }
        f64::NAN
    }
    fn f_sliderFlameHeight(&mut self, mut v_l1625_v: f64) -> f64 {
        self.v_maxCooling = ((0.25) + (((1.0) - (v_l1625_v)) * (0.2)));
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l1947_v: f64) -> f64 {
        self.v_simulationSpeed = ((v_l1947_v) * (200.0));
        f64::NAN
    }
    fn f_swapBuffers(&mut self) -> f64 {
        let mut v_l3119_tmp: Grid = Default::default();
        v_l3119_tmp = self.v_pb1.clone();
        self.v_pb1 = self.v_pb2.clone();
        self.v_pb2 = v_l3119_tmp.clone();
        f64::NAN
    }
}
