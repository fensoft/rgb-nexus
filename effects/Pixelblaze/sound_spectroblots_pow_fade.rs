// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/vXGvYT7tqJCsCKfiD
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 2ca5f38c6135e673ad10232e748c5b5b813bded8c6026342db4fd6553a79da56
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
    id: "pixelblaze:2ca5f38c6135e673ad10232e748c5b5b813bded8c6026342db4fd6553a79da56",
    name: "sound - spectroblots - pow fade",
    source: "Pixelblaze",
    sha256: Some("da959baaa29c116a76002851412d1c0d9893e6e78d2d137629f5eb991df593c8"),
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
    v_averageWindowMs: f64,
    v_averages: Buffer,
    v_beat: f64,
    v_claps: f64,
    v_dw: f64,
    v_energyAverage: f64,
    v_fade: f64,
    v_feedback: f64,
    v_frameFade: f64,
    v_frameFadeM: f64,
    v_frequencyData: Buffer,
    v_highHat: f64,
    v_i: f64,
    v_lead: f64,
    v_light: f64,
    v_livecount: f64,
    v_maxFrequency: f64,
    v_maxFrequencyMagnitude: f64,
    v_measurePeriod: f64,
    v_p: f64,
    v_pic: Buffer,
    v_pixels: Buffer,
    v_scale: f64,
    v_secondcolor: f64,
    v_sensitivity: f64,
    v_speed: f64,
    v_t1: f64,
    v_tM: f64,
    v_tP: f64,
    v_target: f64,
    v_timer: f64,
    v_vals: Buffer,
    v_zmorph: f64,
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
        self.v_averageWindowMs = f64::NAN;
        self.v_beat = f64::NAN;
        self.v_claps = f64::NAN;
        self.v_dw = f64::NAN;
        self.v_energyAverage = f64::NAN;
        self.v_fade = f64::NAN;
        self.v_feedback = f64::NAN;
        self.v_frameFade = f64::NAN;
        self.v_frameFadeM = f64::NAN;
        self.v_highHat = f64::NAN;
        self.v_i = f64::NAN;
        self.v_lead = f64::NAN;
        self.v_light = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_maxFrequency = f64::NAN;
        self.v_maxFrequencyMagnitude = f64::NAN;
        self.v_measurePeriod = f64::NAN;
        self.v_p = f64::NAN;
        self.v_scale = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_sensitivity = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_tM = f64::NAN;
        self.v_tP = f64::NAN;
        self.v_target = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_zmorph = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_light = (-(1.0));
        self.v_frequencyData = Buffer::zeros(32.0);
        self.v_averageWindowMs = 5000.0;
        self.v_fade = 0.8;
        self.v_speed = 0.3;
        self.v_target = 0.2;
        self.v_pic = self.f_makePIController(10.0, 0.2, 450.0, 0.0, 600.0);
        self.v_sensitivity = 0.0;
        self.v_feedback = 0.0;
        self.v_vals = Buffer::zeros(32.0);
        self.v_averages = Buffer::zeros(32.0);
        self.v_pixels = Buffer::zeros(132.0);
        self.v_scale = 0.0;
        self.v_dw = 0.0;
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
    fn f_beforeRender(&mut self, mut v_l1970_delta: f64) -> f64 {
        let mut v_l1970_v: f64 = f64::NAN;
        v_l1970_v = 0.0;
        self.v_t1 = ({
            let (__arg0,) = ((((30.0) / (65.536)) * (self.v_speed)),);
            self.pb.time(__arg0)
        });
        self.v_zmorph = (({
            let (__arg0,) = ((((5000.0) / (65.536)) * (self.v_speed)),);
            self.pb.time(__arg0)
        }) * (256.0));
        let _ = ({
            self.pb.reset_transform();
            f64::NAN
        });
        let _ = ({
            self.pb.translate3d((-(0.5)), (-(0.5)), (-(0.5)));
            f64::NAN
        });
        self.v_scale = (((0.15) * (2.0))
            + (((0.5) * (2.0))
                * (wave(
                    ({
                        let (__arg0,) = ((((40.0) / (65.536)) * (self.v_speed)),);
                        self.pb.time(__arg0)
                    }),
                ))));
        if pb::truth((if (self.f_nodeId()) == (1.0) { 1.0 } else { 0.0 })) {
            self.v_scale = 0.7;
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_scale, self.v_scale, self.v_scale);
            self.pb.scale3d(__arg0, __arg1, __arg2);
            f64::NAN
        });
        if pb::truth((if (self.v_light) == (-(1.0)) { 1.0 } else { 0.0 })) {
            let _ = ({
                let arg_1: f64 = v_l1970_delta;
                self.f_doAt(40.0, arg_1, 1.0)
            });
        }
        self.v_dw = ((1.0)
            - ({
                let (__x, __y): (f64, f64) = (0.98, ((v_l1970_delta) / (100.0)));
                if __x.abs() == 1.0 && !__y.is_finite() {
                    f64::NAN
                } else {
                    pow(__x, __y)
                }
            }));
        self.v_sensitivity = ({
            let arg_0: Buffer = self.v_pic.clone();
            let arg_1: f64 = ((self.v_target) - (self.v_feedback));
            self.f_calcPIController(arg_0, arg_1)
        });
        self.v_sensitivity = 50.0;
        self.v_feedback = 0.0;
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
                    let key = f64::trunc(self.v_i);
                    let val = max(
                        1e-5,
                        ((((self.v_averages.clone()).get(f64::trunc(self.v_i)))
                            * ((1.0) - (self.v_dw)))
                            + ((((self.v_frequencyData.clone()).get(f64::trunc(self.v_i)))
                                * (self.v_dw))
                                * (self.v_sensitivity))),
                    );
                    buf.set(key, val)
                });
                v_l1970_v = ((((((self.v_frequencyData.clone()).get(f64::trunc(self.v_i)))
                    * (self.v_sensitivity))
                    - ((4.0) * ((self.v_averages.clone()).get(f64::trunc(self.v_i)))))
                    * (10.0))
                    * ((0.2) + (((self.v_averages.clone()).get(f64::trunc(self.v_i))) * (100.0))));
                let _ = ({
                    let buf = self.v_vals.clone();
                    let key = f64::trunc(self.v_i);
                    let val = pb::clamp(
                        ((((self.v_vals.clone()).get(f64::trunc(self.v_i))) * (0.5))
                            + ((v_l1970_v) * (0.5))),
                        0.0,
                        20.0,
                    );
                    buf.set(key, val)
                });
                self.v_feedback = ((self.v_feedback)
                    + (max(0.0, (self.v_vals.clone()).get(f64::trunc(self.v_i)))));
            }
        }
        self.v_feedback = ((self.v_feedback) / (32.0));
        self.v_frameFade = ({
            let (__x, __y): (f64, f64) = (self.v_fade, ((v_l1970_delta) / (100.0)));
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        });
        self.v_frameFadeM = ((1.0) - (self.v_frameFade));
        f64::NAN
    }
    fn f_calcPIController(&mut self, mut v_l1826_pic: Buffer, mut v_l1826_err: f64) -> f64 {
        let _ = ({
            let buf = v_l1826_pic.clone();
            let key = 2.0;
            let val = pb::clamp(
                (((v_l1826_pic.clone()).get(2.0)) + (v_l1826_err)),
                (v_l1826_pic.clone()).get(3.0),
                (v_l1826_pic.clone()).get(4.0),
            );
            buf.set(key, val)
        });
        return max(
            ((((v_l1826_pic.clone()).get(0.0)) * (v_l1826_err))
                + (((v_l1826_pic.clone()).get(1.0)) * ((v_l1826_pic.clone()).get(2.0)))),
            0.3,
        );
        f64::NAN
    }
    fn f_doAt(
        &mut self,
        mut v_l4142_hertz: f64,
        mut v_l4142_delta: f64,
        mut v_l4142_fn: f64,
    ) -> f64 {
        self.v_accumDelta = ((self.v_accumDelta) + (v_l4142_delta));
        if pb::truth(
            (if (self.v_accumDelta) <= ((1000.0) / (v_l4142_hertz)) {
                1.0
            } else {
                0.0
            }),
        ) {
            return f64::NAN;
        } else {
            self.v_accumDelta = ((self.v_accumDelta) - ((1000.0) / (v_l4142_hertz)));
            let _ = (match (v_l4142_fn) as usize {
                1 => self.f_simulateSound(),
                _ => f64::NAN,
            });
        }
        f64::NAN
    }
    fn f_gaugeComplexity(&mut self) -> f64 {
        return ((self.v_scale) / (1.3));
        f64::NAN
    }
    fn f_gaugeFeedback(&mut self) -> f64 {
        return self.v_feedback;
        f64::NAN
    }
    fn f_gaugeGain(&mut self) -> f64 {
        return ((self.v_sensitivity) / (100.0));
        f64::NAN
    }
    fn f_makePIController(
        &mut self,
        mut v_l1661_kp: f64,
        mut v_l1661_ki: f64,
        mut v_l1661_start: f64,
        mut v_l1661_min: f64,
        mut v_l1661_max: f64,
    ) -> Buffer {
        let mut v_l1661_pic: Buffer = Default::default();
        v_l1661_pic = Buffer::zeros(5.0);
        let _ = ({
            let buf = v_l1661_pic.clone();
            let key = 0.0;
            let val = v_l1661_kp;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l1661_pic.clone();
            let key = 1.0;
            let val = v_l1661_ki;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l1661_pic.clone();
            let key = 2.0;
            let val = v_l1661_start;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l1661_pic.clone();
            let key = 3.0;
            let val = v_l1661_min;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l1661_pic.clone();
            let key = 4.0;
            let val = v_l1661_max;
            buf.set(key, val)
        });
        return v_l1661_pic.clone();
        Default::default()
    }
    fn f_nodeId(&mut self) -> f64 {
        return 0.0;
        f64::NAN
    }
    fn f_r(&mut self, mut v_l6013_p: f64) -> f64 {
        return (if (self.pb.random(1.0)) < (v_l6013_p) {
            1.0
        } else {
            0.0
        });
        f64::NAN
    }
    fn f_render(&mut self, mut v_l3923_index: f64, mut v_l3923_x: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l3923_index;
            let arg_1: f64 = v_l3923_x;
            self.f_render3D(arg_0, arg_1, 0.0, 0.0)
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l3681_index: f64,
        mut v_l3681_x: f64,
        mut v_l3681_y: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l3681_index;
            let arg_1: f64 = v_l3681_x;
            let arg_2: f64 = v_l3681_y;
            self.f_render3D(arg_0, arg_1, arg_2, 0.0)
        });
        f64::NAN
    }
    fn f_render3D(
        &mut self,
        mut v_l3220_index: f64,
        mut v_l3220_x: f64,
        mut v_l3220_y: f64,
        mut v_l3220_z: f64,
    ) -> f64 {
        let mut v_l3220_h: f64 = f64::NAN;
        let mut v_l3220_i: f64 = f64::NAN;
        let mut v_l3220_s: f64 = f64::NAN;
        let mut v_l3220_v: f64 = f64::NAN;
        v_l3220_i = 0.0;
        v_l3220_h = 0.0;
        v_l3220_s = 0.0;
        v_l3220_v = 0.0;
        v_l3220_x = f64::abs(v_l3220_x);
        self.v_p = pb::triangle(
            ({
                let (__arg0, __arg1, __arg2, __arg3, __arg4, __arg5) = (
                    v_l3220_x,
                    v_l3220_y,
                    ((v_l3220_z) + (self.v_zmorph)),
                    2.0,
                    1.0,
                    2.0,
                );
                self.pb
                    .perlin_fbm(__arg0, __arg1, __arg2, __arg3, __arg4, __arg5)
            }),
        );
        v_l3220_v = (self.v_vals.clone()).get(f64::trunc(((self.v_p) * (31.0))));
        v_l3220_v = ({
            let buf = self.v_pixels.clone();
            let key = f64::trunc(v_l3220_index);
            let val = ((((self.v_pixels.clone()).get(f64::trunc(v_l3220_index)))
                * (self.v_frameFade))
                + ((v_l3220_v) * (self.v_frameFadeM)));
            buf.set(key, val)
        });
        v_l3220_h = ((self.v_p) + (self.v_t1));
        v_l3220_s = ((4.5) - (v_l3220_v));
        v_l3220_v = min(v_l3220_v, 1.0);
        let _ = ({
            self.pb
                .hsv(v_l3220_h, v_l3220_s, ((v_l3220_v) * (v_l3220_v)));
            f64::NAN
        });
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
                    let key = f64::trunc(self.v_i);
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
                    let key = f64::trunc(self.v_i);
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
                    let key = f64::trunc(self.v_i);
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
                    let key = f64::trunc(self.v_i);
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
                    let key = f64::trunc(self.v_i);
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
    fn f_wander(&mut self, mut v_l5848_t: f64) -> f64 {
        v_l5848_t = ((v_l5848_t) * (49.261));
        return (((((wave(((v_l5848_t) / (2.0)))) * (wave(((v_l5848_t) / (3.0)))))
            * (wave(((v_l5848_t) / (5.0)))))
            + (wave(((v_l5848_t) / (7.0)))))
            / (2.0));
        f64::NAN
    }
}
