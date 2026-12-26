// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/tno34uLKqLtBjuNRD
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: ca4f4d2a95919079817e70d3c610ac08fcc15ddcf067a3a5958b7766b6e732aa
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
    id: "pixelblaze:ca4f4d2a95919079817e70d3c610ac08fcc15ddcf067a3a5958b7766b6e732aa",
    name: "A Peak Integrator",
    source: "Pixelblaze",
    sha256: Some("e581410a9c63c81df876935ff71d6d91d6ea877251aa0a9c3e392fab5f93356b"),
    audio: true,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Integration Time", "number", 0, 100, 50),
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
    v_ADebug: f64,
    v_AFinal: f64,
    v_AvLong: Buffer,
    v_AvShort: Buffer,
    v_DebugMode: f64,
    v_DeltaArray: Buffer,
    v_DeltaCnt: f64,
    v_Integrate: f64,
    v_L3Index: Buffer,
    v_Last3Seconds: Buffer,
    v_LastBin: f64,
    v_LedMags: Buffer,
    v_LedTimes: Buffer,
    v_LedsPerBin: f64,
    v_LongEHistCnt: Buffer,
    v_LongEHistory: Buffer,
    v_LongRunningTotals: Buffer,
    v_MaxEnergyChannel: f64,
    v_MaxIntent: Buffer,
    v_MaxfEnergy: f64,
    v_OnBeat: f64,
    v_PeakCenterTimes: Buffer,
    v_PeakEHistCnt: Buffer,
    v_PeakHistory: Buffer,
    v_PeakMagnitudes: Buffer,
    v_PeakPeriod: Buffer,
    v_PeakTriggers: Buffer,
    v_Peaking: Buffer,
    v_SampleCnt: f64,
    v_SampleTime: f64,
    v_ShortEHistCnt: Buffer,
    v_ShortEHistory: Buffer,
    v_ShortRunningTotals: Buffer,
    v_TimePassed: f64,
    v_binindex: f64,
    v_bins: f64,
    v_deltaArraySamples: f64,
    v_energyAverage: f64,
    v_frametime: f64,
    v_frequencyData: Buffer,
    v_hue: f64,
    v_indextime: f64,
    v_indx: f64,
    v_l3time: f64,
    v_lastf: f64,
    v_ledindex: f64,
    v_lindex: f64,
    v_livecount: f64,
    v_longsamplelength: f64,
    v_mag: f64,
    v_magfill: f64,
    v_magwidth: f64,
    v_maxFrequency: f64,
    v_maxFrequencyMagnitude: f64,
    v_minpeak: f64,
    v_nAveragesOK: f64,
    v_nPeaksOK: f64,
    v_offtime: f64,
    v_peaksamples: f64,
    v_prevFFT: Buffer,
    v_pulsetime: f64,
    v_secondcolor: f64,
    v_shortsamplelength: f64,
    v_t: f64,
    v_time: f64,
    v_timer: f64,
    v_totaldelta: f64,
    v_totaltime: f64,
    v_x: f64,
    v_y: f64,
    v_zerotime: f64,
    v_zerowidth: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_ADebug = f64::NAN;
        self.v_AFinal = f64::NAN;
        self.v_DebugMode = f64::NAN;
        self.v_DeltaCnt = f64::NAN;
        self.v_Integrate = f64::NAN;
        self.v_LastBin = f64::NAN;
        self.v_LedsPerBin = f64::NAN;
        self.v_MaxEnergyChannel = f64::NAN;
        self.v_MaxfEnergy = f64::NAN;
        self.v_OnBeat = f64::NAN;
        self.v_SampleCnt = f64::NAN;
        self.v_SampleTime = f64::NAN;
        self.v_TimePassed = f64::NAN;
        self.v_binindex = f64::NAN;
        self.v_bins = f64::NAN;
        self.v_deltaArraySamples = f64::NAN;
        self.v_energyAverage = f64::NAN;
        self.v_frametime = f64::NAN;
        self.v_hue = f64::NAN;
        self.v_indextime = f64::NAN;
        self.v_indx = f64::NAN;
        self.v_l3time = f64::NAN;
        self.v_lastf = f64::NAN;
        self.v_ledindex = f64::NAN;
        self.v_lindex = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_longsamplelength = f64::NAN;
        self.v_mag = f64::NAN;
        self.v_magfill = f64::NAN;
        self.v_magwidth = f64::NAN;
        self.v_maxFrequency = f64::NAN;
        self.v_maxFrequencyMagnitude = f64::NAN;
        self.v_minpeak = f64::NAN;
        self.v_nAveragesOK = f64::NAN;
        self.v_nPeaksOK = f64::NAN;
        self.v_offtime = f64::NAN;
        self.v_peaksamples = f64::NAN;
        self.v_pulsetime = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_shortsamplelength = f64::NAN;
        self.v_t = f64::NAN;
        self.v_time = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_totaldelta = f64::NAN;
        self.v_totaltime = f64::NAN;
        self.v_x = f64::NAN;
        self.v_y = f64::NAN;
        self.v_zerotime = f64::NAN;
        self.v_zerowidth = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_time = 0.0;
        self.v_Integrate = 1.0;
        self.v_DebugMode = 0.0;
        self.v_frequencyData = Buffer::zeros(32.0);
        self.v_prevFFT = Buffer::zeros(32.0);
        self.v_bins = 8.0;
        self.v_AvLong = Buffer::zeros(self.v_bins);
        self.v_AvShort = Buffer::zeros(self.v_bins);
        self.v_shortsamplelength = 12.0;
        self.v_longsamplelength = 64.0;
        self.v_peaksamples = 64.0;
        self.v_PeakPeriod = Buffer::zeros(self.v_bins);
        self.v_minpeak = 4.0;
        self.v_LongEHistCnt = Buffer::zeros(self.v_bins);
        self.v_ShortEHistCnt = Buffer::zeros(self.v_bins);
        self.v_PeakEHistCnt = Buffer::zeros(self.v_bins);
        self.v_LongRunningTotals = Buffer::zeros(self.v_bins);
        self.v_ShortRunningTotals = Buffer::zeros(self.v_bins);
        self.v_LongEHistory = Buffer::zeros(((self.v_bins) * (self.v_longsamplelength)));
        self.v_ShortEHistory = Buffer::zeros(((self.v_bins) * (self.v_shortsamplelength)));
        self.v_PeakHistory = Buffer::zeros(((self.v_bins) * (self.v_peaksamples)));
        self.v_PeakCenterTimes = Buffer::zeros(((self.v_bins) * (self.v_peaksamples)));
        self.v_Peaking = Buffer::zeros(self.v_bins);
        self.v_PeakTriggers = Buffer::zeros(self.v_bins);
        self.v_PeakMagnitudes = Buffer::zeros(self.v_bins);
        self.v_l3time = 150.0;
        self.v_Last3Seconds = Buffer::zeros(((self.v_bins) * (self.v_l3time)));
        self.v_L3Index = Buffer::zeros(self.v_bins);
        self.v_nAveragesOK = 0.0;
        self.v_nPeaksOK = 0.0;
        self.v_DeltaArray = Buffer::zeros(300.0);
        self.v_deltaArraySamples = 300.0;
        self.v_DeltaCnt = 0.0;
        self.v_SampleCnt = 0.0;
        self.v_SampleTime = 30.0;
        self.v_MaxfEnergy = 0.0;
        self.v_MaxEnergyChannel = 0.0;
        self.v_ADebug = 0.0;
        self.v_zerowidth = 0.0;
        self.v_MaxIntent = Buffer::zeros(self.v_bins);
        self.v_totaltime = 0.0;
        self.v_pulsetime = 0.0;
        self.v_offtime = 0.0;
        self.v_lastf = 0.0;
        self.v_totaldelta = 0.0;
        self.v_frametime = 0.0;
        self.v_OnBeat = 0.0;
        self.v_LedTimes = Buffer::zeros(self.v_bins);
        self.v_LedMags = Buffer::zeros(self.v_bins);
        self.v_LedsPerBin = ((144.0) / (self.v_bins));
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderIntegrationTime(arg_0)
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
    fn f_AddPulseWidth(&mut self, mut v_l5223_index: f64) -> f64 {
        self.v_zerotime = ({
            let arg_0: f64 = (self.v_PeakTriggers.clone()).get(f64::trunc(v_l5223_index));
            let arg_1: f64 = (self.v_L3Index.clone()).get(f64::trunc(v_l5223_index));
            self.f_Decr(arg_0, arg_1, 32768.0)
        });
        self.v_zerotime = pb::modulo(self.v_zerotime, ((20.0) * (self.v_l3time)));
        self.v_time = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !pb::truth(
                    (if (self.v_time) < (self.v_zerotime) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_time = ((self.v_time) + (20.0));
                self.v_indextime =
                    (((self.v_L3Index.clone()).get(f64::trunc(v_l5223_index))) + (self.v_time));
                if pb::truth((if (self.v_indextime) < (0.0) { 1.0 } else { 0.0 })) {
                    self.v_indextime = ((self.v_indextime) + (32768.0));
                }
                self.v_indx = pb::modulo(((self.v_indextime) / (20.0)), self.v_l3time);
                let _ = ({
                    let buf = self.v_Last3Seconds.clone();
                    let key = f64::trunc((((v_l5223_index) * (self.v_l3time)) + (self.v_indx)));
                    let val = 0.0;
                    buf.set(key, val)
                });
                if pb::truth((if (self.v_time) > (3000.0) { 1.0 } else { 0.0 })) {
                    break;
                }
            }
        }
        let _ = ({
            let buf = self.v_L3Index.clone();
            let key = f64::trunc(self.v_x);
            let val = ((buf.get(key)) + (self.v_time));
            buf.set(key, val)
        });
        if pb::truth(
            (if ((self.v_L3Index.clone()).get(v_l5223_index)) < (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let buf = self.v_L3Index.clone();
                let key = v_l5223_index;
                let val = ((buf.get(key)) + (32768.0));
                buf.set(key, val)
            });
        }
        self.v_magwidth = ({
            let arg_0: f64 = self.v_totaltime;
            let arg_1: f64 = (self.v_PeakTriggers.clone()).get(f64::trunc(v_l5223_index));
            self.f_Decr(arg_0, arg_1, 32768.0)
        });
        self.v_magfill = (self.v_PeakMagnitudes.clone()).get(f64::trunc(v_l5223_index));
        if pb::truth(
            (if ((self.v_MaxIntent.clone()).get(f64::trunc(v_l5223_index))) < (self.v_magfill) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let buf = self.v_MaxIntent.clone();
                let key = f64::trunc(v_l5223_index);
                let val = self.v_magfill;
                buf.set(key, val)
            });
        }
        self.v_time = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !pb::truth(
                    (if (self.v_time) < (self.v_magwidth) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_time = ((self.v_time) + (20.0));
                self.v_indextime =
                    (((self.v_L3Index.clone()).get(f64::trunc(v_l5223_index))) + (self.v_time));
                if pb::truth((if (self.v_indextime) < (0.0) { 1.0 } else { 0.0 })) {
                    self.v_indextime = ((self.v_indextime) + (32768.0));
                }
                self.v_indx = pb::modulo(((self.v_indextime) / (20.0)), self.v_l3time);
                let _ = ({
                    let buf = self.v_Last3Seconds.clone();
                    let key = f64::trunc((((v_l5223_index) * (self.v_l3time)) + (self.v_indx)));
                    let val = self.v_magfill;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_LedTimes.clone();
                    let key = f64::trunc(self.v_x);
                    let val = ((buf.get(key)) + ((self.v_Integrate) * (200.0)));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_LedMags.clone();
                    let key = f64::trunc(self.v_x);
                    let val = ((self.v_magfill)
                        / ((self.v_MaxIntent.clone()).get(f64::trunc(v_l5223_index))));
                    buf.set(key, val)
                });
            }
        }
        let _ = ({
            let buf = self.v_L3Index.clone();
            let key = f64::trunc(v_l5223_index);
            let val = ((buf.get(key)) + (self.v_magwidth));
            buf.set(key, val)
        });
        if pb::truth(
            (if ((self.v_L3Index.clone()).get(f64::trunc(self.v_x))) < (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let buf = self.v_L3Index.clone();
                let key = f64::trunc(self.v_x);
                let val = ((buf.get(key)) + (32768.0));
                buf.set(key, val)
            });
        }
        f64::NAN
    }
    fn f_Decr(
        &mut self,
        mut v_l6683_val: f64,
        mut v_l6683_vsub: f64,
        mut v_l6683_roll: f64,
    ) -> f64 {
        self.v_t = ((v_l6683_val) - (v_l6683_vsub));
        if pb::truth((if (self.v_t) < (0.0) { 1.0 } else { 0.0 })) {
            self.v_t = ((self.v_t) + (v_l6683_roll));
        }
        return self.v_t;
        f64::NAN
    }
    fn f_UpdateFreqs(&mut self, mut v_l1323_delta: f64) -> f64 {
        let mut v_l1323_binoff: f64 = f64::NAN;
        let mut v_l1323_c: f64 = f64::NAN;
        let mut v_l1323_cnt: f64 = f64::NAN;
        self.v_SampleCnt = ((self.v_SampleCnt) + (v_l1323_delta));
        if pb::truth(
            (if (self.v_SampleCnt) < (self.v_SampleTime) {
                1.0
            } else {
                0.0
            }),
        ) {
            return f64::NAN;
        }
        self.v_AFinal = self.v_SampleCnt;
        if pb::truth(self.v_DebugMode) {
            return f64::NAN;
        }
        if pb::truth(
            (if ((self.v_LongEHistory.clone()).get(0.0)) > ((self.v_longsamplelength) / (2.0)) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_nAveragesOK = 1.0;
        }
        self.v_SampleCnt = 0.0;
        self.v_MaxfEnergy = 0.0;
        let _ = ({
            self.v_x = 0.0;
            self.v_x
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_x;
                        self.v_x += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (self.v_x) < (self.v_bins) { 1.0 } else { 0.0 })) {
                    break;
                }
                v_l1323_cnt = 0.0;
                v_l1323_binoff = ((32.0) / (self.v_bins));
                let _ = ({
                    self.v_y = ((self.v_x) * (self.v_bins));
                    self.v_y
                });
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = self.v_y;
                                self.v_y += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (self.v_y) < (((self.v_x) * (self.v_bins)) + (v_l1323_binoff)) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        v_l1323_c = (self.v_frequencyData.clone()).get(f64::trunc(self.v_x));
                        let _ = ({
                            let buf = self.v_prevFFT.clone();
                            let key = f64::trunc(self.v_x);
                            let val = v_l1323_c;
                            buf.set(key, val)
                        });
                        v_l1323_c = ((f64::ln(((1.0) + ((10000.0) * (v_l1323_c))))) * (2.0));
                        if pb::truth(
                            (if (v_l1323_c) > (self.v_MaxfEnergy) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            self.v_MaxfEnergy = max(v_l1323_c, self.v_MaxfEnergy);
                            self.v_MaxEnergyChannel = self.v_x;
                        }
                        if pb::truth(
                            (if ((v_l1323_c) - ((self.v_prevFFT.clone()).get(f64::trunc(self.v_x))))
                                > (0.0)
                            {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            v_l1323_cnt = ((v_l1323_cnt) + (v_l1323_c));
                        }
                    }
                }
                v_l1323_cnt = ((v_l1323_cnt) / (16.0));
                self.v_LastBin = v_l1323_cnt;
                let _ = ({
                    let buf = self.v_LongRunningTotals.clone();
                    let key = f64::trunc(self.v_x);
                    let val = ((buf.get(key))
                        - ((self.v_LongEHistory.clone()).get(f64::trunc(
                            (((self.v_x) * (self.v_longsamplelength))
                                + ((self.v_LongEHistCnt.clone()).get(f64::trunc(self.v_x)))),
                        ))));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_LongRunningTotals.clone();
                    let key = f64::trunc(self.v_x);
                    let val = ((buf.get(key)) + (v_l1323_cnt));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_LongEHistory.clone();
                    let key = f64::trunc(
                        (((self.v_x) * (self.v_longsamplelength))
                            + ((self.v_LongEHistCnt.clone()).get(f64::trunc(self.v_x)))),
                    );
                    let val = v_l1323_cnt;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_AvLong.clone();
                    let key = f64::trunc(self.v_x);
                    let val = (((self.v_LongRunningTotals.clone()).get(f64::trunc(self.v_x)))
                        / (self.v_longsamplelength));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_LongEHistCnt.clone();
                    let key = f64::trunc(self.v_x);
                    let val = pb::modulo(
                        (((self.v_LongEHistCnt.clone()).get(f64::trunc(self.v_x))) + (1.0)),
                        self.v_longsamplelength,
                    );
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_ShortRunningTotals.clone();
                    let key = f64::trunc(self.v_x);
                    let val = ((buf.get(key))
                        - ((self.v_ShortEHistory.clone()).get(f64::trunc(
                            (((self.v_x) * (self.v_shortsamplelength))
                                + ((self.v_ShortEHistCnt.clone()).get(f64::trunc(self.v_x)))),
                        ))));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_ShortRunningTotals.clone();
                    let key = f64::trunc(self.v_x);
                    let val = ((buf.get(key)) + (v_l1323_cnt));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_ShortEHistory.clone();
                    let key = f64::trunc(
                        (((self.v_x) * (self.v_shortsamplelength))
                            + ((self.v_ShortEHistCnt.clone()).get(f64::trunc(self.v_x)))),
                    );
                    let val = v_l1323_cnt;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_AvShort.clone();
                    let key = f64::trunc(self.v_x);
                    let val = (((self.v_ShortRunningTotals.clone()).get(f64::trunc(self.v_x)))
                        / (self.v_shortsamplelength));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_ShortEHistCnt.clone();
                    let key = f64::trunc(self.v_x);
                    let val = pb::modulo(
                        (((self.v_ShortEHistCnt.clone()).get(f64::trunc(self.v_x))) + (1.0)),
                        self.v_shortsamplelength,
                    );
                    buf.set(key, val)
                });
                if pb::truth(
                    (if ((self.v_AvShort.clone()).get(0.0)) < (0.5) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    return f64::NAN;
                }
                if pb::truth(
                    (if ((self.v_PeakHistory.clone()).get(f64::trunc(
                        (((self.v_x) * (self.v_peaksamples))
                            + ((self.v_PeakEHistCnt.clone()).get(f64::trunc(self.v_x)))),
                    ))) < (v_l1323_cnt)
                    {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_PeakHistory.clone();
                        let key = f64::trunc(
                            (((self.v_x) * (self.v_peaksamples))
                                + ((self.v_PeakEHistCnt.clone()).get(f64::trunc(self.v_x)))),
                        );
                        let val = v_l1323_cnt;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_PeakCenterTimes.clone();
                        let key = f64::trunc(
                            (((self.v_x) * (self.v_peaksamples))
                                + ((self.v_PeakEHistCnt.clone()).get(f64::trunc(self.v_x)))),
                        );
                        let val = self.v_totaltime;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_PeakPeriod.clone();
                        let key = f64::trunc(self.v_x);
                        let val = ((buf.get(key)) + (self.v_minpeak));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_PeakMagnitudes.clone();
                        let key = f64::trunc(self.v_x);
                        let val = v_l1323_cnt;
                        buf.set(key, val)
                    });
                    if pb::truth(
                        (if !pb::truth((self.v_Peaking.clone()).get(f64::trunc(self.v_x))) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        let _ = ({
                            let buf = self.v_Peaking.clone();
                            let key = f64::trunc(self.v_x);
                            let val = 1.0;
                            buf.set(key, val)
                        });
                        let _ = ({
                            let buf = self.v_PeakTriggers.clone();
                            let key = f64::trunc(self.v_x);
                            let val = self.v_totaltime;
                            buf.set(key, val)
                        });
                    }
                }
                if pb::truth((self.v_Peaking.clone()).get(f64::trunc(self.v_x))) {
                    self.v_TimePassed = ({
                        let arg_0: f64 = self.v_totaltime;
                        let arg_1: f64 = (self.v_PeakCenterTimes.clone()).get(f64::trunc(
                            (((self.v_x) * (self.v_peaksamples))
                                + ((self.v_PeakEHistCnt.clone()).get(f64::trunc(self.v_x)))),
                        ));
                        self.f_Decr(arg_0, arg_1, 32768.0)
                    });
                    if pb::truth(
                        (if (self.v_TimePassed)
                            > (((self.v_PeakPeriod.clone()).get(f64::trunc(self.v_x))) * (10.0))
                        {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        if pb::truth(
                            (if ((self.v_PeakHistory.clone()).get(f64::trunc(
                                (((self.v_x) * (self.v_peaksamples))
                                    + ((self.v_PeakEHistCnt.clone()).get(f64::trunc(self.v_x)))),
                            ))) < (((self.v_AvShort.clone()).get(f64::trunc(self.v_x))) * (1.3))
                            {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            let _ = ({
                                let arg_0: f64 = self.v_x;
                                self.f_AddPulseWidth(arg_0)
                            });
                            let _ = ({
                                let buf = self.v_PeakEHistCnt.clone();
                                let key = f64::trunc(self.v_x);
                                let val = pb::modulo(
                                    (((self.v_PeakEHistCnt.clone()).get(f64::trunc(self.v_x)))
                                        + (1.0)),
                                    self.v_peaksamples,
                                );
                                buf.set(key, val)
                            });
                            let _ = ({
                                let buf = self.v_PeakHistory.clone();
                                let key = f64::trunc(
                                    (((self.v_x) * (self.v_peaksamples))
                                        + ((self.v_PeakEHistCnt.clone())
                                            .get(f64::trunc(self.v_x)))),
                                );
                                let val = (self.v_AvShort.clone()).get(f64::trunc(self.v_x));
                                buf.set(key, val)
                            });
                            let _ = ({
                                let buf = self.v_Peaking.clone();
                                let key = f64::trunc(self.v_x);
                                let val = 0.0;
                                buf.set(key, val)
                            });
                            let _ = ({
                                let buf = self.v_PeakPeriod.clone();
                                let key = f64::trunc(self.v_x);
                                let val = self.v_shortsamplelength;
                                buf.set(key, val)
                            });
                        } else {
                            if pb::truth(
                                (if (self.v_TimePassed) > (400.0) {
                                    1.0
                                } else {
                                    0.0
                                }),
                            ) {
                                let _ = ({
                                    let buf = self.v_PeakHistory.clone();
                                    let key = f64::trunc(
                                        (((self.v_x) * (self.v_peaksamples))
                                            + ((self.v_PeakEHistCnt.clone())
                                                .get(f64::trunc(self.v_x)))),
                                    );
                                    let val = (self.v_AvShort.clone()).get(f64::trunc(self.v_x));
                                    buf.set(key, val)
                                });
                                let _ = ({
                                    let buf = self.v_Peaking.clone();
                                    let key = f64::trunc(self.v_x);
                                    let val = 0.0;
                                    buf.set(key, val)
                                });
                                let _ = ({
                                    let buf = self.v_PeakPeriod.clone();
                                    let key = f64::trunc(self.v_x);
                                    let val = self.v_shortsamplelength;
                                    buf.set(key, val)
                                });
                            }
                        }
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l6906_delta: f64) -> f64 {
        self.v_totaltime = ((self.v_totaltime) + (v_l6906_delta));
        if pb::truth((if (self.v_totaltime) < (0.0) { 1.0 } else { 0.0 })) {
            self.v_totaltime = ((self.v_totaltime) + (32768.0));
        }
        let _ = ({
            let arg_0: f64 = self.v_totaldelta;
            self.f_UpdateFreqs(arg_0)
        });
        self.v_totaldelta = v_l6906_delta;
        self.v_frametime = v_l6906_delta;
        f64::NAN
    }
    fn f_render(&mut self, mut v_l7306_index: f64) -> f64 {
        self.v_binindex = ((v_l7306_index) / (self.v_LedsPerBin));
        self.v_ledindex =
            (((self.v_binindex) - (f64::floor(self.v_binindex))) * (self.v_LedsPerBin));
        if pb::truth(
            (if ((self.v_LedTimes.clone()).get(f64::trunc(self.v_binindex))) == (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                self.pb.hsv(0.0, 0.0, 0.0);
                f64::NAN
            });
            return f64::NAN;
        }
        let _ = ({
            let buf = self.v_LedTimes.clone();
            let key = f64::trunc(self.v_binindex);
            let val = ((buf.get(key)) - (self.v_frametime));
            buf.set(key, val)
        });
        if pb::truth(
            (if ((self.v_LedTimes.clone()).get(f64::trunc(self.v_binindex))) < (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let buf = self.v_LedTimes.clone();
                let key = f64::trunc(self.v_binindex);
                let val = 0.0;
                buf.set(key, val)
            });
        }
        self.v_lindex = (((self.v_L3Index.clone()).get(f64::trunc(self.v_binindex))) - (20.0));
        if pb::truth((if (v_l7306_index) < (0.0) { 1.0 } else { 0.0 })) {
            self.v_lindex = ((self.v_lindex) + (32768.0));
        }
        self.v_lindex = pb::modulo(
            ({
                v_l7306_index = ((v_l7306_index) / (20.0));
                v_l7306_index
            }),
            self.v_l3time,
        );
        self.v_mag = (self.v_LedMags.clone()).get(f64::trunc(self.v_binindex));
        self.v_hue = ((self.v_ledindex) / (self.v_LedsPerBin));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ((self.v_binindex) / (8.0)),
                self.v_mag,
                ((self.v_mag) / (3.0)),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderIntegrationTime(&mut self, mut v_l82_v: f64) -> f64 {
        self.v_Integrate = v_l82_v;
        f64::NAN
    }
}
