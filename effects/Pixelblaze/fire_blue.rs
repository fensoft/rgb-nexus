// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/duZeHjkKSnHXF5Tp8
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: a2239b9e92fc4d64a1c8e9cfdc874b5e1c26723cc4af67d08bd37e8727612dc0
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
    id: "pixelblaze:a2239b9e92fc4d64a1c8e9cfdc874b5e1c26723cc4af67d08bd37e8727612dc0",
    name: "fire - blue",
    source: "Pixelblaze",
    sha256: Some("a2239b9e92fc4d64a1c8e9cfdc874b5e1c26723cc4af67d08bd37e8727612dc0"),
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
    v_b: f64,
    v_cooling: f64,
    v_delay: f64,
    v_dirMode: f64,
    v_g: f64,
    v_heat: Buffer,
    v_heatColors_b: Buffer,
    v_heatColors_g: Buffer,
    v_heatColors_r: Buffer,
    v_heat_index: f64,
    v_i: f64,
    v_pixelsUsed: f64,
    v_r: f64,
    v_sparking: f64,
    v_timer: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_b = f64::NAN;
        self.v_cooling = f64::NAN;
        self.v_delay = f64::NAN;
        self.v_dirMode = f64::NAN;
        self.v_g = f64::NAN;
        self.v_heat_index = f64::NAN;
        self.v_i = f64::NAN;
        self.v_pixelsUsed = f64::NAN;
        self.v_r = f64::NAN;
        self.v_sparking = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_cooling = 0.045;
        self.v_sparking = 0.45;
        self.v_delay = 20.0;
        self.v_timer = 0.0;
        self.v_dirMode = 0.0;
        if pb::truth((if (self.v_dirMode) < (2.0) { 1.0 } else { 0.0 })) {
            self.v_pixelsUsed = 132.0;
        } else {
            self.v_pixelsUsed = f64::floor(((132.0) / (2.0)));
            self.v_cooling = ((self.v_cooling) + (0.04));
        }
        self.v_heat = Buffer::zeros(self.v_pixelsUsed);
        self.v_heatColors_r = Buffer::zeros(256.0);
        self.v_heatColors_g = Buffer::zeros(256.0);
        self.v_heatColors_b = Buffer::zeros(256.0);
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
                if !pb::truth((if (self.v_i) < (256.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth((if (self.v_i) < (85.0) { 1.0 } else { 0.0 })) {
                    let _ = ({
                        let buf = self.v_heatColors_b.clone();
                        let key = self.v_i;
                        let val = ((self.v_i) / (85.0));
                        buf.set(key, val)
                    });
                } else {
                    let _ = ({
                        let buf = self.v_heatColors_b.clone();
                        let key = self.v_i;
                        let val = 1.0;
                        buf.set(key, val)
                    });
                }
                if pb::truth((if (self.v_i) >= (85.0) { 1.0 } else { 0.0 })) {
                    if pb::truth((if (self.v_i) < (170.0) { 1.0 } else { 0.0 })) {
                        let _ = ({
                            let buf = self.v_heatColors_g.clone();
                            let key = self.v_i;
                            let val = (((self.v_i) - (85.0)) / (85.0));
                            buf.set(key, val)
                        });
                    } else {
                        let _ = ({
                            let buf = self.v_heatColors_g.clone();
                            let key = self.v_i;
                            let val = 1.0;
                            buf.set(key, val)
                        });
                    }
                }
                if pb::truth((if (self.v_i) >= (170.0) { 1.0 } else { 0.0 })) {
                    let _ = ({
                        let buf = self.v_heatColors_r.clone();
                        let key = self.v_i;
                        let val = (((self.v_i) - (170.0)) / (85.0));
                        buf.set(key, val)
                    });
                }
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
    fn f_beforeRender(&mut self, mut v_l1272_delta: f64) -> f64 {
        self.v_timer = ((self.v_timer) + (v_l1272_delta));
        if pb::truth(
            (if (self.v_timer) >= (self.v_delay) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_timer = ((self.v_timer) - (self.v_delay));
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
                        (if (self.v_i) < (self.v_pixelsUsed) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        break;
                    }
                    let _ = ({
                        let buf = self.v_heat.clone();
                        let key = self.v_i;
                        let val = ((buf.get(key))
                            - ({
                                let (__arg0,) = (self.v_cooling,);
                                self.pb.random(__arg0)
                            }));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_heat.clone();
                        let key = self.v_i;
                        let val = pb::clamp((self.v_heat.clone()).get(self.v_i), 0.0, 1.0);
                        buf.set(key, val)
                    });
                }
            }
            let _ = ({
                self.v_i = ((self.v_pixelsUsed) - (1.0));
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
                    if !pb::truth((if (self.v_i) >= (2.0) { 1.0 } else { 0.0 })) {
                        break;
                    }
                    let _ = ({
                        let buf = self.v_heat.clone();
                        let key = self.v_i;
                        let val = (((((self.v_heat.clone()).get(((self.v_i) - (1.0))))
                            + ((self.v_heat.clone()).get(((self.v_i) - (2.0)))))
                            + ((self.v_heat.clone()).get(((self.v_i) - (2.0)))))
                            / (3.0));
                        buf.set(key, val)
                    });
                }
            }
            if pb::truth(
                (if (self.v_sparking) > (self.pb.random(1.0)) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_i = f64::floor(
                    ({
                        let (__arg0,) = (((self.v_pixelsUsed) / (10.0)),);
                        self.pb.random(__arg0)
                    }),
                );
                let _ = ({
                    let buf = self.v_heat.clone();
                    let key = self.v_i;
                    let val =
                        ((((self.v_heat.clone()).get(self.v_i)) + (self.pb.random(0.37))) + (0.63));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_heat.clone();
                    let key = self.v_i;
                    let val = pb::clamp((self.v_heat.clone()).get(self.v_i), 0.0, 1.0);
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l2093_index: f64) -> f64 {
        if pb::truth((if (self.v_dirMode) == (0.0) { 1.0 } else { 0.0 })) {
            self.v_heat_index = pb::clamp(
                (((self.v_heat.clone()).get(v_l2093_index)) * (256.0)),
                0.0,
                255.0,
            );
        }
        if pb::truth((if (self.v_dirMode) == (1.0) { 1.0 } else { 0.0 })) {
            self.v_heat_index = pb::clamp(
                (((self.v_heat.clone()).get((((self.v_pixelsUsed) - (v_l2093_index)) - (1.0))))
                    * (256.0)),
                0.0,
                255.0,
            );
        }
        if pb::truth((if (self.v_dirMode) == (2.0) { 1.0 } else { 0.0 })) {
            if pb::truth(
                (if (v_l2093_index) < (self.v_pixelsUsed) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_heat_index = pb::clamp(
                    (((self.v_heat.clone()).get(v_l2093_index)) * (256.0)),
                    0.0,
                    255.0,
                );
            } else {
                self.v_heat_index = pb::clamp(
                    (((self.v_heat.clone())
                        .get(((((2.0) * (self.v_pixelsUsed)) - (v_l2093_index)) - (1.0))))
                        * (256.0)),
                    0.0,
                    255.0,
                );
            }
        }
        if pb::truth((if (self.v_dirMode) == (3.0) { 1.0 } else { 0.0 })) {
            if pb::truth(
                (if (v_l2093_index) < (self.v_pixelsUsed) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_heat_index = pb::clamp(
                    (((self.v_heat.clone())
                        .get((((self.v_pixelsUsed) - (v_l2093_index)) - (1.0))))
                        * (256.0)),
                    0.0,
                    255.0,
                );
            } else {
                self.v_heat_index = pb::clamp(
                    (((self.v_heat.clone()).get(((v_l2093_index) - (self.v_pixelsUsed))))
                        * (256.0)),
                    0.0,
                    255.0,
                );
            }
        }
        self.v_r = (self.v_heatColors_r.clone()).get(self.v_heat_index);
        self.v_g = (self.v_heatColors_g.clone()).get(self.v_heat_index);
        self.v_b = (self.v_heatColors_b.clone()).get(self.v_heat_index);
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_r, self.v_g, self.v_b);
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
