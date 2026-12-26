// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/mPfzL6z2mf9nACtsM
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 6061b9899e5961c4bd9af04ae5ce8c3f99310d6598f6c830fa52ec6711489089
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
    id: "pixelblaze:6061b9899e5961c4bd9af04ae5ce8c3f99310d6598f6c830fa52ec6711489089",
    name: "Light Organ - 2.0",
    source: "Pixelblaze",
    sha256: Some("fb04006159560376b138dbc82b32973f80dcbf2afc1f34b592081e687ab90e9e"),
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
    v_BassThresh: f64,
    v_Bavg: f64,
    v_Bsum: f64,
    v_Havg: f64,
    v_HighThresh: f64,
    v_HighdiminTimer: f64,
    v_Hsum: f64,
    v_Lavg: f64,
    v_LowThresh: f64,
    v_LowdiminTimer: f64,
    v_Lsum: f64,
    v_Ltma: f64,
    v_Mavg: f64,
    v_MidThresh: f64,
    v_MiddiminTimer: f64,
    v_Msum: f64,
    v_Stma: f64,
    v_alpha: f64,
    v_alphaBass: f64,
    v_alphaHigh: f64,
    v_alphaLow: f64,
    v_alphaMid: f64,
    v_ampScale: Buffer,
    v_band: f64,
    v_bandpeak: f64,
    v_bar2: f64,
    v_bar3: f64,
    v_barwidth: f64,
    v_barwidthsum: f64,
    v_bassBorder: f64,
    v_bassbarwidth: f64,
    v_basssum: f64,
    v_beat: f64,
    v_bin: f64,
    v_bini: f64,
    v_bndavgHigh: f64,
    v_bndavgLow: f64,
    v_bndavgMid: f64,
    v_bndmaxBass: f64,
    v_bndmaxHigh: f64,
    v_bndmaxLow: f64,
    v_bndmaxMid: f64,
    v_clr: Buffer,
    v_color: f64,
    v_count: f64,
    v_datamult: f64,
    v_diminishTimer: f64,
    v_dimwhite: f64,
    v_duplicate: f64,
    v_encoded: Buffer,
    v_energyAverage: f64,
    v_f1: f64,
    v_f2: f64,
    v_freq: Buffer,
    v_frequencyData: Buffer,
    v_gap: f64,
    v_h: f64,
    v_harmonic: f64,
    v_highBandLimit: f64,
    v_highbarwidth: f64,
    v_i: f64,
    v_ind: f64,
    v_j: f64,
    v_last: f64,
    v_limit: f64,
    v_livecount: f64,
    v_lowbarwidth: f64,
    v_maBass: f64,
    v_maHigh: f64,
    v_maLow: f64,
    v_maMid: f64,
    v_mag: Buffer,
    v_magHiBin: Buffer,
    v_maga: f64,
    v_maxFrequency: f64,
    v_maxFrequencyMagnitude: f64,
    v_maxHigh: f64,
    v_maxLow: f64,
    v_maxMid: f64,
    v_midbarwidth: f64,
    v_n: f64,
    v_nummaxamps: f64,
    v_p: f64,
    v_pattern: f64,
    v_pcount: f64,
    v_pct: f64,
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
    v_ratio: f64,
    v_realindex: f64,
    v_redampScale: Buffer,
    v_s: f64,
    v_secondcolor: f64,
    v_stopLtma: f64,
    v_strongestHigh: f64,
    v_strongestLow: f64,
    v_strongestMid: f64,
    v_sum: f64,
    v_t: f64,
    v_tauBass: f64,
    v_tauHigh: f64,
    v_tauLow: f64,
    v_tauMid: f64,
    v_tcnt: f64,
    v_td: f64,
    v_temp: f64,
    v_threshold: f64,
    v_thresholdAdjust: f64,
    v_timer: f64,
    v_timerBand: f64,
    v_timerExpAvg: f64,
    v_timeralpha: f64,
    v_timerbeat: f64,
    v_timerdim: f64,
    v_timerpeak: f64,
    v_tol: f64,
    v_topIndexes: Buffer,
    v_v: f64,
    v_white: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_BassThresh = f64::NAN;
        self.v_Bavg = f64::NAN;
        self.v_Bsum = f64::NAN;
        self.v_Havg = f64::NAN;
        self.v_HighThresh = f64::NAN;
        self.v_HighdiminTimer = f64::NAN;
        self.v_Hsum = f64::NAN;
        self.v_Lavg = f64::NAN;
        self.v_LowThresh = f64::NAN;
        self.v_LowdiminTimer = f64::NAN;
        self.v_Lsum = f64::NAN;
        self.v_Ltma = f64::NAN;
        self.v_Mavg = f64::NAN;
        self.v_MidThresh = f64::NAN;
        self.v_MiddiminTimer = f64::NAN;
        self.v_Msum = f64::NAN;
        self.v_Stma = f64::NAN;
        self.v_alpha = f64::NAN;
        self.v_alphaBass = f64::NAN;
        self.v_alphaHigh = f64::NAN;
        self.v_alphaLow = f64::NAN;
        self.v_alphaMid = f64::NAN;
        self.v_band = f64::NAN;
        self.v_bandpeak = f64::NAN;
        self.v_bar2 = f64::NAN;
        self.v_bar3 = f64::NAN;
        self.v_barwidth = f64::NAN;
        self.v_barwidthsum = f64::NAN;
        self.v_bassBorder = f64::NAN;
        self.v_bassbarwidth = f64::NAN;
        self.v_basssum = f64::NAN;
        self.v_beat = f64::NAN;
        self.v_bin = f64::NAN;
        self.v_bini = f64::NAN;
        self.v_bndavgHigh = f64::NAN;
        self.v_bndavgLow = f64::NAN;
        self.v_bndavgMid = f64::NAN;
        self.v_bndmaxBass = f64::NAN;
        self.v_bndmaxHigh = f64::NAN;
        self.v_bndmaxLow = f64::NAN;
        self.v_bndmaxMid = f64::NAN;
        self.v_color = f64::NAN;
        self.v_count = f64::NAN;
        self.v_datamult = f64::NAN;
        self.v_diminishTimer = f64::NAN;
        self.v_dimwhite = f64::NAN;
        self.v_duplicate = f64::NAN;
        self.v_energyAverage = f64::NAN;
        self.v_f1 = f64::NAN;
        self.v_f2 = f64::NAN;
        self.v_gap = f64::NAN;
        self.v_h = f64::NAN;
        self.v_harmonic = f64::NAN;
        self.v_highBandLimit = f64::NAN;
        self.v_highbarwidth = f64::NAN;
        self.v_i = f64::NAN;
        self.v_ind = f64::NAN;
        self.v_j = f64::NAN;
        self.v_last = f64::NAN;
        self.v_limit = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_lowbarwidth = f64::NAN;
        self.v_maBass = f64::NAN;
        self.v_maHigh = f64::NAN;
        self.v_maLow = f64::NAN;
        self.v_maMid = f64::NAN;
        self.v_maga = f64::NAN;
        self.v_maxFrequency = f64::NAN;
        self.v_maxFrequencyMagnitude = f64::NAN;
        self.v_maxHigh = f64::NAN;
        self.v_maxLow = f64::NAN;
        self.v_maxMid = f64::NAN;
        self.v_midbarwidth = f64::NAN;
        self.v_n = f64::NAN;
        self.v_nummaxamps = f64::NAN;
        self.v_p = f64::NAN;
        self.v_pattern = f64::NAN;
        self.v_pcount = f64::NAN;
        self.v_pct = f64::NAN;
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
        self.v_ratio = f64::NAN;
        self.v_realindex = f64::NAN;
        self.v_s = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_stopLtma = f64::NAN;
        self.v_strongestHigh = f64::NAN;
        self.v_strongestLow = f64::NAN;
        self.v_strongestMid = f64::NAN;
        self.v_sum = f64::NAN;
        self.v_t = f64::NAN;
        self.v_tauBass = f64::NAN;
        self.v_tauHigh = f64::NAN;
        self.v_tauLow = f64::NAN;
        self.v_tauMid = f64::NAN;
        self.v_tcnt = f64::NAN;
        self.v_td = f64::NAN;
        self.v_temp = f64::NAN;
        self.v_threshold = f64::NAN;
        self.v_thresholdAdjust = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_timerBand = f64::NAN;
        self.v_timerExpAvg = f64::NAN;
        self.v_timeralpha = f64::NAN;
        self.v_timerbeat = f64::NAN;
        self.v_timerdim = f64::NAN;
        self.v_timerpeak = f64::NAN;
        self.v_tol = f64::NAN;
        self.v_v = f64::NAN;
        self.v_white = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_random3 = 0.0;
        self.v_random2 = 0.0;
        self.v_pxmagBass = 0.0;
        self.v_pxmagLow = 0.0;
        self.v_pxmagMid = 0.0;
        self.v_pxmagHigh = 0.0;
        self.v_bndmaxBass = 0.0;
        self.v_bndmaxLow = 0.0;
        self.v_bndmaxMid = 0.0;
        self.v_bndmaxHigh = 0.0;
        self.v_bndavgLow = 0.0;
        self.v_bndavgMid = 0.0;
        self.v_bndavgHigh = 0.0;
        self.v_maBass = 0.0;
        self.v_maLow = 0.0;
        self.v_maMid = 0.0;
        self.v_maHigh = 0.0;
        self.v_peakBass = 0.0;
        self.v_peakLow = 0.0;
        self.v_peakMid = 0.0;
        self.v_peakHigh = 0.0;
        self.v_timerdim = 0.0;
        self.v_stopLtma = 0.0;
        self.v_pcount = 0.0;
        self.v_tcnt = 0.0;
        self.v_t = 0.0;
        self.v_random1 = 0.0;
        self.v_random4 = 0.0;
        self.v_random5 = 0.0;
        self.v_white = 0.0;
        self.v_dimwhite = 0.0;
        self.v_bandpeak = 0.0;
        self.v_LowdiminTimer = 0.0;
        self.v_MiddiminTimer = 0.0;
        self.v_HighdiminTimer = 0.0;
        self.v_frequencyData = Buffer::zeros(32.0);
        self.v_energyAverage = 0.0;
        self.v_maxFrequencyMagnitude = 0.0;
        self.v_Ltma = 0.0;
        self.v_Stma = 0.0;
        self.v_alphaBass = 0.0;
        self.v_alphaLow = 0.0;
        self.v_alphaMid = 0.0;
        self.v_alphaHigh = 0.0;
        self.v_count = 0.0;
        self.v_beat = 0.0;
        self.v_Bsum = 0.0;
        self.v_Lsum = 0.0;
        self.v_Msum = 0.0;
        self.v_Hsum = 0.0;
        self.v_Stma = 0.0;
        self.v_Ltma = 0.01;
        self.v_count = 3.0;
        self.v_beat = 1.0;
        self.v_barwidth = ((f64::trunc(self.pb.random(3.25))) + (2.0));
        self.v_gap = 0.0;
        self.v_freq = Buffer::from_vec(vec![
            37.5, 50.0, 75.0, 100.0, 125.0, 163.0, 195.0, 234.0, 312.0, 391.0, 469.0, 586.0, 703.0,
            859.0, 976.0, 1170.0, 1370.0, 1560.0, 1800.0, 2070.0, 2380.0, 2730.0, 3120.0, 3590.0,
            4100.0, 4650.0, 5310.0, 6020.0, 6840.0, 7770.0, 8790.0, 9960.0,
        ]);
        self.v_s = 1.0;
        self.v_mag = Buffer::zeros(6.0);
        self.v_clr = Buffer::zeros(6.0);
        self.v_timerExpAvg = 5000.0;
        self.v_timerBand = 5000.0;
        self.v_timerbeat = 0.0;
        self.v_timeralpha = 1000.0;
        self.v_pattern = 1.0;
        self.v_timerpeak = 1865.0;
        self.v_peak = 0.5;
        self.v_gap = 0.0;
        self.v_magHiBin = Buffer::zeros(3.0);
        self.v_bassBorder = 3.0;
        self.v_highBandLimit = 25.0;
        self.v_thresholdAdjust = 1.0;
        self.v_nummaxamps = 3.0;
        self.v_datamult = 1000.0;
        self.v_topIndexes = Buffer::zeros(self.v_nummaxamps);
        self.v_p = (((self.v_highBandLimit) - (self.v_bassBorder)) + (1.0));
        self.v_encoded = Buffer::zeros(self.v_p);
        self.v_limit = min(self.v_nummaxamps, self.v_p);
        self.v_last = ((self.v_p) - (1.0));
        self.v_redampScale = Buffer::zeros(32.0);
        self.v_td = 15.0;
        self.v_diminishTimer = 0.0;
        self.v_alpha = 0.175;
        self.v_ampScale = Buffer::from_vec(vec![
            0.035, 0.0581, 0.11, 0.1683, 0.2216, 0.29, 0.3581, 0.42, 0.5076, 0.5834, 0.6412,
            0.6942, 0.72, 0.7354, 0.7071, 0.6, 0.5, 0.4603, 0.53, 0.6615, 0.87, 0.97, 0.992, 0.95,
            0.86, 0.7, 0.52, 0.37, 0.28, 0.21, 0.1903, 0.1832,
        ]);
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
                if !pb::truth((if (self.v_i) <= (31.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_ampScale.clone();
                    let key = f64::trunc(self.v_i);
                    let val = ((buf.get(key)) * (self.v_datamult));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_redampScale.clone();
                    let key = f64::trunc(self.v_i);
                    let val = (((self.v_ampScale.clone()).get(f64::trunc(self.v_i))) * (0.5));
                    buf.set(key, val)
                });
            }
        }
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
    fn f_beforeRender(&mut self, mut v_l7793_delta: f64) -> f64 {
        self.v_basssum = 0.0;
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
                    (if (self.v_i) < ((self.v_bassBorder) + (1.0)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_basssum =
                    ((self.v_basssum) + ((self.v_frequencyData.clone()).get(f64::trunc(self.v_i))));
            }
        }
        self.v_energyAverage = ((((32.0) * (self.v_energyAverage)) - (self.v_basssum))
            / ((32.0) - ((self.v_bassBorder) + (1.0))));
        self.v_energyAverage = ((self.v_energyAverage) * (10.0));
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
                    (if (self.v_i) <= (self.v_highBandLimit) {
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
                    let val =
                        ((buf.get(key)) * ((self.v_ampScale.clone()).get(f64::trunc(self.v_i))));
                    buf.set(key, val)
                });
            }
        }
        self.v_pxmagBassOld = self.v_pxmagBass;
        let _ = ({
            self.v_i = 1.0;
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
                if !pb::truth((if (self.v_i) < (self.v_p) { 1.0 } else { 0.0 })) {
                    break;
                }
                self.v_bin = ((self.v_bassBorder) + (self.v_i));
                let _ = ({
                    let buf = self.v_encoded.clone();
                    let key = f64::trunc(self.v_i);
                    let val = f64::from(
                        pb::int(f64::from(
                            pb::int(pb::round(
                                (((self.v_frequencyData.clone()).get(f64::trunc(self.v_bin)))
                                    * (16384.0)),
                            ))
                            .wrapping_shl(pb::int(5.0) as u32),
                        )) | pb::int(self.v_bin),
                    );
                    buf.set(key, val)
                });
            }
        }
        let _ = ({
            let items = self.v_encoded.clone();
            items.sort_by(|left, right| {
                ({
                    let arg_0: f64 = left;
                    let arg_1: f64 = right;
                    self.f_orderNumbers(arg_0, arg_1)
                })
            });
            f64::NAN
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
                if !pb::truth(
                    (if (self.v_i) < (self.v_limit) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_topIndexes.clone();
                    let key = f64::trunc(self.v_i);
                    let val = f64::from(
                        pb::int(
                            (self.v_encoded.clone()).get(f64::trunc(((self.v_last) - (self.v_i)))),
                        ) & pb::int(31.0),
                    );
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
                if !pb::truth((if (self.v_i) < (3.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_magHiBin.clone();
                    let key = f64::trunc(self.v_i);
                    let val = 31.0;
                    buf.set(key, val)
                });
            }
        }
        self.v_count = 0.0;
        self.v_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !pb::truth(
                    ({
                        let __lhs = (if (self.v_count) < (3.0) { 1.0 } else { 0.0 });
                        if pb::truth(__lhs) {
                            (if (self.v_i) < (self.v_nummaxamps) {
                                1.0
                            } else {
                                0.0
                            })
                        } else {
                            __lhs
                        }
                    }),
                ) {
                    break;
                }
                self.v_f1 = (self.v_freq.clone()).get(f64::trunc(
                    (self.v_topIndexes.clone()).get(f64::trunc(self.v_i)),
                ));
                self.v_harmonic = 0.0;
                let _ = ({
                    self.v_j = 0.0;
                    self.v_j
                });
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = self.v_j;
                                self.v_j += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (self.v_j) < (self.v_count) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        self.v_f2 = (self.v_freq.clone()).get(f64::trunc(
                            (self.v_magHiBin.clone()).get(f64::trunc(self.v_j)),
                        ));
                        self.v_ratio = ((max(self.v_f1, self.v_f2)) / (min(self.v_f1, self.v_f2)));
                        self.v_n = pb::round(self.v_ratio);
                        self.v_tol = 0.15;
                        if pb::truth(
                            ({
                                let __lhs = (if (self.v_n) > (1.0) { 1.0 } else { 0.0 });
                                if pb::truth(__lhs) {
                                    (if (self.v_n) < (11.0) { 1.0 } else { 0.0 })
                                } else {
                                    __lhs
                                }
                            }),
                        ) {
                            if pb::truth(
                                (if (f64::abs(((self.v_ratio) - (self.v_n)))) < (self.v_tol) {
                                    1.0
                                } else {
                                    0.0
                                }),
                            ) {
                                self.v_harmonic = 1.0;
                                break;
                            }
                        }
                    }
                }
                self.v_duplicate = 0.0;
                let _ = ({
                    self.v_j = 0.0;
                    self.v_j
                });
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = self.v_j;
                                self.v_j += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (self.v_j) < (self.v_count) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        if pb::truth(
                            (if ((self.v_topIndexes.clone()).get(f64::trunc(self.v_i)))
                                == ((self.v_magHiBin.clone()).get(f64::trunc(self.v_j)))
                            {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            self.v_duplicate = 1.0;
                            break;
                        }
                    }
                }
                if pb::truth(
                    ({
                        let __lhs = (if !pb::truth(self.v_harmonic) {
                            1.0
                        } else {
                            0.0
                        });
                        if pb::truth(__lhs) {
                            (if !pb::truth(self.v_duplicate) {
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
                        let buf = self.v_magHiBin.clone();
                        let key = f64::trunc(self.v_count);
                        let val = (self.v_topIndexes.clone()).get(f64::trunc(self.v_i));
                        buf.set(key, val)
                    });
                    self.v_count = ((self.v_count) + (1.0));
                }
                self.v_i = ((self.v_i) + (1.0));
            }
        }
        let _ = ({
            let items = self.v_magHiBin.clone();
            items.sort_by(|left, right| {
                ({
                    let arg_0: f64 = left;
                    let arg_1: f64 = right;
                    self.f_orderNumbers(arg_0, arg_1)
                })
            });
            f64::NAN
        });
        self.v_strongestLow = (-(1.0));
        self.v_strongestMid = (-(1.0));
        self.v_strongestHigh = (-(1.0));
        self.v_maxLow = 0.0;
        self.v_maxMid = 0.0;
        self.v_maxHigh = 0.0;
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
                    (if (self.v_i) < (self.v_count) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_bini = (self.v_magHiBin.clone()).get(f64::trunc(self.v_i));
                self.v_maga = (self.v_frequencyData.clone()).get(f64::trunc(self.v_bin));
                if pb::truth(
                    ({
                        let __lhs = (if (self.v_bini) >= (self.v_bassBorder) {
                            1.0
                        } else {
                            0.0
                        });
                        if pb::truth(__lhs) {
                            (if (self.v_bini) < (10.0) { 1.0 } else { 0.0 })
                        } else {
                            __lhs
                        }
                    }),
                ) {
                    if pb::truth(
                        (if (self.v_maga) > (self.v_maxLow) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        self.v_maxLow = self.v_maga;
                        self.v_strongestLow = self.v_bini;
                    }
                } else {
                    if pb::truth(
                        ({
                            let __lhs = (if (self.v_bini) >= (10.0) { 1.0 } else { 0.0 });
                            if pb::truth(__lhs) {
                                (if (self.v_bini) < (18.0) { 1.0 } else { 0.0 })
                            } else {
                                __lhs
                            }
                        }),
                    ) {
                        if pb::truth(
                            (if (self.v_maga) > (self.v_maxMid) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            self.v_maxMid = self.v_maga;
                            self.v_strongestMid = self.v_bini;
                        }
                    } else {
                        if pb::truth(
                            ({
                                let __lhs = (if (self.v_bini) >= (18.0) { 1.0 } else { 0.0 });
                                if pb::truth(__lhs) {
                                    (if (self.v_bini) <= (self.v_highBandLimit) {
                                        1.0
                                    } else {
                                        0.0
                                    })
                                } else {
                                    __lhs
                                }
                            }),
                        ) {
                            if pb::truth(
                                (if (self.v_maga) > (self.v_maxHigh) {
                                    1.0
                                } else {
                                    0.0
                                }),
                            ) {
                                self.v_maxHigh = self.v_maga;
                                self.v_strongestHigh = self.v_bini;
                            }
                        }
                    }
                }
            }
        }
        if pb::truth(
            (if (self.v_strongestLow) >= (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_bndavgLow = (self.v_frequencyData.clone()).get(f64::trunc(self.v_strongestLow));
        }
        if pb::truth(
            (if (self.v_strongestMid) >= (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_bndavgMid = (self.v_frequencyData.clone()).get(f64::trunc(self.v_strongestMid));
        }
        if pb::truth(
            (if (self.v_strongestHigh) >= (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_bndavgHigh =
                (self.v_frequencyData.clone()).get(f64::trunc(self.v_strongestHigh));
        }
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
                if !pb::truth(
                    (if (self.v_i) < (self.v_bassBorder) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_temp = (self.v_frequencyData.clone()).get(f64::trunc(self.v_i));
                if pb::truth(
                    (if (self.v_temp) > (self.v_bndmaxBass) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    self.v_bndmaxBass = self.v_temp;
                    self.v_tauBass = 0.85;
                    self.v_diminishTimer = 0.0;
                    self.v_td = 20.0;
                } else {
                    self.v_tauBass = 0.95;
                }
            }
        }
        if pb::truth(
            (if (self.v_bndavgLow) > (self.v_bndmaxLow) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_bndmaxLow = self.v_bndavgLow;
            self.v_tauLow = 0.794;
            self.v_LowdiminTimer = 0.0;
            self.v_td = 20.0;
        } else {
            self.v_tauLow = 0.923;
        }
        if pb::truth(
            (if (self.v_bndavgMid) > (self.v_bndmaxMid) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_bndmaxMid = self.v_bndavgMid;
            self.v_tauMid = 0.767;
            self.v_MiddiminTimer = 0.0;
            self.v_td = 20.0;
        } else {
            self.v_tauMid = 0.902;
        }
        if pb::truth(
            (if (self.v_bndavgHigh) > (self.v_bndmaxHigh) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_bndmaxHigh = self.v_bndavgHigh;
            self.v_tauHigh = 0.851;
            self.v_HighdiminTimer = 0.0;
            self.v_td = 20.0;
        } else {
            self.v_tauHigh = 0.944;
        }
        self.v_timerExpAvg = ((self.v_timerExpAvg) + (v_l7793_delta));
        if pb::truth(
            (if (self.v_timerExpAvg) > (180.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            if pb::truth((if (self.v_gap) == (0.0) { 1.0 } else { 0.0 })) {
                self.v_alpha = 0.015;
            } else {
                self.v_alpha = 0.5;
            }
            self.v_Stma = ((((1.0) - (self.v_alpha)) * (self.v_Stma))
                + ((self.v_alpha) * (self.v_energyAverage)));
            self.v_timerExpAvg = 0.0;
            if pb::truth((if (self.v_stopLtma) == (0.0) { 1.0 } else { 0.0 })) {
                if pb::truth(
                    (if (self.v_energyAverage) > (self.v_Ltma) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    self.v_alpha = 0.004;
                } else {
                    self.v_alpha = 0.05;
                }
                self.v_Ltma = ((((1.0) - (self.v_alpha)) * (self.v_Ltma))
                    + ((self.v_alpha) * (self.v_energyAverage)));
            }
            if pb::truth((if (self.v_Ltma) < (0.01) { 1.0 } else { 0.0 })) {
                self.v_Ltma = 0.01;
            }
        }
        self.v_timerBand = ((self.v_timerBand) + (v_l7793_delta));
        if pb::truth(
            (if (self.v_timerBand) > (40.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_Bsum = 0.0;
            self.v_Lsum = 0.0;
            self.v_Msum = 0.0;
            self.v_Hsum = 0.0;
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
                        (if (self.v_i) < (self.v_bassBorder) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        break;
                    }
                    self.v_Bsum = ((self.v_Bsum)
                        + ((self.v_frequencyData.clone()).get(f64::trunc(self.v_i))));
                }
            }
            self.v_Bavg = ((self.v_Bsum) / (self.v_bassBorder));
            let _ = ({
                self.v_i = self.v_bassBorder;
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
                    self.v_Lsum = ((self.v_Lsum)
                        + ((self.v_frequencyData.clone()).get(f64::trunc(self.v_i))));
                }
            }
            self.v_Lavg = ((self.v_Lsum) / ((10.0) - (self.v_bassBorder)));
            let _ = ({
                self.v_i = 10.0;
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
                    if !pb::truth((if (self.v_i) < (18.0) { 1.0 } else { 0.0 })) {
                        break;
                    }
                    self.v_Msum = ((self.v_Msum)
                        + ((self.v_frequencyData.clone()).get(f64::trunc(self.v_i))));
                }
            }
            self.v_Mavg = ((self.v_Msum) / ((18.0) - (10.0)));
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
                    if !pb::truth(
                        (if (self.v_i) <= (self.v_highBandLimit) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        break;
                    }
                    self.v_Hsum = ((self.v_Hsum)
                        + ((self.v_frequencyData.clone()).get(f64::trunc(self.v_i))));
                }
            }
            self.v_Havg = ((self.v_Hsum) / (((self.v_highBandLimit) + (1.0)) - (18.0)));
            self.v_maBass = ((((1.0) - (self.v_alphaBass)) * (self.v_maBass))
                + ((self.v_alphaBass) * (self.v_Bavg)));
            self.v_maLow = ((((1.0) - (self.v_alphaLow)) * (self.v_maLow))
                + ((self.v_alphaLow) * (self.v_Lavg)));
            self.v_maMid = ((((1.0) - (self.v_alphaMid)) * (self.v_maMid))
                + ((self.v_alphaMid) * (self.v_Mavg)));
            self.v_maHigh = ((((1.0) - (self.v_alphaHigh)) * (self.v_maHigh))
                + ((self.v_alphaHigh) * (self.v_Havg)));
            self.v_BassThresh = ((self.v_maBass) * (self.v_thresholdAdjust));
            self.v_LowThresh = ((self.v_maLow) * (self.v_thresholdAdjust));
            self.v_MidThresh = ((self.v_maMid) * (self.v_thresholdAdjust));
            self.v_HighThresh = ((self.v_maHigh) * (self.v_thresholdAdjust));
            self.v_timerBand = 0.0;
        }
        self.v_timerdim = ((self.v_timerdim) + (v_l7793_delta));
        if pb::truth(
            ({
                let __lhs = (if (self.v_gap) == (1.0) { 1.0 } else { 0.0 });
                if pb::truth(__lhs) {
                    (if (self.v_timerdim) > (8.0) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
            self.v_peak = max(self.v_maxFrequencyMagnitude, ((self.v_peak) * (0.9995)));
            self.v_peakBass = max(self.v_bndmaxBass, ((self.v_peakBass) * (0.9995)));
            self.v_peakLow = max(self.v_bndmaxLow, ((self.v_peakLow) * (0.9995)));
            self.v_peakMid = max(self.v_bndmaxMid, ((self.v_peakMid) * (0.9995)));
            self.v_peakHigh = max(self.v_bndmaxHigh, ((self.v_peakHigh) * (0.9992)));
            self.v_timerdim = 0.0;
        }
        self.v_timeralpha = ((self.v_timeralpha) + (v_l7793_delta));
        if pb::truth(
            (if (self.v_timeralpha) > (40.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_alphaBass = pb::clamp(
                ((f64::ln(((self.v_peakBass) / (self.v_maBass)))) * (0.045)),
                0.04,
                0.3,
            );
            self.v_alphaLow = pb::clamp(
                ((f64::ln(((self.v_peakLow) / (self.v_maLow)))) * (0.06)),
                0.04,
                0.3,
            );
            self.v_alphaMid = pb::clamp(
                ((f64::ln(((self.v_peakMid) / (self.v_maMid)))) * (0.055)),
                0.04,
                0.3,
            );
            self.v_alphaHigh = pb::clamp(
                ((f64::ln(((self.v_peakHigh) / (self.v_maHigh)))) * (0.035)),
                0.01,
                0.3,
            );
            self.v_timeralpha = 0.0;
        }
        if pb::truth(
            (if ((self.v_Stma) * (2.0)) < (self.v_Ltma) {
                1.0
            } else {
                0.0
            }),
        ) {
            if pb::truth((if (self.v_gap) == (1.0) { 1.0 } else { 0.0 })) {
                self.v_Stma = 0.0;
                self.v_Ltma = ((self.v_Ltma) * (0.7));
            }
            self.v_gap = 0.0;
            self.v_timerdim = 0.0;
            self.v_timerBand = 0.0;
            self.v_timerpeak = 1865.0;
            self.v_timerbeat = 0.0;
            self.v_pattern = ((self.v_pattern) + (2.0));
            if pb::truth((if (self.v_pattern) > (4.0) { 1.0 } else { 0.0 })) {
                self.v_pattern = 1.0;
            }
            self.v_peak = max(((self.v_Ltma) * (0.2)), self.v_peak);
            self.v_peakBass = max(((self.v_maBass) * (1.4)), self.v_peakBass);
            self.v_peakLow = max(((self.v_maLow) * (1.4)), self.v_peakLow);
            self.v_peakMid = max(((self.v_maMid) * (1.4)), self.v_peakMid);
            self.v_peakHigh = max(((self.v_maHigh) * (1.4)), self.v_peakHigh);
            self.v_stopLtma = 1.0;
        } else {
            self.v_threshold = ((max(self.v_Stma, self.v_Ltma)) * (0.1414));
            self.v_white = pb::clamp(
                (((self.v_bandpeak) - (self.v_threshold)) / ((self.v_peak) - (self.v_threshold))),
                0.0,
                1.0,
            );
            self.v_white = ((self.v_white) * (self.v_white));
            self.v_dimwhite = ((self.v_white) / (5.0));
            self.v_pxmagBass = pb::clamp(
                (((self.v_bndmaxBass) - (self.v_BassThresh))
                    / ((self.v_peakBass) - (self.v_BassThresh))),
                0.0,
                1.0,
            );
            self.v_pxmagBass = ((self.v_pxmagBass) * (self.v_pxmagBass));
            self.v_pxmagLow = pb::clamp(
                (((self.v_bndmaxLow) - (self.v_LowThresh))
                    / ((self.v_peakLow) - (self.v_LowThresh))),
                0.0,
                1.0,
            );
            self.v_pxmagLow = ((self.v_pxmagLow) * (self.v_pxmagLow));
            self.v_pxmagMid = pb::clamp(
                (((self.v_bndmaxMid) - (self.v_MidThresh))
                    / ((self.v_peakMid) - (self.v_MidThresh))),
                0.0,
                1.0,
            );
            self.v_pxmagMid = ((self.v_pxmagMid) * (self.v_pxmagMid));
            self.v_pxmagHigh = pb::clamp(
                (((self.v_bndmaxHigh) - (self.v_HighThresh))
                    / ((self.v_peakHigh) - (self.v_HighThresh))),
                0.0,
                1.0,
            );
            self.v_pxmagHigh = ((self.v_pxmagHigh) * (self.v_pxmagHigh));
            if pb::truth(
                (if (self.v_timerbeat) > (3000.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_pxmagBassOld = (-(1.0));
            }
        }
        if pb::truth(
            ({
                let __lhs = (if ((self.v_Stma) * (1.0)) > (self.v_Ltma) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_gap) == (0.0) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
            self.v_gap = 1.0;
            self.v_Ltma = ((self.v_Ltma) * (0.5));
            self.v_stopLtma = 0.0;
        }
        if pb::truth(
            ({
                let __lhs = ({
                    let __lhs = (if (self.v_Stma) < (self.v_Ltma) {
                        1.0
                    } else {
                        0.0
                    });
                    if pb::truth(__lhs) {
                        (if (self.v_gap) == (1.0) { 1.0 } else { 0.0 })
                    } else {
                        __lhs
                    }
                });
                if pb::truth(__lhs) {
                    (if (self.v_timerpeak) > (600.0) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            self.v_timerpeak = 1900.0;
            self.v_pattern = ((self.v_pattern) + (2.0));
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
        }
        self.v_timerpeak = ((self.v_timerpeak) + ((v_l7793_delta) / (8.0)));
        if pb::truth((if (self.v_timerpeak) < (0.0) { 1.0 } else { 0.0 })) {
            self.v_timerpeak = 1865.0;
        }
        if pb::truth(
            ({
                let __lhs = (if (self.v_timerpeak) > (1875.0) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_gap) == (1.0) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
            self.v_timerpeak = 0.0;
        }
        self.v_timerbeat = ((self.v_timerbeat) + (v_l7793_delta));
        if pb::truth(
            ({
                let __lhs = (if (self.v_pxmagBass) > (((self.v_pxmagBassOld) * (3.5)) + (0.02)) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (self.v_timerbeat) > (80.0) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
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
            self.v_barwidth = ((f64::trunc(self.pb.random(3.25))) + (2.0));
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
            self.v_timerbeat = 0.0;
        }
        if pb::truth(
            (if (self.v_maxFrequencyMagnitude) > (self.v_bandpeak) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_bandpeak = self.v_maxFrequencyMagnitude;
            self.v_td = 50.0;
            self.v_diminishTimer = 0.0;
        }
        self.v_diminishTimer = ((self.v_diminishTimer) + (v_l7793_delta));
        if pb::truth(
            (if (self.v_diminishTimer) > (self.v_td) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_bndmaxBass = ((self.v_bndmaxBass) * (self.v_tauBass));
            self.v_bandpeak = ((self.v_bandpeak) * (0.995));
            if pb::truth((if (self.v_td) > (15.0) { 1.0 } else { 0.0 })) {
                self.v_td = 15.0;
            } else {
                self.v_diminishTimer = 0.0;
            }
        }
        self.v_LowdiminTimer = ((self.v_LowdiminTimer) + (v_l7793_delta));
        if pb::truth(
            (if (self.v_LowdiminTimer) > (self.v_td) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_bndmaxLow = ((self.v_bndmaxLow) * (self.v_tauLow));
            self.v_LowdiminTimer = 0.0;
        }
        self.v_MiddiminTimer = ((self.v_MiddiminTimer) + (v_l7793_delta));
        if pb::truth(
            (if (self.v_MiddiminTimer) > (self.v_td) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_bndmaxMid = ((self.v_bndmaxMid) * (self.v_tauMid));
            self.v_MiddiminTimer = 0.0;
        }
        self.v_HighdiminTimer = ((self.v_HighdiminTimer) + (v_l7793_delta));
        if pb::truth(
            (if (self.v_HighdiminTimer) > (self.v_td) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_bndmaxHigh = ((self.v_bndmaxHigh) * (self.v_tauBass));
            self.v_HighdiminTimer = 0.0;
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
        self.v_t = wave(self.pb.time(0.4));
        self.v_ind = pb::round(((pb::triangle(self.v_t)) * (132.0)));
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
                let val = self.v_random3;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_mag.clone();
                let key = 4.0;
                let val = ((self.v_pxmagHigh) * (4.0));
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
            let _ = (self.v_clr.clone()).set(2.0, 0.01);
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
                let val = self.v_random3;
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
                let val = self.v_random3;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_mag.clone();
                let key = 2.0;
                let val = ((self.v_pxmagHigh) * (4.0));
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
                let val = self.v_random3;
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
            let _ = (self.v_clr.clone()).set(4.0, 0.01);
        }
        self.v_bar2 = ((self.v_lowbarwidth) + (self.v_highbarwidth));
        self.v_bar3 = ((self.v_midbarwidth) + (self.v_bar2));
        f64::NAN
    }
    fn f_orderNumbers(&mut self, mut v_l32993_a: f64, mut v_l32993_b: f64) -> f64 {
        return ((v_l32993_a) - (v_l32993_b));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l23719_index: f64) -> f64 {
        self.v_realindex = v_l23719_index;
        if pb::truth((if (self.v_pattern) <= (2.0) { 1.0 } else { 0.0 })) {
            v_l23719_index = ((v_l23719_index)
                % (f64::from(pb::int(self.v_barwidth).wrapping_shl(pb::int(2.0) as u32))));
            if pb::truth(
                (if (v_l23719_index) < (self.v_barwidth) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_color = (self.v_clr.clone()).get(2.0);
                self.v_band = (self.v_mag.clone()).get(2.0);
            } else {
                if pb::truth(
                    (if (v_l23719_index)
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
                        (if (v_l23719_index) < ((3.0) * (self.v_barwidth)) {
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
            v_l23719_index = ((v_l23719_index) % (self.v_barwidthsum));
            if pb::truth(
                (if (v_l23719_index) <= (self.v_highbarwidth) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_color = (self.v_clr.clone()).get(4.0);
                self.v_band = self.v_pxmagHigh;
            } else {
                if pb::truth(
                    (if (v_l23719_index) <= (self.v_bar2) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    self.v_color = (self.v_clr.clone()).get(2.0);
                    self.v_band = self.v_pxmagLow;
                } else {
                    if pb::truth(
                        (if (v_l23719_index) <= (self.v_bar3) {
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
            if pb::truth(
                ({
                    let __lhs = (if (self.v_color) < (0.7) { 1.0 } else { 0.0 });
                    if pb::truth(__lhs) {
                        (if (self.v_color) > (0.65) { 1.0 } else { 0.0 })
                    } else {
                        __lhs
                    }
                }),
            ) {
                self.v_band = ((self.v_band) * (4.0));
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
                    (if (self.v_white) > (0.5) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (0.5, 0.0, self.v_dimwhite);
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        }
        if pb::truth((if (self.v_gap) == (0.0) { 1.0 } else { 0.0 })) {
            self.v_pct = ((self.v_realindex) / (132.0));
            self.v_h = (((self.v_pct) * (((5.0) * (wave(self.v_t))) + (5.0)))
                + ((2.0) * (wave(self.v_t))));
            self.v_h = (((self.v_h) % (0.5)) + (self.v_t));
            self.v_v = pb::triangle((((5.0) * (self.v_pct)) + ((10.0) * (self.v_t))));
            self.v_v = (({
                let (__x, __y): (f64, f64) = (self.v_v, 6.0);
                if __x.abs() == 1.0 && !__y.is_finite() {
                    f64::NAN
                } else {
                    pow(__x, __y)
                }
            }) * (0.01));
            let _ = ({
                let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, self.v_v);
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        }
        f64::NAN
    }
}
