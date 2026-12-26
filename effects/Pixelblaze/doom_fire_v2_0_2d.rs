// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/iQwYYKEYjnx4yFPZ5
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 97aa797f6eeaa5743f15cf6fd738522a3cacb48aea39684b8dc1ccaa299fcf2a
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
    id: "pixelblaze:97aa797f6eeaa5743f15cf6fd738522a3cacb48aea39684b8dc1ccaa299fcf2a",
    name: "Doom Fire (v2.0) 2D",
    source: "Pixelblaze",
    sha256: Some("cbaa93076b5e7265a8b3db1fcd214a7b88ac1aa8c9bf6d7c29a154e18161ae1f"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Flame Height", "number", 0, 100, 50),
        Parameter::new("pb1", "Wind", "number", 0, 100, 50),
        Parameter::new("pb2", "Dragon Mode", "number", 0, 100, 50),
        Parameter::new("pb3", "Speed", "number", 0, 100, 50),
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
    v_dragonMode: f64,
    v_frameTimer: f64,
    v_height: f64,
    v_lastCol: f64,
    v_lastDragonMode: f64,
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
    v_windDirection: f64,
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
        self.v_dragonMode = f64::NAN;
        self.v_frameTimer = f64::NAN;
        self.v_height = f64::NAN;
        self.v_lastCol = f64::NAN;
        self.v_lastDragonMode = f64::NAN;
        self.v_lastRow = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_maxCooling = f64::NAN;
        self.v_perturb = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_simulationSpeed = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_width = f64::NAN;
        self.v_wind = f64::NAN;
        self.v_windDirection = f64::NAN;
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
        self.v_maxCooling = 0.275;
        self.v_dragonMode = 0.0;
        self.v_breathTimer = 0.0;
        self.v_wind = 0.5;
        self.v_windDirection = 0.0;
        self.v_frameTimer = 9999.0;
        self.v_simulationSpeed = 60.0;
        self.v_perturb = 1.0;
        self.v_lastDragonMode = self.v_dragonMode;
        let _ = self.f_allocateFrameBuffers();
        let _ = self.f_initBuffers();
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderFlameHeight(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderWind(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderDragonMode(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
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
        let mut v_l2440_i: f64 = f64::NAN;
        v_l2440_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2440_i;
                        v_l2440_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2440_i) < (self.v_arrayWidth) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_buffer1.clone();
                    let key = f64::trunc(v_l2440_i);
                    let val = Buffer::zeros(self.v_arrayHeight);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_buffer2.clone();
                    let key = f64::trunc(v_l2440_i);
                    let val = Buffer::zeros(self.v_arrayHeight);
                    buf.set(key, val)
                });
            }
        }
        self.v_pb1 = self.v_buffer1.clone();
        self.v_pb2 = self.v_buffer2.clone();
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l4189_delta: f64) -> f64 {
        self.v_frameTimer = ((self.v_frameTimer) + (v_l4189_delta));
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
        let mut v_l3503_r: f64 = f64::NAN;
        let mut v_l3503_windFx: f64 = f64::NAN;
        let mut v_l3503_x: f64 = f64::NAN;
        let mut v_l3503_y: f64 = f64::NAN;
        let _ = self.f_swapBuffers();
        if pb::truth((if (self.v_wind) > (0.0) { 1.0 } else { 0.0 })) {
            self.v_windDirection = (if pb::truth(
                (if (self.pb.random(1.0)) < (self.v_wind) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                ((f64::floor(self.pb.random(3.0))) - (1.0))
            } else {
                self.v_windDirection
            });
        }
        v_l3503_x = 1.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l3503_x;
                        v_l3503_x += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l3503_x) < (self.v_lastCol) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l3503_y = 1.0;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l3503_y;
                                v_l3503_y += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l3503_y) < (self.v_lastRow) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        v_l3503_r = (({
                            let (__arg0,) = (self.v_maxCooling,);
                            self.pb.random(__arg0)
                        }) * ((v_l3503_y) / (self.v_lastRow)));
                        v_l3503_windFx = ((f64::abs((((self.v_lastRow) / (2.0)) - (v_l3503_y))))
                            / (self.v_lastRow));
                        v_l3503_windFx = ((v_l3503_x)
                            + ((if (self.pb.random(1.0)) < ((0.5) - (v_l3503_windFx)) {
                                1.0
                            } else {
                                0.0
                            }) * (self.v_windDirection)));
                        let _ = ({
                            let buf = (self.v_pb2.clone()).row(f64::trunc(v_l3503_x));
                            let key = f64::trunc(v_l3503_y);
                            let val = max(
                                0.0,
                                ((((self.v_pb1.clone()).row(f64::trunc(v_l3503_windFx)))
                                    .get(f64::trunc(((v_l3503_y) + (1.0)))))
                                    - (v_l3503_r)),
                            );
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_hsvPickerHue(
        &mut self,
        mut v_l1743_h: f64,
        mut v_l1743_s: f64,
        mut v_l1743_v: f64,
    ) -> f64 {
        self.v_baseHue = v_l1743_h;
        self.v_baseBri = v_l1743_v;
        f64::NAN
    }
    fn f_initBuffers(&mut self) -> f64 {
        let mut v_l2715_i: f64 = f64::NAN;
        v_l2715_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2715_i;
                        v_l2715_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2715_i) < (self.v_arrayWidth) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = (self.v_pb1.clone()).row(f64::trunc(v_l2715_i));
                    let key = f64::trunc(self.v_lastRow);
                    let val = 1.0;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = (self.v_pb2.clone()).row(f64::trunc(v_l2715_i));
                    let key = f64::trunc(self.v_lastRow);
                    let val = 1.0;
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_perturbDragonBreath(&mut self) -> f64 {
        let mut v_l2891_i: f64 = f64::NAN;
        v_l2891_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2891_i;
                        v_l2891_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2891_i) < (self.v_arrayWidth) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = (self.v_pb2.clone()).row(f64::trunc(v_l2891_i));
                    let key = f64::trunc(self.v_lastRow);
                    let val = ((self.v_breathTimer)
                        + (wave(((-(0.21)) + ((v_l2891_i) / (self.v_arrayWidth))))));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_perturbNormal(&mut self) -> f64 {
        let mut v_l3095_i: f64 = f64::NAN;
        v_l3095_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l3095_i;
                        v_l3095_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l3095_i) < (self.v_arrayWidth) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = (self.v_pb2.clone()).row(f64::trunc(v_l3095_i));
                    let key = f64::trunc(self.v_lastRow);
                    let val = ((0.9)
                        + ((wave(
                            ((pb::triangle(self.pb.time(0.3)))
                                + ((v_l3095_i) / (self.v_arrayWidth))),
                        )) / (3.0)));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l4385_index: f64,
        mut v_l4385_x: f64,
        mut v_l4385_y: f64,
    ) -> f64 {
        v_l4385_x = ((1.0) + ((v_l4385_x) * (self.v_width)));
        v_l4385_y = ((v_l4385_y) * (self.v_height));
        self.v_bri = ((self.v_pb2.clone()).row(f64::trunc(v_l4385_x))).get(f64::trunc(v_l4385_y));
        self.v_bri = (((self.v_bri) * (self.v_bri)) * (self.v_bri));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ((self.v_baseHue) + ((0.05) * (self.v_bri))),
                ((1.3) - ((self.v_bri) / (4.0))),
                ((self.v_baseBri) * (self.v_bri)),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderDragonMode(&mut self, mut v_l2016_v: f64) -> f64 {
        self.v_dragonMode = (if (v_l2016_v) > (0.5) { 1.0 } else { 0.0 });
        if pb::truth(
            (if (self.v_dragonMode) == (self.v_lastDragonMode) {
                1.0
            } else {
                0.0
            }),
        ) {
            return f64::NAN;
        }
        self.v_lastDragonMode = self.v_dragonMode;
        if pb::truth(self.v_dragonMode) {
            self.v_perturb = 2.0;
        } else {
            let _ = self.f_initBuffers();
            self.v_perturb = 3.0;
        }
        f64::NAN
    }
    fn f_sliderFlameHeight(&mut self, mut v_l1807_v: f64) -> f64 {
        v_l1807_v = ((1.0) - (v_l1807_v));
        v_l1807_v = ((v_l1807_v) * (v_l1807_v));
        self.v_maxCooling = max(((4.0) * (v_l1807_v)), 0.1);
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l2344_v: f64) -> f64 {
        self.v_simulationSpeed = ((v_l2344_v) * (200.0));
        f64::NAN
    }
    fn f_sliderWind(&mut self, mut v_l1897_v: f64) -> f64 {
        self.v_wind = (((v_l1897_v) * (v_l1897_v)) / (2.0));
        if pb::truth((if (self.v_wind) == (0.0) { 1.0 } else { 0.0 })) {
            self.v_windDirection = 0.0;
        }
        f64::NAN
    }
    fn f_swapBuffers(&mut self) -> f64 {
        let mut v_l3263_tmp: Grid = Default::default();
        v_l3263_tmp = self.v_pb1.clone();
        self.v_pb1 = self.v_pb2.clone();
        self.v_pb2 = v_l3263_tmp.clone();
        f64::NAN
    }
}
