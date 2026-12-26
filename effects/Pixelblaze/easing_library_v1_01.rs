// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/8jFuGXr68mpJsRkvg
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: e3e58c0d234a5db6efd4b55b41e9568e67af79525c652ba948ed92cdcfe32e4a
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
    id: "pixelblaze:e3e58c0d234a5db6efd4b55b41e9568e67af79525c652ba948ed92cdcfe32e4a",
    name: "Easing Library v1.01",
    source: "Pixelblaze",
    sha256: Some("e3e58c0d234a5db6efd4b55b41e9568e67af79525c652ba948ed92cdcfe32e4a"),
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
    v_c1: f64,
    v_c2: f64,
    v_c3: f64,
    v_c4: f64,
    v_c5: f64,
    v_currentdemo: f64,
    v_d1: f64,
    v_demo: Buffer,
    v_demofunctions: f64,
    v_demot: f64,
    v_distance: f64,
    v_h: f64,
    v_max: f64,
    v_min: f64,
    v_n1: f64,
    v_prevmax: f64,
    v_prevmin: f64,
    v_s: f64,
    v_sqrtpc: f64,
    v_timeelapsed: f64,
    v_timing: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_c1 = f64::NAN;
        self.v_c2 = f64::NAN;
        self.v_c3 = f64::NAN;
        self.v_c4 = f64::NAN;
        self.v_c5 = f64::NAN;
        self.v_currentdemo = f64::NAN;
        self.v_d1 = f64::NAN;
        self.v_demofunctions = f64::NAN;
        self.v_demot = f64::NAN;
        self.v_distance = f64::NAN;
        self.v_h = f64::NAN;
        self.v_max = f64::NAN;
        self.v_min = f64::NAN;
        self.v_n1 = f64::NAN;
        self.v_prevmax = f64::NAN;
        self.v_prevmin = f64::NAN;
        self.v_s = f64::NAN;
        self.v_sqrtpc = f64::NAN;
        self.v_timeelapsed = f64::NAN;
        self.v_timing = f64::NAN;
        self.v_v = f64::NAN;
        self.v_c1 = 1.70158;
        self.v_c2 = ((self.v_c1) * (1.525));
        self.v_c3 = ((self.v_c1) + (1.0));
        self.v_c4 = ((TAU) / (3.0));
        self.v_c5 = ((TAU) / (4.5));
        self.v_demofunctions = 30.0;
        self.v_demo = Buffer::zeros(self.v_demofunctions);
        let _ = (self.v_demo.clone()).set(0.0, 0.0);
        let _ = (self.v_demo.clone()).set(1.0, 1.0);
        let _ = (self.v_demo.clone()).set(2.0, 2.0);
        let _ = (self.v_demo.clone()).set(3.0, 3.0);
        let _ = (self.v_demo.clone()).set(4.0, 4.0);
        let _ = (self.v_demo.clone()).set(5.0, 5.0);
        let _ = (self.v_demo.clone()).set(6.0, 6.0);
        let _ = (self.v_demo.clone()).set(7.0, 7.0);
        let _ = (self.v_demo.clone()).set(8.0, 8.0);
        let _ = (self.v_demo.clone()).set(9.0, 9.0);
        let _ = (self.v_demo.clone()).set(10.0, 10.0);
        let _ = (self.v_demo.clone()).set(11.0, 11.0);
        let _ = (self.v_demo.clone()).set(12.0, 12.0);
        let _ = (self.v_demo.clone()).set(13.0, 13.0);
        let _ = (self.v_demo.clone()).set(14.0, 14.0);
        let _ = (self.v_demo.clone()).set(15.0, 15.0);
        let _ = (self.v_demo.clone()).set(16.0, 16.0);
        let _ = (self.v_demo.clone()).set(17.0, 17.0);
        let _ = (self.v_demo.clone()).set(18.0, 18.0);
        let _ = (self.v_demo.clone()).set(19.0, 19.0);
        let _ = (self.v_demo.clone()).set(20.0, 20.0);
        let _ = (self.v_demo.clone()).set(21.0, 21.0);
        let _ = (self.v_demo.clone()).set(22.0, 22.0);
        let _ = (self.v_demo.clone()).set(23.0, 23.0);
        let _ = (self.v_demo.clone()).set(24.0, 24.0);
        let _ = (self.v_demo.clone()).set(25.0, 25.0);
        let _ = (self.v_demo.clone()).set(26.0, 26.0);
        let _ = (self.v_demo.clone()).set(27.0, 27.0);
        let _ = (self.v_demo.clone()).set(28.0, 28.0);
        let _ = (self.v_demo.clone()).set(29.0, 29.0);
        self.v_currentdemo = 0.0;
        self.v_demot = 0.0;
        self.v_timing = 5.0;
        self.v_min = 1.0;
        self.v_max = 0.0;
        self.v_sqrtpc = f64::sqrt(132.0);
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
    fn f_beforeRender(&mut self, mut v_l4624_delta: f64) -> f64 {
        self.v_timeelapsed = ((self.v_timeelapsed) + (v_l4624_delta));
        self.v_demot =
            ((((self.v_timeelapsed) / ((self.v_timing) * (1000.0))) * (self.v_timing)) % (2.0));
        if pb::truth((if (self.v_demot) > (1.0) { 1.0 } else { 0.0 })) {
            self.v_demot = ((2.0) - (self.v_demot));
        }
        if pb::truth(
            (if (self.v_timeelapsed) >= ((self.v_timing) * (1000.0)) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_timeelapsed = 0.0;
            self.v_currentdemo = ((self.v_currentdemo) + (1.0));
            self.v_prevmin = self.v_min;
            self.v_prevmax = self.v_max;
            self.v_min = 1.0;
            self.v_max = 0.0;
            self.v_demot = 0.0;
            if pb::truth(
                (if (self.v_currentdemo) == (30.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_currentdemo = 0.0;
            }
        }
        f64::NAN
    }
    fn f_callback_4256(&mut self, mut v_l3505_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l3505_x;
            self.f_easeInSine(arg_0)
        })
    }
    fn f_callback_4299(&mut self, mut v_l3536_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l3536_x;
            self.f_easeOutSine(arg_0)
        })
    }
    fn f_callback_4343(&mut self, mut v_l3568_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l3568_x;
            self.f_easeInOutSine(arg_0)
        })
    }
    fn f_callback_4389(&mut self, mut v_l3602_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l3602_x;
            self.f_easeInQuad(arg_0)
        })
    }
    fn f_callback_4432(&mut self, mut v_l3633_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l3633_x;
            self.f_easeOutQuad(arg_0)
        })
    }
    fn f_callback_4476(&mut self, mut v_l3665_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l3665_x;
            self.f_easeInOutQuad(arg_0)
        })
    }
    fn f_callback_4522(&mut self, mut v_l3699_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l3699_x;
            self.f_easeInCubic(arg_0)
        })
    }
    fn f_callback_4566(&mut self, mut v_l3731_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l3731_x;
            self.f_easeOutCubic(arg_0)
        })
    }
    fn f_callback_4611(&mut self, mut v_l3764_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l3764_x;
            self.f_easeInOutCubic(arg_0)
        })
    }
    fn f_callback_4658(&mut self, mut v_l3799_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l3799_x;
            self.f_easeInQuart(arg_0)
        })
    }
    fn f_callback_4703(&mut self, mut v_l3832_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l3832_x;
            self.f_easeOutQuart(arg_0)
        })
    }
    fn f_callback_4749(&mut self, mut v_l3866_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l3866_x;
            self.f_easeInOutQuart(arg_0)
        })
    }
    fn f_callback_4797(&mut self, mut v_l3902_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l3902_x;
            self.f_easeInQuint(arg_0)
        })
    }
    fn f_callback_4842(&mut self, mut v_l3935_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l3935_x;
            self.f_easeOutQuint(arg_0)
        })
    }
    fn f_callback_4888(&mut self, mut v_l3969_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l3969_x;
            self.f_easeInOutQuint(arg_0)
        })
    }
    fn f_callback_4936(&mut self, mut v_l4005_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l4005_x;
            self.f_easeInExpo(arg_0)
        })
    }
    fn f_callback_4980(&mut self, mut v_l4037_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l4037_x;
            self.f_easeOutExpo(arg_0)
        })
    }
    fn f_callback_5025(&mut self, mut v_l4070_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l4070_x;
            self.f_easeInOutExpo(arg_0)
        })
    }
    fn f_callback_5072(&mut self, mut v_l4105_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l4105_x;
            self.f_easeInCirc(arg_0)
        })
    }
    fn f_callback_5116(&mut self, mut v_l4137_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l4137_x;
            self.f_easeOutCirc(arg_0)
        })
    }
    fn f_callback_5161(&mut self, mut v_l4170_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l4170_x;
            self.f_easeInOutCirc(arg_0)
        })
    }
    fn f_callback_5208(&mut self, mut v_l4205_x: f64) -> f64 {
        ((0.09)
            + ((0.9)
                * ({
                    let arg_0: f64 = v_l4205_x;
                    self.f_easeInBack(arg_0)
                })))
    }
    fn f_callback_5263(&mut self, mut v_l4248_x: f64) -> f64 {
        ((0.9)
            * ({
                let arg_0: f64 = v_l4248_x;
                self.f_easeOutBack(arg_0)
            }))
    }
    fn f_callback_5313(&mut self, mut v_l4286_x: f64) -> f64 {
        ((0.09)
            + ((0.83)
                * ({
                    let arg_0: f64 = v_l4286_x;
                    self.f_easeInOutBack(arg_0)
                })))
    }
    fn f_callback_5372(&mut self, mut v_l4333_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l4333_x;
            self.f_easeInElastic(arg_0)
        })
    }
    fn f_callback_5419(&mut self, mut v_l4368_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l4368_x;
            self.f_easeOutElastic(arg_0)
        })
    }
    fn f_callback_5467(&mut self, mut v_l4404_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l4404_x;
            self.f_easeInOutElastic(arg_0)
        })
    }
    fn f_callback_5517(&mut self, mut v_l4442_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l4442_x;
            self.f_easeInBounce(arg_0)
        })
    }
    fn f_callback_5563(&mut self, mut v_l4476_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l4476_x;
            self.f_easeOutBounce(arg_0)
        })
    }
    fn f_callback_5610(&mut self, mut v_l4511_x: f64) -> f64 {
        ({
            let arg_0: f64 = v_l4511_x;
            self.f_easeInOutBounce(arg_0)
        })
    }
    fn f_easeInBack(&mut self, mut v_l2011_x: f64) -> f64 {
        return (((((self.v_c3) * (v_l2011_x)) * (v_l2011_x)) * (v_l2011_x))
            - (((self.v_c1) * (v_l2011_x)) * (v_l2011_x)));
        f64::NAN
    }
    fn f_easeInBounce(&mut self, mut v_l2836_x: f64) -> f64 {
        return ((1.0)
            - ({
                let arg_0: f64 = ((1.0) - (v_l2836_x));
                self.f_easeOutBounce(arg_0)
            }));
        f64::NAN
    }
    fn f_easeInCirc(&mut self, mut v_l1759_x: f64) -> f64 {
        return ((1.0)
            - (f64::sqrt(
                ((1.0)
                    - ({
                        let (__x, __y): (f64, f64) = (v_l1759_x, 2.0);
                        if __x.abs() == 1.0 && !__y.is_finite() {
                            f64::NAN
                        } else {
                            pow(__x, __y)
                        }
                    })),
            )));
        f64::NAN
    }
    fn f_easeInCubic(&mut self, mut v_l847_x: f64) -> f64 {
        return (((v_l847_x) * (v_l847_x)) * (v_l847_x));
        f64::NAN
    }
    fn f_easeInElastic(&mut self, mut v_l2398_x: f64) -> f64 {
        return (if pb::truth((if (v_l2398_x) == (0.0) { 1.0 } else { 0.0 })) {
            0.0
        } else {
            (if pb::truth((if (v_l2398_x) == (1.0) { 1.0 } else { 0.0 })) {
                1.0
            } else {
                ((-({
                    let (__x, __y): (f64, f64) = (2.0, (((10.0) * (v_l2398_x)) - (10.0)));
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                })) * (f64::sin(((((v_l2398_x) * (10.0)) - (10.75)) * (self.v_c4)))))
            })
        });
        f64::NAN
    }
    fn f_easeInExpo(&mut self, mut v_l1478_x: f64) -> f64 {
        return (if pb::truth((if (v_l1478_x) == (0.0) { 1.0 } else { 0.0 })) {
            0.0
        } else {
            ({
                let (__x, __y): (f64, f64) = (2.0, (((10.0) * (v_l1478_x)) - (10.0)));
                if __x.abs() == 1.0 && !__y.is_finite() {
                    f64::NAN
                } else {
                    pow(__x, __y)
                }
            })
        });
        f64::NAN
    }
    fn f_easeInOutBack(&mut self, mut v_l2196_x: f64) -> f64 {
        return (if pb::truth((if (v_l2196_x) < (0.5) { 1.0 } else { 0.0 })) {
            ((({
                let (__x, __y): (f64, f64) = (((2.0) * (v_l2196_x)), 2.0);
                if __x.abs() == 1.0 && !__y.is_finite() {
                    f64::NAN
                } else {
                    pow(__x, __y)
                }
            }) * (((((self.v_c2) + (1.0)) * (2.0)) * (v_l2196_x)) - (self.v_c2)))
                / (2.0))
        } else {
            (((({
                let (__x, __y): (f64, f64) = ((((2.0) * (v_l2196_x)) - (2.0)), 2.0);
                if __x.abs() == 1.0 && !__y.is_finite() {
                    f64::NAN
                } else {
                    pow(__x, __y)
                }
            }) * ((((self.v_c2) + (1.0)) * (((v_l2196_x) * (2.0)) - (2.0))) + (self.v_c2)))
                + (2.0))
                / (2.0))
        });
        f64::NAN
    }
    fn f_easeInOutBounce(&mut self, mut v_l3289_x: f64) -> f64 {
        return (if pb::truth((if (v_l3289_x) < (0.5) { 1.0 } else { 0.0 })) {
            (((1.0)
                - ({
                    let arg_0: f64 = ((1.0) - ((2.0) * (v_l3289_x)));
                    self.f_easeOutBounce(arg_0)
                }))
                / (2.0))
        } else {
            (((1.0)
                + ({
                    let arg_0: f64 = (((2.0) * (v_l3289_x)) - (1.0));
                    self.f_easeOutBounce(arg_0)
                }))
                / (2.0))
        });
        f64::NAN
    }
    fn f_easeInOutCirc(&mut self, mut v_l1884_x: f64) -> f64 {
        return (if pb::truth((if (v_l1884_x) < (0.5) { 1.0 } else { 0.0 })) {
            (((1.0)
                - (f64::sqrt(
                    ((1.0)
                        - ({
                            let (__x, __y): (f64, f64) = (((2.0) * (v_l1884_x)), 2.0);
                            if __x.abs() == 1.0 && !__y.is_finite() {
                                f64::NAN
                            } else {
                                pow(__x, __y)
                            }
                        })),
                )))
                / (2.0))
        } else {
            (((f64::sqrt(
                ((1.0)
                    - ({
                        let (__x, __y): (f64, f64) = ((((-(2.0)) * (v_l1884_x)) + (2.0)), 2.0);
                        if __x.abs() == 1.0 && !__y.is_finite() {
                            f64::NAN
                        } else {
                            pow(__x, __y)
                        }
                    })),
            )) + (1.0))
                / (2.0))
        });
        f64::NAN
    }
    fn f_easeInOutCubic(&mut self, mut v_l954_x: f64) -> f64 {
        return (if pb::truth((if (v_l954_x) < (0.5) { 1.0 } else { 0.0 })) {
            ((((4.0) * (v_l954_x)) * (v_l954_x)) * (v_l954_x))
        } else {
            ((1.0)
                - (({
                    let (__x, __y): (f64, f64) = ((((-(2.0)) * (v_l954_x)) + (2.0)), 3.0);
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                }) / (2.0)))
        });
        f64::NAN
    }
    fn f_easeInOutElastic(&mut self, mut v_l2632_x: f64) -> f64 {
        return (if pb::truth((if (v_l2632_x) == (0.0) { 1.0 } else { 0.0 })) {
            0.0
        } else {
            (if pb::truth((if (v_l2632_x) == (1.0) { 1.0 } else { 0.0 })) {
                1.0
            } else {
                (if pb::truth((if (v_l2632_x) < (0.5) { 1.0 } else { 0.0 })) {
                    ((-(({
                        let (__x, __y): (f64, f64) = (2.0, (((20.0) * (v_l2632_x)) - (10.0)));
                        if __x.abs() == 1.0 && !__y.is_finite() {
                            f64::NAN
                        } else {
                            pow(__x, __y)
                        }
                    }) * (f64::sin(((((20.0) * (v_l2632_x)) - (11.125)) * (self.v_c5))))))
                        / (2.0))
                } else {
                    (((({
                        let (__x, __y): (f64, f64) = (2.0, (((-(20.0)) * (v_l2632_x)) + (10.0)));
                        if __x.abs() == 1.0 && !__y.is_finite() {
                            f64::NAN
                        } else {
                            pow(__x, __y)
                        }
                    }) * (f64::sin(((((20.0) * (v_l2632_x)) - (11.125)) * (self.v_c5)))))
                        / (2.0))
                        + (1.0))
                })
            })
        });
        f64::NAN
    }
    fn f_easeInOutExpo(&mut self, mut v_l1621_x: f64) -> f64 {
        return (if pb::truth((if (v_l1621_x) == (0.0) { 1.0 } else { 0.0 })) {
            0.0
        } else {
            (if pb::truth((if (v_l1621_x) == (1.0) { 1.0 } else { 0.0 })) {
                1.0
            } else {
                (if pb::truth((if (v_l1621_x) < (0.5) { 1.0 } else { 0.0 })) {
                    (({
                        let (__x, __y): (f64, f64) = (2.0, (((20.0) * (v_l1621_x)) - (10.0)));
                        if __x.abs() == 1.0 && !__y.is_finite() {
                            f64::NAN
                        } else {
                            pow(__x, __y)
                        }
                    }) / (2.0))
                } else {
                    (((2.0)
                        - ({
                            let (__x, __y): (f64, f64) =
                                (2.0, (((-(20.0)) * (v_l1621_x)) + (10.0)));
                            if __x.abs() == 1.0 && !__y.is_finite() {
                                f64::NAN
                            } else {
                                pow(__x, __y)
                            }
                        }))
                        / (2.0))
                })
            })
        });
        f64::NAN
    }
    fn f_easeInOutQuad(&mut self, mut v_l757_x: f64) -> f64 {
        return (if pb::truth((if (v_l757_x) < (0.5) { 1.0 } else { 0.0 })) {
            (((2.0) * (v_l757_x)) * (v_l757_x))
        } else {
            ((1.0)
                - (({
                    let (__x, __y): (f64, f64) = ((((-(2.0)) * (v_l757_x)) + (2.0)), 2.0);
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                }) / (2.0)))
        });
        f64::NAN
    }
    fn f_easeInOutQuart(&mut self, mut v_l1160_x: f64) -> f64 {
        return (if pb::truth((if (v_l1160_x) < (0.5) { 1.0 } else { 0.0 })) {
            (((((8.0) * (v_l1160_x)) * (v_l1160_x)) * (v_l1160_x)) * (v_l1160_x))
        } else {
            ((1.0)
                - (({
                    let (__x, __y): (f64, f64) = ((((-(2.0)) * (v_l1160_x)) + (2.0)), 4.0);
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                }) / (2.0)))
        });
        f64::NAN
    }
    fn f_easeInOutQuint(&mut self, mut v_l1374_x: f64) -> f64 {
        return (if pb::truth((if (v_l1374_x) < (0.5) { 1.0 } else { 0.0 })) {
            ((((((16.0) * (v_l1374_x)) * (v_l1374_x)) * (v_l1374_x)) * (v_l1374_x)) * (v_l1374_x))
        } else {
            ((1.0)
                - (({
                    let (__x, __y): (f64, f64) = ((((-(2.0)) * (v_l1374_x)) + (2.0)), 5.0);
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                }) / (2.0)))
        });
        f64::NAN
    }
    fn f_easeInOutSine(&mut self, mut v_l589_x: f64) -> f64 {
        return ((-((f64::cos(((PI) * (v_l589_x)))) - (1.0))) / (2.0));
        f64::NAN
    }
    fn f_easeInQuad(&mut self, mut v_l652_x: f64) -> f64 {
        return ((v_l652_x) * (v_l652_x));
        f64::NAN
    }
    fn f_easeInQuart(&mut self, mut v_l1049_x: f64) -> f64 {
        return ((((v_l1049_x) * (v_l1049_x)) * (v_l1049_x)) * (v_l1049_x));
        f64::NAN
    }
    fn f_easeInQuint(&mut self, mut v_l1259_x: f64) -> f64 {
        return (((((v_l1259_x) * (v_l1259_x)) * (v_l1259_x)) * (v_l1259_x)) * (v_l1259_x));
        f64::NAN
    }
    fn f_easeInSine(&mut self, mut v_l433_x: f64) -> f64 {
        return ((1.0) - (f64::cos((((v_l433_x) * (PI)) / (2.0)))));
        f64::NAN
    }
    fn f_easeOutBack(&mut self, mut v_l2113_x: f64) -> f64 {
        return (((1.0)
            + ((self.v_c3)
                * ({
                    let (__x, __y): (f64, f64) = (((v_l2113_x) - (1.0)), 3.0);
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                })))
            + ((self.v_c1)
                * ({
                    let (__x, __y): (f64, f64) = (((v_l2113_x) - (1.0)), 2.0);
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                })));
        f64::NAN
    }
    fn f_easeOutBounce(&mut self, mut v_l2975_x: f64) -> f64 {
        self.v_n1 = 7.5625;
        self.v_d1 = 2.75;
        if pb::truth(
            (if (v_l2975_x) < ((1.0) / (self.v_d1)) {
                1.0
            } else {
                0.0
            }),
        ) {
            return (((self.v_n1) * (v_l2975_x)) * (v_l2975_x));
        } else {
            if pb::truth(
                (if (v_l2975_x) < ((2.0) / (self.v_d1)) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                return ((((self.v_n1)
                    * ({
                        v_l2975_x = ((v_l2975_x) - ((1.5) / (self.v_d1)));
                        v_l2975_x
                    }))
                    * (v_l2975_x))
                    + (0.75));
            } else {
                if pb::truth(
                    (if (v_l2975_x) < ((2.5) / (self.v_d1)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    return ((((self.v_n1)
                        * ({
                            v_l2975_x = ((v_l2975_x) - ((2.25) / (self.v_d1)));
                            v_l2975_x
                        }))
                        * (v_l2975_x))
                        + (0.9375));
                } else {
                    return ((((self.v_n1)
                        * ({
                            v_l2975_x = ((v_l2975_x) - ((2.625) / (self.v_d1)));
                            v_l2975_x
                        }))
                        * (v_l2975_x))
                        + (0.984375));
                }
            }
        }
        f64::NAN
    }
    fn f_easeOutCirc(&mut self, mut v_l1821_x: f64) -> f64 {
        return f64::sqrt(
            ((1.0)
                - ({
                    let (__x, __y): (f64, f64) = (((v_l1821_x) - (1.0)), 2.0);
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                })),
        );
        f64::NAN
    }
    fn f_easeOutCubic(&mut self, mut v_l896_x: f64) -> f64 {
        return ((1.0)
            - ({
                let (__x, __y): (f64, f64) = (((1.0) - (v_l896_x)), 3.0);
                if __x.abs() == 1.0 && !__y.is_finite() {
                    f64::NAN
                } else {
                    pow(__x, __y)
                }
            }));
        f64::NAN
    }
    fn f_easeOutElastic(&mut self, mut v_l2516_x: f64) -> f64 {
        return (if pb::truth((if (v_l2516_x) == (0.0) { 1.0 } else { 0.0 })) {
            0.0
        } else {
            (if pb::truth((if (v_l2516_x) == (1.0) { 1.0 } else { 0.0 })) {
                1.0
            } else {
                ((({
                    let (__x, __y): (f64, f64) = (2.0, ((-(10.0)) * (v_l2516_x)));
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                }) * (f64::sin(((((v_l2516_x) * (10.0)) - (0.75)) * (self.v_c4)))))
                    + (1.0))
            })
        });
        f64::NAN
    }
    fn f_easeOutExpo(&mut self, mut v_l1549_x: f64) -> f64 {
        return (if pb::truth((if (v_l1549_x) == (1.0) { 1.0 } else { 0.0 })) {
            1.0
        } else {
            ((1.0)
                - ({
                    let (__x, __y): (f64, f64) = (2.0, ((-(10.0)) * (v_l1549_x)));
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                }))
        });
        f64::NAN
    }
    fn f_easeOutQuad(&mut self, mut v_l696_x: f64) -> f64 {
        return ((1.0) - (((1.0) - (v_l696_x)) * ((1.0) - (v_l696_x))));
        f64::NAN
    }
    fn f_easeOutQuart(&mut self, mut v_l1102_x: f64) -> f64 {
        return ((1.0)
            - ({
                let (__x, __y): (f64, f64) = (((1.0) - (v_l1102_x)), 4.0);
                if __x.abs() == 1.0 && !__y.is_finite() {
                    f64::NAN
                } else {
                    pow(__x, __y)
                }
            }));
        f64::NAN
    }
    fn f_easeOutQuint(&mut self, mut v_l1316_x: f64) -> f64 {
        return ((1.0)
            - ({
                let (__x, __y): (f64, f64) = (((1.0) - (v_l1316_x)), 5.0);
                if __x.abs() == 1.0 && !__y.is_finite() {
                    f64::NAN
                } else {
                    pow(__x, __y)
                }
            }));
        f64::NAN
    }
    fn f_easeOutSine(&mut self, mut v_l532_x: f64) -> f64 {
        return f64::sin((((v_l532_x) * (PI)) / (2.0)));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l5047_index: f64) -> f64 {
        self.v_distance = f64::abs(
            (((v_l5047_index) / (132.0))
                - (match ((self.v_demo.clone()).get(self.v_currentdemo)) as usize {
                    0 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4256(arg_0)
                        })
                    }
                    1 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4299(arg_0)
                        })
                    }
                    2 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4343(arg_0)
                        })
                    }
                    3 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4389(arg_0)
                        })
                    }
                    4 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4432(arg_0)
                        })
                    }
                    5 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4476(arg_0)
                        })
                    }
                    6 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4522(arg_0)
                        })
                    }
                    7 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4566(arg_0)
                        })
                    }
                    8 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4611(arg_0)
                        })
                    }
                    9 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4658(arg_0)
                        })
                    }
                    10 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4703(arg_0)
                        })
                    }
                    11 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4749(arg_0)
                        })
                    }
                    12 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4797(arg_0)
                        })
                    }
                    13 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4842(arg_0)
                        })
                    }
                    14 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4888(arg_0)
                        })
                    }
                    15 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4936(arg_0)
                        })
                    }
                    16 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4980(arg_0)
                        })
                    }
                    17 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_5025(arg_0)
                        })
                    }
                    18 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_5072(arg_0)
                        })
                    }
                    19 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_5116(arg_0)
                        })
                    }
                    20 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_5161(arg_0)
                        })
                    }
                    21 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_5208(arg_0)
                        })
                    }
                    22 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_5263(arg_0)
                        })
                    }
                    23 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_5313(arg_0)
                        })
                    }
                    24 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_5372(arg_0)
                        })
                    }
                    25 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_5419(arg_0)
                        })
                    }
                    26 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_5467(arg_0)
                        })
                    }
                    27 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_5517(arg_0)
                        })
                    }
                    28 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_5563(arg_0)
                        })
                    }
                    29 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_5610(arg_0)
                        })
                    }
                    _ => f64::NAN,
                })),
        );
        if pb::truth(
            (if (self.v_distance) < ((1.1) / (132.0)) {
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
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l5202_index: f64,
        mut v_l5202_x: f64,
        mut v_l5202_y: f64,
    ) -> f64 {
        self.v_distance = f64::abs(
            (((v_l5202_index) / (132.0))
                - (match ((self.v_demo.clone()).get(self.v_currentdemo)) as usize {
                    0 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4256(arg_0)
                        })
                    }
                    1 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4299(arg_0)
                        })
                    }
                    2 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4343(arg_0)
                        })
                    }
                    3 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4389(arg_0)
                        })
                    }
                    4 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4432(arg_0)
                        })
                    }
                    5 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4476(arg_0)
                        })
                    }
                    6 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4522(arg_0)
                        })
                    }
                    7 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4566(arg_0)
                        })
                    }
                    8 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4611(arg_0)
                        })
                    }
                    9 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4658(arg_0)
                        })
                    }
                    10 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4703(arg_0)
                        })
                    }
                    11 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4749(arg_0)
                        })
                    }
                    12 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4797(arg_0)
                        })
                    }
                    13 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4842(arg_0)
                        })
                    }
                    14 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4888(arg_0)
                        })
                    }
                    15 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4936(arg_0)
                        })
                    }
                    16 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_4980(arg_0)
                        })
                    }
                    17 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_5025(arg_0)
                        })
                    }
                    18 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_5072(arg_0)
                        })
                    }
                    19 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_5116(arg_0)
                        })
                    }
                    20 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_5161(arg_0)
                        })
                    }
                    21 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_5208(arg_0)
                        })
                    }
                    22 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_5263(arg_0)
                        })
                    }
                    23 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_5313(arg_0)
                        })
                    }
                    24 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_5372(arg_0)
                        })
                    }
                    25 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_5419(arg_0)
                        })
                    }
                    26 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_5467(arg_0)
                        })
                    }
                    27 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_5517(arg_0)
                        })
                    }
                    28 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_5563(arg_0)
                        })
                    }
                    29 => {
                        ({
                            let arg_0: f64 = self.v_demot;
                            self.f_callback_5610(arg_0)
                        })
                    }
                    _ => f64::NAN,
                })),
        );
        if pb::truth(
            (if (self.v_distance) < ((1.1) / (132.0)) {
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
            self.v_h = (match ((self.v_demo.clone()).get(self.v_currentdemo)) as usize {
                0 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_4256(arg_0)
                    })
                }
                1 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_4299(arg_0)
                    })
                }
                2 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_4343(arg_0)
                    })
                }
                3 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_4389(arg_0)
                    })
                }
                4 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_4432(arg_0)
                    })
                }
                5 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_4476(arg_0)
                    })
                }
                6 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_4522(arg_0)
                    })
                }
                7 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_4566(arg_0)
                    })
                }
                8 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_4611(arg_0)
                    })
                }
                9 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_4658(arg_0)
                    })
                }
                10 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_4703(arg_0)
                    })
                }
                11 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_4749(arg_0)
                    })
                }
                12 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_4797(arg_0)
                    })
                }
                13 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_4842(arg_0)
                    })
                }
                14 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_4888(arg_0)
                    })
                }
                15 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_4936(arg_0)
                    })
                }
                16 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_4980(arg_0)
                    })
                }
                17 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_5025(arg_0)
                    })
                }
                18 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_5072(arg_0)
                    })
                }
                19 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_5116(arg_0)
                    })
                }
                20 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_5161(arg_0)
                    })
                }
                21 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_5208(arg_0)
                    })
                }
                22 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_5263(arg_0)
                    })
                }
                23 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_5313(arg_0)
                    })
                }
                24 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_5372(arg_0)
                    })
                }
                25 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_5419(arg_0)
                    })
                }
                26 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_5467(arg_0)
                    })
                }
                27 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_5517(arg_0)
                    })
                }
                28 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_5563(arg_0)
                    })
                }
                29 => {
                    ({
                        let arg_0: f64 = v_l5202_x;
                        self.f_callback_5610(arg_0)
                    })
                }
                _ => f64::NAN,
            });
            if pb::truth((if (self.v_h) < (self.v_min) { 1.0 } else { 0.0 })) {
                self.v_min = self.v_h;
            }
            if pb::truth((if (self.v_h) > (self.v_max) { 1.0 } else { 0.0 })) {
                self.v_max = self.v_h;
            }
            self.v_s = 1.0;
            self.v_v = 1.0;
            if pb::truth(
                (if (f64::abs(((self.v_h) - (v_l5202_y)))) < ((1.25) / (self.v_sqrtpc)) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                let _ = ({
                    let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
                    self.pb.hsv(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            } else {
                if pb::truth(
                    ({
                        let __lhs = ({
                            let __lhs = (if (0.49) <= (v_l5202_y) { 1.0 } else { 0.0 });
                            if pb::truth(__lhs) {
                                (if (v_l5202_y) <= (0.54) { 1.0 } else { 0.0 })
                            } else {
                                __lhs
                            }
                        });
                        if pb::truth(__lhs) {
                            (if (f64::abs(
                                ((match ((self.v_demo.clone()).get(self.v_currentdemo)) as usize {
                                    0 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_4256(arg_0)
                                        })
                                    }
                                    1 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_4299(arg_0)
                                        })
                                    }
                                    2 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_4343(arg_0)
                                        })
                                    }
                                    3 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_4389(arg_0)
                                        })
                                    }
                                    4 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_4432(arg_0)
                                        })
                                    }
                                    5 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_4476(arg_0)
                                        })
                                    }
                                    6 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_4522(arg_0)
                                        })
                                    }
                                    7 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_4566(arg_0)
                                        })
                                    }
                                    8 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_4611(arg_0)
                                        })
                                    }
                                    9 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_4658(arg_0)
                                        })
                                    }
                                    10 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_4703(arg_0)
                                        })
                                    }
                                    11 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_4749(arg_0)
                                        })
                                    }
                                    12 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_4797(arg_0)
                                        })
                                    }
                                    13 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_4842(arg_0)
                                        })
                                    }
                                    14 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_4888(arg_0)
                                        })
                                    }
                                    15 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_4936(arg_0)
                                        })
                                    }
                                    16 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_4980(arg_0)
                                        })
                                    }
                                    17 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_5025(arg_0)
                                        })
                                    }
                                    18 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_5072(arg_0)
                                        })
                                    }
                                    19 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_5116(arg_0)
                                        })
                                    }
                                    20 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_5161(arg_0)
                                        })
                                    }
                                    21 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_5208(arg_0)
                                        })
                                    }
                                    22 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_5263(arg_0)
                                        })
                                    }
                                    23 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_5313(arg_0)
                                        })
                                    }
                                    24 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_5372(arg_0)
                                        })
                                    }
                                    25 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_5419(arg_0)
                                        })
                                    }
                                    26 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_5467(arg_0)
                                        })
                                    }
                                    27 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_5517(arg_0)
                                        })
                                    }
                                    28 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_5563(arg_0)
                                        })
                                    }
                                    29 => {
                                        ({
                                            let arg_0: f64 = self.v_demot;
                                            self.f_callback_5610(arg_0)
                                        })
                                    }
                                    _ => f64::NAN,
                                }) - (v_l5202_x)),
                            )) <= (0.05)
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
                    let _ = ({
                        self.pb.hsv(1.0, 1.0, 1.0);
                        f64::NAN
                    });
                } else {
                    if pb::truth((if (v_l5202_x) == (v_l5202_y) { 1.0 } else { 0.0 })) {
                        let _ = ({
                            self.pb.rgb(0.3, 0.3, 0.3);
                            f64::NAN
                        });
                    } else {
                        let _ = ({
                            self.pb.hsv(0.0, 0.0, 0.0);
                            f64::NAN
                        });
                    }
                }
            }
        }
        f64::NAN
    }
}
