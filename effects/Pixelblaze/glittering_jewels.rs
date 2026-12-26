// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/5b3a4tQBuAKfRfgbk
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 30a6a14aa6475bfef1a382abbd870c5c665bc6725198e74f0c71493a2942b532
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
    id: "pixelblaze:30a6a14aa6475bfef1a382abbd870c5c665bc6725198e74f0c71493a2942b532",
    name: "Glittering Jewels",
    source: "Pixelblaze",
    sha256: Some("de5341a40e7427ef5fedc8103cb3f0a6f6fff87fabea3aaa379b116623081307"),
    audio: false,
    clock: true,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Speed", "number", 0, 100, 50),
        Parameter::new("pb1", "Glow Width", "number", 0, 100, 50),
        Parameter::new("pb2", "Sparkle", "number", 0, 100, 50),
        Parameter::new("pb3", "Jewel Count", "number", 0, 100, 50),
        Parameter::new("pb4", "Color Mode", "number", 0, 100, 50),
        Parameter::new("pb5", "Day Change", "number", 0, 100, 50),
    ],
    create: || Box::new(Pattern::<Kernel>::new(true)),
};

#[derive(Default)]
struct Kernel {
    pb: pb::Runtime,
    palette: Option<Buffer>,
    clock: [f64; 4],
    fuel: u32,
    depth: u8,
    v_MAX_JEWELS: f64,
    v_colorMode: f64,
    v_dayChange: f64,
    v_dt: f64,
    v_glowWidth: f64,
    v_jewelCount: f64,
    v_jewelFadePortion: Buffer,
    v_jewelHue: Buffer,
    v_jewelPhase: Buffer,
    v_jewelPos: Buffer,
    v_jewelRate: Buffer,
    v_jewelSparkleOffset: Buffer,
    v_jewelWidth: Buffer,
    v_lastWeekday: f64,
    v_livecount: f64,
    v_secondcolor: f64,
    v_sparkleAmount: f64,
    v_speed: f64,
    v_timer: f64,
    v_uniformColor: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_MAX_JEWELS = f64::NAN;
        self.v_colorMode = f64::NAN;
        self.v_dayChange = f64::NAN;
        self.v_dt = f64::NAN;
        self.v_glowWidth = f64::NAN;
        self.v_jewelCount = f64::NAN;
        self.v_lastWeekday = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_sparkleAmount = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_uniformColor = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_lastWeekday = 0.0;
        self.v_speed = 0.16;
        self.v_glowWidth = 0.07;
        self.v_sparkleAmount = 0.7;
        self.v_jewelCount = 16.0;
        self.v_uniformColor = 0.748;
        self.v_colorMode = 1.0;
        self.v_dayChange = 0.0;
        self.v_MAX_JEWELS = 132.0;
        self.v_jewelPos = Buffer::zeros(self.v_MAX_JEWELS);
        self.v_jewelHue = Buffer::zeros(self.v_MAX_JEWELS);
        self.v_jewelPhase = Buffer::zeros(self.v_MAX_JEWELS);
        self.v_jewelRate = Buffer::zeros(self.v_MAX_JEWELS);
        self.v_jewelWidth = Buffer::zeros(self.v_MAX_JEWELS);
        self.v_jewelFadePortion = Buffer::zeros(self.v_MAX_JEWELS);
        self.v_jewelSparkleOffset = Buffer::zeros(self.v_MAX_JEWELS);
        self.v_dt = 0.0;
        let _ = self.f_initJewels();
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderGlowWidth(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderSparkle(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderJewelCount(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[4]) / (100.0));
            self.f_sliderColorMode(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[5]) / (100.0));
            self.f_sliderDayChange(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l2805_delta: f64) -> f64 {
        let mut v_l2805_i: f64 = f64::NAN;
        self.v_dt = ((v_l2805_delta) / (1000.0));
        v_l2805_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2805_i;
                        v_l2805_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2805_i) < (self.v_jewelCount) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_jewelPhase.clone();
                    let key = f64::trunc(v_l2805_i);
                    let val = ((buf.get(key))
                        + (((self.v_dt) * (self.v_speed))
                            * ((self.v_jewelRate.clone()).get(f64::trunc(v_l2805_i)))));
                    buf.set(key, val)
                });
                if pb::truth(
                    (if ((self.v_jewelPhase.clone()).get(f64::trunc(v_l2805_i))) >= (1.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let arg_0: f64 = v_l2805_i;
                        self.f_respawn(arg_0)
                    });
                }
            }
        }
        let _ = self.f_weekdayChange();
        f64::NAN
    }
    fn f_hsvPickerUniformColor(
        &mut self,
        mut v_l644_h: f64,
        mut v_l644_s: f64,
        mut v_l644_v: f64,
    ) -> f64 {
        self.v_uniformColor = v_l644_h;
        f64::NAN
    }
    fn f_initJewels(&mut self) -> f64 {
        let mut v_l2387_i: f64 = f64::NAN;
        v_l2387_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2387_i;
                        v_l2387_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2387_i) < (self.v_MAX_JEWELS) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let arg_0: f64 = v_l2387_i;
                    self.f_respawn(arg_0)
                });
                let _ = ({
                    let buf = self.v_jewelPhase.clone();
                    let key = f64::trunc(v_l2387_i);
                    let val = self.pb.random(1.0);
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l3044_index: f64) -> f64 {
        let mut v_l3044_bestHue: f64 = f64::NAN;
        let mut v_l3044_bestSat: f64 = f64::NAN;
        let mut v_l3044_bestVal: f64 = f64::NAN;
        let mut v_l3044_bloom: f64 = f64::NAN;
        let mut v_l3044_brightness: f64 = f64::NAN;
        let mut v_l3044_core: f64 = f64::NAN;
        let mut v_l3044_d: f64 = f64::NAN;
        let mut v_l3044_dynamicRadius: f64 = f64::NAN;
        let mut v_l3044_fadeEnd: f64 = f64::NAN;
        let mut v_l3044_halo: f64 = f64::NAN;
        let mut v_l3044_haloCore: f64 = f64::NAN;
        let mut v_l3044_haloTrail: f64 = f64::NAN;
        let mut v_l3044_hue: f64 = f64::NAN;
        let mut v_l3044_i: f64 = f64::NAN;
        let mut v_l3044_phase: f64 = f64::NAN;
        let mut v_l3044_sparkleHueShift: f64 = f64::NAN;
        let mut v_l3044_sparkleMod: f64 = f64::NAN;
        let mut v_l3044_spike: f64 = f64::NAN;
        let mut v_l3044_t1: f64 = f64::NAN;
        let mut v_l3044_trailFactor: f64 = f64::NAN;
        let mut v_l3044_width: f64 = f64::NAN;
        let mut v_l3044_x: f64 = f64::NAN;
        v_l3044_x = ((v_l3044_index) / (132.0));
        v_l3044_bestHue = 0.0;
        v_l3044_bestSat = 0.0;
        v_l3044_bestVal = 0.0;
        v_l3044_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l3044_i;
                        v_l3044_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l3044_i) < (self.v_jewelCount) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l3044_phase = (self.v_jewelPhase.clone()).get(f64::trunc(v_l3044_i));
                v_l3044_fadeEnd = (self.v_jewelFadePortion.clone()).get(f64::trunc(v_l3044_i));
                v_l3044_bloom = 0.0;
                if pb::truth(
                    (if (v_l3044_phase) < (v_l3044_fadeEnd) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    v_l3044_bloom = f64::sin((((v_l3044_phase) / (v_l3044_fadeEnd)) * (PI)));
                }
                v_l3044_d = f64::abs(
                    ((v_l3044_x) - ((self.v_jewelPos.clone()).get(f64::trunc(v_l3044_i)))),
                );
                v_l3044_width = (self.v_jewelWidth.clone()).get(f64::trunc(v_l3044_i));
                v_l3044_dynamicRadius = (((self.v_jewelWidth.clone()).get(f64::trunc(v_l3044_i)))
                    * ((0.3) + ((0.7) * (v_l3044_bloom))));
                v_l3044_haloCore = max(0.0, ((1.0) - ((v_l3044_d) / (v_l3044_dynamicRadius))));
                v_l3044_haloCore = ((v_l3044_haloCore) * (v_l3044_haloCore));
                v_l3044_trailFactor = 0.3;
                v_l3044_haloTrail = max(
                    0.0,
                    ((1.0)
                        - ((v_l3044_d)
                            / ((v_l3044_dynamicRadius) * ((1.0) + (v_l3044_trailFactor))))),
                );
                v_l3044_haloTrail = (((v_l3044_haloTrail) * (v_l3044_haloTrail)) * (0.5));
                v_l3044_halo = max(v_l3044_haloCore, v_l3044_haloTrail);
                v_l3044_brightness = ((v_l3044_bloom) * (v_l3044_halo));
                if pb::truth(
                    ({
                        let __lhs = (if (v_l3044_brightness) > (0.0) {
                            1.0
                        } else {
                            0.0
                        });
                        if pb::truth(__lhs) {
                            (if (self.v_sparkleAmount) > (0.0) {
                                1.0
                            } else {
                                0.0
                            })
                        } else {
                            __lhs
                        }
                    }),
                ) {
                    v_l3044_core = (((v_l3044_haloCore) * (v_l3044_haloCore)) * (v_l3044_haloCore));
                    v_l3044_t1 = (({
                        let (__arg0,) = (((6.0) + ((30.0) * (self.v_sparkleAmount))),);
                        self.pb.time(__arg0)
                    }) + ((self.v_jewelSparkleOffset.clone())
                        .get(f64::trunc(v_l3044_i))));
                    v_l3044_spike = f64::abs(f64::sin((((2.0) * (PI)) * (v_l3044_t1))));
                    v_l3044_spike =
                        ((((v_l3044_spike) * (v_l3044_spike)) * (v_l3044_spike)) * (v_l3044_spike));
                    v_l3044_sparkleMod = ((1.0)
                        + ((((v_l3044_spike) * (self.v_sparkleAmount)) * (v_l3044_core)) * (1.8)));
                    v_l3044_brightness = ((v_l3044_brightness) * (v_l3044_sparkleMod));
                    v_l3044_sparkleHueShift = (((v_l3044_spike) * (self.v_sparkleAmount)) * (0.03));
                } else {
                    v_l3044_sparkleHueShift = 0.0;
                }
                v_l3044_hue = (if pb::truth(
                    (if (self.v_colorMode) >= (0.5) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    self.v_uniformColor
                } else {
                    (self.v_jewelHue.clone()).get(f64::trunc(v_l3044_i))
                });
                v_l3044_hue = ((v_l3044_hue) + (v_l3044_sparkleHueShift));
                if pb::truth(
                    (if (v_l3044_brightness) > (v_l3044_bestVal) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    v_l3044_bestVal = v_l3044_brightness;
                    v_l3044_bestHue = v_l3044_hue;
                    v_l3044_bestSat = 0.9;
                }
            }
        }
        let _ = ({
            self.pb
                .hsv(v_l3044_bestHue, v_l3044_bestSat, v_l3044_bestVal);
            f64::NAN
        });
        f64::NAN
    }
    fn f_respawn(&mut self, mut v_l1493_i: f64) -> f64 {
        let _ = ({
            let buf = self.v_jewelHue.clone();
            let key = f64::trunc(v_l1493_i);
            let val = self.pb.random(1.0);
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_jewelRate.clone();
            let key = f64::trunc(v_l1493_i);
            let val = ((0.8) + (self.pb.random(0.7)));
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_jewelWidth.clone();
            let key = f64::trunc(v_l1493_i);
            let val = ((self.v_glowWidth) * ((0.7) + (self.pb.random(0.6))));
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_jewelFadePortion.clone();
            let key = f64::trunc(v_l1493_i);
            let val = ((0.6) + (self.pb.random(0.25)));
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_jewelSparkleOffset.clone();
            let key = f64::trunc(v_l1493_i);
            let val = self.pb.random(1.0);
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_jewelPhase.clone();
            let key = f64::trunc(v_l1493_i);
            let val = 0.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_jewelPos.clone();
            let key = f64::trunc(v_l1493_i);
            let val = self.pb.random(1.0);
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_sliderColorMode(&mut self, mut v_l1295_v: f64) -> f64 {
        self.v_colorMode = v_l1295_v;
        f64::NAN
    }
    fn f_sliderDayChange(&mut self, mut v_l1364_v: f64) -> f64 {
        self.v_dayChange = v_l1364_v;
        f64::NAN
    }
    fn f_sliderGlowWidth(&mut self, mut v_l1104_v: f64) -> f64 {
        self.v_glowWidth = ((0.01) + ((v_l1104_v) * ((0.35) - (0.01))));
        f64::NAN
    }
    fn f_sliderJewelCount(&mut self, mut v_l1219_v: f64) -> f64 {
        self.v_jewelCount = f64::floor(((v_l1219_v) * (((self.v_MAX_JEWELS) / (2.0)) - (1.0))));
        f64::NAN
    }
    fn f_sliderSparkle(&mut self, mut v_l1171_v: f64) -> f64 {
        self.v_sparkleAmount = v_l1171_v;
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l1047_v: f64) -> f64 {
        self.v_speed = ((0.01) + ((v_l1047_v) * ((0.5) - (0.01))));
        f64::NAN
    }
    fn f_weekdayChange(&mut self) -> f64 {
        let mut v_l2529_currentWeekday: f64 = f64::NAN;
        v_l2529_currentWeekday = self.clock[3];
        if pb::truth(
            ({
                let __lhs = (if (v_l2529_currentWeekday) != (self.v_lastWeekday) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    self.v_dayChange
                } else {
                    __lhs
                }
            }),
        ) {
            self.v_lastWeekday = v_l2529_currentWeekday;
            self.v_uniformColor = self.pb.random(1.0);
        }
        f64::NAN
    }
}
