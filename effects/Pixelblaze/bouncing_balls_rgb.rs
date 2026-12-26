// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/vbSQZCm7rbHWa4uNv
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 0075213827cdf30b7d9a7abedd8e81ee913421c4e91871a2dae32dbb3ca08233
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
    id: "pixelblaze:0075213827cdf30b7d9a7abedd8e81ee913421c4e91871a2dae32dbb3ca08233",
    name: "bouncing balls - rgb",
    source: "Pixelblaze",
    sha256: Some("0075213827cdf30b7d9a7abedd8e81ee913421c4e91871a2dae32dbb3ca08233"),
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
    v_CoR: Buffer,
    v_dirMode: f64,
    v_gravity: f64,
    v_h: Buffer,
    v_h0: f64,
    v_i: f64,
    v_leds_b: Buffer,
    v_leds_g: Buffer,
    v_leds_r: Buffer,
    v_millis: f64,
    v_numBalls: f64,
    v_pixelsUsed: f64,
    v_pos: Buffer,
    v_tCycle: Buffer,
    v_tLast: Buffer,
    v_vImpact: Buffer,
    v_vImpact0: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_dirMode = f64::NAN;
        self.v_gravity = f64::NAN;
        self.v_h0 = f64::NAN;
        self.v_i = f64::NAN;
        self.v_millis = f64::NAN;
        self.v_numBalls = f64::NAN;
        self.v_pixelsUsed = f64::NAN;
        self.v_vImpact0 = f64::NAN;
        self.v_numBalls = 8.0;
        self.v_dirMode = 0.0;
        if pb::truth((if (self.v_dirMode) < (2.0) { 1.0 } else { 0.0 })) {
            self.v_pixelsUsed = 132.0;
        } else {
            self.v_pixelsUsed = f64::floor(((132.0) / (2.0)));
        }
        self.v_gravity = (-(0.5));
        self.v_h0 = 1.0;
        self.v_h = Buffer::zeros(self.v_numBalls);
        self.v_vImpact0 = f64::sqrt((((-(2.0)) * (self.v_gravity)) * (self.v_h0)));
        self.v_vImpact = Buffer::zeros(self.v_numBalls);
        self.v_tCycle = Buffer::zeros(self.v_numBalls);
        self.v_pos = Buffer::zeros(self.v_numBalls);
        self.v_tLast = Buffer::zeros(self.v_numBalls);
        self.v_CoR = Buffer::zeros(self.v_numBalls);
        self.v_millis = 0.0;
        self.v_leds_r = Buffer::zeros(self.v_pixelsUsed);
        self.v_leds_g = Buffer::zeros(self.v_pixelsUsed);
        self.v_leds_b = Buffer::zeros(self.v_pixelsUsed);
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
                if !pb::truth(
                    (if (self.v_i) < (self.v_numBalls) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_tLast.clone();
                    let key = self.v_i;
                    let val = (-(1.0));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_h.clone();
                    let key = self.v_i;
                    let val = self.v_h0;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_pos.clone();
                    let key = self.v_i;
                    let val = 0.0;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_vImpact.clone();
                    let key = self.v_i;
                    let val = self.v_vImpact0;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_tCycle.clone();
                    let key = self.v_i;
                    let val = 0.0;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_CoR.clone();
                    let key = self.v_i;
                    let val = ((0.95)
                        - ((self.v_i)
                            / ({
                                let (__x, __y): (f64, f64) = (self.v_numBalls, 2.0);
                                if __x.abs() == 1.0 && !__y.is_finite() {
                                    f64::NAN
                                } else {
                                    pow(__x, __y)
                                }
                            })));
                    buf.set(key, val)
                });
            }
        }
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
    fn f_beforeRender(&mut self, mut v_l1292_delta: f64) -> f64 {
        self.v_millis = ((self.v_millis) + (v_l1292_delta));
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
                if !pb::truth(
                    (if (self.v_i) < (self.v_numBalls) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if ((self.v_tLast.clone()).get(self.v_i)) == (-(1.0)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_tLast.clone();
                        let key = self.v_i;
                        let val = self.v_millis;
                        buf.set(key, val)
                    });
                }
                let _ = ({
                    let buf = self.v_tCycle.clone();
                    let key = self.v_i;
                    let val = ((self.v_millis) - ((self.v_tLast.clone()).get(self.v_i)));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_h.clone();
                    let key = self.v_i;
                    let val = ((((0.5) * (self.v_gravity))
                        * ({
                            let (__x, __y): (f64, f64) =
                                ((((self.v_tCycle.clone()).get(self.v_i)) / (1000.0)), 2.0);
                            if __x.abs() == 1.0 && !__y.is_finite() {
                                f64::NAN
                            } else {
                                pow(__x, __y)
                            }
                        }))
                        + ((((self.v_vImpact.clone()).get(self.v_i))
                            * ((self.v_tCycle.clone()).get(self.v_i)))
                            / (1000.0)));
                    buf.set(key, val)
                });
                if pb::truth(
                    (if ((self.v_h.clone()).get(self.v_i)) < (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_h.clone();
                        let key = self.v_i;
                        let val = 0.0;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_vImpact.clone();
                        let key = self.v_i;
                        let val = (((self.v_CoR.clone()).get(self.v_i))
                            * ((self.v_vImpact.clone()).get(self.v_i)));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_tLast.clone();
                        let key = self.v_i;
                        let val = self.v_millis;
                        buf.set(key, val)
                    });
                    if pb::truth(
                        (if ((self.v_vImpact.clone()).get(self.v_i)) < (0.1) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        let _ = ({
                            let buf = self.v_vImpact.clone();
                            let key = self.v_i;
                            let val = self.v_vImpact0;
                            buf.set(key, val)
                        });
                    }
                }
                let _ = ({
                    let buf = self.v_pos.clone();
                    let key = self.v_i;
                    let val = f64::floor(
                        ((((self.v_h.clone()).get(self.v_i)) * ((self.v_pixelsUsed) - (1.0)))
                            / (self.v_h0)),
                    );
                    buf.set(key, val)
                });
                if pb::truth((if (self.v_i) == (0.0) { 1.0 } else { 0.0 })) {
                    let _ = ({
                        let buf = self.v_leds_r.clone();
                        let key = (self.v_pos.clone()).get(self.v_i);
                        let val = ((buf.get(key)) + (1.0));
                        buf.set(key, val)
                    });
                }
                if pb::truth((if (self.v_i) == (1.0) { 1.0 } else { 0.0 })) {
                    let _ = ({
                        let buf = self.v_leds_r.clone();
                        let key = (self.v_pos.clone()).get(self.v_i);
                        let val = ((buf.get(key)) + (0.82));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_leds_g.clone();
                        let key = (self.v_pos.clone()).get(self.v_i);
                        let val = ((buf.get(key)) + (0.19));
                        buf.set(key, val)
                    });
                }
                if pb::truth((if (self.v_i) == (2.0) { 1.0 } else { 0.0 })) {
                    let _ = ({
                        let buf = self.v_leds_r.clone();
                        let key = (self.v_pos.clone()).get(self.v_i);
                        let val = ((buf.get(key)) + (0.58));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_leds_g.clone();
                        let key = (self.v_pos.clone()).get(self.v_i);
                        let val = ((buf.get(key)) + (0.42));
                        buf.set(key, val)
                    });
                }
                if pb::truth((if (self.v_i) == (3.0) { 1.0 } else { 0.0 })) {
                    let _ = ({
                        let buf = self.v_leds_g.clone();
                        let key = (self.v_pos.clone()).get(self.v_i);
                        let val = ((buf.get(key)) + (1.0));
                        buf.set(key, val)
                    });
                }
                if pb::truth((if (self.v_i) == (4.0) { 1.0 } else { 0.0 })) {
                    let _ = ({
                        let buf = self.v_leds_g.clone();
                        let key = (self.v_pos.clone()).get(self.v_i);
                        let val = ((buf.get(key)) + (0.5));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_leds_b.clone();
                        let key = (self.v_pos.clone()).get(self.v_i);
                        let val = ((buf.get(key)) + (0.5));
                        buf.set(key, val)
                    });
                }
                if pb::truth((if (self.v_i) == (5.0) { 1.0 } else { 0.0 })) {
                    let _ = ({
                        let buf = self.v_leds_b.clone();
                        let key = (self.v_pos.clone()).get(self.v_i);
                        let val = ((buf.get(key)) + (1.0));
                        buf.set(key, val)
                    });
                }
                if pb::truth((if (self.v_i) == (6.0) { 1.0 } else { 0.0 })) {
                    let _ = ({
                        let buf = self.v_leds_b.clone();
                        let key = (self.v_pos.clone()).get(self.v_i);
                        let val = ((buf.get(key)) + (0.75));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_leds_r.clone();
                        let key = (self.v_pos.clone()).get(self.v_i);
                        let val = ((buf.get(key)) + (0.25));
                        buf.set(key, val)
                    });
                }
                if pb::truth((if (self.v_i) == (7.0) { 1.0 } else { 0.0 })) {
                    let _ = ({
                        let buf = self.v_leds_b.clone();
                        let key = (self.v_pos.clone()).get(self.v_i);
                        let val = ((buf.get(key)) + (0.25));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_leds_r.clone();
                        let key = (self.v_pos.clone()).get(self.v_i);
                        let val = ((buf.get(key)) + (0.75));
                        buf.set(key, val)
                    });
                }
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l2629_index: f64) -> f64 {
        if pb::truth((if (self.v_dirMode) == (0.0) { 1.0 } else { 0.0 })) {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (
                    (self.v_leds_r.clone()).get(v_l2629_index),
                    (self.v_leds_g.clone()).get(v_l2629_index),
                    (self.v_leds_b.clone()).get(v_l2629_index),
                );
                self.pb.rgb(__arg0, __arg1, __arg2);
                f64::NAN
            });
            let _ = ({
                let buf = self.v_leds_r.clone();
                let key = v_l2629_index;
                let val = 0.0;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_leds_g.clone();
                let key = v_l2629_index;
                let val = 0.0;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_leds_b.clone();
                let key = v_l2629_index;
                let val = 0.0;
                buf.set(key, val)
            });
        }
        if pb::truth((if (self.v_dirMode) == (1.0) { 1.0 } else { 0.0 })) {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (
                    (self.v_leds_r.clone()).get((((self.v_pixelsUsed) - (v_l2629_index)) - (1.0))),
                    (self.v_leds_g.clone()).get((((self.v_pixelsUsed) - (v_l2629_index)) - (1.0))),
                    (self.v_leds_b.clone()).get((((self.v_pixelsUsed) - (v_l2629_index)) - (1.0))),
                );
                self.pb.rgb(__arg0, __arg1, __arg2);
                f64::NAN
            });
            let _ = ({
                let buf = self.v_leds_r.clone();
                let key = (((self.v_pixelsUsed) - (v_l2629_index)) - (1.0));
                let val = 0.0;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_leds_g.clone();
                let key = (((self.v_pixelsUsed) - (v_l2629_index)) - (1.0));
                let val = 0.0;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_leds_b.clone();
                let key = (((self.v_pixelsUsed) - (v_l2629_index)) - (1.0));
                let val = 0.0;
                buf.set(key, val)
            });
        }
        if pb::truth((if (self.v_dirMode) == (2.0) { 1.0 } else { 0.0 })) {
            if pb::truth(
                (if (v_l2629_index) < (self.v_pixelsUsed) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                let _ = ({
                    let (__arg0, __arg1, __arg2) = (
                        (self.v_leds_r.clone()).get(v_l2629_index),
                        (self.v_leds_g.clone()).get(v_l2629_index),
                        (self.v_leds_b.clone()).get(v_l2629_index),
                    );
                    self.pb.rgb(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            } else {
                let _ = ({
                    let (__arg0, __arg1, __arg2) = (
                        (self.v_leds_r.clone())
                            .get(((((2.0) * (self.v_pixelsUsed)) - (v_l2629_index)) - (1.0))),
                        (self.v_leds_g.clone())
                            .get(((((2.0) * (self.v_pixelsUsed)) - (v_l2629_index)) - (1.0))),
                        (self.v_leds_b.clone())
                            .get(((((2.0) * (self.v_pixelsUsed)) - (v_l2629_index)) - (1.0))),
                    );
                    self.pb.rgb(__arg0, __arg1, __arg2);
                    f64::NAN
                });
                let _ = ({
                    let buf = self.v_leds_r.clone();
                    let key = ((((2.0) * (self.v_pixelsUsed)) - (v_l2629_index)) - (1.0));
                    let val = 0.0;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_leds_g.clone();
                    let key = ((((2.0) * (self.v_pixelsUsed)) - (v_l2629_index)) - (1.0));
                    let val = 0.0;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_leds_b.clone();
                    let key = ((((2.0) * (self.v_pixelsUsed)) - (v_l2629_index)) - (1.0));
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        if pb::truth((if (self.v_dirMode) == (3.0) { 1.0 } else { 0.0 })) {
            if pb::truth(
                (if (v_l2629_index) < (self.v_pixelsUsed) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                let _ = ({
                    let (__arg0, __arg1, __arg2) = (
                        (self.v_leds_r.clone())
                            .get((((self.v_pixelsUsed) - (v_l2629_index)) - (1.0))),
                        (self.v_leds_g.clone())
                            .get((((self.v_pixelsUsed) - (v_l2629_index)) - (1.0))),
                        (self.v_leds_b.clone())
                            .get((((self.v_pixelsUsed) - (v_l2629_index)) - (1.0))),
                    );
                    self.pb.rgb(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            } else {
                let _ = ({
                    let (__arg0, __arg1, __arg2) = (
                        (self.v_leds_r.clone()).get(((v_l2629_index) - (self.v_pixelsUsed))),
                        (self.v_leds_g.clone()).get(((v_l2629_index) - (self.v_pixelsUsed))),
                        (self.v_leds_b.clone()).get(((v_l2629_index) - (self.v_pixelsUsed))),
                    );
                    self.pb.rgb(__arg0, __arg1, __arg2);
                    f64::NAN
                });
                let _ = ({
                    let buf = self.v_leds_r.clone();
                    let key = ((v_l2629_index) - (self.v_pixelsUsed));
                    let val = 0.0;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_leds_g.clone();
                    let key = ((v_l2629_index) - (self.v_pixelsUsed));
                    let val = 0.0;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_leds_b.clone();
                    let key = ((v_l2629_index) - (self.v_pixelsUsed));
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
}
