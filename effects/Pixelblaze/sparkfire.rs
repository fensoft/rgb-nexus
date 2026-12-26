// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/FBki9iXodqFM26SfH
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 94d5eea42dbeabb15036d47622fbe63c049b1062c17d28e6d921c71d78cd6062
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
    id: "pixelblaze:94d5eea42dbeabb15036d47622fbe63c049b1062c17d28e6d921c71d78cd6062",
    name: "sparkfire",
    source: "Pixelblaze",
    sha256: Some("94d5eea42dbeabb15036d47622fbe63c049b1062c17d28e6d921c71d78cd6062"),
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
    v_accel: f64,
    v_cooldown: f64,
    v_cooling1: f64,
    v_cooling2: f64,
    v_h1: f64,
    v_h2: f64,
    v_h3: f64,
    v_h4: f64,
    v_i: f64,
    v_j: f64,
    v_k: f64,
    v_numSparks: f64,
    v_ox: f64,
    v_pixels: Buffer,
    v_sparkX: Buffer,
    v_sparks: Buffer,
    v_speed: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_accel = f64::NAN;
        self.v_cooldown = f64::NAN;
        self.v_cooling1 = f64::NAN;
        self.v_cooling2 = f64::NAN;
        self.v_h1 = f64::NAN;
        self.v_h2 = f64::NAN;
        self.v_h3 = f64::NAN;
        self.v_h4 = f64::NAN;
        self.v_i = f64::NAN;
        self.v_j = f64::NAN;
        self.v_k = f64::NAN;
        self.v_numSparks = f64::NAN;
        self.v_ox = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_v = f64::NAN;
        self.v_numSparks = 5.0;
        self.v_accel = 0.03;
        self.v_speed = 0.05;
        self.v_cooling1 = 0.04;
        self.v_cooling2 = 0.99;
        self.v_sparks = Buffer::zeros(self.v_numSparks);
        self.v_sparkX = Buffer::zeros(self.v_numSparks);
        self.v_pixels = Buffer::zeros(132.0);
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
                    (if (self.v_i) < (self.v_numSparks) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_sparks.clone();
                    let key = self.v_i;
                    let val = self.pb.random(0.4);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_sparkX.clone();
                    let key = self.v_i;
                    let val = self.pb.random(132.0);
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
    fn f_beforeRender(&mut self, mut v_l291_delta: f64) -> f64 {
        v_l291_delta = ((v_l291_delta) * (self.v_speed));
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
                if !pb::truth((if (self.v_i) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                self.v_cooldown = ((self.v_cooling1) * (v_l291_delta));
                if pb::truth(
                    (if (self.v_cooldown) > ((self.v_pixels.clone()).get(self.v_i)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_pixels.clone();
                        let key = self.v_i;
                        let val = 0.0;
                        buf.set(key, val)
                    });
                } else {
                    let _ = ({
                        let buf = self.v_pixels.clone();
                        let key = self.v_i;
                        let val = ((((self.v_pixels.clone()).get(self.v_i)) * (self.v_cooling2))
                            - (self.v_cooldown));
                        buf.set(key, val)
                    });
                }
            }
        }
        let _ = ({
            self.v_k = ((132.0) - (1.0));
            self.v_k
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_k;
                        self.v_k -= 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (self.v_k) >= (4.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                self.v_h1 = (self.v_pixels.clone()).get(((self.v_k) - (1.0)));
                self.v_h2 = (self.v_pixels.clone()).get(((self.v_k) - (2.0)));
                self.v_h3 = (self.v_pixels.clone()).get(((self.v_k) - (3.0)));
                self.v_h4 = (self.v_pixels.clone()).get(((self.v_k) - (4.0)));
                let _ = ({
                    let buf = self.v_pixels.clone();
                    let key = self.v_k;
                    let val = (((((self.v_h1) + (self.v_h2)) + ((self.v_h3) * (2.0)))
                        + ((self.v_h4) * (3.0)))
                        / (7.0));
                    buf.set(key, val)
                });
            }
        }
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
                    (if (self.v_i) < (self.v_numSparks) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if ((self.v_sparks.clone()).get(self.v_i)) <= (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_sparks.clone();
                        let key = self.v_i;
                        let val = self.pb.random(1.0);
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_sparkX.clone();
                        let key = self.v_i;
                        let val = 0.0;
                        buf.set(key, val)
                    });
                }
                let _ = ({
                    let buf = self.v_sparks.clone();
                    let key = self.v_i;
                    let val = ((buf.get(key)) + ((self.v_accel) * (v_l291_delta)));
                    buf.set(key, val)
                });
                self.v_ox = (self.v_sparkX.clone()).get(self.v_i);
                let _ = ({
                    let buf = self.v_sparkX.clone();
                    let key = self.v_i;
                    let val = ((buf.get(key))
                        + ((((self.v_sparks.clone()).get(self.v_i))
                            * ((self.v_sparks.clone()).get(self.v_i)))
                            * (v_l291_delta)));
                    buf.set(key, val)
                });
                if pb::truth(
                    (if ((self.v_sparkX.clone()).get(self.v_i)) > (132.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_sparkX.clone();
                        let key = self.v_i;
                        let val = 0.0;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_sparks.clone();
                        let key = self.v_i;
                        let val = 0.0;
                        buf.set(key, val)
                    });
                    continue;
                }
                let _ = ({
                    self.v_j = self.v_ox;
                    self.v_j
                });
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = self.v_j;
                                self.v_j += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (self.v_j) < ((self.v_sparkX.clone()).get(self.v_i)) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        let _ = ({
                            let buf = self.v_pixels.clone();
                            let key = self.v_j;
                            let val = ((buf.get(key))
                                + ((pb::clamp(
                                    ((1.0) - (((self.v_sparks.clone()).get(self.v_i)) * (0.4))),
                                    0.0,
                                    1.0,
                                )) * (0.5)));
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l1196_index: f64) -> f64 {
        self.v_v = (self.v_pixels.clone()).get(v_l1196_index);
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ((0.1) * (pb::clamp(((self.v_v) * (self.v_v)), 0.0, 1.0))),
                ((1.0) - (((self.v_v) - (1.0)) * (2.0))),
                ((self.v_v) * (2.0)),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
