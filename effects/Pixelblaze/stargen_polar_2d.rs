// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/EWLQn3iqPKzqHBtRt
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 3f1dde260feef9c72570c9099f83b4d23fea67e2d989bc5268a3de3817163ec6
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
    id: "pixelblaze:3f1dde260feef9c72570c9099f83b4d23fea67e2d989bc5268a3de3817163ec6",
    name: "StarGen polar 2D",
    source: "Pixelblaze",
    sha256: Some("8ba85b26518ddbf082e15b9380015354537a2d6a60c446034f9f0df732ebef04"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Mode Override", "number", 0, 100, 50),
        Parameter::new("pb1", "Minutes Per Mode", "number", 0, 100, 50),
        Parameter::new("pb2", "Offset Angle", "number", 0, 100, 50),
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
    v_beforeRenders: Buffer,
    v_breath: f64,
    v_dSides: f64,
    v_flap: f64,
    v_friction: f64,
    v_halfwidthDefault: f64,
    v_i: f64,
    v_lfo10: f64,
    v_lfo6: f64,
    v_lfo8: f64,
    v_line: f64,
    v_livecount: f64,
    v_mode: f64,
    v_modeCount: f64,
    v_modeOverride: f64,
    v_modeTime: f64,
    v_numSparks: f64,
    v_o15: f64,
    v_o21: f64,
    v_o23: f64,
    v_o3: f64,
    v_o4: f64,
    v_o40: f64,
    v_o400: f64,
    v_o4_6_10: f64,
    v_o5: f64,
    v_o50: f64,
    v_o8: f64,
    v_offsetAngle: f64,
    v_ovalHue: f64,
    v_parity: f64,
    v_pctIntoXfFade: f64,
    v_pentaParam1: f64,
    v_pentaParam2: f64,
    v_pixels: Buffer,
    v_renderers: Buffer,
    v_secPerMode: f64,
    v_secondcolor: f64,
    v_skew: f64,
    v_slice: f64,
    v_slowness: f64,
    v_sparkX: Buffer,
    v_sparks: Buffer,
    v_t3: f64,
    v_t6: f64,
    v_tMode: f64,
    v_timer: f64,
    v_wander: f64,
    v_wingbend: f64,
    v_xFadePct: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_breath = f64::NAN;
        self.v_dSides = f64::NAN;
        self.v_flap = f64::NAN;
        self.v_friction = f64::NAN;
        self.v_halfwidthDefault = f64::NAN;
        self.v_i = f64::NAN;
        self.v_lfo10 = f64::NAN;
        self.v_lfo6 = f64::NAN;
        self.v_lfo8 = f64::NAN;
        self.v_line = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_mode = f64::NAN;
        self.v_modeCount = f64::NAN;
        self.v_modeOverride = f64::NAN;
        self.v_modeTime = f64::NAN;
        self.v_numSparks = f64::NAN;
        self.v_o15 = f64::NAN;
        self.v_o21 = f64::NAN;
        self.v_o23 = f64::NAN;
        self.v_o3 = f64::NAN;
        self.v_o4 = f64::NAN;
        self.v_o40 = f64::NAN;
        self.v_o400 = f64::NAN;
        self.v_o4_6_10 = f64::NAN;
        self.v_o5 = f64::NAN;
        self.v_o50 = f64::NAN;
        self.v_o8 = f64::NAN;
        self.v_offsetAngle = f64::NAN;
        self.v_ovalHue = f64::NAN;
        self.v_parity = f64::NAN;
        self.v_pctIntoXfFade = f64::NAN;
        self.v_pentaParam1 = f64::NAN;
        self.v_pentaParam2 = f64::NAN;
        self.v_secPerMode = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_skew = f64::NAN;
        self.v_slice = f64::NAN;
        self.v_slowness = f64::NAN;
        self.v_t3 = f64::NAN;
        self.v_t6 = f64::NAN;
        self.v_tMode = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_wander = f64::NAN;
        self.v_wingbend = f64::NAN;
        self.v_xFadePct = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_modeOverride = 0.0;
        self.v_secPerMode = 20.0;
        self.v_xFadePct = ((4.0) / (self.v_secPerMode));
        self.v_offsetAngle = 0.0;
        self.v_modeCount = 12.0;
        self.v_beforeRenders = Buffer::zeros(self.v_modeCount);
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
                    (if (self.v_i) < (self.v_modeCount) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_beforeRenders.clone();
                    let key = f64::trunc(self.v_i);
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        self.v_renderers = Buffer::zeros(self.v_modeCount);
        let _ = (self.v_beforeRenders.clone()).set(0.0, 1.0);
        let _ = (self.v_renderers.clone()).set(0.0, 0.0);
        let _ = (self.v_beforeRenders.clone()).set(1.0, 2.0);
        let _ = (self.v_renderers.clone()).set(1.0, 1.0);
        let _ = (self.v_beforeRenders.clone()).set(2.0, 3.0);
        let _ = (self.v_renderers.clone()).set(2.0, 2.0);
        let _ = (self.v_beforeRenders.clone()).set(3.0, 4.0);
        let _ = (self.v_renderers.clone()).set(3.0, 3.0);
        let _ = (self.v_beforeRenders.clone()).set(4.0, 5.0);
        let _ = (self.v_renderers.clone()).set(4.0, 4.0);
        let _ = (self.v_beforeRenders.clone()).set(5.0, 6.0);
        let _ = (self.v_renderers.clone()).set(5.0, 5.0);
        let _ = (self.v_beforeRenders.clone()).set(6.0, 7.0);
        let _ = (self.v_renderers.clone()).set(6.0, 6.0);
        let _ = (self.v_beforeRenders.clone()).set(7.0, 8.0);
        let _ = (self.v_renderers.clone()).set(7.0, 7.0);
        let _ = (self.v_renderers.clone()).set(8.0, 8.0);
        let _ = (self.v_beforeRenders.clone()).set(9.0, 9.0);
        let _ = (self.v_renderers.clone()).set(9.0, 9.0);
        let _ = (self.v_beforeRenders.clone()).set(10.0, 10.0);
        let _ = (self.v_renderers.clone()).set(10.0, 10.0);
        let _ = (self.v_beforeRenders.clone()).set(11.0, 11.0);
        let _ = (self.v_renderers.clone()).set(11.0, 11.0);
        self.v_mode = 0.0;
        self.v_modeTime = 0.0;
        self.v_ovalHue = 0.0;
        self.v_o3 = 0.0;
        self.v_o4_6_10 = 0.0;
        self.v_o8 = 0.0;
        self.v_o15 = 0.0;
        self.v_t6 = 0.0;
        self.v_t3 = 0.0;
        self.v_t3 = 0.0;
        self.v_o21 = 0.0;
        self.v_o23 = 0.0;
        self.v_dSides = 0.0;
        self.v_o40 = 0.0;
        self.v_o50 = 0.0;
        self.v_o50 = 0.0;
        self.v_wander = 0.0;
        self.v_o400 = 0.0;
        self.v_o40 = 0.0;
        self.v_wingbend = 0.0;
        self.v_breath = 0.0;
        self.v_flap = 0.0;
        self.v_lfo10 = 0.0;
        self.v_lfo8 = 0.0;
        self.v_lfo6 = 0.0;
        self.v_numSparks = 20.0;
        self.v_friction = (((1.0) / (132.0)) / (2.0));
        self.v_sparks = Buffer::zeros(self.v_numSparks);
        self.v_sparkX = Buffer::zeros(self.v_numSparks);
        self.v_pixels = Buffer::zeros(132.0);
        self.v_halfwidthDefault = 0.125;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderModeOverride(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderMinutesPerMode(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderOffsetAngle(arg_0)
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
            let arg_1: f64 = x;
            let arg_2: f64 = y;
            self.f_render2D(arg_0, arg_1, arg_2)
        });
    }
}
impl Kernel {
    fn f_beforeBethlehem(&mut self, mut v_l5679_delta: f64) -> f64 {
        self.v_o4 = self.f_osc(4.0);
        self.v_o5 = self.f_osc(5.0);
        f64::NAN
    }
    fn f_beforeBirdflap(&mut self, mut v_l7575_delta: f64) -> f64 {
        self.v_wingbend = ((0.175) + ((self.f_osc(2.5)) * (0.35)));
        self.v_breath = ((0.2) + ((0.9) * (self.f_osc(4.0))));
        self.v_flap = ((-(0.19))
            + ((0.14) * (f64::abs(f64::cos(((TAU) * (self.pb.time(((5.0) / (65.536))))))))));
        f64::NAN
    }
    fn f_beforeDavid(&mut self, mut v_l5351_delta: f64) -> f64 {
        self.v_o21 = self.f_osc(21.0);
        self.v_o23 = self.f_osc(23.0);
        self.v_dSides = 6.0;
        f64::NAN
    }
    fn f_beforeDecagram(&mut self, mut v_l6772_delta: f64) -> f64 {
        self.v_o400 = self.f_osc(400.0);
        f64::NAN
    }
    fn f_beforeHexagram(&mut self, mut v_l7081_delta: f64) -> f64 {
        self.v_o40 = self.f_osc(40.0);
        f64::NAN
    }
    fn f_beforeOvals(&mut self, mut v_l4147_delta: f64) -> f64 {
        self.v_o8 = self.f_osc(8.0);
        self.v_ovalHue = ((0.07)
            + (if pb::truth((if (self.v_o8) > (0.96) { 1.0 } else { 0.0 })) {
                ((1.0) - (self.v_o8))
            } else {
                0.0
            }));
        self.v_o3 = self.f_osc(3.0);
        self.v_o15 = self.f_osc(15.0);
        self.v_o4_6_10 = (((self.f_osc(4.0)) * (self.f_osc(6.0))) * (self.f_osc(10.0)));
        self.v_t6 = self.pb.time(((6.0) / (65.536)));
        f64::NAN
    }
    fn f_beforePentagram(&mut self, mut v_l6120_delta: f64) -> f64 {
        let mut v_l6120_lfo: f64 = f64::NAN;
        self.v_o50 = self.f_osc(50.0);
        v_l6120_lfo = (((80.0) * (pb::triangle(self.pb.time(((600.0) / (65.536)))))) - (20.0));
        self.v_pentaParam1 = (({
            let (__x, __y): (f64, f64) = (
                ((((1.6) * (f64::sin(v_l6120_lfo))) / (v_l6120_lfo)) + (1.532)),
                3.0,
            );
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        }) - (1.0));
        self.v_wander = pb::clamp(
            ((self.v_wander) + ((0.001) * ((self.pb.random(2.0)) - (1.0)))),
            (-(0.4)),
            0.4,
        );
        self.v_pentaParam2 =
            (((((3.6) / (30.0)) * (self.v_pentaParam1)) + (0.4)) + (self.v_wander));
        f64::NAN
    }
    fn f_beforeRainbowSpirals(&mut self, mut v_l8032_delta: f64) -> f64 {
        self.v_slowness = 9.0;
        self.v_lfo10 = ((3.0)
            * ({
                let arg_0: f64 = ((5.0) * (self.v_slowness));
                self.f_osc(arg_0)
            }));
        self.v_lfo8 = ((0.5)
            + ({
                let arg_0: f64 = ((4.0) * (self.v_slowness));
                self.f_osc(arg_0)
            }));
        self.v_lfo6 = ((0.1)
            + ({
                let arg_0: f64 = ((3.0) * (self.v_slowness));
                self.f_osc(arg_0)
            }));
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l2518_delta: f64) -> f64 {
        self.v_tMode = ({
            let (__arg0,) = ((((self.v_secPerMode) * (self.v_modeCount)) / (65.536)),);
            self.pb.time(__arg0)
        });
        if pb::truth(
            (if (self.v_modeOverride) == (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_mode = f64::floor(((self.v_modeCount) * (self.v_tMode)));
        }
        let _ = (match ((self.v_beforeRenders.clone()).get(f64::trunc(self.v_mode))) as usize {
            0 => {
                ({
                    let arg_0: f64 = v_l2518_delta;
                    self.f_callback_1751(arg_0)
                })
            }
            1 => {
                ({
                    let arg_0: f64 = v_l2518_delta;
                    self.f_beforeOvals(arg_0)
                })
            }
            2 => {
                ({
                    let arg_0: f64 = v_l2518_delta;
                    self.f_beforeSinustar6(arg_0)
                })
            }
            3 => {
                ({
                    let arg_0: f64 = v_l2518_delta;
                    self.f_beforeSinushimmer(arg_0)
                })
            }
            4 => {
                ({
                    let arg_0: f64 = v_l2518_delta;
                    self.f_beforeDavid(arg_0)
                })
            }
            5 => {
                ({
                    let arg_0: f64 = v_l2518_delta;
                    self.f_beforeBethlehem(arg_0)
                })
            }
            6 => {
                ({
                    let arg_0: f64 = v_l2518_delta;
                    self.f_beforePentagram(arg_0)
                })
            }
            7 => {
                ({
                    let arg_0: f64 = v_l2518_delta;
                    self.f_beforeDecagram(arg_0)
                })
            }
            8 => {
                ({
                    let arg_0: f64 = v_l2518_delta;
                    self.f_beforeHexagram(arg_0)
                })
            }
            9 => {
                ({
                    let arg_0: f64 = v_l2518_delta;
                    self.f_beforeBirdflap(arg_0)
                })
            }
            10 => {
                ({
                    let arg_0: f64 = v_l2518_delta;
                    self.f_beforeRainbowSpirals(arg_0)
                })
            }
            11 => {
                ({
                    let arg_0: f64 = v_l2518_delta;
                    self.f_beforeSnowglobe(arg_0)
                })
            }
            _ => f64::NAN,
        });
        self.v_modeTime = (({
            let (__arg0,) = ((((self.v_secPerMode) * (self.v_modeCount)) / (65.536)),);
            self.pb.time(__arg0)
        }) * (self.v_modeCount));
        self.v_pctIntoXfFade = max(
            ((((self.v_modeTime) % (1.0)) - ((1.0) - (self.v_xFadePct))) / (self.v_xFadePct)),
            0.0,
        );
        if pb::truth(
            (if (self.v_pctIntoXfFade) > (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = (match ((self.v_beforeRenders.clone())
                .get(f64::trunc((((self.v_mode) + (1.0)) % (self.v_modeCount)))))
                as usize
            {
                0 => {
                    ({
                        let arg_0: f64 = v_l2518_delta;
                        self.f_callback_1751(arg_0)
                    })
                }
                1 => {
                    ({
                        let arg_0: f64 = v_l2518_delta;
                        self.f_beforeOvals(arg_0)
                    })
                }
                2 => {
                    ({
                        let arg_0: f64 = v_l2518_delta;
                        self.f_beforeSinustar6(arg_0)
                    })
                }
                3 => {
                    ({
                        let arg_0: f64 = v_l2518_delta;
                        self.f_beforeSinushimmer(arg_0)
                    })
                }
                4 => {
                    ({
                        let arg_0: f64 = v_l2518_delta;
                        self.f_beforeDavid(arg_0)
                    })
                }
                5 => {
                    ({
                        let arg_0: f64 = v_l2518_delta;
                        self.f_beforeBethlehem(arg_0)
                    })
                }
                6 => {
                    ({
                        let arg_0: f64 = v_l2518_delta;
                        self.f_beforePentagram(arg_0)
                    })
                }
                7 => {
                    ({
                        let arg_0: f64 = v_l2518_delta;
                        self.f_beforeDecagram(arg_0)
                    })
                }
                8 => {
                    ({
                        let arg_0: f64 = v_l2518_delta;
                        self.f_beforeHexagram(arg_0)
                    })
                }
                9 => {
                    ({
                        let arg_0: f64 = v_l2518_delta;
                        self.f_beforeBirdflap(arg_0)
                    })
                }
                10 => {
                    ({
                        let arg_0: f64 = v_l2518_delta;
                        self.f_beforeRainbowSpirals(arg_0)
                    })
                }
                11 => {
                    ({
                        let arg_0: f64 = v_l2518_delta;
                        self.f_beforeSnowglobe(arg_0)
                    })
                }
                _ => f64::NAN,
            });
        }
        f64::NAN
    }
    fn f_beforeSinushimmer(&mut self, mut v_l5058_delta: f64) -> f64 {
        self.v_t3 = self.pb.time(((3.0) / (65.536)));
        f64::NAN
    }
    fn f_beforeSinustar6(&mut self, mut v_l4746_delta: f64) -> f64 {
        self.v_t3 = self.pb.time(((3.0) / (65.536)));
        f64::NAN
    }
    fn f_beforeSnowglobe(&mut self, mut v_l8537_delta: f64) -> f64 {
        v_l8537_delta = ((v_l8537_delta) * (0.1));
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
                    let buf = self.v_pixels.clone();
                    let key = f64::trunc(self.v_i);
                    let val = 0.0;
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
                    (if (f64::abs((self.v_sparks.clone()).get(f64::trunc(self.v_i)))) <= (0.001) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_sparks.clone();
                        let key = f64::trunc(self.v_i);
                        let val = ((0.1) + (self.pb.random(0.4)));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_sparkX.clone();
                        let key = f64::trunc(self.v_i);
                        let val = self.pb.random(132.0);
                        buf.set(key, val)
                    });
                    if pb::truth(
                        (if (self.pb.random(1.0)) > (0.5) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        let _ = ({
                            let buf = self.v_sparks.clone();
                            let key = f64::trunc(self.v_i);
                            let val = ((buf.get(key)) * (-(1.0)));
                            buf.set(key, val)
                        });
                    }
                }
                let _ = ({
                    let buf = self.v_sparks.clone();
                    let key = f64::trunc(self.v_i);
                    let val = ((buf.get(key))
                        - (((self.v_friction) * (v_l8537_delta))
                            * (if pb::truth(
                                (if ((self.v_sparks.clone()).get(f64::trunc(self.v_i))) > (0.0) {
                                    1.0
                                } else {
                                    0.0
                                }),
                            ) {
                                1.0
                            } else {
                                (-(1.0))
                            })));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_sparkX.clone();
                    let key = f64::trunc(self.v_i);
                    let val = ((buf.get(key))
                        + (((self.v_sparks.clone()).get(f64::trunc(self.v_i))) * (v_l8537_delta)));
                    buf.set(key, val)
                });
                if pb::truth(
                    ({
                        let __lhs =
                            (if ((self.v_sparkX.clone()).get(f64::trunc(self.v_i))) > (132.0) {
                                1.0
                            } else {
                                0.0
                            });
                        if !pb::truth(__lhs) {
                            (if ((self.v_sparkX.clone()).get(f64::trunc(self.v_i))) < (0.0) {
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
                        let buf = self.v_sparkX.clone();
                        let key = f64::trunc(self.v_i);
                        let val = 0.0;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_sparks.clone();
                        let key = f64::trunc(self.v_i);
                        let val = 0.0;
                        buf.set(key, val)
                    });
                }
                let _ = ({
                    let buf = self.v_pixels.clone();
                    let key = f64::trunc((self.v_sparkX.clone()).get(f64::trunc(self.v_i)));
                    let val = ((buf.get(key))
                        + (f64::abs((self.v_sparks.clone()).get(f64::trunc(self.v_i)))));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_bethlehem(
        &mut self,
        mut v_l5743_index: f64,
        mut v_l5743_r: f64,
        mut v_l5743_phi: f64,
        mut v_l5743_theta: f64,
    ) -> f64 {
        let mut v_l5743_h: f64 = f64::NAN;
        let mut v_l5743_s: f64 = f64::NAN;
        let mut v_l5743_v: f64 = f64::NAN;
        self.v_line = ({
            let arg_0: f64 = (((v_l5743_phi) * (8.0)) % (1.0));
            let arg_2: f64 = ((1.1)
                - ({
                    let (__x, __y): (f64, f64) = (v_l5743_r, ((2.0) * (self.v_o5)));
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                }));
            self.f_wrappedNear(arg_0, 1.0, arg_2)
        });
        v_l5743_h = ((0.05) + (((1.0) - (v_l5743_r)) / (8.0)));
        v_l5743_s = f64::sqrt(f64::sqrt(v_l5743_r));
        v_l5743_v = ((self.v_line)
            - ((self.v_o4) * (pb::triangle(((4.0) * ((v_l5743_phi) - ((TAU) / (8.0))))))));
        let _ = ({
            self.pb.hsv(v_l5743_h, v_l5743_s, v_l5743_v);
            f64::NAN
        });
        f64::NAN
    }
    fn f_birdflap(
        &mut self,
        mut v_l7796_index: f64,
        mut v_l7796_r: f64,
        mut v_l7796_phi: f64,
        mut v_l7796_theta: f64,
    ) -> f64 {
        self.v_line = ({
            let arg_0: f64 = v_l7796_r;
            let arg_1: f64 = ((self.v_wingbend)
                / (f64::cos(((TAU) * ((f64::abs(((v_l7796_phi) - (1.253)))) + (self.v_flap))))));
            let arg_2: f64 = ((0.9) * (v_l7796_r));
            self.f_near(arg_0, arg_1, arg_2)
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (0.04, 0.95, ((self.v_breath) * (self.v_line)));
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_callback_1751(&mut self, mut v_l1717_d: f64) -> f64 {
        f64::NAN
    }
    fn f_david(
        &mut self,
        mut v_l5429_index: f64,
        mut v_l5429_r: f64,
        mut v_l5429_phi: f64,
        mut v_l5429_theta: f64,
    ) -> f64 {
        self.v_slice = f64::floor((((v_l5429_phi) * (self.v_dSides)) * (2.0)));
        self.v_parity = ((self.v_slice) % (2.0));
        self.v_line = ({
            let arg_0: f64 = v_l5429_r;
            let arg_1: f64 = ((self.v_o23)
                / (f64::cos(
                    ((TAU)
                        * ((((v_l5429_phi) + (self.v_o21)) - ((self.v_parity) / (self.v_dSides)))
                            - (((self.v_slice) / (self.v_dSides)) / (2.0)))),
                )));
            let arg_2: f64 = f64::NAN;
            self.f_near(arg_0, arg_1, arg_2)
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (0.0, 0.0, self.v_line);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_decagram(
        &mut self,
        mut v_l6847_index: f64,
        mut v_l6847_r: f64,
        mut v_l6847_phi: f64,
        mut v_l6847_theta: f64,
    ) -> f64 {
        self.v_line = ({
            let arg_0: f64 = ((v_l6847_r) * (3.5));
            let arg_1: f64 = ((1.0)
                / (f64::cos(
                    ((0.4)
                        * (f64::acos(f64::cos(
                            (((10.0) * ((v_l6847_phi) - (self.v_o400))) * (TAU)),
                        )))),
                )));
            self.f_near(arg_0, arg_1, 1.5)
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                0.0,
                0.0,
                ((self.v_line) + (if (v_l6847_r) < (0.3) { 1.0 } else { 0.0 })),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_fixH(&mut self, mut v_l10601_pH: f64) -> f64 {
        v_l10601_pH = (((v_l10601_pH) % (1.0)) + (if (v_l10601_pH) < (1.0) { 1.0 } else { 0.0 }));
        return wave((((v_l10601_pH) - (0.5)) / (2.0)));
        f64::NAN
    }
    fn f_heart(
        &mut self,
        mut v_l7306_index: f64,
        mut v_l7306_r: f64,
        mut v_l7306_phi: f64,
        mut v_l7306_theta: f64,
    ) -> f64 {
        let mut v_l7306_p: f64 = f64::NAN;
        let mut v_l7306_s: f64 = f64::NAN;
        v_l7306_s = self.f_osc(20.0);
        v_l7306_p = (((v_l7306_phi) - (0.5)) * (TAU));
        self.v_line = ({
            let arg_0: f64 = (((4.0) * (v_l7306_s)) * (v_l7306_r));
            let arg_1: f64 = (((2.0) - ((2.0) * (f64::sin(v_l7306_p))))
                + (((f64::sin(v_l7306_p)) * (f64::sqrt(f64::abs(f64::cos(v_l7306_p)))))
                    / ((f64::sin(v_l7306_p)) + (1.4))));
            self.f_near(arg_0, arg_1, 0.6)
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (0.0, ((1.5) * (f64::sqrt(v_l7306_s))), self.v_line);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_hexagram(
        &mut self,
        mut v_l7132_index: f64,
        mut v_l7132_r: f64,
        mut v_l7132_phi: f64,
        mut v_l7132_theta: f64,
    ) -> f64 {
        let mut v_l7132_sides: f64 = f64::NAN;
        v_l7132_sides = 6.0;
        self.v_line = ({
            let arg_0: f64 = ((v_l7132_r) * (2.5));
            let arg_1: f64 = ((1.0)
                / (f64::cos(
                    (((2.0) / (v_l7132_sides))
                        * (f64::acos(f64::cos(
                            (((v_l7132_sides) * ((v_l7132_phi) - (self.v_o40))) * (TAU)),
                        )))),
                )));
            self.f_near(arg_0, arg_1, 0.45)
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (0.0, 0.0, self.v_line);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_near(
        &mut self,
        mut v_l9859_a: f64,
        mut v_l9859_b: f64,
        mut v_l9859_halfwidth: f64,
    ) -> f64 {
        let mut v_l9859_v: f64 = f64::NAN;
        if pb::truth(
            (if (v_l9859_halfwidth) == (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l9859_halfwidth = self.v_halfwidthDefault;
        }
        v_l9859_v = pb::clamp(
            ((1.0) - ((f64::abs(((v_l9859_a) - (v_l9859_b)))) / (v_l9859_halfwidth))),
            0.0,
            1.0,
        );
        return ((v_l9859_v) * (v_l9859_v));
        f64::NAN
    }
    fn f_osc(&mut self, mut v_l9479_sec: f64) -> f64 {
        return wave(self.pb.time(((v_l9479_sec) / (65.536))));
        f64::NAN
    }
    fn f_ovals(
        &mut self,
        mut v_l4329_index: f64,
        mut v_l4329_r: f64,
        mut v_l4329_phi: f64,
        mut v_l4329_theta: f64,
    ) -> f64 {
        let mut v_l4329_a: f64 = f64::NAN;
        let mut v_l4329_b: f64 = f64::NAN;
        let mut v_l4329_p: f64 = f64::NAN;
        v_l4329_p = (((v_l4329_phi) - ((self.v_t6) * (self.v_o15))) * (TAU));
        v_l4329_p = ((v_l4329_p) + ((v_l4329_r) * (self.v_o4_6_10)));
        v_l4329_a = ((1.0) + ((2.0) * (self.v_o3)));
        v_l4329_b = ((((1.0) + ((2.0) * (self.v_o8))) + (2.0)) - (v_l4329_a));
        self.v_line = ({
            let arg_0: f64 = ((4.0) * (v_l4329_r));
            let arg_1: f64 = (((v_l4329_a) * (v_l4329_b))
                / (f64::sqrt(
                    (({
                        let (__x, __y): (f64, f64) = (((v_l4329_b) * (f64::cos(v_l4329_p))), 2.0);
                        if __x.abs() == 1.0 && !__y.is_finite() {
                            f64::NAN
                        } else {
                            pow(__x, __y)
                        }
                    }) + ({
                        let (__x, __y): (f64, f64) = (((v_l4329_a) * (f64::sin(v_l4329_p))), 2.0);
                        if __x.abs() == 1.0 && !__y.is_finite() {
                            f64::NAN
                        } else {
                            pow(__x, __y)
                        }
                    })),
                )));
            self.f_near(arg_0, arg_1, 1.0)
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                self.v_ovalHue,
                ((0.85) - ((0.08) * ((1.0) - (f64::abs(((v_l4329_a) - (v_l4329_b))))))),
                self.v_line,
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        if pb::truth((if (v_l4329_r) == (0.0) { 1.0 } else { 0.0 })) {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (self.v_o8, 1.0, 0.5);
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        }
        f64::NAN
    }
    fn f_pentagram(
        &mut self,
        mut v_l6542_index: f64,
        mut v_l6542_r: f64,
        mut v_l6542_phi: f64,
        mut v_l6542_theta: f64,
    ) -> f64 {
        self.v_line = ({
            let arg_0: f64 = ((v_l6542_r) * (self.v_pentaParam1));
            let arg_1: f64 = ((1.0)
                / (f64::cos(
                    (((2.0) / (5.0))
                        * (f64::acos(f64::cos(
                            (((5.0) * ((v_l6542_phi) - (self.v_o50))) * (TAU)),
                        )))),
                )));
            let arg_2: f64 = self.v_pentaParam2;
            self.f_near(arg_0, arg_1, arg_2)
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (0.0, 0.0, self.v_line);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_rainbowSpirals(
        &mut self,
        mut v_l8184_index: f64,
        mut v_l8184_r: f64,
        mut v_l8184_phi: f64,
        mut v_l8184_theta: f64,
    ) -> f64 {
        let mut v_l8184_line: f64 = f64::NAN;
        v_l8184_line = 0.0;
        v_l8184_line = ({
            let arg_0: f64 = ((2.0) * (((v_l8184_r) * (self.v_lfo10)) % (self.v_lfo8)));
            let arg_1: f64 = ((self.v_lfo6) * (v_l8184_phi));
            let arg_2: f64 = f64::NAN;
            self.f_near(arg_0, arg_1, arg_2)
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ({
                    let arg_0: f64 = ((v_l8184_r) + (v_l8184_phi));
                    self.f_fixH(arg_0)
                }),
                1.0,
                v_l8184_line,
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_render(&mut self, mut v_l3967_index: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l3967_index;
            let arg_1: f64 = ((v_l3967_index) / (132.0));
            self.f_render2D(arg_0, arg_1, 0.0)
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l3877_index: f64,
        mut v_l3877_r: f64,
        mut v_l3877_phi: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l3877_index;
            let arg_1: f64 = v_l3877_r;
            let arg_2: f64 = v_l3877_phi;
            self.f_render3D(arg_0, arg_1, arg_2, 0.5)
        });
        f64::NAN
    }
    fn f_render3D(
        &mut self,
        mut v_l3189_index: f64,
        mut v_l3189_r: f64,
        mut v_l3189_phi: f64,
        mut v_l3189_theta: f64,
    ) -> f64 {
        self.v_skew = (if (self.pb.random(1.0)) < (wave((((self.v_pctIntoXfFade) - (0.5)) / (2.0))))
        {
            1.0
        } else {
            0.0
        });
        if pb::truth(
            (if (self.v_modeOverride) == (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_mode = f64::floor((((self.v_modeTime) + (self.v_skew)) % (self.v_modeCount)));
        }
        let _ = (match ((self.v_renderers.clone()).get(f64::trunc(self.v_mode))) as usize {
            0 => {
                ({
                    let arg_0: f64 = v_l3189_index;
                    let arg_1: f64 = v_l3189_r;
                    let arg_2: f64 = ((v_l3189_phi) + (self.v_offsetAngle));
                    let arg_3: f64 = v_l3189_theta;
                    self.f_ovals(arg_0, arg_1, arg_2, arg_3)
                })
            }
            1 => {
                ({
                    let arg_0: f64 = v_l3189_index;
                    let arg_1: f64 = v_l3189_r;
                    let arg_2: f64 = ((v_l3189_phi) + (self.v_offsetAngle));
                    let arg_3: f64 = v_l3189_theta;
                    self.f_sinustar6(arg_0, arg_1, arg_2, arg_3)
                })
            }
            2 => {
                ({
                    let arg_0: f64 = v_l3189_index;
                    let arg_1: f64 = v_l3189_r;
                    let arg_2: f64 = ((v_l3189_phi) + (self.v_offsetAngle));
                    let arg_3: f64 = v_l3189_theta;
                    self.f_sinushimmer(arg_0, arg_1, arg_2, arg_3)
                })
            }
            3 => {
                ({
                    let arg_0: f64 = v_l3189_index;
                    let arg_1: f64 = v_l3189_r;
                    let arg_2: f64 = ((v_l3189_phi) + (self.v_offsetAngle));
                    let arg_3: f64 = v_l3189_theta;
                    self.f_david(arg_0, arg_1, arg_2, arg_3)
                })
            }
            4 => {
                ({
                    let arg_0: f64 = v_l3189_index;
                    let arg_1: f64 = v_l3189_r;
                    let arg_2: f64 = ((v_l3189_phi) + (self.v_offsetAngle));
                    let arg_3: f64 = v_l3189_theta;
                    self.f_bethlehem(arg_0, arg_1, arg_2, arg_3)
                })
            }
            5 => {
                ({
                    let arg_0: f64 = v_l3189_index;
                    let arg_1: f64 = v_l3189_r;
                    let arg_2: f64 = ((v_l3189_phi) + (self.v_offsetAngle));
                    let arg_3: f64 = v_l3189_theta;
                    self.f_pentagram(arg_0, arg_1, arg_2, arg_3)
                })
            }
            6 => {
                ({
                    let arg_0: f64 = v_l3189_index;
                    let arg_1: f64 = v_l3189_r;
                    let arg_2: f64 = ((v_l3189_phi) + (self.v_offsetAngle));
                    let arg_3: f64 = v_l3189_theta;
                    self.f_decagram(arg_0, arg_1, arg_2, arg_3)
                })
            }
            7 => {
                ({
                    let arg_0: f64 = v_l3189_index;
                    let arg_1: f64 = v_l3189_r;
                    let arg_2: f64 = ((v_l3189_phi) + (self.v_offsetAngle));
                    let arg_3: f64 = v_l3189_theta;
                    self.f_hexagram(arg_0, arg_1, arg_2, arg_3)
                })
            }
            8 => {
                ({
                    let arg_0: f64 = v_l3189_index;
                    let arg_1: f64 = v_l3189_r;
                    let arg_2: f64 = ((v_l3189_phi) + (self.v_offsetAngle));
                    let arg_3: f64 = v_l3189_theta;
                    self.f_heart(arg_0, arg_1, arg_2, arg_3)
                })
            }
            9 => {
                ({
                    let arg_0: f64 = v_l3189_index;
                    let arg_1: f64 = v_l3189_r;
                    let arg_2: f64 = ((v_l3189_phi) + (self.v_offsetAngle));
                    let arg_3: f64 = v_l3189_theta;
                    self.f_birdflap(arg_0, arg_1, arg_2, arg_3)
                })
            }
            10 => {
                ({
                    let arg_0: f64 = v_l3189_index;
                    let arg_1: f64 = v_l3189_r;
                    let arg_2: f64 = ((v_l3189_phi) + (self.v_offsetAngle));
                    let arg_3: f64 = v_l3189_theta;
                    self.f_rainbowSpirals(arg_0, arg_1, arg_2, arg_3)
                })
            }
            11 => {
                ({
                    let arg_0: f64 = v_l3189_index;
                    self.f_snowglobe(arg_0)
                })
            }
            _ => f64::NAN,
        });
        f64::NAN
    }
    fn f_sinushimmer(
        &mut self,
        mut v_l5120_index: f64,
        mut v_l5120_r: f64,
        mut v_l5120_phi: f64,
        mut v_l5120_theta: f64,
    ) -> f64 {
        self.v_line = ({
            let arg_0: f64 = v_l5120_r;
            let arg_1: f64 = ((0.94)
                + ((0.4)
                    * (f64::cos((((((6.0) * (v_l5120_phi)) * (6.0)) - (self.v_t3)) * (TAU))))));
            self.f_near(arg_0, arg_1, 0.4)
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (0.0, 0.0, self.v_line);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sinustar6(
        &mut self,
        mut v_l4806_index: f64,
        mut v_l4806_r: f64,
        mut v_l4806_phi: f64,
        mut v_l4806_theta: f64,
    ) -> f64 {
        self.v_line = ({
            let arg_0: f64 = v_l4806_r;
            let arg_1: f64 = (((2.0) * (self.f_osc(10.0)))
                + ((0.4) * (f64::cos(((((6.0) * (v_l4806_phi)) - (self.v_t3)) * (TAU))))));
            self.f_near(arg_0, arg_1, 0.4)
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (0.0, 0.0, self.v_line);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderMinutesPerMode(&mut self, mut v_l1185_v: f64) -> f64 {
        self.v_secPerMode = ((v_l1185_v) * (60.0));
        self.v_xFadePct = ((4.0) / (self.v_secPerMode));
        f64::NAN
    }
    fn f_sliderModeOverride(&mut self, mut v_l939_v: f64) -> f64 {
        self.v_modeOverride = f64::floor(((v_l939_v) * (self.v_modeCount)));
        self.v_mode = ((self.v_modeOverride) - (1.0));
        f64::NAN
    }
    fn f_sliderOffsetAngle(&mut self, mut v_l1338_v: f64) -> f64 {
        self.v_offsetAngle = v_l1338_v;
        f64::NAN
    }
    fn f_snowglobe(&mut self, mut v_l9249_index: f64) -> f64 {
        let mut v_l9249_v: f64 = f64::NAN;
        v_l9249_v = (self.v_pixels.clone()).get(f64::trunc(v_l9249_index));
        let _ = ({
            self.pb
                .hsv(0.63, ((1.0) - (v_l9249_v)), ((v_l9249_v) * (v_l9249_v)));
            f64::NAN
        });
        f64::NAN
    }
    fn f_wrappedNear(
        &mut self,
        mut v_l10335_a: f64,
        mut v_l10335_b: f64,
        mut v_l10335_halfwidth: f64,
    ) -> f64 {
        let mut v_l10335_v: f64 = f64::NAN;
        if pb::truth(
            (if (v_l10335_halfwidth) == (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l10335_halfwidth = self.v_halfwidthDefault;
        }
        v_l10335_v = pb::clamp(
            ((1.0)
                - (((pb::triangle(((v_l10335_a) - (v_l10335_b)))) / (v_l10335_halfwidth)) / (2.0))),
            0.0,
            1.0,
        );
        return ((v_l10335_v) * (v_l10335_v));
        f64::NAN
    }
}
