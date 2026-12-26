// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/MNA8SCYvtgLmMa7zc
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: ec34439c2667a3a446ec00d6d3c493d5e76d91e8768a0c32ed7db71cca5dd284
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
    id: "pixelblaze:ec34439c2667a3a446ec00d6d3c493d5e76d91e8768a0c32ed7db71cca5dd284",
    name: "sound - Starburst 2",
    source: "Pixelblaze",
    sha256: Some("ec34439c2667a3a446ec00d6d3c493d5e76d91e8768a0c32ed7db71cca5dd284"),
    audio: true,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "How Many Leaders", "number", 0, 100, 50),
        Parameter::new("pb1", "Rainbow", "number", 0, 100, 50),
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
    v_average: f64,
    v_average2: f64,
    v_bassPause: f64,
    v_bassPauseHigh: f64,
    v_bassPauseHue: f64,
    v_bassPauseLow: f64,
    v_energyAverage: f64,
    v_fading: f64,
    v_fastTimer: f64,
    v_frequencyData: Buffer,
    v_h: f64,
    v_highs: f64,
    v_howmany: f64,
    v_index: f64,
    v_lows: f64,
    v_lowthresh: f64,
    v_maxFrequency: f64,
    v_maxFrequencyMagnitude: f64,
    v_nofade: f64,
    v_pixels_age: Buffer,
    v_pixels_sat: Buffer,
    v_pixels_val: Buffer,
    v_pixels_val_coeff: Buffer,
    v_posTimer: f64,
    v_posTimerReverse: f64,
    v_rainbow: f64,
    v_s: f64,
    v_samples: f64,
    v_sat: f64,
    v_slowTimer: f64,
    v_sum: f64,
    v_v: f64,
    v_val: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_average = f64::NAN;
        self.v_average2 = f64::NAN;
        self.v_bassPause = f64::NAN;
        self.v_bassPauseHigh = f64::NAN;
        self.v_bassPauseHue = f64::NAN;
        self.v_bassPauseLow = f64::NAN;
        self.v_energyAverage = f64::NAN;
        self.v_fading = f64::NAN;
        self.v_fastTimer = f64::NAN;
        self.v_h = f64::NAN;
        self.v_highs = f64::NAN;
        self.v_howmany = f64::NAN;
        self.v_index = f64::NAN;
        self.v_lows = f64::NAN;
        self.v_lowthresh = f64::NAN;
        self.v_maxFrequency = f64::NAN;
        self.v_maxFrequencyMagnitude = f64::NAN;
        self.v_nofade = f64::NAN;
        self.v_posTimer = f64::NAN;
        self.v_posTimerReverse = f64::NAN;
        self.v_rainbow = f64::NAN;
        self.v_s = f64::NAN;
        self.v_samples = f64::NAN;
        self.v_sat = f64::NAN;
        self.v_slowTimer = f64::NAN;
        self.v_sum = f64::NAN;
        self.v_v = f64::NAN;
        self.v_val = f64::NAN;
        self.v_pixels_val = Buffer::zeros(132.0);
        self.v_pixels_val_coeff = Buffer::zeros(132.0);
        self.v_pixels_sat = Buffer::zeros(132.0);
        self.v_pixels_age = Buffer::zeros(132.0);
        self.v_fading = 0.86;
        self.v_nofade = 0.96;
        self.v_average = 0.0;
        self.v_average2 = 0.0;
        self.v_lowthresh = 6.0;
        self.v_howmany = 6.0;
        self.v_rainbow = 0.0;
        self.v_fastTimer = 0.0;
        self.v_slowTimer = 0.0;
        self.v_bassPause = 9.0;
        self.v_bassPauseHue = 0.0;
        self.v_bassPauseHigh = 4000.0;
        self.v_bassPauseLow = 220.0;
        self.v_samples = 12.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderHowManyLeaders(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderRainbow(arg_0)
        });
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
            self.f_render(arg_0)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l1104_delta: f64) -> f64 {
        let mut v_l1104_i: f64 = f64::NAN;
        let mut v_l1104_leader: f64 = f64::NAN;
        self.v_posTimer = self.pb.time(0.1);
        self.v_posTimerReverse = ((1.0) - (self.v_posTimer));
        self.v_fastTimer =
            (((self.v_fastTimer) + ((v_l1104_delta) / (self.v_bassPauseLow))) % (1.0));
        self.v_slowTimer =
            (((self.v_slowTimer) + ((v_l1104_delta) / (self.v_bassPauseHigh))) % (1.0));
        self.v_lows = 0.0;
        self.v_highs = 0.0;
        v_l1104_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1104_i;
                        v_l1104_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1104_i) < (32.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(
                    (if (v_l1104_i) < (self.v_lowthresh) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    self.v_lows = ((self.v_lows) + ((self.v_frequencyData.clone()).get(v_l1104_i)));
                } else {
                    if pb::truth(
                        (if (v_l1104_i) > (self.v_lowthresh) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        self.v_highs =
                            ((self.v_highs) + ((self.v_frequencyData.clone()).get(v_l1104_i)));
                    }
                }
            }
        }
        self.v_sum = ((self.v_highs) + (self.v_lows));
        self.v_average =
            ((((self.v_average) * ((self.v_samples) - (1.0))) + (self.v_sum)) / (self.v_samples));
        self.v_average2 = ((((self.v_average2) * (((self.v_samples) * (2.0)) - (1.0)))
            + (self.v_sum))
            / ((self.v_samples) * (2.0)));
        self.v_val = (((if (self.v_average) > (self.v_average2) {
            1.0
        } else {
            0.0
        }) * (self.v_energyAverage))
            * (80.0));
        self.v_sat = 0.3;
        v_l1104_leader = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1104_leader;
                        v_l1104_leader += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l1104_leader) < (self.v_howmany) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_index = f64::floor(
                    ((((self.v_posTimer) + ((v_l1104_leader) / (self.v_howmany))) % (1.0))
                        * (132.0)),
                );
                let _ = ({
                    let buf = self.v_pixels_sat.clone();
                    let key = self.v_index;
                    let val = self.v_sat;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_pixels_val.clone();
                    let key = self.v_index;
                    let val = self.v_val;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_pixels_age.clone();
                    let key = self.v_index;
                    let val = 0.0;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_pixels_val_coeff.clone();
                    let key = self.v_index;
                    let val = self.v_nofade;
                    buf.set(key, val)
                });
                self.v_index = f64::floor(
                    ((((self.v_posTimerReverse) + ((v_l1104_leader) / (self.v_howmany))) % (1.0))
                        * (132.0)),
                );
                let _ = ({
                    let buf = self.v_pixels_sat.clone();
                    let key = self.v_index;
                    let val = self.v_sat;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_pixels_val.clone();
                    let key = self.v_index;
                    let val = self.v_val;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_pixels_age.clone();
                    let key = self.v_index;
                    let val = 0.0;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_pixels_val_coeff.clone();
                    let key = self.v_index;
                    let val = self.v_nofade;
                    buf.set(key, val)
                });
            }
        }
        self.v_bassPauseHue = (if pb::truth(
            (if (self.v_average) > (self.v_average2) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_slowTimer
        } else {
            self.v_fastTimer
        });
        f64::NAN
    }
    fn f_render(&mut self, mut v_l2712_index: f64) -> f64 {
        self.v_h = 0.0;
        self.v_h = (((self.v_bassPauseHue)
            + ((((16.0) * (v_l2712_index)) / ((132.0) * (4.0)))
                * (if (self.v_average) < (self.v_average2) {
                    1.0
                } else {
                    0.0
                })))
            + ((((16.0) * (v_l2712_index)) / (132.0)) * (self.v_rainbow)));
        let _ = ({
            let buf = self.v_pixels_sat.clone();
            let key = v_l2712_index;
            let val = min(
                (((self.v_pixels_sat.clone()).get(v_l2712_index)) * (1.3)),
                1.0,
            );
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_pixels_val_coeff.clone();
            let key = v_l2712_index;
            let val = min(
                (self.v_pixels_val_coeff.clone()).get(v_l2712_index),
                (if pb::truth(
                    (if (self.v_average) > (self.v_average2) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    self.v_nofade
                } else {
                    self.v_fading
                }),
            );
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_pixels_val.clone();
            let key = v_l2712_index;
            let val = (((self.v_pixels_val.clone()).get(v_l2712_index))
                * ((self.v_pixels_val_coeff.clone()).get(v_l2712_index)));
            buf.set(key, val)
        });
        self.v_s = (self.v_pixels_sat.clone()).get(v_l2712_index);
        self.v_v = (self.v_pixels_val.clone()).get(v_l2712_index);
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderHowManyLeaders(&mut self, mut v_l516_v: f64) -> f64 {
        self.v_howmany = ((f64::floor(((v_l516_v) * (11.0)))) + (1.0));
        f64::NAN
    }
    fn f_sliderRainbow(&mut self, mut v_l597_v: f64) -> f64 {
        self.v_rainbow = (if (v_l597_v) > (0.5) { 1.0 } else { 0.0 });
        f64::NAN
    }
}
