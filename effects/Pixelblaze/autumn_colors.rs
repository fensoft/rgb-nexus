// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/WqPXx7uBwDsYwwJmx
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Pattern author: David Kindred
// Source SHA-256: 084e2d99bf48af4733db999f3b6f8bc6013f9d19deb55c4ca19f7caf76c5056c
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
    id: "pixelblaze:084e2d99bf48af4733db999f3b6f8bc6013f9d19deb55c4ca19f7caf76c5056c",
    name: "Autumn Colors",
    source: "Pixelblaze",
    sha256: Some("21e2c536b6f29bf06c36f19aee5e7cdcd94ff5d102fd57b811e5b555c60105a8"),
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
    v_brown: f64,
    v_hues: Buffer,
    v_i: f64,
    v_livecount: f64,
    v_orange: f64,
    v_red: f64,
    v_secondcolor: f64,
    v_timer: f64,
    v_v: f64,
    v_vals: Buffer,
    v_yellow: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_brown = f64::NAN;
        self.v_i = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_orange = f64::NAN;
        self.v_red = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_yellow = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_vals = Buffer::zeros(132.0);
        self.v_hues = Buffer::zeros(132.0);
        self.v_red = 0.001;
        self.v_brown = 0.03;
        self.v_orange = 0.06;
        self.v_yellow = 0.11;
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
    fn f_beforeRender(&mut self, mut v_l796_delta: f64) -> f64 {
        let mut v_l796_random_num: f64 = f64::NAN;
        self.v_timer = ((self.v_timer) + (v_l796_delta));
        if pb::truth((if (self.v_timer) > (30.0) { 1.0 } else { 0.0 })) {
            self.v_timer = ((self.v_timer) - (30.0));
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
                    let _ = ({
                        let buf = self.v_vals.clone();
                        let key = self.v_i;
                        let val = ((buf.get(key)) - (((0.002) * (v_l796_delta)) * (0.1)));
                        buf.set(key, val)
                    });
                    v_l796_random_num = self.pb.random(1.0);
                    if pb::truth(
                        (if ((self.v_vals.clone()).get(self.v_i)) <= (0.0) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        if pb::truth(
                            (if (v_l796_random_num) < (0.3) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            let _ = ({
                                let buf = self.v_hues.clone();
                                let key = self.v_i;
                                let val = self.v_red;
                                buf.set(key, val)
                            });
                        } else {
                            if pb::truth(
                                ({
                                    let __lhs = (if (v_l796_random_num) > (0.3) {
                                        1.0
                                    } else {
                                        0.0
                                    });
                                    if pb::truth(__lhs) {
                                        (if (v_l796_random_num) <= (0.6) {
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
                                    let buf = self.v_hues.clone();
                                    let key = self.v_i;
                                    let val = self.v_brown;
                                    buf.set(key, val)
                                });
                            } else {
                                if pb::truth(
                                    ({
                                        let __lhs = (if (v_l796_random_num) > (0.6) {
                                            1.0
                                        } else {
                                            0.0
                                        });
                                        if pb::truth(__lhs) {
                                            (if (v_l796_random_num) <= (0.97) {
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
                                        let buf = self.v_hues.clone();
                                        let key = self.v_i;
                                        let val = self.v_orange;
                                        buf.set(key, val)
                                    });
                                } else {
                                    if pb::truth(
                                        (if (v_l796_random_num) > (0.97) {
                                            1.0
                                        } else {
                                            0.0
                                        }),
                                    ) {
                                        let _ = ({
                                            let buf = self.v_hues.clone();
                                            let key = self.v_i;
                                            let val = self.v_yellow;
                                            buf.set(key, val)
                                        });
                                    }
                                }
                            }
                        }
                        let _ = ({
                            let buf = self.v_vals.clone();
                            let key = self.v_i;
                            let val = self.pb.random(1.0);
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l1800_index: f64) -> f64 {
        self.v_v = (((self.v_vals.clone()).get(v_l1800_index))
            * ((self.v_vals.clone()).get(v_l1800_index)));
        let _ = ({
            let (__arg0, __arg1, __arg2) =
                ((self.v_hues.clone()).get(v_l1800_index), 1.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
