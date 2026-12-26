// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/88jB89jqQojktXgc4
// Git author: ZRanger1
// Git repository: https://github.com/zranger1/PixelblazePatterns
// Git commit: c259deb07daac45e9e62de14aff1bce1fda1ec00
// Source: https://github.com/zranger1/PixelblazePatterns/blob/c259deb07daac45e9e62de14aff1bce1fda1ec00/Experimental/bubble-column.js
// Source SHA-256: 3e7b48b617b79cca3dd910bf13ccbb7c0f399975aa231df487c8432b4fef32f9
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
    id: "pixelblaze:3e7b48b617b79cca3dd910bf13ccbb7c0f399975aa231df487c8432b4fef32f9",
    name: "Bubble Column",
    source: "Pixelblaze",
    sha256: Some("3e7b48b617b79cca3dd910bf13ccbb7c0f399975aa231df487c8432b4fef32f9"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Bubble Valve", "number", 0, 100, 50),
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
    v_a: f64,
    v_acceleration: f64,
    v_bubble: f64,
    v_bubbleSize: f64,
    v_dist: f64,
    v_fluidB: f64,
    v_fluidH: f64,
    v_i: f64,
    v_numBubbles: f64,
    v_pixel: f64,
    v_pixels: Buffer,
    v_position: Buffer,
    v_startVelocity: f64,
    v_timebase: f64,
    v_v: f64,
    v_valve: f64,
    v_valveOpen: f64,
    v_velocity: Buffer,
    v_velocityRange: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_a = f64::NAN;
        self.v_acceleration = f64::NAN;
        self.v_bubble = f64::NAN;
        self.v_bubbleSize = f64::NAN;
        self.v_dist = f64::NAN;
        self.v_fluidB = f64::NAN;
        self.v_fluidH = f64::NAN;
        self.v_i = f64::NAN;
        self.v_numBubbles = f64::NAN;
        self.v_pixel = f64::NAN;
        self.v_startVelocity = f64::NAN;
        self.v_timebase = f64::NAN;
        self.v_v = f64::NAN;
        self.v_valve = f64::NAN;
        self.v_valveOpen = f64::NAN;
        self.v_velocityRange = f64::NAN;
        self.v_numBubbles = 9.0;
        self.v_bubbleSize = 3.0;
        self.v_valveOpen = 0.6;
        self.v_fluidH = 0.64;
        self.v_fluidB = 0.08;
        self.v_startVelocity = 10.0;
        self.v_velocityRange = ((1.5) * (self.v_startVelocity));
        self.v_acceleration = 0.02;
        self.v_velocity = Buffer::zeros(self.v_numBubbles);
        self.v_position = Buffer::zeros(self.v_numBubbles);
        self.v_pixels = Buffer::zeros(132.0);
        self.v_timebase = 0.0;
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
                    (if (self.v_i) < (self.v_numBubbles) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_position.clone();
                    let key = self.v_i;
                    let val = ((132.0) + (10.0));
                    buf.set(key, val)
                });
            }
        }
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderBubbleValve(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l1061_delta: f64) -> f64 {
        v_l1061_delta = ((v_l1061_delta) / (1000.0));
        self.v_timebase = (((self.v_timebase) + (v_l1061_delta)) % (3600.0));
        self.v_valve = ((0.5)
            + ((0.5)
                * ({
                    let (__arg0, __arg1, __arg2, __arg3) =
                        (((self.v_timebase) / (2.0)), self.v_timebase, 21.76, TAU);
                    self.pb.perlin(__arg0, __arg1, __arg2)
                })));
        let _ = ({
            self.v_pixel = 0.0;
            self.v_pixel
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_pixel;
                        self.v_pixel += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (self.v_pixel) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pixels.clone();
                    let key = self.v_pixel;
                    let val = 0.0;
                    buf.set(key, val)
                });
                let _ = ({
                    self.v_bubble = 0.0;
                    self.v_bubble
                });
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = self.v_bubble;
                                self.v_bubble += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (self.v_bubble) < (self.v_numBubbles) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        if pb::truth(
                            (if ((self.v_pixels.clone()).get(self.v_pixel)) > (self.v_fluidB) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        self.v_dist = ((1.0)
                            - (min(
                                1.0,
                                ((f64::abs(
                                    ((self.v_pixel)
                                        - ((self.v_position.clone()).get(self.v_bubble))),
                                )) / (self.v_bubbleSize)),
                            )));
                        let _ = ({
                            let buf = self.v_pixels.clone();
                            let key = self.v_pixel;
                            let val = ((buf.get(key))
                                + ((((self.v_dist) * (self.v_dist)) * (self.v_dist))
                                    * (self.v_dist)));
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        let _ = ({
            self.v_bubble = 0.0;
            self.v_bubble
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_bubble;
                        self.v_bubble += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_bubble) < (self.v_numBubbles) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_position.clone();
                    let key = self.v_bubble;
                    let val = ((buf.get(key))
                        + (((self.v_velocity.clone()).get(self.v_bubble)) * (v_l1061_delta)));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_velocity.clone();
                    let key = self.v_bubble;
                    let val = ((buf.get(key)) + (self.v_acceleration));
                    buf.set(key, val)
                });
                if pb::truth(
                    (if ((self.v_position.clone()).get(self.v_bubble)) > (132.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    if pb::truth(
                        (if (self.v_valve) >= (self.v_valveOpen) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        let _ = ({
                            let buf = self.v_position.clone();
                            let key = self.v_bubble;
                            let val = 0.0;
                            buf.set(key, val)
                        });
                        let _ = ({
                            let buf = self.v_velocity.clone();
                            let key = self.v_bubble;
                            let val = self.f_randomSpeed();
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_hsvPickerFluidHue(
        &mut self,
        mut v_l813_h: f64,
        mut v_l813_s: f64,
        mut v_l813_v: f64,
    ) -> f64 {
        self.v_fluidH = v_l813_h;
        f64::NAN
    }
    fn f_randomSpeed(&mut self) -> f64 {
        return (((self.v_startVelocity)
            + ({
                let (__arg0,) = (self.v_velocityRange,);
                self.pb.random(__arg0)
            }))
            - ((self.v_velocityRange) / (2.0)));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l2311_index: f64) -> f64 {
        self.v_a = ((0.165)
            * ({
                let (__arg0, __arg1, __arg2, __arg3) = (
                    ((11.0) * (((v_l2311_index) / (132.0)) - ((self.v_timebase) / (10.0)))),
                    66.6,
                    33.3,
                    TAU,
                );
                self.pb.perlin(__arg0, __arg1, __arg2)
            }));
        self.v_v = (self.v_pixels.clone()).get(v_l2311_index);
        if pb::truth(
            (if (self.v_v) <= (self.v_fluidB) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (((self.v_fluidH) + (self.v_a)), 1.0, self.v_fluidB);
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        } else {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (((self.v_fluidH) + (self.v_a)), 0.45, self.v_v);
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        }
        f64::NAN
    }
    fn f_sliderBubbleValve(&mut self, mut v_l902_v: f64) -> f64 {
        self.v_valveOpen = ((0.8) * ((1.0) - (v_l902_v)));
        f64::NAN
    }
}
