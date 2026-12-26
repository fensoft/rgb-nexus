// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/DAQPGJGEsCyjhwiCp
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: ac2b8d6556262b78513644c1d83fdedbc4ad13b9b2b603607ef35d4a656306bb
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
    id: "pixelblaze:ac2b8d6556262b78513644c1d83fdedbc4ad13b9b2b603607ef35d4a656306bb",
    name: "Nyan Lights",
    source: "Pixelblaze",
    sha256: Some("ac2b8d6556262b78513644c1d83fdedbc4ad13b9b2b603607ef35d4a656306bb"),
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
    v_beadie: Buffer,
    v_berry: Buffer,
    v_colors: f64,
    v_crust: Buffer,
    v_frame: f64,
    v_fuzz: Buffer,
    v_h: Buffer,
    v_i: f64,
    v_l: Buffer,
    v_millis: f64,
    v_offset: f64,
    v_rainbow: Buffer,
    v_s: Buffer,
    v_shifted: f64,
    v_tart: Buffer,
    v_thrust_width: f64,
    v_w: f64,
    v_x: f64,
    v_y: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_colors = f64::NAN;
        self.v_frame = f64::NAN;
        self.v_i = f64::NAN;
        self.v_millis = f64::NAN;
        self.v_offset = f64::NAN;
        self.v_shifted = f64::NAN;
        self.v_thrust_width = f64::NAN;
        self.v_w = f64::NAN;
        self.v_x = f64::NAN;
        self.v_y = f64::NAN;
        self.v_w = 30.0;
        self.v_shifted = 0.0;
        self.v_millis = 0.0;
        self.v_thrust_width = 4.0;
        self.v_frame = 0.0;
        self.v_colors = 9.0;
        self.v_rainbow = Buffer::zeros(self.v_colors);
        let _ = (self.v_rainbow.clone()).set(0.0, 0.0);
        let _ = (self.v_rainbow.clone()).set(1.0, 0.0);
        let _ = (self.v_rainbow.clone()).set(2.0, 1.0);
        let _ = (self.v_rainbow.clone()).set(3.0, 0.1);
        let _ = (self.v_rainbow.clone()).set(4.0, 0.21);
        let _ = (self.v_rainbow.clone()).set(5.0, 0.3);
        let _ = (self.v_rainbow.clone()).set(6.0, 0.4);
        let _ = (self.v_rainbow.clone()).set(7.0, 0.7);
        let _ = (self.v_rainbow.clone()).set(8.0, 0.0);
        self.v_offset = 1.0;
        self.v_h = Buffer::zeros(300.0);
        self.v_s = Buffer::zeros(300.0);
        self.v_l = Buffer::zeros(300.0);
        self.v_crust = Buffer::zeros(2.0);
        let _ = (self.v_crust.clone()).set(0.0, 0.14);
        let _ = (self.v_crust.clone()).set(1.0, 1.0);
        self.v_tart = Buffer::zeros(2.0);
        let _ = (self.v_tart.clone()).set(0.0, 1.0);
        let _ = (self.v_tart.clone()).set(1.0, 0.5);
        self.v_berry = Buffer::zeros(2.0);
        let _ = (self.v_berry.clone()).set(0.0, 1.0);
        let _ = (self.v_berry.clone()).set(1.0, 0.9);
        self.v_fuzz = Buffer::zeros(3.0);
        let _ = (self.v_fuzz.clone()).set(0.0, 0.1);
        let _ = (self.v_fuzz.clone()).set(1.0, 0.04);
        self.v_beadie = Buffer::zeros(2.0);
        let _ = (self.v_beadie.clone()).set(0.0, 0.1);
        let _ = (self.v_beadie.clone()).set(1.0, 0.04);
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(7.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(8.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(9.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(10.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(11.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(12.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(13.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(14.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(36.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(66.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(96.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(45.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(75.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(105.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(135.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(165.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(195.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(225.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(255.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(255.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(254.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(253.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(252.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(251.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(250.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(249.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(248.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(247.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_crust.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(246.0, arg_1, arg_2)
        });
        self.v_i = 30.0;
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
                if !pb::truth((if (self.v_i) < (255.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                self.v_y = f64::floor(((self.v_i) / (self.v_w)));
                self.v_x = ((self.v_i) % (self.v_w));
                if pb::truth(
                    ({
                        let __lhs = ({
                            let __lhs = ({
                                let __lhs = (if (self.v_x) > (6.0) { 1.0 } else { 0.0 });
                                if pb::truth(__lhs) {
                                    (if (self.v_x) < (15.0) { 1.0 } else { 0.0 })
                                } else {
                                    __lhs
                                }
                            });
                            if pb::truth(__lhs) {
                                (if (self.v_y) > (0.0) { 1.0 } else { 0.0 })
                            } else {
                                __lhs
                            }
                        });
                        if pb::truth(__lhs) {
                            (if (self.v_y) < (8.0) { 1.0 } else { 0.0 })
                        } else {
                            __lhs
                        }
                    }),
                ) {
                    if pb::truth(
                        ({
                            let __lhs = ((self.v_x) % (2.0));
                            if pb::truth(__lhs) {
                                (if !pb::truth(((self.v_y) % (2.0))) {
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
                            let arg_0: f64 = self.v_i;
                            let arg_1: Buffer = self.v_berry.clone();
                            let arg_2: f64 = f64::NAN;
                            self.f_set(arg_0, arg_1, arg_2)
                        });
                    } else {
                        let _ = ({
                            let arg_0: f64 = self.v_i;
                            let arg_1: Buffer = self.v_tart.clone();
                            let arg_2: f64 = f64::NAN;
                            self.f_set(arg_0, arg_1, arg_2)
                        });
                    }
                }
            }
        }
        let _ = self.f_set_fuzz(245.0);
        let _ = self.f_set_fuzz(275.0);
        let _ = self.f_set_fuzz(276.0);
        let _ = self.f_set_fuzz(278.0);
        let _ = self.f_set_fuzz(279.0);
        let _ = self.f_set_fuzz(283.0);
        let _ = self.f_set_fuzz(284.0);
        let _ = self.f_set_fuzz(286.0);
        let _ = self.f_set_fuzz(287.0);
        let _ = self.f_set_fuzz(256.0);
        let _ = self.f_set_fuzz(257.0);
        let _ = self.f_set_fuzz(226.0);
        let _ = self.f_set_fuzz(136.0);
        let _ = self.f_set_fuzz(137.0);
        let _ = self.f_set_fuzz(108.0);
        let _ = self.f_set_fuzz(109.0);
        let _ = self.f_set_fuzz(214.0);
        let _ = self.f_set_fuzz(215.0);
        let _ = self.f_set_fuzz(216.0);
        let _ = self.f_set_fuzz(217.0);
        let _ = self.f_set_fuzz(218.0);
        let _ = self.f_set_fuzz(219.0);
        let _ = ({
            let arg_1: Buffer = self.v_tart.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(184.0, arg_1, arg_2)
        });
        let _ = ({
            let arg_1: Buffer = self.v_tart.clone();
            let arg_2: f64 = f64::NAN;
            self.f_set(189.0, arg_1, arg_2)
        });
        let _ = self.f_set_fuzz(183.0);
        let _ = self.f_set_fuzz(185.0);
        let _ = self.f_set_fuzz(186.0);
        let _ = self.f_set_fuzz(187.0);
        let _ = self.f_set_fuzz(188.0);
        let _ = self.f_set_fuzz(190.0);
        let _ = self.f_set_fuzz(153.0);
        let _ = self.f_set_fuzz(154.0);
        let _ = ({
            let arg_1: Buffer = self.v_beadie.clone();
            self.f_set(155.0, arg_1, 0.01)
        });
        let _ = self.f_set_fuzz(156.0);
        let _ = self.f_set_fuzz(157.0);
        let _ = ({
            let arg_1: Buffer = self.v_beadie.clone();
            self.f_set(158.0, arg_1, 0.01)
        });
        let _ = self.f_set_fuzz(159.0);
        let _ = self.f_set_fuzz(160.0);
        let _ = self.f_set_fuzz(129.0);
        let _ = self.f_set_fuzz(128.0);
        let _ = self.f_set_fuzz(127.0);
        let _ = self.f_set_fuzz(126.0);
        let _ = self.f_set_fuzz(125.0);
        let _ = self.f_set_fuzz(124.0);
        let _ = self.f_set_fuzz(95.0);
        let _ = self.f_set_fuzz(94.0);
        let _ = self.f_set_fuzz(64.0);
        let _ = self.f_set_fuzz(99.0);
        let _ = self.f_set_fuzz(98.0);
        let _ = self.f_set_fuzz(69.0);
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
    fn f_beforeRender(&mut self, mut v_l96_delta: f64) -> f64 {
        self.v_millis = ((self.v_millis) + (v_l96_delta));
        if pb::truth((if (self.v_millis) > (200.0) { 1.0 } else { 0.0 })) {
            self.v_shifted = (if !pb::truth(self.v_shifted) { 1.0 } else { 0.0 });
            self.v_millis = 0.0;
            let _ = ({
                let old = self.v_frame;
                self.v_frame += 1.0;
                old
            });
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l2429_index: f64) -> f64 {
        let mut v_l2429_hue: f64 = f64::NAN;
        self.v_y = f64::floor(((v_l2429_index) / (self.v_w)));
        self.v_x = ((v_l2429_index) % (self.v_w));
        self.v_x = (if pb::truth(
            (if ((self.v_y) % (2.0)) == (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_x
        } else {
            (((self.v_w) - (1.0)) - (self.v_x))
        });
        self.v_i = (((self.v_y) * (self.v_w)) + (self.v_x));
        if pb::truth((self.v_h.clone()).get(self.v_i)) {
            self.v_i = ((self.v_i) + (if pb::truth(self.v_shifted) { 1.0 } else { 0.0 }));
            if pb::truth((self.v_h.clone()).get(self.v_i)) {
                let _ = ({
                    let (__arg0, __arg1, __arg2) = (
                        (self.v_h.clone()).get(self.v_i),
                        (self.v_s.clone()).get(self.v_i),
                        (self.v_l.clone()).get(self.v_i),
                    );
                    self.pb.hsv(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            }
        } else {
            if pb::truth((if (self.v_x) > (9.0) { 1.0 } else { 0.0 })) {
                if pb::truth(
                    ({
                        let __lhs = f64::from(
                            pb::int(
                                (if ((self.v_x) % (8.0)) < (4.0) {
                                    1.0
                                } else {
                                    0.0
                                }),
                            ) & pb::int(
                                (if (self.v_y)
                                    > ((1.0) + (if pb::truth(self.v_shifted) { 0.0 } else { 1.0 }))
                                {
                                    1.0
                                } else {
                                    0.0
                                }),
                            ),
                        );
                        if pb::truth(__lhs) {
                            (if (self.v_y)
                                < ((8.0) + (if pb::truth(self.v_shifted) { 0.0 } else { 1.0 }))
                            {
                                1.0
                            } else {
                                0.0
                            })
                        } else {
                            __lhs
                        }
                    }),
                ) {
                    v_l2429_hue = (self.v_rainbow.clone()).get(
                        (((self.v_y) - (if pb::truth(self.v_shifted) { 0.0 } else { 1.0 }))
                            % (8.0)),
                    );
                    let _ = ({
                        self.pb.hsv(v_l2429_hue, 1.0, 1.0);
                        f64::NAN
                    });
                } else {
                    if pb::truth(
                        ({
                            let __lhs = f64::from(
                                pb::int(
                                    (if ((self.v_x) % (8.0)) >= (4.0) {
                                        1.0
                                    } else {
                                        0.0
                                    }),
                                ) & pb::int(
                                    (if (self.v_y)
                                        > ((1.0)
                                            + (if pb::truth(
                                                (if !pb::truth(self.v_shifted) {
                                                    1.0
                                                } else {
                                                    0.0
                                                }),
                                            ) {
                                                0.0
                                            } else {
                                                1.0
                                            }))
                                    {
                                        1.0
                                    } else {
                                        0.0
                                    }),
                                ),
                            );
                            if pb::truth(__lhs) {
                                (if (self.v_y)
                                    < ((8.0)
                                        + (if pb::truth(
                                            (if !pb::truth(self.v_shifted) { 1.0 } else { 0.0 }),
                                        ) {
                                            0.0
                                        } else {
                                            1.0
                                        }))
                                {
                                    1.0
                                } else {
                                    0.0
                                })
                            } else {
                                __lhs
                            }
                        }),
                    ) {
                        v_l2429_hue = (self.v_rainbow.clone()).get(
                            (((self.v_y)
                                - (if pb::truth(
                                    (if !pb::truth(self.v_shifted) { 1.0 } else { 0.0 }),
                                ) {
                                    0.0
                                } else {
                                    1.0
                                }))
                                % (8.0)),
                        );
                        let _ = ({
                            self.pb.hsv(v_l2429_hue, 1.0, 1.0);
                            f64::NAN
                        });
                    } else {
                        let _ = ({
                            self.pb.hsv(0.0, 0.0, 0.0);
                            f64::NAN
                        });
                    }
                }
            } else {
                let _ = ({
                    self.pb.hsv(0.0, 0.0, 0.0);
                    f64::NAN
                });
            }
        }
        f64::NAN
    }
    fn f_set(&mut self, mut v_l778_i: f64, mut v_l778_color: Buffer, mut v_l778_lum: f64) -> f64 {
        v_l778_i = ((v_l778_i) - (2.0));
        let _ = ({
            let buf = self.v_h.clone();
            let key = v_l778_i;
            let val = (v_l778_color.clone()).get(0.0);
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_s.clone();
            let key = v_l778_i;
            let val = (v_l778_color.clone()).get(1.0);
            buf.set(key, val)
        });
        if pb::truth((if (v_l778_lum) > (0.0) { 1.0 } else { 0.0 })) {
            let _ = ({
                let buf = self.v_l.clone();
                let key = v_l778_i;
                let val = v_l778_lum;
                buf.set(key, val)
            });
        } else {
            let _ = ({
                let buf = self.v_l.clone();
                let key = v_l778_i;
                let val = 1.0;
                buf.set(key, val)
            });
        }
        f64::NAN
    }
    fn f_set_fuzz(&mut self, mut v_l2383_i: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l2383_i;
            let arg_1: Buffer = self.v_fuzz.clone();
            self.f_set(arg_0, arg_1, 0.3)
        });
        f64::NAN
    }
}
