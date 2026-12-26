// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/S2GRkFEY8WdqeH5kd
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: b451716794cfde6f38ba9dc36b32305877cf618f839d9906218205505a691bd2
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
    id: "pixelblaze:b451716794cfde6f38ba9dc36b32305877cf618f839d9906218205505a691bd2",
    name: "1-USFLAG_BLINK",
    source: "Pixelblaze",
    sha256: Some("b451716794cfde6f38ba9dc36b32305877cf618f839d9906218205505a691bd2"),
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
    v_BLUE: f64,
    v_FLAG_STEP: f64,
    v_RED: f64,
    v_WHITE: f64,
    v_colorToggle: f64,
    v_i: f64,
    v_iColor: f64,
    v_iOffset: f64,
    v_initialized: f64,
    v_lastTt: f64,
    v_newIndex: f64,
    v_pixels: Buffer,
    v_pulsePixels: Buffer,
    v_reset: f64,
    v_s: f64,
    v_toggleCount: f64,
    v_var1: f64,
    v_x: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_BLUE = f64::NAN;
        self.v_FLAG_STEP = f64::NAN;
        self.v_RED = f64::NAN;
        self.v_WHITE = f64::NAN;
        self.v_colorToggle = f64::NAN;
        self.v_i = f64::NAN;
        self.v_iColor = f64::NAN;
        self.v_iOffset = f64::NAN;
        self.v_initialized = f64::NAN;
        self.v_lastTt = f64::NAN;
        self.v_newIndex = f64::NAN;
        self.v_reset = f64::NAN;
        self.v_s = f64::NAN;
        self.v_toggleCount = f64::NAN;
        self.v_var1 = f64::NAN;
        self.v_x = f64::NAN;
        self.v_RED = 1.0;
        self.v_BLUE = 2.0;
        self.v_WHITE = 3.0;
        self.v_FLAG_STEP = 5.0;
        self.v_colorToggle = 0.0;
        self.v_pixels = Buffer::zeros(132.0);
        self.v_pulsePixels = Buffer::zeros(132.0);
        self.v_initialized = 0.0;
        self.v_lastTt = 1.0;
        self.v_reset = 0.0;
        self.v_iOffset = (-(12.0));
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
    fn f_alternateColors(
        &mut self,
        mut v_l1042_start: f64,
        mut v_l1042_stop: f64,
        mut v_l1042_step: f64,
        mut v_l1042_color1: f64,
        mut v_l1042_color2: f64,
    ) -> f64 {
        self.v_toggleCount = 0.0;
        self.v_iColor = v_l1042_color1;
        let _ = ({
            self.v_i = v_l1042_start;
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
                    (if (self.v_i) <= (v_l1042_stop) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let old = self.v_toggleCount;
                    self.v_toggleCount += 1.0;
                    old
                });
                if pb::truth(
                    (if (self.v_toggleCount) > (v_l1042_step) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    self.v_toggleCount = 0.0;
                    self.v_iColor = (if pb::truth(
                        (if (self.v_iColor) == (v_l1042_color1) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        v_l1042_color2
                    } else {
                        v_l1042_color1
                    });
                }
                let _ = ({
                    let buf = self.v_pixels.clone();
                    let key = ({
                        let arg_0: f64 = self.v_i;
                        self.f_getOffsetValue(arg_0)
                    });
                    let val = self.v_iColor;
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l212_delta: f64) -> f64 {
        self.v_lastTt = self.pb.time(0.07);
        self.v_s = pb::square(self.v_lastTt, 0.9);
        if pb::truth(
            ({
                let __lhs = (if (self.v_initialized) == (1.0) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_lastTt) > (0.5) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
            return f64::NAN;
        } else {
            if pb::truth(
                (if (self.v_initialized) == (0.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_initialized = 1.0;
                let _ = self.f_drawFlag();
            }
        }
        f64::NAN
    }
    fn f_drawFlag(&mut self) -> f64 {
        let _ = ({
            let arg_1: f64 = ((132.0) / (4.0));
            let arg_3: f64 = self.v_RED;
            let arg_4: f64 = self.v_WHITE;
            self.f_alternateColors(1.0, arg_1, 5.0, arg_3, arg_4)
        });
        let _ = ({
            let arg_0: f64 = (((132.0) / (4.0)) + (1.0));
            let arg_1: f64 = (((132.0) / (2.0)) + (1.0));
            let arg_2: f64 = self.v_BLUE;
            self.f_setColor(arg_0, arg_1, arg_2)
        });
        let _ = ({
            self.v_i = (((132.0) / (4.0)) + (1.0));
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
                    (if (self.v_i) < ((132.0) / (2.0)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if ((self.v_i) % (5.0)) < (1.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let arg_0: f64 = self.v_i;
                        self.f_setPulse(arg_0)
                    });
                }
            }
        }
        let _ = ({
            let arg_0: f64 = (((132.0) / (2.0)) + (1.0));
            let arg_3: f64 = self.v_RED;
            let arg_4: f64 = self.v_WHITE;
            self.f_alternateColors(arg_0, 132.0, 5.0, arg_3, arg_4)
        });
        return f64::NAN;
        f64::NAN
    }
    fn f_getOffsetValue(&mut self, mut v_l1677_index: f64) -> f64 {
        self.v_newIndex = ((v_l1677_index) + (self.v_iOffset));
        if pb::truth((if (self.v_newIndex) < (0.0) { 1.0 } else { 0.0 })) {
            self.v_newIndex = ((132.0) + (self.v_newIndex));
        }
        return self.v_newIndex;
        f64::NAN
    }
    fn f_render(&mut self, mut v_l469_index: f64) -> f64 {
        if pb::truth(
            (if ((self.v_pixels.clone()).get(v_l469_index)) == (self.v_BLUE) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                self.pb.rgb(0.0, 0.0, 1.0);
                f64::NAN
            });
        } else {
            if pb::truth(
                (if ((self.v_pixels.clone()).get(v_l469_index)) == (self.v_RED) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                let _ = ({
                    self.pb.rgb(1.0, 0.0, 0.0);
                    f64::NAN
                });
            } else {
                if pb::truth(
                    ({
                        let __lhs =
                            (if ((self.v_pixels.clone()).get(v_l469_index)) == (self.v_WHITE) {
                                1.0
                            } else {
                                0.0
                            });
                        if pb::truth(__lhs) {
                            (if ((self.v_pulsePixels.clone()).get(v_l469_index)) == (1.0) {
                                1.0
                            } else {
                                0.0
                            })
                        } else {
                            __lhs
                        }
                    }),
                ) {
                    let _ = ({
                        let (__arg0, __arg1, __arg2) = (0.0, 0.0, self.v_s);
                        self.pb.hsv(__arg0, __arg1, __arg2);
                        f64::NAN
                    });
                } else {
                    if pb::truth(
                        (if ((self.v_pixels.clone()).get(v_l469_index)) == (self.v_WHITE) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        let _ = ({
                            self.pb.rgb(1.0, 1.0, 1.0);
                            f64::NAN
                        });
                    } else {
                        let _ = ({
                            self.pb.rgb(0.0, 0.0, 0.0);
                            f64::NAN
                        });
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_rotateRight(&mut self) -> f64 {
        let mut v_l749_lastLightValue: f64 = f64::NAN;
        v_l749_lastLightValue = (self.v_pixels.clone()).get(((132.0) - (1.0)));
        let _ = ({
            let buf = self.v_pixels.clone();
            let key = 0.0;
            let val = v_l749_lastLightValue;
            buf.set(key, val)
        });
        let _ = ({
            self.v_i = ((132.0) - (1.0));
            self.v_i
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_i;
                        self.v_i -= 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (self.v_i) > (0.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pixels.clone();
                    let key = self.v_i;
                    let val = (self.v_pixels.clone()).get(((self.v_i) - (1.0)));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_setColor(
        &mut self,
        mut v_l1371_start: f64,
        mut v_l1371_stop: f64,
        mut v_l1371_color1: f64,
    ) -> f64 {
        let _ = ({
            self.v_x = v_l1371_start;
            self.v_x
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_x;
                        self.v_x += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_x) <= (v_l1371_stop) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pixels.clone();
                    let key = ({
                        let arg_0: f64 = self.v_x;
                        self.f_getOffsetValue(arg_0)
                    });
                    let val = v_l1371_color1;
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_setPulse(&mut self, mut v_l1506_pulseIndex: f64) -> f64 {
        self.v_var1 = v_l1506_pulseIndex;
        let _ = ({
            let buf = self.v_pixels.clone();
            let key = ({
                let arg_0: f64 = v_l1506_pulseIndex;
                self.f_getOffsetValue(arg_0)
            });
            let val = self.v_WHITE;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_pulsePixels.clone();
            let key = ({
                let arg_0: f64 = v_l1506_pulseIndex;
                self.f_getOffsetValue(arg_0)
            });
            let val = 1.0;
            buf.set(key, val)
        });
        f64::NAN
    }
}
