// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/npb7eQGfzNcXbQ37g
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 3413a447ba9641bce3d3642aabc23dc6bcdbe227c90a5f39ad60a004a7211472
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
    id: "pixelblaze:3413a447ba9641bce3d3642aabc23dc6bcdbe227c90a5f39ad60a004a7211472",
    name: "sound - rays Frequency-BPM Reactive 1",
    source: "Pixelblaze",
    sha256: Some("3413a447ba9641bce3d3642aabc23dc6bcdbe227c90a5f39ad60a004a7211472"),
    audio: true,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Beat Sensitivity", "number", 0, 100, 50),
        Parameter::new("pb1", "Bpm Speed Factor", "number", 0, 100, 50),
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
    v_Atest: f64,
    v_BPM: f64,
    v_BPMspeedFactor: f64,
    v_averageBeatsPerMs: f64,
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
    v_currentTime: f64,
    v_debounceTimer: f64,
    v_elapsedTime: f64,
    v_energyAverage: f64,
    v_estimatedBeatsPerMinute: f64,
    v_frequencyData: Buffer,
    v_globalDelta: f64,
    v_h: f64,
    v_hues: Buffer,
    v_i: f64,
    v_lastBassFastEMA: f64,
    v_lastVal: f64,
    v_light: f64,
    v_maxBass: f64,
    v_maxFrequency: f64,
    v_maxFrequencyMagnitude: f64,
    v_minBeatRetrigger: f64,
    v_pic: Buffer,
    v_pos: f64,
    v_prevTime: f64,
    v_sensitivity: f64,
    v_speed: f64,
    v_t1: f64,
    v_v: f64,
    v_vals: Buffer,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_Atest = f64::NAN;
        self.v_BPM = f64::NAN;
        self.v_BPMspeedFactor = f64::NAN;
        self.v_averageBeatsPerMs = f64::NAN;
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
        self.v_currentTime = f64::NAN;
        self.v_debounceTimer = f64::NAN;
        self.v_elapsedTime = f64::NAN;
        self.v_energyAverage = f64::NAN;
        self.v_estimatedBeatsPerMinute = f64::NAN;
        self.v_globalDelta = f64::NAN;
        self.v_h = f64::NAN;
        self.v_i = f64::NAN;
        self.v_lastBassFastEMA = f64::NAN;
        self.v_lastVal = f64::NAN;
        self.v_light = f64::NAN;
        self.v_maxBass = f64::NAN;
        self.v_maxFrequency = f64::NAN;
        self.v_maxFrequencyMagnitude = f64::NAN;
        self.v_minBeatRetrigger = f64::NAN;
        self.v_pos = f64::NAN;
        self.v_prevTime = f64::NAN;
        self.v_sensitivity = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_light = (-(1.0));
        self.v_frequencyData = Buffer::zeros(32.0);
        self.v_BPM = 120.0;
        self.v_globalDelta = 0.0;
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
        self.v_elapsedTime = 0.0;
        self.v_currentTime = 0.0;
        self.v_prevTime = 0.0;
        self.v_beatSensitivity = 0.5;
        self.v_BPMspeedFactor = 1.0;
        self.v_speed = 0.05;
        self.v_light = (-(1.0));
        self.v_hues = Buffer::zeros(132.0);
        self.v_vals = Buffer::zeros(132.0);
        self.v_pos = 0.0;
        self.v_lastVal = 0.0;
        self.v_pic = self.f_makePIController(0.05, 0.35, 200.0, 0.0, 400.0);
        self.v_Atest = 0.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderBeatSensitivity(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderBpmSpeedFactor(arg_0)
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
    fn f_SB(&mut self) -> f64 {
        return (if (self.v_light) != (-(1.0)) { 1.0 } else { 0.0 });
        f64::NAN
    }
    fn f_beatDetected(&mut self) -> f64 {
        let mut v_l5973_averageBeatsPerMsAdjusted: f64 = f64::NAN;
        let mut v_l5973_i: f64 = f64::NAN;
        self.v_averageBeatsPerMs = 0.0;
        v_l5973_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l5973_i;
                        v_l5973_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l5973_i) < ((self.v_beatIntervals.clone()).length()) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_averageBeatsPerMs =
                    ((self.v_averageBeatsPerMs) + ((self.v_beatIntervals.clone()).get(v_l5973_i)));
            }
        }
        self.v_averageBeatsPerMs =
            ((self.v_averageBeatsPerMs) / ((self.v_beatIntervals.clone()).length()));
        v_l5973_averageBeatsPerMsAdjusted = ((self.v_averageBeatsPerMs) / (100.0));
        self.v_estimatedBeatsPerMinute = ((600.0) / (v_l5973_averageBeatsPerMsAdjusted));
        self.v_speed = (((self.v_estimatedBeatsPerMinute) / (10000.0)) * (self.v_BPMspeedFactor));
        f64::NAN
    }
    fn f_beatDetectedWrapper(&mut self) -> f64 {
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
    fn f_beatsToMs(&mut self, mut v_l7121__beats: f64) -> f64 {
        return ((((1000.0) / (self.v_BPM)) * (60.0)) * (v_l7121__beats));
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l8716_globalDelta: f64) -> f64 {
        let _ = self.f_updateDeltaTimer();
        if pb::truth(self.f_SB()) {
            let _ = ({
                let arg_0: f64 = v_l8716_globalDelta;
                self.f_processSound(arg_0)
            });
        }
        self.v_sensitivity = ({
            let arg_0: Buffer = self.v_pic.clone();
            let arg_1: f64 = ((0.5) - (self.v_lastVal));
            self.f_calcPIController(arg_0, arg_1)
        });
        self.v_pos = (((self.v_pos) + ((v_l8716_globalDelta) * (self.v_speed))) % (132.0));
        if pb::truth((if (self.v_light) == (-(1.0)) { 1.0 } else { 0.0 })) {
            let _ = self.f_simulateSound();
        }
        self.v_lastVal = ({
            let buf = self.v_vals.clone();
            let key = self.v_pos;
            let val = ({
                let (__x, __y): (f64, f64) =
                    (((self.v_maxFrequencyMagnitude) * (self.v_sensitivity)), 2.0);
                if __x.abs() == 1.0 && !__y.is_finite() {
                    f64::NAN
                } else {
                    pow(__x, __y)
                }
            });
            buf.set(key, val)
        });
        self.v_Atest = self.v_lastVal;
        let _ = ({
            let buf = self.v_hues.clone();
            let key = self.v_pos;
            let val = ((self.v_maxFrequency) / (5000.0));
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_calcPIController(&mut self, mut v_l8563_pic: Buffer, mut v_l8563_err: f64) -> f64 {
        let _ = ({
            let buf = v_l8563_pic.clone();
            let key = 2.0;
            let val = pb::clamp(
                (((v_l8563_pic.clone()).get(2.0)) + (v_l8563_err)),
                (v_l8563_pic.clone()).get(3.0),
                (v_l8563_pic.clone()).get(4.0),
            );
            buf.set(key, val)
        });
        return max(
            ((((v_l8563_pic.clone()).get(0.0)) * (v_l8563_err))
                + (((v_l8563_pic.clone()).get(1.0)) * ((v_l8563_pic.clone()).get(2.0)))),
            0.3,
        );
        f64::NAN
    }
    fn f_debounce(
        &mut self,
        mut v_l3845_trigger: f64,
        mut v_l3845_fn: f64,
        mut v_l3845_duration: f64,
        mut v_l3845_elapsed: f64,
    ) -> f64 {
        if pb::truth(
            ({
                let __lhs = v_l3845_trigger;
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
            let _ = (match (v_l3845_fn) as usize {
                1 => self.f_beatDetectedWrapper(),
                _ => f64::NAN,
            });
            self.v_debounceTimer = v_l3845_duration;
        } else {
            self.v_debounceTimer = max((-(30000.0)), ((self.v_debounceTimer) - (v_l3845_elapsed)));
        }
        f64::NAN
    }
    fn f_inferTempo(&mut self, mut v_l4586_delt: f64) -> f64 {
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
            let arg_3: f64 = v_l4586_delt;
            self.f_debounce(arg_0, 1.0, arg_2, arg_3)
        });
        self.v_beatIntervalTimer = ((self.v_beatIntervalTimer) + (v_l4586_delt));
        self.v_lastBassFastEMA = self.v_bassFastEMA;
        f64::NAN
    }
    fn f_makePIController(
        &mut self,
        mut v_l8365_kp: f64,
        mut v_l8365_ki: f64,
        mut v_l8365_start: f64,
        mut v_l8365_min: f64,
        mut v_l8365_max: f64,
    ) -> Buffer {
        let mut v_l8365_pic: Buffer = Default::default();
        v_l8365_pic = Buffer::zeros(5.0);
        let _ = ({
            let buf = v_l8365_pic.clone();
            let key = 0.0;
            let val = v_l8365_kp;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l8365_pic.clone();
            let key = 1.0;
            let val = v_l8365_ki;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l8365_pic.clone();
            let key = 2.0;
            let val = v_l8365_start;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l8365_pic.clone();
            let key = 3.0;
            let val = v_l8365_min;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l8365_pic.clone();
            let key = 4.0;
            let val = v_l8365_max;
            buf.set(key, val)
        });
        return v_l8365_pic.clone();
        Default::default()
    }
    fn f_processInstruments(&mut self, mut v_l4049_delt: f64) -> f64 {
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
    fn f_processSound(&mut self, mut v_l3745_delt: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l3745_delt;
            self.f_processInstruments(arg_0)
        });
        let _ = ({
            let arg_0: f64 = v_l3745_delt;
            self.f_inferTempo(arg_0)
        });
        f64::NAN
    }
    fn f_render(&mut self, mut v_l10418_index: f64) -> f64 {
        v_l10418_index = ((132.0) - (v_l10418_index));
        self.v_i = (((v_l10418_index) + (self.v_pos)) % (132.0));
        self.v_h = (self.v_hues.clone()).get(self.v_i);
        self.v_v = (self.v_vals.clone()).get(self.v_i);
        self.v_v = ((self.v_v) * (self.v_v));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_showNumberBeatSensitivity(&mut self) -> f64 {
        return self.v_beatSensitivity;
        f64::NAN
    }
    fn f_showNumberbpmSpeedFactor(&mut self) -> f64 {
        return self.v_BPMspeedFactor;
        f64::NAN
    }
    fn f_simulateSound(&mut self) -> f64 {
        self.v_t1 = self.pb.time(((10.0) / (65.536)));
        self.v_maxFrequency =
            (((2000.0) * ((1.0) + (wave(self.v_t1)))) * ((0.7) + (self.pb.random(0.3))));
        self.v_maxFrequencyMagnitude = f64::ln(
            ((1.05)
                + (((wave(((17.0) * (self.v_t1)))) * (wave(((19.0) * (self.v_t1)))))
                    * (wave(((23.0) * (self.v_t1)))))),
        );
        self.v_maxFrequencyMagnitude =
            ((self.v_maxFrequencyMagnitude) * ((0.7) + (self.pb.random(0.3))));
        f64::NAN
    }
    fn f_sliderBeatSensitivity(&mut self, mut v_l3259__v: f64) -> f64 {
        self.v_beatSensitivity = v_l3259__v;
        f64::NAN
    }
    fn f_sliderBpmSpeedFactor(&mut self, mut v_l3384__v: f64) -> f64 {
        self.v_BPMspeedFactor = v_l3384__v;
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
