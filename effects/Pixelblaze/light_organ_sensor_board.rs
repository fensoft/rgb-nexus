// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/YezrqhTE26wNmBRJy
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 1815639a2d3ced03b50fac5751ba94355d787c996ba95388342fc7d008118a2b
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
    id: "pixelblaze:1815639a2d3ced03b50fac5751ba94355d787c996ba95388342fc7d008118a2b",
    name: "Light Organ -- sensor board",
    source: "Pixelblaze",
    sha256: Some("c05307fa01dabc9a239e9fcdd9c306c0ae466cad0022e9239d25074f649ba894"),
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
    v_Ltma: f64,
    v_Stma: f64,
    v_avgBass: Buffer,
    v_avgHigh: Buffer,
    v_avgLow: Buffer,
    v_avgLtma: Buffer,
    v_avgMid: Buffer,
    v_avgStma: Buffer,
    v_band: f64,
    v_bandpeak: f64,
    v_bar2: f64,
    v_bar3: f64,
    v_barwidth: f64,
    v_barwidthsum: f64,
    v_bassbarwidth: f64,
    v_beat: f64,
    v_bndavgBass: f64,
    v_bndavgHigh: f64,
    v_bndavgLow: f64,
    v_bndavgMid: f64,
    v_bndmaxBass: f64,
    v_bndmaxHigh: f64,
    v_bndmaxLow: f64,
    v_bndmaxMid: f64,
    v_clr: Buffer,
    v_color: f64,
    v_energyAverage: f64,
    v_frequencyData: Buffer,
    v_gain: f64,
    v_gainBass: f64,
    v_gainHigh: f64,
    v_gainLow: f64,
    v_gainMid: f64,
    v_highbarwidth: f64,
    v_i: f64,
    v_j: f64,
    v_livecount: f64,
    v_lowbarwidth: f64,
    v_maBass: f64,
    v_maHigh: f64,
    v_maLow: f64,
    v_maMid: f64,
    v_mag: Buffer,
    v_maxFrequency: f64,
    v_maxFrequencyMagnitude: f64,
    v_midbarwidth: f64,
    v_pattern: f64,
    v_pcount: f64,
    v_peak: f64,
    v_peakBass: f64,
    v_peakHigh: f64,
    v_peakLow: f64,
    v_peakMid: f64,
    v_pxmagBass: f64,
    v_pxmagBassOld: f64,
    v_pxmagHigh: f64,
    v_pxmagLow: f64,
    v_pxmagMid: f64,
    v_random1: f64,
    v_random2: f64,
    v_random3: f64,
    v_random4: f64,
    v_random5: f64,
    v_realindex: f64,
    v_s: f64,
    v_secondcolor: f64,
    v_sum: f64,
    v_sumBass: f64,
    v_sumHigh: f64,
    v_sumLow: f64,
    v_sumLtma: f64,
    v_sumMid: f64,
    v_sumStma: f64,
    v_t: f64,
    v_tcnt: f64,
    v_threshold: f64,
    v_timer: f64,
    v_timerBand: f64,
    v_timerLtma: f64,
    v_timerStma: f64,
    v_timerpeak: f64,
    v_white: f64,
    v_windowBand: f64,
    v_windowLtma: f64,
    v_windowStma: f64,
    v_y: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_Ltma = f64::NAN;
        self.v_Stma = f64::NAN;
        self.v_band = f64::NAN;
        self.v_bandpeak = f64::NAN;
        self.v_bar2 = f64::NAN;
        self.v_bar3 = f64::NAN;
        self.v_barwidth = f64::NAN;
        self.v_barwidthsum = f64::NAN;
        self.v_bassbarwidth = f64::NAN;
        self.v_beat = f64::NAN;
        self.v_bndavgBass = f64::NAN;
        self.v_bndavgHigh = f64::NAN;
        self.v_bndavgLow = f64::NAN;
        self.v_bndavgMid = f64::NAN;
        self.v_bndmaxBass = f64::NAN;
        self.v_bndmaxHigh = f64::NAN;
        self.v_bndmaxLow = f64::NAN;
        self.v_bndmaxMid = f64::NAN;
        self.v_color = f64::NAN;
        self.v_energyAverage = f64::NAN;
        self.v_gain = f64::NAN;
        self.v_gainBass = f64::NAN;
        self.v_gainHigh = f64::NAN;
        self.v_gainLow = f64::NAN;
        self.v_gainMid = f64::NAN;
        self.v_highbarwidth = f64::NAN;
        self.v_i = f64::NAN;
        self.v_j = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_lowbarwidth = f64::NAN;
        self.v_maBass = f64::NAN;
        self.v_maHigh = f64::NAN;
        self.v_maLow = f64::NAN;
        self.v_maMid = f64::NAN;
        self.v_maxFrequency = f64::NAN;
        self.v_maxFrequencyMagnitude = f64::NAN;
        self.v_midbarwidth = f64::NAN;
        self.v_pattern = f64::NAN;
        self.v_pcount = f64::NAN;
        self.v_peak = f64::NAN;
        self.v_peakBass = f64::NAN;
        self.v_peakHigh = f64::NAN;
        self.v_peakLow = f64::NAN;
        self.v_peakMid = f64::NAN;
        self.v_pxmagBass = f64::NAN;
        self.v_pxmagBassOld = f64::NAN;
        self.v_pxmagHigh = f64::NAN;
        self.v_pxmagLow = f64::NAN;
        self.v_pxmagMid = f64::NAN;
        self.v_random1 = f64::NAN;
        self.v_random2 = f64::NAN;
        self.v_random3 = f64::NAN;
        self.v_random4 = f64::NAN;
        self.v_random5 = f64::NAN;
        self.v_realindex = f64::NAN;
        self.v_s = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_sum = f64::NAN;
        self.v_sumBass = f64::NAN;
        self.v_sumHigh = f64::NAN;
        self.v_sumLow = f64::NAN;
        self.v_sumLtma = f64::NAN;
        self.v_sumMid = f64::NAN;
        self.v_sumStma = f64::NAN;
        self.v_t = f64::NAN;
        self.v_tcnt = f64::NAN;
        self.v_threshold = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_timerBand = f64::NAN;
        self.v_timerLtma = f64::NAN;
        self.v_timerStma = f64::NAN;
        self.v_timerpeak = f64::NAN;
        self.v_white = f64::NAN;
        self.v_windowBand = f64::NAN;
        self.v_windowLtma = f64::NAN;
        self.v_windowStma = f64::NAN;
        self.v_y = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_pxmagBass = 0.0;
        self.v_bndmaxBass = 0.0;
        self.v_bndmaxLow = 0.0;
        self.v_bndmaxMid = 0.0;
        self.v_bndmaxHigh = 0.0;
        self.v_peakBass = 0.0;
        self.v_peakLow = 0.0;
        self.v_peakMid = 0.0;
        self.v_peakHigh = 0.0;
        self.v_peak = 0.0;
        self.v_sumStma = 0.0;
        self.v_sumLtma = 0.0;
        self.v_sumBass = 0.0;
        self.v_sumLow = 0.0;
        self.v_sumMid = 0.0;
        self.v_sumHigh = 0.0;
        self.v_pattern = 0.0;
        self.v_timerpeak = 0.0;
        self.v_beat = 0.0;
        self.v_pcount = 0.0;
        self.v_tcnt = 0.0;
        self.v_barwidth = 0.0;
        self.v_t = 0.0;
        self.v_random1 = 0.0;
        self.v_random4 = 0.0;
        self.v_random5 = 0.0;
        self.v_threshold = 0.0;
        self.v_frequencyData = Buffer::zeros(32.0);
        self.v_energyAverage = 0.0;
        self.v_maxFrequencyMagnitude = 0.0;
        self.v_y = 3.0;
        self.v_s = 1.0;
        self.v_mag = Buffer::zeros(6.0);
        self.v_clr = Buffer::zeros(6.0);
        self.v_windowLtma = 200.0;
        self.v_windowStma = 25.0;
        self.v_windowBand = 8.0;
        self.v_avgBass = Buffer::zeros(((self.v_windowBand) + (1.0)));
        self.v_avgLow = Buffer::zeros(((self.v_windowBand) + (1.0)));
        self.v_avgMid = Buffer::zeros(((self.v_windowBand) + (1.0)));
        self.v_avgHigh = Buffer::zeros(((self.v_windowBand) + (1.0)));
        self.v_avgLtma = Buffer::zeros(((self.v_windowLtma) + (1.0)));
        self.v_avgStma = Buffer::zeros(((self.v_windowStma) + (1.0)));
        self.v_timerLtma = 5000.0;
        self.v_timerStma = 5000.0;
        self.v_timerBand = 5000.0;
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
    fn f_beforeRender(&mut self, mut v_l4439_delta: f64) -> f64 {
        self.v_pxmagBassOld = self.v_pxmagBass;
        self.v_bndmaxBass = ((self.v_bndmaxBass) * (0.97));
        self.v_sum = 0.0;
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
                if !pb::truth((if (self.v_i) < (7.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                self.v_bndmaxBass = max(
                    (self.v_frequencyData.clone()).get(f64::trunc(self.v_i)),
                    self.v_bndmaxBass,
                );
                self.v_sum =
                    (((self.v_frequencyData.clone()).get(f64::trunc(self.v_i))) + (self.v_sum));
            }
        }
        self.v_bndavgBass = ((self.v_sum) / (7.0));
        self.v_bndmaxLow = ((self.v_bndmaxLow) * (0.97));
        self.v_sum = 0.0;
        let _ = ({
            self.v_i = 7.0;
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
                if !pb::truth((if (self.v_i) < (11.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                self.v_bndmaxLow = max(
                    (self.v_frequencyData.clone()).get(f64::trunc(self.v_i)),
                    self.v_bndmaxLow,
                );
                self.v_sum =
                    (((self.v_frequencyData.clone()).get(f64::trunc(self.v_i))) + (self.v_sum));
            }
        }
        self.v_bndavgLow = ((self.v_sum) / (4.0));
        self.v_bndmaxMid = ((self.v_bndmaxMid) * (0.97));
        self.v_sum = 0.0;
        let _ = ({
            self.v_i = 11.0;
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
                if !pb::truth((if (self.v_i) < (19.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                self.v_bndmaxMid = max(
                    (self.v_frequencyData.clone()).get(f64::trunc(self.v_i)),
                    self.v_bndmaxMid,
                );
                self.v_sum =
                    (((self.v_frequencyData.clone()).get(f64::trunc(self.v_i))) + (self.v_sum));
            }
        }
        self.v_bndavgMid = ((self.v_sum) / (8.0));
        self.v_bndmaxHigh = ((self.v_bndmaxHigh) * (0.97));
        self.v_sum = 0.0;
        let _ = ({
            self.v_i = 19.0;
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
                self.v_bndmaxHigh = max(
                    (self.v_frequencyData.clone()).get(f64::trunc(self.v_i)),
                    self.v_bndmaxHigh,
                );
                self.v_sum =
                    (((self.v_frequencyData.clone()).get(f64::trunc(self.v_i))) + (self.v_sum));
            }
        }
        self.v_bndavgHigh = ((self.v_sum) / (13.0));
        self.v_timerStma = ((self.v_timerStma) + (v_l4439_delta));
        if pb::truth(
            (if (self.v_timerStma) > (120.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                self.v_j = self.v_windowStma;
                self.v_j
            });
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !initial {
                        let _ = ({
                            let old = self.v_j;
                            self.v_j -= 1.0;
                            old
                        });
                    }
                    initial = false;
                    if !pb::truth((if (self.v_j) > (0.0) { 1.0 } else { 0.0 })) {
                        break;
                    }
                    let _ = ({
                        let buf = self.v_avgStma.clone();
                        let key = f64::trunc(self.v_j);
                        let val = (self.v_avgStma.clone()).get(f64::trunc(((self.v_j) - (1.0))));
                        buf.set(key, val)
                    });
                }
            }
            let _ = ({
                let buf = self.v_avgStma.clone();
                let key = 0.0;
                let val = self.v_energyAverage;
                buf.set(key, val)
            });
            self.v_sumStma = (((self.v_sumStma) + ((self.v_avgStma.clone()).get(0.0)))
                - ((self.v_avgStma.clone()).get(f64::trunc(self.v_windowStma))));
            self.v_Stma = ((self.v_sumStma) / (self.v_windowStma));
            self.v_timerStma = 0.0;
        }
        self.v_timerLtma = ((self.v_timerLtma) + (v_l4439_delta));
        if pb::truth(
            (if (self.v_timerLtma) > (630.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                self.v_j = self.v_windowLtma;
                self.v_j
            });
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !initial {
                        let _ = ({
                            let old = self.v_j;
                            self.v_j -= 1.0;
                            old
                        });
                    }
                    initial = false;
                    if !pb::truth((if (self.v_j) > (0.0) { 1.0 } else { 0.0 })) {
                        break;
                    }
                    let _ = ({
                        let buf = self.v_avgLtma.clone();
                        let key = f64::trunc(self.v_j);
                        let val = (self.v_avgLtma.clone()).get(f64::trunc(((self.v_j) - (1.0))));
                        buf.set(key, val)
                    });
                }
            }
            let _ = ({
                let buf = self.v_avgLtma.clone();
                let key = 0.0;
                let val = self.v_energyAverage;
                buf.set(key, val)
            });
            self.v_sumLtma = (((self.v_sumLtma) + ((self.v_avgLtma.clone()).get(0.0)))
                - ((self.v_avgLtma.clone()).get(f64::trunc(self.v_windowLtma))));
            self.v_Ltma = ((self.v_sumLtma) / (self.v_windowLtma));
            if pb::truth((if (self.v_Ltma) < (0.002) { 1.0 } else { 0.0 })) {
                self.v_Ltma = 0.002;
            }
            self.v_timerLtma = 0.0;
        }
        self.v_timerBand = ((self.v_timerBand) + (v_l4439_delta));
        if pb::truth(
            (if (self.v_timerBand) > (250.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                self.v_j = self.v_windowBand;
                self.v_j
            });
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !initial {
                        let _ = ({
                            let old = self.v_j;
                            self.v_j -= 1.0;
                            old
                        });
                    }
                    initial = false;
                    if !pb::truth((if (self.v_j) > (0.0) { 1.0 } else { 0.0 })) {
                        break;
                    }
                    let _ = ({
                        let buf = self.v_avgBass.clone();
                        let key = f64::trunc(self.v_j);
                        let val = (self.v_avgBass.clone()).get(f64::trunc(((self.v_j) - (1.0))));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_avgLow.clone();
                        let key = f64::trunc(self.v_j);
                        let val = (self.v_avgLow.clone()).get(f64::trunc(((self.v_j) - (1.0))));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_avgMid.clone();
                        let key = f64::trunc(self.v_j);
                        let val = (self.v_avgMid.clone()).get(f64::trunc(((self.v_j) - (1.0))));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_avgHigh.clone();
                        let key = f64::trunc(self.v_j);
                        let val = (self.v_avgHigh.clone()).get(f64::trunc(((self.v_j) - (1.0))));
                        buf.set(key, val)
                    });
                }
            }
            let _ = ({
                let buf = self.v_avgBass.clone();
                let key = 0.0;
                let val = self.v_bndavgBass;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_avgLow.clone();
                let key = 0.0;
                let val = self.v_bndavgLow;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_avgMid.clone();
                let key = 0.0;
                let val = self.v_bndavgMid;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_avgHigh.clone();
                let key = 0.0;
                let val = self.v_bndavgHigh;
                buf.set(key, val)
            });
            self.v_sumBass = (((self.v_sumBass) + ((self.v_avgBass.clone()).get(0.0)))
                - ((self.v_avgBass.clone()).get(f64::trunc(self.v_windowBand))));
            self.v_sumLow = (((self.v_sumLow) + ((self.v_avgLow.clone()).get(0.0)))
                - ((self.v_avgLow.clone()).get(f64::trunc(self.v_windowBand))));
            self.v_sumMid = (((self.v_sumMid) + ((self.v_avgMid.clone()).get(0.0)))
                - ((self.v_avgMid.clone()).get(f64::trunc(self.v_windowBand))));
            self.v_sumHigh = (((self.v_sumHigh) + ((self.v_avgHigh.clone()).get(0.0)))
                - ((self.v_avgHigh.clone()).get(f64::trunc(self.v_windowBand))));
            self.v_maBass = (((self.v_sumBass) * (self.v_y)) / (self.v_windowBand));
            self.v_maLow = (((self.v_sumLow) * (self.v_y)) / (self.v_windowBand));
            self.v_maMid = (((self.v_sumMid) * (self.v_y)) / (self.v_windowBand));
            self.v_maHigh = (((self.v_sumHigh) * (self.v_y)) / (self.v_windowBand));
            self.v_timerBand = 0.0;
        }
        self.v_bandpeak = self.v_maxFrequencyMagnitude;
        self.v_peak = max(self.v_bandpeak, self.v_peak);
        self.v_peakBass = max(self.v_bndmaxBass, self.v_peakBass);
        self.v_peakLow = max(self.v_bndmaxLow, self.v_peakLow);
        self.v_peakMid = max(self.v_bndmaxMid, self.v_peakMid);
        self.v_peakHigh = max(self.v_bndmaxHigh, self.v_peakHigh);
        if pb::truth(
            (if ((self.v_Stma) * (2.5)) < (self.v_Ltma) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_gain = 0.0;
            self.v_gainBass = 0.0;
            self.v_gainLow = 0.0;
            self.v_gainMid = 0.0;
            self.v_gainHigh = 0.0;
            self.v_timerLtma = 0.0;
            self.v_timerBand = 0.0;
            self.v_timerpeak = 0.0;
            self.v_pattern = ((self.v_pattern) + (2.0));
            if pb::truth((if (self.v_pattern) > (4.0) { 1.0 } else { 0.0 })) {
                self.v_pattern = 1.0;
            }
        } else {
            self.v_threshold = ((max(self.v_Stma, self.v_Ltma)) * (self.v_y));
            self.v_gain = ((1.0) / ((self.v_peak) - (self.v_threshold)));
            self.v_gain = pb::clamp(self.v_gain, 0.0, 1000.0);
            self.v_gainBass = ((1.0) / ((self.v_peakBass) - (self.v_maBass)));
            self.v_gainBass = pb::clamp(self.v_gainBass, 0.0, 1000.0);
            self.v_gainLow = ((1.0) / ((self.v_peakLow) - (self.v_maLow)));
            self.v_gainLow = pb::clamp(self.v_gainLow, 0.0, 1000.0);
            self.v_gainMid = ((1.0) / ((self.v_peakMid) - (self.v_maMid)));
            self.v_gainMid = pb::clamp(self.v_gainMid, 0.0, 1000.0);
            self.v_gainHigh = ((1.0) / ((self.v_peakHigh) - (self.v_maHigh)));
            self.v_gainHigh = pb::clamp(self.v_gainHigh, 0.0, 1000.0);
        }
        self.v_pxmagBass = (((self.v_bndmaxBass) - (self.v_maBass)) * (self.v_gainBass));
        if pb::truth((if (self.v_pxmagBass) < (0.0) { 1.0 } else { 0.0 })) {
            self.v_pxmagBass = 0.0;
        }
        self.v_pxmagLow = (((self.v_bndmaxLow) - (self.v_maLow)) * (self.v_gainLow));
        self.v_pxmagMid = (((self.v_bndmaxMid) - (self.v_maMid)) * (self.v_gainMid));
        self.v_pxmagHigh = (((self.v_bndmaxHigh) - (self.v_maHigh)) * (self.v_gainHigh));
        self.v_white = (((self.v_bandpeak) - (self.v_threshold)) * (self.v_gain));
        self.v_timerpeak = ((self.v_timerpeak) + (v_l4439_delta));
        if pb::truth(
            (if (self.v_timerpeak) > (1000.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_peak = ((self.v_peak) * (0.98));
            self.v_peakBass = ((self.v_peakBass) * (0.98));
            self.v_peakLow = ((self.v_peakLow) * (0.98));
            self.v_peakMid = ((self.v_peakMid) * (0.98));
            self.v_peakHigh = ((self.v_peakHigh) * (0.98));
            self.v_timerpeak = 0.0;
        }
        if pb::truth(
            (if (self.v_pxmagBass) > ((self.v_pxmagBassOld) + (0.3)) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_beat = ((self.v_beat) + (1.0));
            if pb::truth((if (self.v_beat) > (4.0) { 1.0 } else { 0.0 })) {
                self.v_beat = 1.0;
            }
            self.v_pcount = ((self.v_pcount) - (4.0));
            if pb::truth((if (self.v_pcount) < (0.0) { 1.0 } else { 0.0 })) {
                self.v_pcount = 132.0;
            }
            self.v_barwidth = f64::trunc(((self.pb.random(3.5)) + (1.0)));
            self.v_tcnt = ((self.v_tcnt) + (1.0));
            if pb::truth((if (self.v_tcnt) > (60.0) { 1.0 } else { 0.0 })) {
                self.v_pattern = ((self.v_pattern) + (2.0));
                self.v_tcnt = 0.0;
            }
            if pb::truth(
                ({
                    let __lhs = (if (self.v_pattern) > (4.0) { 1.0 } else { 0.0 });
                    if !pb::truth(__lhs) {
                        (if (self.v_pattern) < (0.0) { 1.0 } else { 0.0 })
                    } else {
                        __lhs
                    }
                }),
            ) {
                self.v_pattern = 1.0;
            }
            self.v_random1 = self.pb.random(1.0);
            self.v_random2 = ((f64::ceil(self.pb.random(6.0))) + (1.0));
            self.v_random3 = ((self.v_t) + (0.25));
            self.v_random4 = ((self.v_t) + (0.5));
            self.v_random5 = self.v_t;
        }
        self.v_highbarwidth = pb::clamp(
            ((f64::ceil(f64::from(
                pb::int(self.v_pxmagBass).wrapping_shl(pb::int(2.0) as u32),
            ))) - (1.0)),
            (-(1.0)),
            7.0,
        );
        self.v_lowbarwidth = pb::clamp(
            f64::ceil(f64::from(
                pb::int(self.v_pxmagLow).wrapping_shl(pb::int(2.0) as u32),
            )),
            1.0,
            8.0,
        );
        self.v_midbarwidth = pb::clamp(
            f64::ceil(f64::from(
                pb::int(self.v_pxmagMid).wrapping_shl(pb::int(2.0) as u32),
            )),
            1.0,
            8.0,
        );
        self.v_bassbarwidth = pb::clamp(
            f64::ceil(f64::from(
                pb::int(self.v_pxmagHigh).wrapping_shl(pb::int(2.0) as u32),
            )),
            1.0,
            8.0,
        );
        self.v_barwidthsum = (((((self.v_bassbarwidth) + (self.v_lowbarwidth))
            + (self.v_midbarwidth))
            + (self.v_highbarwidth))
            + (1.0));
        self.v_t = self.pb.time(0.2);
        if pb::truth((if (self.v_beat) == (1.0) { 1.0 } else { 0.0 })) {
            let _ = ({
                let buf = self.v_mag.clone();
                let key = 1.0;
                let val = self.v_pxmagBass;
                buf.set(key, val)
            });
            let _ = (self.v_clr.clone()).set(1.0, 0.0);
            let _ = ({
                let buf = self.v_mag.clone();
                let key = 2.0;
                let val = self.v_pxmagLow;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_clr.clone();
                let key = 2.0;
                let val = self.v_random5;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_mag.clone();
                let key = 3.0;
                let val = self.v_pxmagMid;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_clr.clone();
                let key = 3.0;
                let val = self.v_random1;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_mag.clone();
                let key = 4.0;
                let val = self.v_pxmagHigh;
                buf.set(key, val)
            });
            let _ = (self.v_clr.clone()).set(4.0, 0.66);
        }
        if pb::truth((if (self.v_beat) == (2.0) { 1.0 } else { 0.0 })) {
            let _ = ({
                let buf = self.v_mag.clone();
                let key = 1.0;
                let val = self.v_pxmagHigh;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_clr.clone();
                let key = 1.0;
                let val = self.v_random4;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_mag.clone();
                let key = 2.0;
                let val = self.v_pxmagBass;
                buf.set(key, val)
            });
            let _ = (self.v_clr.clone()).set(2.0, 0.0);
            let _ = ({
                let buf = self.v_mag.clone();
                let key = 3.0;
                let val = self.v_pxmagLow;
                buf.set(key, val)
            });
            let _ = (self.v_clr.clone()).set(3.0, 0.1);
            let _ = ({
                let buf = self.v_mag.clone();
                let key = 4.0;
                let val = self.v_pxmagMid;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_clr.clone();
                let key = 4.0;
                let val = self.v_random1;
                buf.set(key, val)
            });
        }
        if pb::truth((if (self.v_beat) == (3.0) { 1.0 } else { 0.0 })) {
            let _ = ({
                let buf = self.v_mag.clone();
                let key = 1.0;
                let val = self.v_pxmagMid;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_clr.clone();
                let key = 1.0;
                let val = self.v_random1;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_mag.clone();
                let key = 2.0;
                let val = self.v_pxmagHigh;
                buf.set(key, val)
            });
            let _ = (self.v_clr.clone()).set(2.0, 0.66);
            let _ = ({
                let buf = self.v_mag.clone();
                let key = 3.0;
                let val = self.v_pxmagBass;
                buf.set(key, val)
            });
            let _ = (self.v_clr.clone()).set(3.0, 0.0);
            let _ = ({
                let buf = self.v_mag.clone();
                let key = 4.0;
                let val = self.v_pxmagLow;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_clr.clone();
                let key = 4.0;
                let val = self.v_random5;
                buf.set(key, val)
            });
        }
        if pb::truth((if (self.v_beat) == (4.0) { 1.0 } else { 0.0 })) {
            let _ = ({
                let buf = self.v_mag.clone();
                let key = 1.0;
                let val = self.v_pxmagLow;
                buf.set(key, val)
            });
            let _ = (self.v_clr.clone()).set(1.0, 0.1);
            let _ = ({
                let buf = self.v_mag.clone();
                let key = 2.0;
                let val = self.v_pxmagMid;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_clr.clone();
                let key = 2.0;
                let val = self.v_random1;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_mag.clone();
                let key = 3.0;
                let val = self.v_pxmagHigh;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_clr.clone();
                let key = 3.0;
                let val = self.v_random4;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_mag.clone();
                let key = 4.0;
                let val = self.v_pxmagBass;
                buf.set(key, val)
            });
            let _ = (self.v_clr.clone()).set(4.0, 0.0);
        }
        self.v_bar2 = ((self.v_lowbarwidth) + (self.v_highbarwidth));
        self.v_bar3 = ((self.v_midbarwidth) + (self.v_bar2));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l12735_index: f64) -> f64 {
        self.v_realindex = v_l12735_index;
        if pb::truth((if (self.v_pattern) <= (2.0) { 1.0 } else { 0.0 })) {
            v_l12735_index = ((v_l12735_index)
                % (f64::from(pb::int(self.v_barwidth).wrapping_shl(pb::int(2.0) as u32))));
            if pb::truth(
                (if (v_l12735_index) < (self.v_barwidth) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_color = (self.v_clr.clone()).get(2.0);
                self.v_band = (self.v_mag.clone()).get(2.0);
            } else {
                if pb::truth(
                    (if (v_l12735_index)
                        < (f64::from(pb::int(self.v_barwidth).wrapping_shl(pb::int(1.0) as u32)))
                    {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    self.v_color = (self.v_clr.clone()).get(3.0);
                    self.v_band = (self.v_mag.clone()).get(3.0);
                } else {
                    if pb::truth(
                        (if (v_l12735_index) < ((3.0) * (self.v_barwidth)) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        self.v_color = (self.v_clr.clone()).get(1.0);
                        self.v_band = (self.v_mag.clone()).get(1.0);
                    } else {
                        self.v_color = (self.v_clr.clone()).get(4.0);
                        self.v_band = (self.v_mag.clone()).get(4.0);
                    }
                }
            }
            let _ = ({
                let (__arg0, __arg1, __arg2) = (self.v_color, 1.0, self.v_band);
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        } else {
            v_l12735_index = ((v_l12735_index) % (self.v_barwidthsum));
            if pb::truth(
                (if (v_l12735_index) <= (self.v_highbarwidth) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_color = (self.v_clr.clone()).get(4.0);
                self.v_band = self.v_pxmagHigh;
            } else {
                if pb::truth(
                    (if (v_l12735_index) <= (self.v_bar2) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    self.v_color = (self.v_clr.clone()).get(2.0);
                    self.v_band = self.v_pxmagLow;
                } else {
                    if pb::truth(
                        (if (v_l12735_index) <= (self.v_bar3) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        self.v_color = (self.v_clr.clone()).get(3.0);
                        self.v_band = self.v_pxmagMid;
                    } else {
                        self.v_color = (self.v_clr.clone()).get(1.0);
                        self.v_band = self.v_pxmagBass;
                    }
                }
            }
            let _ = ({
                let (__arg0, __arg1, __arg2) = (self.v_color, 1.0, self.v_band);
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        }
        if pb::truth(
            ({
                let __lhs = (if ((self.v_realindex) % (8.0)) == ((self.v_pcount) % (8.0)) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_white) > (0.6) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (0.0, 0.0, self.v_white);
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        }
        f64::NAN
    }
}
