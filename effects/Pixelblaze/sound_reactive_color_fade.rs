// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/QhsaiD6Kbq2LnZ54p
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: d650b5360926fe464649bf78dfac61e69ab2732f147a7d30215c2791f75801c8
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
    id: "pixelblaze:d650b5360926fe464649bf78dfac61e69ab2732f147a7d30215c2791f75801c8",
    name: "Sound Reactive Color Fade",
    source: "Pixelblaze",
    sha256: Some("d650b5360926fe464649bf78dfac61e69ab2732f147a7d30215c2791f75801c8"),
    audio: true,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Beat Sensitivity", "number", 0, 100, 50),
        Parameter::new("pb1", "Fade Speed", "number", 0, 100, 50),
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
    v_BPM: f64,
    v_bass: f64,
    v_bassFastEMA: f64,
    v_bassOn: f64,
    v_bassSlowEMA: f64,
    v_bassThreshold: f64,
    v_bassVelocities: Buffer,
    v_bassVelocitiesAvg: f64,
    v_bassVelocitiesPointer: f64,
    v_bassVelocitiesSize: f64,
    v_beatIntervalPtr: f64,
    v_beatIntervalSamples: f64,
    v_beatIntervalTimer: f64,
    v_beatIntervals: Buffer,
    v_beatSensitivity: f64,
    v_blue: f64,
    v_colors: Buffer,
    v_currentColor: f64,
    v_currentTime: f64,
    v_cyan: f64,
    v_debounceTimer: f64,
    v_elapsedTime: f64,
    v_energyAverage: f64,
    v_fadeSpeed: f64,
    v_frequencyData: Buffer,
    v_globalDelta: f64,
    v_green: f64,
    v_lastBassFastEMA: f64,
    v_light: f64,
    v_magenta: f64,
    v_maxBass: f64,
    v_maxFrequency: f64,
    v_maxFrequencyMagnitude: f64,
    v_minBeatRetrigger: f64,
    v_prevTime: f64,
    v_red: f64,
    v_yellow: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_BPM = f64::NAN;
        self.v_bass = f64::NAN;
        self.v_bassFastEMA = f64::NAN;
        self.v_bassOn = f64::NAN;
        self.v_bassSlowEMA = f64::NAN;
        self.v_bassThreshold = f64::NAN;
        self.v_bassVelocitiesAvg = f64::NAN;
        self.v_bassVelocitiesPointer = f64::NAN;
        self.v_bassVelocitiesSize = f64::NAN;
        self.v_beatIntervalPtr = f64::NAN;
        self.v_beatIntervalSamples = f64::NAN;
        self.v_beatIntervalTimer = f64::NAN;
        self.v_beatSensitivity = f64::NAN;
        self.v_blue = f64::NAN;
        self.v_currentColor = f64::NAN;
        self.v_currentTime = f64::NAN;
        self.v_cyan = f64::NAN;
        self.v_debounceTimer = f64::NAN;
        self.v_elapsedTime = f64::NAN;
        self.v_energyAverage = f64::NAN;
        self.v_fadeSpeed = f64::NAN;
        self.v_globalDelta = f64::NAN;
        self.v_green = f64::NAN;
        self.v_lastBassFastEMA = f64::NAN;
        self.v_light = f64::NAN;
        self.v_magenta = f64::NAN;
        self.v_maxBass = f64::NAN;
        self.v_maxFrequency = f64::NAN;
        self.v_maxFrequencyMagnitude = f64::NAN;
        self.v_minBeatRetrigger = f64::NAN;
        self.v_prevTime = f64::NAN;
        self.v_red = f64::NAN;
        self.v_yellow = f64::NAN;
        self.v_light = (-(1.0));
        self.v_frequencyData = Buffer::zeros(32.0);
        self.v_red = 0.0;
        self.v_yellow = 0.1;
        self.v_green = 0.33;
        self.v_cyan = 0.5;
        self.v_blue = 0.66;
        self.v_magenta = 0.9;
        self.v_colors = Buffer::from_vec(vec![
            self.v_red,
            self.v_yellow,
            self.v_green,
            self.v_cyan,
            self.v_blue,
            self.v_magenta,
        ]);
        self.v_currentColor = 0.0;
        self.v_BPM = 120.0;
        self.v_globalDelta = 0.0;
        self.v_elapsedTime = 0.0;
        self.v_currentTime = 0.0;
        self.v_prevTime = 0.0;
        self.v_minBeatRetrigger = 0.2;
        self.v_debounceTimer = ({
            let arg_0: f64 = self.v_minBeatRetrigger;
            self.f_beatsToMs(arg_0)
        });
        self.v_bassSlowEMA = 0.001;
        self.v_bassFastEMA = 0.001;
        self.v_bassThreshold = 0.02;
        self.v_maxBass = self.v_bassThreshold;
        self.v_bassVelocitiesSize = ((((2.0)
            * ({
                let (__x, __y): (f64, f64) = (self.v_beatSensitivity, 2.0);
                if __x.abs() == 1.0 && !__y.is_finite() {
                    f64::NAN
                } else {
                    pow(__x, __y)
                }
            }))
            + ((11.0) * (self.v_beatSensitivity)))
            + (2.0));
        self.v_bassVelocities = Buffer::zeros(self.v_bassVelocitiesSize);
        self.v_lastBassFastEMA = 0.5;
        self.v_bassVelocitiesAvg = 0.5;
        self.v_bassVelocitiesPointer = 0.0;
        self.v_beatIntervalSamples = 8.0;
        self.v_beatIntervalPtr = 0.0;
        self.v_beatIntervalTimer = 0.0;
        self.v_beatIntervals = Buffer::zeros(self.v_beatIntervalSamples);
        self.v_beatSensitivity = 0.5;
        self.v_fadeSpeed = 0.5;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderBeatSensitivity(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderFadeSpeed(arg_0)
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
            let arg_1: f64 = x;
            let arg_2: f64 = y;
            self.f_render2D(arg_0, arg_1, arg_2)
        });
    }
}
impl Kernel {
    fn f_SB(&mut self) -> f64 {
        return (if (self.v_light) != (-(1.0)) { 1.0 } else { 0.0 });
        f64::NAN
    }
    fn f_beatDetected(&mut self) -> f64 {
        if pb::truth(
            (if (self.v_currentColor) < ((self.v_colors.clone()).get(1.0)) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_currentColor = (self.v_colors.clone()).get(1.0);
        } else {
            if pb::truth(
                (if (self.v_currentColor) < ((self.v_colors.clone()).get(2.0)) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_currentColor = (self.v_colors.clone()).get(2.0);
            } else {
                if pb::truth(
                    (if (self.v_currentColor) < ((self.v_colors.clone()).get(3.0)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    self.v_currentColor = (self.v_colors.clone()).get(3.0);
                } else {
                    if pb::truth(
                        (if (self.v_currentColor) < ((self.v_colors.clone()).get(4.0)) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        self.v_currentColor = (self.v_colors.clone()).get(4.0);
                    } else {
                        if pb::truth(
                            (if (self.v_currentColor) < ((self.v_colors.clone()).get(5.0)) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            self.v_currentColor = (self.v_colors.clone()).get(5.0);
                        } else {
                            self.v_currentColor = (self.v_colors.clone()).get(0.0);
                        }
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_beatDetectedWrapper(&mut self) -> f64 {
        if pb::truth(
            (if (self.v_beatIntervalTimer) >= (5000.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let items = self.v_beatIntervals.clone();
                let dest = items.clone();
                for ix in 0..items.length() as usize {
                    let next = 0.0;
                    dest.set(ix as f64, next);
                }
                f64::NAN
            });
            self.v_beatIntervalTimer = ({
                self.v_beatIntervalPtr = 0.0;
                self.v_beatIntervalPtr
            });
        }
        let _ = ({
            let buf = self.v_beatIntervals.clone();
            let key = self.v_beatIntervalPtr;
            let val = self.v_beatIntervalTimer;
            buf.set(key, val)
        });
        self.v_beatIntervalTimer = 0.0;
        self.v_beatIntervalPtr =
            (((self.v_beatIntervalPtr) + (1.0)) % (self.v_beatIntervalSamples));
        let _ = self.f_beatDetected();
        f64::NAN
    }
    fn f_beatsToMs(&mut self, mut v_l9175__beats: f64) -> f64 {
        return ((((1000.0) / (self.v_BPM)) * (60.0)) * (v_l9175__beats));
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l9607_globalDelta: f64) -> f64 {
        let _ = self.f_updateDeltaTimer();
        if pb::truth(self.f_SB()) {
            let _ = ({
                let arg_0: f64 = v_l9607_globalDelta;
                self.f_processSound(arg_0)
            });
        }
        if pb::truth(
            (if (self.pb.time(((0.0001) / (65.536)))) == (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = self.f_progressColor();
        }
        f64::NAN
    }
    fn f_debounce(
        &mut self,
        mut v_l5134_trigger: f64,
        mut v_l5134_fn: f64,
        mut v_l5134_duration: f64,
        mut v_l5134_elapsed: f64,
    ) -> f64 {
        if pb::truth(
            ({
                let __lhs = v_l5134_trigger;
                if pb::truth(__lhs) {
                    (if (self.v_debounceTimer) <= (0.0) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            let _ = (match (v_l5134_fn) as usize {
                1 => self.f_beatDetectedWrapper(),
                _ => f64::NAN,
            });
            self.v_debounceTimer = v_l5134_duration;
        } else {
            self.v_debounceTimer = max((-(30000.0)), ((self.v_debounceTimer) - (v_l5134_elapsed)));
        }
        f64::NAN
    }
    fn f_inferTempo(&mut self, mut v_l5875_delt: f64) -> f64 {
        let _ = ({
            let buf = self.v_bassVelocities.clone();
            let key = self.v_bassVelocitiesPointer;
            let val = (((self.v_bassFastEMA) - (self.v_lastBassFastEMA)) / (self.v_maxBass));
            buf.set(key, val)
        });
        self.v_bassVelocitiesAvg = ((self.v_bassVelocitiesAvg)
            + (((self.v_bassVelocities.clone()).get(self.v_bassVelocitiesPointer))
                / (self.v_bassVelocitiesSize)));
        self.v_bassVelocitiesPointer =
            (((self.v_bassVelocitiesPointer) + (1.0)) % (self.v_bassVelocitiesSize));
        self.v_bassVelocitiesAvg = ((self.v_bassVelocitiesAvg)
            - (((self.v_bassVelocities.clone()).get(self.v_bassVelocitiesPointer))
                / (self.v_bassVelocitiesSize)));
        self.v_bassOn = (if (self.v_bassVelocitiesAvg) > (0.51) {
            1.0
        } else {
            0.0
        });
        let _ = ({
            let arg_0: f64 = self.v_bassOn;
            let arg_2: f64 = ({
                let arg_0: f64 = self.v_minBeatRetrigger;
                self.f_beatsToMs(arg_0)
            });
            let arg_3: f64 = v_l5875_delt;
            self.f_debounce(arg_0, 1.0, arg_2, arg_3)
        });
        self.v_beatIntervalTimer = ((self.v_beatIntervalTimer) + (v_l5875_delt));
        if pb::truth(
            (if (self.v_beatIntervalTimer) > (5000.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_beatIntervalTimer = 5000.0;
        }
        self.v_lastBassFastEMA = self.v_bassFastEMA;
        f64::NAN
    }
    fn f_processInstruments(&mut self, mut v_l5338_delt: f64) -> f64 {
        self.v_bass = ((((self.v_frequencyData.clone()).get(1.0))
            + ((self.v_frequencyData.clone()).get(2.0)))
            + ((self.v_frequencyData.clone()).get(3.0)));
        self.v_maxBass = max(self.v_maxBass, self.v_bass);
        if pb::truth(
            ({
                let __lhs = (if (self.v_maxBass) > ((10.0) * (self.v_bassSlowEMA)) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_maxBass) > (self.v_bassThreshold) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            self.v_maxBass = ((self.v_maxBass) * (0.99));
        }
        self.v_bassSlowEMA = ((((self.v_bassSlowEMA) * (999.0)) + (self.v_bass)) / (1000.0));
        self.v_bassFastEMA = ((((self.v_bassFastEMA) * (9.0)) + (self.v_bass)) / (10.0));
        f64::NAN
    }
    fn f_processSound(&mut self, mut v_l5034_delt: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l5034_delt;
            self.f_processInstruments(arg_0)
        });
        let _ = ({
            let arg_0: f64 = v_l5034_delt;
            self.f_inferTempo(arg_0)
        });
        f64::NAN
    }
    fn f_progressColor(&mut self) -> f64 {
        self.v_currentColor = pb::modulo(
            (((self.v_currentColor) + (0.0001)) + ((0.0009) * (self.v_fadeSpeed))),
            1.0,
        );
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l9891_index: f64,
        mut v_l9891_x: f64,
        mut v_l9891_y: f64,
    ) -> f64 {
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_currentColor, 1.0, 1.0);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_showNumberBeatSensitivity(&mut self) -> f64 {
        return self.v_beatSensitivity;
        f64::NAN
    }
    fn f_showNumberFadeSpeed(&mut self) -> f64 {
        return self.v_fadeSpeed;
        f64::NAN
    }
    fn f_sliderBeatSensitivity(&mut self, mut v_l4436__v: f64) -> f64 {
        self.v_beatSensitivity = v_l4436__v;
        f64::NAN
    }
    fn f_sliderFadeSpeed(&mut self, mut v_l4561__v: f64) -> f64 {
        self.v_fadeSpeed = v_l4561__v;
        f64::NAN
    }
    fn f_updateDeltaTimer(&mut self) -> f64 {
        self.v_currentTime = ((1000.0) * (self.pb.time(((1.0) / (65.536)))));
        if pb::truth(
            (if (self.v_currentTime) >= (self.v_prevTime) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_elapsedTime =
                ((self.v_elapsedTime) + ((self.v_currentTime) - (self.v_prevTime)));
        } else {
            self.v_elapsedTime =
                ((self.v_elapsedTime) + ((1.0) - ((self.v_prevTime) - (self.v_currentTime))));
        }
        self.v_prevTime = self.v_currentTime;
        self.v_globalDelta = self.v_elapsedTime;
        self.v_elapsedTime = 0.0;
        f64::NAN
    }
}
