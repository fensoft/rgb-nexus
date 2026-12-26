// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/FRobn9vAtgoAqNCBo
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 4b63f5328e2721b43de8790357135775d39567d8fcffc1b0dc2699cc035745cd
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
    id: "pixelblaze:4b63f5328e2721b43de8790357135775d39567d8fcffc1b0dc2699cc035745cd",
    name: "sound - spectrokalidamandala",
    source: "Pixelblaze",
    sha256: Some("9951a05ec55208c71bde434acf33477f913efc057f20a9614611bef302f32845"),
    audio: true,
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
    v_BPM: f64,
    v_accumDelta: f64,
    v_attack: f64,
    v_averageWindowMs: f64,
    v_averages: Buffer,
    v_beat: f64,
    v_brightnessFeedback: f64,
    v_claps: f64,
    v_dw: f64,
    v_energyAverage: f64,
    v_fade: f64,
    v_frequencyData: Buffer,
    v_highHat: f64,
    v_i: f64,
    v_lead: f64,
    v_light: f64,
    v_livecount: f64,
    v_maxFrequency: f64,
    v_maxFrequencyMagnitude: f64,
    v_measurePeriod: f64,
    v_pic: Buffer,
    v_pixels: Buffer,
    v_s: f64,
    v_secondcolor: f64,
    v_sensitivity: f64,
    v_speed: f64,
    v_t1: f64,
    v_tM: f64,
    v_tP: f64,
    v_targetFill: f64,
    v_timer: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_BPM = f64::NAN;
        self.v_accumDelta = f64::NAN;
        self.v_attack = f64::NAN;
        self.v_averageWindowMs = f64::NAN;
        self.v_beat = f64::NAN;
        self.v_brightnessFeedback = f64::NAN;
        self.v_claps = f64::NAN;
        self.v_dw = f64::NAN;
        self.v_energyAverage = f64::NAN;
        self.v_fade = f64::NAN;
        self.v_highHat = f64::NAN;
        self.v_i = f64::NAN;
        self.v_lead = f64::NAN;
        self.v_light = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_maxFrequency = f64::NAN;
        self.v_maxFrequencyMagnitude = f64::NAN;
        self.v_measurePeriod = f64::NAN;
        self.v_s = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_sensitivity = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_tM = f64::NAN;
        self.v_tP = f64::NAN;
        self.v_targetFill = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_light = (-(1.0));
        self.v_frequencyData = Buffer::zeros(32.0);
        self.v_averageWindowMs = 1500.0;
        self.v_fade = 0.7;
        self.v_attack = 0.7;
        self.v_speed = 10.0;
        self.v_targetFill = 0.3;
        self.v_brightnessFeedback = 0.0;
        self.v_averages = Buffer::zeros(32.0);
        self.v_pixels = Buffer::zeros(132.0);
        self.v_pic = self.f_makePIController(10.0, 0.15, 200.0, 0.0, 1600.0);
        self.v_accumDelta = 0.0;
        self.v_BPM = 120.0;
        self.v_measurePeriod = ((((4.0) * (60.0)) / (self.v_BPM)) / (65.536));
    }
    fn advance(&mut self, dt: f64, ctx: &Context, clock: [f64; 4]) {
        self.fuel = 1000000;
        self.clock = clock;
        (
            self.v_frequencyData,
            self.v_energyAverage,
            self.v_maxFrequencyMagnitude,
            self.v_maxFrequency,
        ) = patterns::spectrum(ctx);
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
    fn f_arrayLerp(&mut self, mut v_l4446_arr: Buffer, mut v_l4446_i: f64) -> f64 {
        let mut v_l4446_iceil: f64 = f64::NAN;
        let mut v_l4446_ifloor: f64 = f64::NAN;
        let mut v_l4446_ratio: f64 = f64::NAN;
        v_l4446_ifloor = f64::floor(v_l4446_i);
        v_l4446_iceil = f64::ceil(v_l4446_i);
        v_l4446_ratio = ((v_l4446_i) - (v_l4446_ifloor));
        return ((((v_l4446_arr.clone()).get(v_l4446_ifloor)) * ((1.0) - (v_l4446_ratio)))
            + (((v_l4446_arr.clone()).get(v_l4446_iceil)) * (v_l4446_ratio)));
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l2734_delta: f64) -> f64 {
        self.v_sensitivity = ({
            let arg_0: Buffer = self.v_pic.clone();
            let arg_1: f64 = ((self.v_targetFill) - ((self.v_brightnessFeedback) / (132.0)));
            self.f_calcPIController(arg_0, arg_1)
        });
        self.v_brightnessFeedback = 0.0;
        self.v_t1 = ({
            let (__arg0,) = (((self.v_speed) / (65.536)),);
            self.pb.time(__arg0)
        });
        if pb::truth((if (self.v_light) == (-(1.0)) { 1.0 } else { 0.0 })) {
            let _ = ({
                let arg_1: f64 = v_l2734_delta;
                self.f_doAt(40.0, arg_1, 1.0)
            });
        }
        self.v_dw = ((v_l2734_delta) / (self.v_averageWindowMs));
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
                if !pb::truth((if (self.v_i) < (32.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_averages.clone();
                    let key = self.v_i;
                    let val = max(
                        0.0001,
                        ((((self.v_averages.clone()).get(self.v_i)) * ((1.0) - (self.v_dw)))
                            + ((((self.v_frequencyData.clone()).get(self.v_i)) * (self.v_dw))
                                * (self.v_sensitivity))),
                    );
                    buf.set(key, val)
                });
            }
        }
        let _ = ({
            self.pb.reset_transform();
            f64::NAN
        });
        let _ = ({
            self.pb.translate3d((-(0.5)), (-(0.5)), (-(0.5)));
            f64::NAN
        });
        self.v_s = ((0.5) + ((3.0) * (wave(self.pb.time(1.0)))));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_s, self.v_s, self.v_s);
            self.pb.scale3d(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_calcPIController(&mut self, mut v_l2597_pic: Buffer, mut v_l2597_err: f64) -> f64 {
        let _ = ({
            let buf = v_l2597_pic.clone();
            let key = 2.0;
            let val = pb::clamp(
                (((v_l2597_pic.clone()).get(2.0)) + (v_l2597_err)),
                (v_l2597_pic.clone()).get(3.0),
                (v_l2597_pic.clone()).get(4.0),
            );
            buf.set(key, val)
        });
        return max(
            ((((v_l2597_pic.clone()).get(0.0)) * (v_l2597_err))
                + (((v_l2597_pic.clone()).get(1.0)) * ((v_l2597_pic.clone()).get(2.0)))),
            0.3,
        );
        f64::NAN
    }
    fn f_doAt(
        &mut self,
        mut v_l6680_hertz: f64,
        mut v_l6680_delta: f64,
        mut v_l6680_fn: f64,
    ) -> f64 {
        self.v_accumDelta = ((self.v_accumDelta) + (v_l6680_delta));
        if pb::truth(
            (if (self.v_accumDelta) <= ((1000.0) / (v_l6680_hertz)) {
                1.0
            } else {
                0.0
            }),
        ) {
            return f64::NAN;
        } else {
            self.v_accumDelta = ((self.v_accumDelta) - ((1000.0) / (v_l6680_hertz)));
            let _ = (match (v_l6680_fn) as usize {
                1 => self.f_simulateSound(),
                _ => f64::NAN,
            });
        }
        f64::NAN
    }
    fn f_makePIController(
        &mut self,
        mut v_l2432_kp: f64,
        mut v_l2432_ki: f64,
        mut v_l2432_start: f64,
        mut v_l2432_min: f64,
        mut v_l2432_max: f64,
    ) -> Buffer {
        let mut v_l2432_pic: Buffer = Default::default();
        v_l2432_pic = Buffer::zeros(5.0);
        let _ = ({
            let buf = v_l2432_pic.clone();
            let key = 0.0;
            let val = v_l2432_kp;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l2432_pic.clone();
            let key = 1.0;
            let val = v_l2432_ki;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l2432_pic.clone();
            let key = 2.0;
            let val = v_l2432_start;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l2432_pic.clone();
            let key = 3.0;
            let val = v_l2432_min;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l2432_pic.clone();
            let key = 4.0;
            let val = v_l2432_max;
            buf.set(key, val)
        });
        return v_l2432_pic.clone();
        Default::default()
    }
    fn f_r(&mut self, mut v_l8492_p: f64) -> f64 {
        return (if (self.pb.random(1.0)) < (v_l8492_p) {
            1.0
        } else {
            0.0
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l4671_index: f64,
        mut v_l4671_x: f64,
        mut v_l4671_y: f64,
    ) -> f64 {
        let mut v_l4671_h: f64 = f64::NAN;
        let mut v_l4671_i: f64 = f64::NAN;
        let mut v_l4671_s: f64 = f64::NAN;
        let mut v_l4671_v: f64 = f64::NAN;
        v_l4671_i =
            ((31.0) * (pb::triangle(((pb::triangle(hypot(v_l4671_x, v_l4671_y))) - (self.v_t1)))));
        v_l4671_v = (((({
            let arg_0: Buffer = self.v_frequencyData.clone();
            let arg_1: f64 = v_l4671_i;
            self.f_arrayLerp(arg_0, arg_1)
        }) * (self.v_sensitivity))
            - ({
                let arg_0: Buffer = self.v_averages.clone();
                let arg_1: f64 = v_l4671_i;
                self.f_arrayLerp(arg_0, arg_1)
            }))
            * ((({
                let arg_0: Buffer = self.v_averages.clone();
                let arg_1: f64 = v_l4671_i;
                self.f_arrayLerp(arg_0, arg_1)
            }) * (10.0))
                + (10.0)));
        v_l4671_v = (if pb::truth((if (v_l4671_v) > (0.0) { 1.0 } else { 0.0 })) {
            ((v_l4671_v) * (v_l4671_v))
        } else {
            0.0
        });
        v_l4671_h = (((v_l4671_i) / (31.0))
            + ((pb::triangle((((atan2(v_l4671_y, v_l4671_x)) / (PI)) * (2.0)))) * (0.5)));
        let _ = ({
            let buf = self.v_pixels.clone();
            let key = v_l4671_index;
            let val = ((((self.v_pixels.clone()).get(v_l4671_index)) * (self.v_fade))
                + ((v_l4671_v) * (self.v_attack)));
            buf.set(key, val)
        });
        v_l4671_v = (self.v_pixels.clone()).get(v_l4671_index);
        v_l4671_s = ((2.0) - (v_l4671_v));
        self.v_brightnessFeedback =
            ((self.v_brightnessFeedback) + (pb::clamp(v_l4671_v, 0.0, 1.0)));
        let _ = ({
            self.pb.hsv(v_l4671_h, v_l4671_s, v_l4671_v);
            f64::NAN
        });
        f64::NAN
    }
    fn f_showNumberS(&mut self) -> f64 {
        return self.v_s;
        f64::NAN
    }
    fn f_simulateSound(&mut self) -> f64 {
        self.v_tM = ({
            let (__arg0,) = (self.v_measurePeriod,);
            self.pb.time(__arg0)
        });
        self.v_tP = ({
            let (__arg0,) = (((8.0) * (self.v_measurePeriod)),);
            self.pb.time(__arg0)
        });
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
                if !pb::truth((if (self.v_i) < (32.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_frequencyData.clone();
                    let key = self.v_i;
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        self.v_beat = ((((-(4.0)) * (self.v_tM)) + (5.0)) % (1.0));
        self.v_beat = ((self.v_beat)
            * ((0.02)
                * ({
                    let (__x, __y): (f64, f64) = (self.v_beat, 4.0);
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                })));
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
                if !pb::truth((if (self.v_i) < (10.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_frequencyData.clone();
                    let key = self.v_i;
                    let val = ((buf.get(key)) + (((self.v_beat) * ((10.0) - (self.v_i))) / (10.0)));
                    buf.set(key, val)
                });
            }
        }
        self.v_claps = ((0.006) * (pb::square((((2.0) * (self.v_tM)) - (0.5)), 0.1)));
        let _ = ({
            self.v_i = 9.0;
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
                    (if (self.v_i) < ((14.0) + (self.pb.random(5.0))) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_frequencyData.clone();
                    let key = self.v_i;
                    let val = ((buf.get(key))
                        + ((self.v_claps)
                            * ((0.7)
                                + ((0.6)
                                    * ({
                                        let (__arg0,) = (((self.v_i) % (2.0)),);
                                        self.pb.random(__arg0)
                                    })))));
                    buf.set(key, val)
                });
            }
        }
        self.v_highHat = ((0.01) * (pb::square((((4.0) * (self.v_tM)) - (0.5)), 0.05)));
        let _ = ({
            self.v_i = 18.0;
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
                if !pb::truth((if (self.v_i) < (20.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_frequencyData.clone();
                    let key = self.v_i;
                    let val =
                        ((buf.get(key)) + ((self.v_highHat) * ((0.8) + (self.pb.random(0.4)))));
                    buf.set(key, val)
                });
            }
        }
        self.v_lead = ((4.0)
            + (f64::floor(
                ((16.0)
                    * ({
                        let arg_0: f64 = self.v_tP;
                        self.f_wander(arg_0)
                    })),
            )));
        let _ = ({
            self.v_i = 4.0;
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
                if !pb::truth((if (self.v_i) < (20.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_frequencyData.clone();
                    let key = self.v_i;
                    let val = ((buf.get(key))
                        + ((0.005)
                            * ({
                                let __lhs = (if (self.v_lead) == (self.v_i) {
                                    1.0
                                } else {
                                    0.0
                                });
                                if !pb::truth(__lhs) {
                                    (if (self.v_lead) == (((self.v_i) - (4.0)) * (self.f_r(0.4))) {
                                        1.0
                                    } else {
                                        0.0
                                    })
                                } else {
                                    __lhs
                                }
                            })));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_wander(&mut self, mut v_l8327_t: f64) -> f64 {
        v_l8327_t = ((v_l8327_t) * (49.261));
        return (((((wave(((v_l8327_t) / (2.0)))) * (wave(((v_l8327_t) / (3.0)))))
            * (wave(((v_l8327_t) / (5.0)))))
            + (wave(((v_l8327_t) / (7.0)))))
            / (2.0));
        f64::NAN
    }
}
