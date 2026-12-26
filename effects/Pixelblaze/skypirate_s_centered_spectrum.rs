// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/gKCGaREm8cD8gfCuY
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 999a1837567a9b388a07aef6f6c45fdfc171f668a73a9f7842471bedaa505f14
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
    id: "pixelblaze:999a1837567a9b388a07aef6f6c45fdfc171f668a73a9f7842471bedaa505f14",
    name: "SkyPirate's Centered Spectrum",
    source: "Pixelblaze",
    sha256: Some("ad6c388e276cdb906bc92f70080a68617200cd8c16f072f445669ca1e08208e8"),
    audio: true,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Silence Level", "number", 0, 100, 50),
        Parameter::new("pb1", "Fill", "number", 0, 100, 50),
        Parameter::new("pb2", "Peak Drop Speed", "number", 0, 100, 50),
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
    v_averageMax: f64,
    v_binRanges: Buffer,
    v_currentMax: f64,
    v_energyAverage: f64,
    v_frequencyData: Buffer,
    v_fy: Buffer,
    v_h: f64,
    v_height: f64,
    v_hueScroll: f64,
    v_hues: Buffer,
    v_i: f64,
    v_livecount: f64,
    v_maxFrequency: f64,
    v_maxFrequencyMagnitude: f64,
    v_minThreshold: f64,
    v_peakDropPct: f64,
    v_peaks: Buffer,
    v_pic: Buffer,
    v_satCache: Buffer,
    v_secondcolor: f64,
    v_sensitivity: f64,
    v_targetMax: f64,
    v_timer: f64,
    v_v: f64,
    v_width: f64,
    v_xPCache: Buffer,
    v_xPixel: f64,
    v_yPCache: Buffer,
    v_yPixel: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_averageMax = f64::NAN;
        self.v_currentMax = f64::NAN;
        self.v_energyAverage = f64::NAN;
        self.v_h = f64::NAN;
        self.v_height = f64::NAN;
        self.v_hueScroll = f64::NAN;
        self.v_i = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_maxFrequency = f64::NAN;
        self.v_maxFrequencyMagnitude = f64::NAN;
        self.v_minThreshold = f64::NAN;
        self.v_peakDropPct = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_sensitivity = f64::NAN;
        self.v_targetMax = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_width = f64::NAN;
        self.v_xPixel = f64::NAN;
        self.v_yPixel = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_width = 3.0;
        self.v_height = (((132.0) / (self.v_width)) / (2.0));
        self.v_frequencyData = Buffer::zeros(32.0);
        self.v_minThreshold = 0.000336;
        self.v_targetMax = 0.9;
        self.v_peakDropPct = 0.1;
        self.v_peaks = Buffer::zeros(self.v_width);
        self.v_fy = Buffer::zeros(self.v_width);
        self.v_averageMax = 0.0;
        self.v_pic = self.f_makePIController(0.25, 1.8, 30.0, 0.0, 100.0);
        self.v_binRanges = Buffer::from_vec(vec![0.0, 2.0, 4.0, 7.0, 11.0, 16.0, 22.0]);
        self.v_xPCache = Buffer::zeros(132.0);
        self.v_yPCache = Buffer::zeros(132.0);
        self.v_satCache = Buffer::zeros(132.0);
        self.v_i = 0.0;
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
                    let buf = self.v_xPCache.clone();
                    let key = f64::trunc(self.v_i);
                    let val = f64::floor(((self.v_i) / ((132.0) / (self.v_width))));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_yPCache.clone();
                    let key = f64::trunc(self.v_i);
                    let val = f64::abs(
                        (((self.v_height) - ((self.v_i) % ((self.v_height) * (2.0)))) - (1.0)),
                    );
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_satCache.clone();
                    let key = f64::trunc(self.v_i);
                    let val = ({
                        let (__x, __y): (f64, f64) = (
                            ((1.0)
                                - (((self.v_yPCache.clone()).get(f64::trunc(self.v_i)))
                                    / (self.v_height))),
                            0.25,
                        );
                        if __x.abs() == 1.0 && !__y.is_finite() {
                            f64::NAN
                        } else {
                            pow(__x, __y)
                        }
                    });
                    buf.set(key, val)
                });
            }
        }
        self.v_hues = Buffer::zeros(self.v_width);
        if pb::truth((if (self.f_nodeId()) == (0.0) { 1.0 } else { 0.0 })) {
            self.v_hues = Buffer::from_vec(vec![0.0, 0.98, 0.93]);
        } else {
            if pb::truth((if (self.f_nodeId()) == (1.0) { 1.0 } else { 0.0 })) {
                self.v_hues = Buffer::from_vec(vec![0.88, 0.82, 0.74]);
            } else {
            }
        }
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSilenceLevel(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderFill(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderPeakDropSpeed(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l3798_delta: f64) -> f64 {
        let mut v_l3798_bar: f64 = f64::NAN;
        let mut v_l3798_bin: f64 = f64::NAN;
        let mut v_l3798_powerLevel: f64 = f64::NAN;
        self.v_sensitivity = max(
            1.0,
            ({
                let arg_0: Buffer = self.v_pic.clone();
                let arg_1: f64 = ((self.v_targetMax) - (self.v_averageMax));
                self.f_calcPIController(arg_0, arg_1)
            }),
        );
        self.v_hueScroll = ((self.pb.time(((8.0) / (65.536)))) / (5.0));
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
                    (if (self.v_i) < (self.v_width) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_peaks.clone();
                    let key = f64::trunc(self.v_i);
                    let val = f64::floor(
                        (((self.v_peaks.clone()).get(f64::trunc(self.v_i)))
                            - ((((self.v_peaks.clone()).get(f64::trunc(self.v_i)))
                                - ((self.v_fy.clone()).get(f64::trunc(self.v_i))))
                                * (self.v_peakDropPct))),
                    );
                    buf.set(key, val)
                });
            }
        }
        self.v_currentMax = 0.0;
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
                    (if (self.v_i) < (self.v_width) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l3798_bar = ((self.v_i) + ((self.f_nodeId()) * (self.v_width)));
                v_l3798_powerLevel = 0.0;
                v_l3798_bin = (self.v_binRanges.clone()).get(f64::trunc(v_l3798_bar));
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l3798_bin;
                                v_l3798_bin += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l3798_bin)
                                < ((self.v_binRanges.clone())
                                    .get(f64::trunc(((v_l3798_bar) + (1.0)))))
                            {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        v_l3798_powerLevel = ((v_l3798_powerLevel)
                            + (max(
                                (((self.v_frequencyData.clone()).get(f64::trunc(v_l3798_bin)))
                                    - (self.v_minThreshold)),
                                0.0,
                            )));
                    }
                }
                v_l3798_powerLevel = (((v_l3798_powerLevel)
                    / (((self.v_binRanges.clone()).get(f64::trunc(((v_l3798_bar) + (1.0)))))
                        - ((self.v_binRanges.clone()).get(f64::trunc(v_l3798_bar)))))
                    * (self.v_sensitivity));
                let _ = ({
                    let buf = self.v_fy.clone();
                    let key = f64::trunc(self.v_i);
                    let val = f64::floor(((min(1.0, v_l3798_powerLevel)) * (self.v_height)));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_peaks.clone();
                    let key = f64::trunc(self.v_i);
                    let val = max(
                        (self.v_peaks.clone()).get(f64::trunc(self.v_i)),
                        (((self.v_fy.clone()).get(f64::trunc(self.v_i))) - (1.0)),
                    );
                    buf.set(key, val)
                });
                self.v_currentMax = max(self.v_currentMax, v_l3798_powerLevel);
            }
        }
        self.v_averageMax = (((self.v_averageMax) - ((self.v_averageMax) / (50.0)))
            + ((self.v_currentMax) / (50.0)));
        let _ = ({
            self.pb.reset_transform();
            f64::NAN
        });
        let _ = ({
            self.pb.translate(0.0, (-(0.5)));
            f64::NAN
        });
        f64::NAN
    }
    fn f_calcPIController(&mut self, mut v_l3061_pic: Buffer, mut v_l3061_err: f64) -> f64 {
        let _ = ({
            let buf = v_l3061_pic.clone();
            let key = 2.0;
            let val = pb::clamp(
                (((v_l3061_pic.clone()).get(2.0)) + (v_l3061_err)),
                (v_l3061_pic.clone()).get(3.0),
                (v_l3061_pic.clone()).get(4.0),
            );
            buf.set(key, val)
        });
        return ((((v_l3061_pic.clone()).get(0.0)) * (v_l3061_err))
            + (((v_l3061_pic.clone()).get(1.0)) * ((v_l3061_pic.clone()).get(2.0))));
        f64::NAN
    }
    fn f_makePIController(
        &mut self,
        mut v_l2896_kp: f64,
        mut v_l2896_ki: f64,
        mut v_l2896_start: f64,
        mut v_l2896_min: f64,
        mut v_l2896_max: f64,
    ) -> Buffer {
        let mut v_l2896_pic: Buffer = Default::default();
        v_l2896_pic = Buffer::zeros(5.0);
        let _ = ({
            let buf = v_l2896_pic.clone();
            let key = 0.0;
            let val = v_l2896_kp;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l2896_pic.clone();
            let key = 1.0;
            let val = v_l2896_ki;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l2896_pic.clone();
            let key = 2.0;
            let val = v_l2896_start;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l2896_pic.clone();
            let key = 3.0;
            let val = v_l2896_min;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l2896_pic.clone();
            let key = 4.0;
            let val = v_l2896_max;
            buf.set(key, val)
        });
        return v_l2896_pic.clone();
        Default::default()
    }
    fn f_nodeId(&mut self) -> f64 {
        return 0.0;
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l6349_index: f64,
        mut v_l6349_x: f64,
        mut v_l6349_y: f64,
    ) -> f64 {
        self.v_xPixel = (self.v_xPCache.clone()).get(f64::trunc(v_l6349_index));
        self.v_yPixel = (self.v_yPCache.clone()).get(f64::trunc(v_l6349_index));
        self.v_h = (self.v_hues.clone()).get(f64::trunc(self.v_xPixel));
        self.v_v = (if ((self.v_fy.clone()).get(f64::trunc(self.v_xPixel))) > (self.v_yPixel) {
            1.0
        } else {
            0.0
        });
        if pb::truth(
            (if ((self.v_peaks.clone()).get(f64::trunc(self.v_xPixel))) == (self.v_yPixel) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_h = 0.0;
            self.v_v = 1.0;
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                self.v_h,
                (self.v_satCache.clone()).get(f64::trunc(v_l6349_index)),
                self.v_v,
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderFill(&mut self, mut v_l2277__v: f64) -> f64 {
        self.v_targetMax = v_l2277__v;
        f64::NAN
    }
    fn f_sliderPeakDropSpeed(&mut self, mut v_l2488__v: f64) -> f64 {
        self.v_peakDropPct = ((0.02) + ((0.4) * (v_l2488__v)));
        f64::NAN
    }
    fn f_sliderSilenceLevel(&mut self, mut v_l1981__v: f64) -> f64 {
        self.v_minThreshold = ((v_l1981__v) * (0.0008));
        f64::NAN
    }
}
