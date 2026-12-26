// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/dE8XEG3wdfu9CeHyR
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 0ebe7d23d8d41f7b528ce1c71f0a215e3c60fd540680c587714cdf2f5b3e35fa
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
    id: "pixelblaze:0ebe7d23d8d41f7b528ce1c71f0a215e3c60fd540680c587714cdf2f5b3e35fa",
    name: "Scanner",
    source: "Pixelblaze",
    sha256: Some("0ebe7d23d8d41f7b528ce1c71f0a215e3c60fd540680c587714cdf2f5b3e35fa"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Speed", "number", 0, 100, 50),
        Parameter::new("pb1", "Trails", "number", 0, 100, 50),
        Parameter::new("pb2", "Color Shift", "number", 0, 100, 50),
        Parameter::new("pb3", "Rainbow", "number", 0, 100, 50),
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
    v_colorShift: f64,
    v_directionA: f64,
    v_directionB: f64,
    v_endSectionA: f64,
    v_endSectionB: f64,
    v_halfCount: f64,
    v_hue: f64,
    v_i: f64,
    v_lastLeaderA: f64,
    v_lastLeaderB: f64,
    v_leaderA: f64,
    v_leaderB: f64,
    v_pixels: Buffer,
    v_rainbow: f64,
    v_saturation: f64,
    v_speed: f64,
    v_startSectionA: f64,
    v_startSectionB: f64,
    v_trails: f64,
    v_up: f64,
    v_v: f64,
    v_value: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_colorShift = f64::NAN;
        self.v_directionA = f64::NAN;
        self.v_directionB = f64::NAN;
        self.v_endSectionA = f64::NAN;
        self.v_endSectionB = f64::NAN;
        self.v_halfCount = f64::NAN;
        self.v_hue = f64::NAN;
        self.v_i = f64::NAN;
        self.v_lastLeaderA = f64::NAN;
        self.v_lastLeaderB = f64::NAN;
        self.v_leaderA = f64::NAN;
        self.v_leaderB = f64::NAN;
        self.v_rainbow = f64::NAN;
        self.v_saturation = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_startSectionA = f64::NAN;
        self.v_startSectionB = f64::NAN;
        self.v_trails = f64::NAN;
        self.v_up = f64::NAN;
        self.v_v = f64::NAN;
        self.v_value = f64::NAN;
        self.v_saturation = 1.0;
        self.v_value = 1.0;
        self.v_halfCount = f64::floor((((132.0) - (1.0)) / (2.0)));
        self.v_startSectionA = 0.0;
        self.v_startSectionB = ((132.0) - (1.0));
        self.v_endSectionA = self.v_halfCount;
        self.v_endSectionB = ((self.v_halfCount) + (1.0));
        self.v_leaderA = self.v_startSectionA;
        self.v_leaderB = self.v_startSectionB;
        self.v_directionA = 1.0;
        self.v_directionB = (-(1.0));
        self.v_pixels = Buffer::zeros(((132.0) + (1.0)));
        self.v_speed = 0.095;
        self.v_trails = 0.0025;
        self.v_colorShift = 1.0;
        self.v_rainbow = 1.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderTrails(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderColorShift(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderRainbow(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l1788_delta: f64) -> f64 {
        if pb::truth((if (self.v_rainbow) < (1.0) { 1.0 } else { 0.0 })) {
            self.v_hue = wave(
                ({
                    let (__arg0,) = (self.v_colorShift,);
                    self.pb.time(__arg0)
                }),
            );
        }
        self.v_lastLeaderA = f64::floor(self.v_leaderA);
        self.v_leaderA =
            ((self.v_leaderA) + (((self.v_directionA) * (v_l1788_delta)) * (self.v_speed)));
        self.v_lastLeaderB = f64::floor(self.v_leaderB);
        self.v_leaderB =
            ((self.v_leaderB) + (((self.v_directionB) * (v_l1788_delta)) * (self.v_speed)));
        if pb::truth(
            (if (self.v_leaderA) > (self.v_endSectionA) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_directionA = (-(self.v_directionA));
            self.v_leaderA = self.v_endSectionA;
        }
        if pb::truth(
            (if (self.v_leaderB) < (self.v_endSectionB) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_directionB = (-(self.v_directionB));
            self.v_leaderB = self.v_endSectionB;
        }
        if pb::truth(
            (if (self.v_leaderA) < (self.v_startSectionA) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_directionA = (-(self.v_directionA));
            self.v_leaderA = self.v_startSectionA;
        }
        if pb::truth(
            (if (self.v_leaderB) > (self.v_startSectionB) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_directionB = (-(self.v_directionB));
            self.v_leaderB = self.v_startSectionB;
        }
        self.v_up = (if (self.v_lastLeaderA) < (self.v_leaderA) {
            1.0
        } else {
            0.0
        });
        let _ = ({
            self.v_i = self.v_lastLeaderA;
            self.v_i
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = (if pb::truth(self.v_up) {
                        ({
                            let old = self.v_i;
                            self.v_i += 1.0;
                            old
                        })
                    } else {
                        ({
                            let old = self.v_i;
                            self.v_i -= 1.0;
                            old
                        })
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_i) != (f64::floor(self.v_leaderA)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pixels.clone();
                    let key = self.v_i;
                    let val = 1.0;
                    buf.set(key, val)
                });
            }
        }
        let _ = ({
            self.v_i = self.v_startSectionA;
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
                if !pb::truth(
                    (if (self.v_i) <= (self.v_endSectionA) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pixels.clone();
                    let key = self.v_i;
                    let val = ((buf.get(key)) - ((v_l1788_delta) * (self.v_trails)));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_pixels.clone();
                    let key = self.v_i;
                    let val = max(0.0, (self.v_pixels.clone()).get(self.v_i));
                    buf.set(key, val)
                });
            }
        }
        self.v_up = (if (self.v_lastLeaderB) < (self.v_leaderB) {
            1.0
        } else {
            0.0
        });
        let _ = ({
            self.v_i = self.v_lastLeaderB;
            self.v_i
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = (if pb::truth(self.v_up) {
                        ({
                            let old = self.v_i;
                            self.v_i += 1.0;
                            old
                        })
                    } else {
                        ({
                            let old = self.v_i;
                            self.v_i -= 1.0;
                            old
                        })
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_i) != (f64::floor(self.v_leaderB)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pixels.clone();
                    let key = self.v_i;
                    let val = 1.0;
                    buf.set(key, val)
                });
            }
        }
        let _ = ({
            self.v_i = self.v_endSectionB;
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
                if !pb::truth(
                    (if (self.v_i) <= (self.v_startSectionB) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pixels.clone();
                    let key = self.v_i;
                    let val = ((buf.get(key)) - ((v_l1788_delta) * (self.v_trails)));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_pixels.clone();
                    let key = self.v_i;
                    let val = max(0.0, (self.v_pixels.clone()).get(self.v_i));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l3427_index: f64) -> f64 {
        self.v_v = (self.v_pixels.clone()).get(v_l3427_index);
        self.v_v = (((self.v_v) * (self.v_v)) * (self.v_v));
        if pb::truth((if (self.v_rainbow) > (0.0) { 1.0 } else { 0.0 })) {
            self.v_hue = (((2.0) * (v_l3427_index)) / (132.0));
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_hue, self.v_saturation, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderColorShift(&mut self, mut v_l1432_setColorShift: f64) -> f64 {
        self.v_colorShift = pb::clamp(((2.0) - ((v_l1432_setColorShift) * (2.0))), 0.15, 2.0);
        f64::NAN
    }
    fn f_sliderRainbow(&mut self, mut v_l1657_setRainbow: f64) -> f64 {
        self.v_rainbow = (if (v_l1657_setRainbow) > (0.0) {
            1.0
        } else {
            0.0
        });
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l994_setSpeed: f64) -> f64 {
        self.v_speed = pb::clamp(((v_l994_setSpeed) * (0.2)), 0.03, 0.2);
        f64::NAN
    }
    fn f_sliderTrails(&mut self, mut v_l1185_setTrails: f64) -> f64 {
        self.v_trails = pb::clamp(((0.008) - ((v_l1185_setTrails) * (0.008))), 0.0005, 0.008);
        f64::NAN
    }
}
