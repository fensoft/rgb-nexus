// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/eCZZDTeyo8dukuWrw
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Pattern author: ZRanger1
// Source SHA-256: e931b84f9bae2f9593bdad3ccba293781a91df8b624cfd862f732cf7098a5a97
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
    id: "pixelblaze:e931b84f9bae2f9593bdad3ccba293781a91df8b624cfd862f732cf7098a5a97",
    name: "Cyclic Cellular Automata 2D",
    source: "Pixelblaze",
    sha256: Some("d2e60136bdd201f8e4da00e2094ed16c9f417686e66649a436fe7b7a0c338091"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Speed", "number", 0, 100, 50),
        Parameter::new("pb1", "Lifetime", "number", 0, 100, 50),
        Parameter::new("pb2", "Mode", "number", 0, 100, 50),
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
    v_buffer1: Grid,
    v_buffer2: Grid,
    v_calcNextGen: f64,
    v_currentState: Grid,
    v_excited: f64,
    v_frameTimer: f64,
    v_height: f64,
    v_lastState: Grid,
    v_lifetime: f64,
    v_livecount: f64,
    v_mode: f64,
    v_nextVal: f64,
    v_numStates: f64,
    v_patternTimer: f64,
    v_pb1: Grid,
    v_pb2: Grid,
    v_refractory: f64,
    v_secondcolor: f64,
    v_speed: f64,
    v_sum: f64,
    v_threshold: f64,
    v_timer: f64,
    v_width: f64,
    v_xm: f64,
    v_xp: f64,
    v_ym: f64,
    v_yp: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_calcNextGen = f64::NAN;
        self.v_excited = f64::NAN;
        self.v_frameTimer = f64::NAN;
        self.v_height = f64::NAN;
        self.v_lifetime = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_mode = f64::NAN;
        self.v_nextVal = f64::NAN;
        self.v_numStates = f64::NAN;
        self.v_patternTimer = f64::NAN;
        self.v_refractory = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_sum = f64::NAN;
        self.v_threshold = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_width = f64::NAN;
        self.v_xm = f64::NAN;
        self.v_xp = f64::NAN;
        self.v_ym = f64::NAN;
        self.v_yp = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_width = 16.0;
        self.v_height = 16.0;
        self.v_buffer1 = Grid::zeros(self.v_height);
        self.v_buffer2 = Grid::zeros(self.v_height);
        self.v_numStates = 24.0;
        self.v_speed = 60.0;
        self.v_lifetime = 10000.0;
        self.v_excited = 0.03;
        self.v_refractory = 0.64;
        self.v_threshold = 1.0;
        self.v_mode = 0.0;
        self.v_calcNextGen = 1.0;
        self.v_nextVal = 1.0;
        self.v_frameTimer = 9999.0;
        self.v_patternTimer = 9999.0;
        self.v_xm = 0.0;
        self.v_xp = 0.0;
        self.v_ym = 0.0;
        self.v_yp = 0.0;
        let _ = self.f_allocateFrameBuffers();
        self.v_sum = 0.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderLifetime(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderMode(arg_0)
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
        let mut v_l5635_i: f64 = f64::NAN;
        v_l5635_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l5635_i;
                        v_l5635_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l5635_i) < (self.v_height) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_buffer1.clone();
                    let key = f64::trunc(v_l5635_i);
                    let val = Buffer::zeros(self.v_width);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_buffer2.clone();
                    let key = f64::trunc(v_l5635_i);
                    let val = Buffer::zeros(self.v_width);
                    buf.set(key, val)
                });
            }
        }
        self.v_pb1 = self.v_buffer1.clone();
        self.v_pb2 = self.v_buffer2.clone();
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l7991_delta: f64) -> f64 {
        self.v_frameTimer = ((self.v_frameTimer) + (v_l7991_delta));
        self.v_patternTimer = ((self.v_patternTimer) + (v_l7991_delta));
        if pb::truth(
            ({
                let __lhs = (if (self.v_sum) == (0.0) { 1.0 } else { 0.0 });
                if !pb::truth(__lhs) {
                    ({
                        let __lhs = self.v_lifetime;
                        if pb::truth(__lhs) {
                            (if (self.v_patternTimer) > (self.v_lifetime) {
                                1.0
                            } else {
                                0.0
                            })
                        } else {
                            __lhs
                        }
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            let _ = self.f_seedCA();
            self.v_patternTimer = 0.0;
        }
        if pb::truth(
            (if (self.v_frameTimer) > (self.v_speed) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_sum = 0.0;
            let _ = (match (self.v_calcNextGen) as usize {
                1 => self.f_doGenerationGH(),
                2 => self.f_doGenerationCCA(),
                3 => self.f_doGenerationGH(),
                _ => f64::NAN,
            });
            self.v_frameTimer = 0.0;
        }
        f64::NAN
    }
    fn f_doGenerationCCA(&mut self) -> f64 {
        let mut v_l7352_s: f64 = f64::NAN;
        let mut v_l7352_x: f64 = f64::NAN;
        let mut v_l7352_y: f64 = f64::NAN;
        let _ = self.f_swapBuffers();
        v_l7352_y = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l7352_y;
                        v_l7352_y += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l7352_y) < (self.v_height) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_yp = (((v_l7352_y) + (1.0)) % (self.v_height));
                self.v_ym = (if pb::truth((if (v_l7352_y) > (0.0) { 1.0 } else { 0.0 })) {
                    ((v_l7352_y) - (1.0))
                } else {
                    ((self.v_height) - (1.0))
                });
                v_l7352_x = 0.0;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l7352_x;
                                v_l7352_x += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l7352_x) < (self.v_width) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        self.v_xm = (if pb::truth((if (v_l7352_x) > (0.0) { 1.0 } else { 0.0 })) {
                            ((v_l7352_x) - (1.0))
                        } else {
                            ((self.v_width) - (1.0))
                        });
                        self.v_xp = (((v_l7352_x) + (1.0)) % (self.v_width));
                        self.v_nextVal = (((((self.v_pb1.clone()).row(f64::trunc(v_l7352_x)))
                            .get(f64::trunc(v_l7352_y)))
                            + (1.0))
                            % (self.v_numStates));
                        v_l7352_s = ({
                            let arg_0: f64 = v_l7352_x;
                            let arg_1: f64 = v_l7352_y;
                            let arg_2: Grid = self.v_pb1.clone();
                            self.f_sumNeighborhood8(arg_0, arg_1, arg_2)
                        });
                        let _ = ({
                            let buf = (self.v_pb2.clone()).row(f64::trunc(v_l7352_x));
                            let key = f64::trunc(v_l7352_y);
                            let val = (if pb::truth(
                                (if (v_l7352_s) >= (self.v_threshold) {
                                    1.0
                                } else {
                                    0.0
                                }),
                            ) {
                                self.v_nextVal
                            } else {
                                ((self.v_pb1.clone()).row(f64::trunc(v_l7352_x)))
                                    .get(f64::trunc(v_l7352_y))
                            });
                            buf.set(key, val)
                        });
                        self.v_sum = ((self.v_sum)
                            + (if (((self.v_pb2.clone()).row(f64::trunc(v_l7352_x)))
                                .get(f64::trunc(v_l7352_y)))
                                != (((self.v_pb1.clone()).row(f64::trunc(v_l7352_x)))
                                    .get(f64::trunc(v_l7352_y)))
                            {
                                1.0
                            } else {
                                0.0
                            }));
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_doGenerationGH(&mut self) -> f64 {
        let mut v_l6724_x: f64 = f64::NAN;
        let mut v_l6724_y: f64 = f64::NAN;
        let _ = self.f_swapBuffers();
        self.v_nextVal = 1.0;
        v_l6724_y = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l6724_y;
                        v_l6724_y += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l6724_y) < (self.v_height) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_yp = (((v_l6724_y) + (1.0)) % (self.v_height));
                self.v_ym = (if pb::truth((if (v_l6724_y) > (0.0) { 1.0 } else { 0.0 })) {
                    ((v_l6724_y) - (1.0))
                } else {
                    ((self.v_height) - (1.0))
                });
                v_l6724_x = 0.0;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l6724_x;
                                v_l6724_x += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l6724_x) < (self.v_width) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        self.v_xm = (if pb::truth((if (v_l6724_x) > (0.0) { 1.0 } else { 0.0 })) {
                            ((v_l6724_x) - (1.0))
                        } else {
                            ((self.v_width) - (1.0))
                        });
                        self.v_xp = (((v_l6724_x) + (1.0)) % (self.v_width));
                        if pb::truth(
                            (if (((self.v_pb1.clone()).row(f64::trunc(v_l6724_x)))
                                .get(f64::trunc(v_l6724_y)))
                                == (0.0)
                            {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            let _ = ({
                                let buf = (self.v_pb2.clone()).row(f64::trunc(v_l6724_x));
                                let key = f64::trunc(v_l6724_y);
                                let val = (if ({
                                    let arg_0: f64 = v_l6724_x;
                                    let arg_1: f64 = v_l6724_y;
                                    let arg_2: Grid = self.v_pb1.clone();
                                    self.f_sumNeighborhood4(arg_0, arg_1, arg_2)
                                }) >= (self.v_threshold)
                                {
                                    1.0
                                } else {
                                    0.0
                                });
                                buf.set(key, val)
                            });
                        } else {
                            let _ = ({
                                let buf = (self.v_pb2.clone()).row(f64::trunc(v_l6724_x));
                                let key = f64::trunc(v_l6724_y);
                                let val = (((((self.v_pb1.clone()).row(f64::trunc(v_l6724_x)))
                                    .get(f64::trunc(v_l6724_y)))
                                    + (1.0))
                                    % (self.v_numStates));
                                buf.set(key, val)
                            });
                        }
                        self.v_sum = ((self.v_sum)
                            + (((self.v_pb2.clone()).row(f64::trunc(v_l6724_x)))
                                .get(f64::trunc(v_l6724_y))));
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l8600_index: f64,
        mut v_l8600_x: f64,
        mut v_l8600_y: f64,
    ) -> f64 {
        let mut v_l8600_cell: f64 = f64::NAN;
        let mut v_l8600_state: f64 = f64::NAN;
        v_l8600_x = ((v_l8600_x) * (self.v_width));
        v_l8600_y = ((v_l8600_y) * (self.v_height));
        v_l8600_cell = ((self.v_pb2.clone()).row(f64::trunc(v_l8600_x))).get(f64::trunc(v_l8600_y));
        v_l8600_state = ((v_l8600_cell) / (self.v_numStates));
        let _ = ({
            self.pb.hsv(v_l8600_state, 1.0, wave(v_l8600_state));
            f64::NAN
        });
        f64::NAN
    }
    fn f_seedCA(&mut self) -> f64 {
        if pb::truth(self.v_mode) {
            let _ = self.f_seedCCA();
        } else {
            let _ = ({
                let arg_0: f64 = self.v_excited;
                let arg_1: f64 = self.v_refractory;
                self.f_seedGH(arg_0, arg_1)
            });
        }
        f64::NAN
    }
    fn f_seedCCA(&mut self) -> f64 {
        let mut v_l4260_i: f64 = f64::NAN;
        let mut v_l4260_x: f64 = f64::NAN;
        let mut v_l4260_y: f64 = f64::NAN;
        v_l4260_x = 0.0;
        v_l4260_y = 0.0;
        v_l4260_i = 0.0;
        self.v_lastState = self.v_buffer1.clone();
        self.v_currentState = self.v_buffer2.clone();
        let _ = ({
            v_l4260_y = 0.0;
            v_l4260_y
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l4260_y;
                        v_l4260_y += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l4260_y) < (self.v_height) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    v_l4260_x = 0.0;
                    v_l4260_x
                });
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l4260_x;
                                v_l4260_x += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l4260_x) < (self.v_width) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        let _ = ({
                            let buf = (self.v_currentState.clone()).row(f64::trunc(v_l4260_x));
                            let key = f64::trunc(v_l4260_y);
                            let val = f64::floor(
                                ({
                                    let (__arg0,) = (self.v_numStates,);
                                    self.pb.random(__arg0)
                                }),
                            );
                            buf.set(key, val)
                        });
                        let _ = ({
                            let buf = (self.v_lastState.clone()).row(f64::trunc(v_l4260_x));
                            let key = f64::trunc(v_l4260_y);
                            let val = ((self.v_currentState.clone()).row(f64::trunc(v_l4260_x)))
                                .get(f64::trunc(v_l4260_y));
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_seedGH(&mut self, mut v_l4780_probX: f64, mut v_l4780_probR: f64) -> f64 {
        let mut v_l4780_i: f64 = f64::NAN;
        let mut v_l4780_x: f64 = f64::NAN;
        let mut v_l4780_y: f64 = f64::NAN;
        v_l4780_x = 0.0;
        v_l4780_y = 0.0;
        v_l4780_i = 0.0;
        self.v_pb1 = self.v_buffer1.clone();
        self.v_pb2 = self.v_buffer2.clone();
        let _ = ({
            v_l4780_y = 0.0;
            v_l4780_y
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l4780_y;
                        v_l4780_y += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l4780_y) < (self.v_height) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    v_l4780_x = 0.0;
                    v_l4780_x
                });
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l4780_x;
                                v_l4780_x += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l4780_x) < (self.v_width) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        let _ = ({
                            let buf = (self.v_pb1.clone()).row(f64::trunc(v_l4780_x));
                            let key = f64::trunc(v_l4780_y);
                            let val = 0.0;
                            buf.set(key, val)
                        });
                        let _ = ({
                            let buf = (self.v_pb2.clone()).row(f64::trunc(v_l4780_x));
                            let key = f64::trunc(v_l4780_y);
                            let val = 0.0;
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        v_l4780_probX = f64::floor(((132.0) * (v_l4780_probX)));
        let _ = ({
            v_l4780_i = 0.0;
            v_l4780_i
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !pb::truth(
                    (if (v_l4780_i) < (v_l4780_probX) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l4780_x = ({
                    let (__arg0,) = (self.v_width,);
                    self.pb.random(__arg0)
                });
                v_l4780_y = ({
                    let (__arg0,) = (self.v_height,);
                    self.pb.random(__arg0)
                });
                if pb::truth(
                    (if (((self.v_pb2.clone()).row(f64::trunc(v_l4780_x)))
                        .get(f64::trunc(v_l4780_y)))
                        == (0.0)
                    {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = (self.v_pb2.clone()).row(f64::trunc(v_l4780_x));
                        let key = f64::trunc(v_l4780_y);
                        let val = 1.0;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let old = v_l4780_i;
                        v_l4780_i += 1.0;
                        old
                    });
                }
            }
        }
        v_l4780_probR = f64::floor(((132.0) * (v_l4780_probR)));
        let _ = ({
            v_l4780_i = 0.0;
            v_l4780_i
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !pb::truth(
                    (if (v_l4780_i) < (v_l4780_probR) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l4780_x = ({
                    let (__arg0,) = (self.v_width,);
                    self.pb.random(__arg0)
                });
                v_l4780_y = ({
                    let (__arg0,) = (self.v_height,);
                    self.pb.random(__arg0)
                });
                if pb::truth(
                    (if (((self.v_pb2.clone()).row(f64::trunc(v_l4780_x)))
                        .get(f64::trunc(v_l4780_y)))
                        == (0.0)
                    {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = (self.v_pb2.clone()).row(f64::trunc(v_l4780_x));
                        let key = f64::trunc(v_l4780_y);
                        let val = ((2.0)
                            + (f64::floor(
                                ({
                                    let (__arg0,) = (((self.v_numStates) - (2.0)),);
                                    self.pb.random(__arg0)
                                }),
                            )));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let old = v_l4780_i;
                        v_l4780_i += 1.0;
                        old
                    });
                }
            }
        }
        f64::NAN
    }
    fn f_sliderLifetime(&mut self, mut v_l2865_v: f64) -> f64 {
        self.v_lifetime = ((v_l2865_v) * (30000.0));
        f64::NAN
    }
    fn f_sliderMode(&mut self, mut v_l2962_v: f64) -> f64 {
        self.v_mode = (if (v_l2962_v) > (0.5) { 1.0 } else { 0.0 });
        self.v_calcNextGen = (if pb::truth(self.v_mode) { 2.0 } else { 3.0 });
        if pb::truth((if (self.v_mode) == (0.0) { 1.0 } else { 0.0 })) {
            self.v_threshold = 1.0;
            self.v_numStates = 24.0;
            self.v_excited = 0.03;
            self.v_refractory = 0.64;
        } else {
            self.v_threshold = 3.0;
            self.v_numStates = 3.0;
        }
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l2758_v: f64) -> f64 {
        self.v_speed = (((1000.0) * (v_l2758_v)) * (v_l2758_v));
        f64::NAN
    }
    fn f_sumNeighborhood4(
        &mut self,
        mut v_l5932_x: f64,
        mut v_l5932_y: f64,
        mut v_l5932_buffer: Grid,
    ) -> f64 {
        return ((((if (((v_l5932_buffer.clone()).row(f64::trunc(v_l5932_x)))
            .get(f64::trunc(self.v_ym)))
            == (self.v_nextVal)
        {
            1.0
        } else {
            0.0
        }) + (if (((v_l5932_buffer.clone()).row(f64::trunc(v_l5932_x)))
            .get(f64::trunc(self.v_yp)))
            == (self.v_nextVal)
        {
            1.0
        } else {
            0.0
        })) + (if (((v_l5932_buffer.clone()).row(f64::trunc(self.v_xm)))
            .get(f64::trunc(v_l5932_y)))
            == (self.v_nextVal)
        {
            1.0
        } else {
            0.0
        })) + (if (((v_l5932_buffer.clone()).row(f64::trunc(self.v_xp)))
            .get(f64::trunc(v_l5932_y)))
            == (self.v_nextVal)
        {
            1.0
        } else {
            0.0
        }));
        f64::NAN
    }
    fn f_sumNeighborhood8(
        &mut self,
        mut v_l6201_x: f64,
        mut v_l6201_y: f64,
        mut v_l6201_buffer: Grid,
    ) -> f64 {
        return ((((((((if (((v_l6201_buffer.clone()).row(f64::trunc(v_l6201_x)))
            .get(f64::trunc(self.v_ym)))
            == (self.v_nextVal)
        {
            1.0
        } else {
            0.0
        }) + (if (((v_l6201_buffer.clone()).row(f64::trunc(v_l6201_x)))
            .get(f64::trunc(self.v_yp)))
            == (self.v_nextVal)
        {
            1.0
        } else {
            0.0
        })) + (if (((v_l6201_buffer.clone()).row(f64::trunc(self.v_xm)))
            .get(f64::trunc(v_l6201_y)))
            == (self.v_nextVal)
        {
            1.0
        } else {
            0.0
        })) + (if (((v_l6201_buffer.clone()).row(f64::trunc(self.v_xp)))
            .get(f64::trunc(v_l6201_y)))
            == (self.v_nextVal)
        {
            1.0
        } else {
            0.0
        })) + (if (((v_l6201_buffer.clone()).row(f64::trunc(self.v_xm)))
            .get(f64::trunc(self.v_ym)))
            == (self.v_nextVal)
        {
            1.0
        } else {
            0.0
        })) + (if (((v_l6201_buffer.clone()).row(f64::trunc(self.v_xp)))
            .get(f64::trunc(self.v_ym)))
            == (self.v_nextVal)
        {
            1.0
        } else {
            0.0
        })) + (if (((v_l6201_buffer.clone()).row(f64::trunc(self.v_xm)))
            .get(f64::trunc(self.v_yp)))
            == (self.v_nextVal)
        {
            1.0
        } else {
            0.0
        })) + (if (((v_l6201_buffer.clone()).row(f64::trunc(self.v_xp)))
            .get(f64::trunc(self.v_yp)))
            == (self.v_nextVal)
        {
            1.0
        } else {
            0.0
        }));
        f64::NAN
    }
    fn f_swapBuffers(&mut self) -> f64 {
        let mut v_l5834_tmp: Grid = Default::default();
        v_l5834_tmp = self.v_pb1.clone();
        self.v_pb1 = self.v_pb2.clone();
        self.v_pb2 = v_l5834_tmp.clone();
        f64::NAN
    }
}
