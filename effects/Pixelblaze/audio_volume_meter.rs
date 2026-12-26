// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/mdfqFWvQz54YqdzQG
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Pattern author: jborcha
// Source SHA-256: 3ebd1d3f53e6e7b3c19a4cf2611cba546b0741326c8cd6e69987547d243d8827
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
    id: "pixelblaze:3ebd1d3f53e6e7b3c19a4cf2611cba546b0741326c8cd6e69987547d243d8827",
    name: "Audio Volume Meter",
    source: "Pixelblaze",
    sha256: Some("5492ed77ca6e646e67f41f4048e8be5a6760beed221fb6126f71f2c9eb760c3c"),
    audio: true,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Color", "number", 0, 100, 50),
        Parameter::new("pb1", "Bass Balance", "number", 0, 100, 50),
        Parameter::new("pb2", "Low Mid Balance", "number", 0, 100, 50),
        Parameter::new("pb3", "Mids Balance", "number", 0, 100, 50),
        Parameter::new("pb4", "Treb Balance", "number", 0, 100, 50),
        Parameter::new("pb5", "Blending", "number", 0, 100, 50),
        Parameter::new("pb6", "Decay", "number", 0, 100, 50),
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
    v_color: f64,
    v_currFreqBin: f64,
    v_currSectPct: f64,
    v_currentWeight: f64,
    v_decay: f64,
    v_energyAverage: f64,
    v_eqBass: f64,
    v_eqLowMid: f64,
    v_eqMids: f64,
    v_eqTreb: f64,
    v_fader: f64,
    v_fiveSect: Buffer,
    v_fiveSectFreqBin: Buffer,
    v_fiveSectHue: Buffer,
    v_fiveSectMid: Buffer,
    v_fiveSectPct: Buffer,
    v_freqAvgs: Buffer,
    v_frequencyData: Buffer,
    v_h: f64,
    v_hueShift: f64,
    v_hueT: f64,
    v_i: f64,
    v_lastFreq: Buffer,
    v_lastVal: Buffer,
    v_livecount: f64,
    v_mapFreq: Buffer,
    v_maxEnergy: f64,
    v_maxFrequency: f64,
    v_maxFrequencyMagnitude: f64,
    v_piMax: f64,
    v_pic: Buffer,
    v_pixel: Buffer,
    v_prevWeight: f64,
    v_refTimer: f64,
    v_refreshRate: f64,
    v_secTime: Buffer,
    v_secondcolor: f64,
    v_sectPix: f64,
    v_sections: f64,
    v_sens: f64,
    v_sensMax: f64,
    v_sensMin: f64,
    v_sensStart: f64,
    v_soundFloor: f64,
    v_startBass: f64,
    v_startLowMids: f64,
    v_startMids: f64,
    v_startTreb: f64,
    v_staticColor: f64,
    v_targetMax: f64,
    v_targetWeight: f64,
    v_threeSect: Buffer,
    v_threeSectFreqBin: Buffer,
    v_threeSectMid: Buffer,
    v_threeSectPct: Buffer,
    v_timer: f64,
    v_v: f64,
    v_vFeedback: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_color = f64::NAN;
        self.v_currFreqBin = f64::NAN;
        self.v_currSectPct = f64::NAN;
        self.v_currentWeight = f64::NAN;
        self.v_decay = f64::NAN;
        self.v_energyAverage = f64::NAN;
        self.v_eqBass = f64::NAN;
        self.v_eqLowMid = f64::NAN;
        self.v_eqMids = f64::NAN;
        self.v_eqTreb = f64::NAN;
        self.v_fader = f64::NAN;
        self.v_h = f64::NAN;
        self.v_hueShift = f64::NAN;
        self.v_hueT = f64::NAN;
        self.v_i = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_maxEnergy = f64::NAN;
        self.v_maxFrequency = f64::NAN;
        self.v_maxFrequencyMagnitude = f64::NAN;
        self.v_piMax = f64::NAN;
        self.v_prevWeight = f64::NAN;
        self.v_refTimer = f64::NAN;
        self.v_refreshRate = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_sectPix = f64::NAN;
        self.v_sections = f64::NAN;
        self.v_sens = f64::NAN;
        self.v_sensMax = f64::NAN;
        self.v_sensMin = f64::NAN;
        self.v_sensStart = f64::NAN;
        self.v_soundFloor = f64::NAN;
        self.v_startBass = f64::NAN;
        self.v_startLowMids = f64::NAN;
        self.v_startMids = f64::NAN;
        self.v_startTreb = f64::NAN;
        self.v_staticColor = f64::NAN;
        self.v_targetMax = f64::NAN;
        self.v_targetWeight = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_vFeedback = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_refreshRate = 40.0;
        self.v_maxEnergy = 3.0;
        self.v_soundFloor = 0.0004;
        self.v_prevWeight = 2.5;
        self.v_targetMax = 0.35;
        self.v_currentWeight = 0.1;
        self.v_targetWeight = 2.0;
        self.v_sensStart = 500.0;
        self.v_sensMax = 5000.0;
        self.v_sensMin = 1.0;
        self.v_startBass = 0.0;
        self.v_startLowMids = 2.0;
        self.v_startMids = 3.0;
        self.v_startTreb = 7.0;
        self.v_eqBass = 0.3;
        self.v_eqLowMid = 0.8;
        self.v_eqMids = 2.0;
        self.v_eqTreb = 5.0;
        self.v_pixel = Buffer::zeros(132.0);
        self.v_freqAvgs = Buffer::zeros(16.0);
        self.v_mapFreq = Buffer::zeros(6.0);
        self.v_lastFreq = Buffer::zeros(6.0);
        self.v_secTime = Buffer::zeros(3.0);
        self.v_lastVal = Buffer::zeros(132.0);
        self.v_sectPix = f64::floor(((132.0) / (5.0)));
        self.v_fiveSectMid = Buffer::zeros(5.0);
        self.v_fiveSectPct = Buffer::zeros(132.0);
        self.v_fiveSectFreqBin = Buffer::zeros(132.0);
        self.v_fiveSect = Buffer::zeros(10.0);
        self.v_threeSect = Buffer::zeros(6.0);
        self.v_threeSectMid = Buffer::zeros(3.0);
        self.v_threeSectPct = Buffer::zeros(132.0);
        self.v_threeSectFreqBin = Buffer::zeros(132.0);
        let _ = self.f_sectionSetup();
        self.v_sens = 0.0;
        self.v_vFeedback = 0.0;
        self.v_piMax = pb::round(((self.v_sensMax) / (self.v_targetWeight)));
        self.v_pic = ({
            let arg_0: f64 = self.v_currentWeight;
            let arg_1: f64 = self.v_targetWeight;
            let arg_2: f64 = self.v_sensStart;
            let arg_3: f64 = self.v_sensMin;
            let arg_4: f64 = self.v_piMax;
            self.f_makePIController(arg_0, arg_1, arg_2, arg_3, arg_4)
        });
        self.v_fiveSectHue = Buffer::from_vec(vec![0.0, 0.0, 2.0, 3.0, 2.0, 2.0]);
        self.v_refTimer = 0.0;
        self.v_hueShift = 0.0;
        self.v_fader = 2.5;
        self.v_decay = 0.99;
        self.v_sections = 5.0;
        self.v_color = 0.28;
        self.v_staticColor = 0.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderColor(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderBassBalance(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderLowMidBalance(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderMidsBalance(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[4]) / (100.0));
            self.f_sliderTrebBalance(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[5]) / (100.0));
            self.f_sliderBlending(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[6]) / (100.0));
            self.f_sliderDecay(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l6875_delta: f64) -> f64 {
        self.v_hueT = pb::triangle(self.pb.time(0.75));
        self.v_hueShift = ((self.v_hueT) * (0.025));
        self.v_refTimer = ((self.v_refTimer) + (v_l6875_delta));
        self.v_sens = ({
            let arg_0: Buffer = self.v_pic.clone();
            let arg_1: f64 = ((self.v_targetMax) - ((self.v_vFeedback) / (132.0)));
            self.f_calcPIController(arg_0, arg_1)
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
                    (if (self.v_i) < ((self.v_mapFreq.clone()).length()) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_mapFreq.clone();
                    let key = f64::trunc(self.v_i);
                    let val =
                        (((self.v_mapFreq.clone()).get(f64::trunc(self.v_i))) * (self.v_decay));
                    buf.set(key, val)
                });
            }
        }
        if pb::truth(
            (if (self.v_refTimer) > (self.v_refreshRate) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_mapFreq = self.f_getFreqs();
            self.v_refTimer = 0.0;
        }
        self.v_vFeedback = 0.0;
        f64::NAN
    }
    fn f_calcPIController(&mut self, mut v_l12594_pic: Buffer, mut v_l12594_err: f64) -> f64 {
        let _ = ({
            let buf = v_l12594_pic.clone();
            let key = 2.0;
            let val = pb::clamp(
                (((v_l12594_pic.clone()).get(2.0)) + (v_l12594_err)),
                (v_l12594_pic.clone()).get(3.0),
                (v_l12594_pic.clone()).get(4.0),
            );
            buf.set(key, val)
        });
        return max(
            ((((v_l12594_pic.clone()).get(0.0)) * (v_l12594_err))
                + (((v_l12594_pic.clone()).get(1.0)) * ((v_l12594_pic.clone()).get(2.0)))),
            0.3,
        );
        f64::NAN
    }
    fn f_gaugeSensitivity(&mut self) -> f64 {
        return ((self.v_sens) / (self.v_sensMax));
        f64::NAN
    }
    fn f_getFreqs(&mut self) -> Buffer {
        let mut v_l9874_i: f64 = f64::NAN;
        let mut v_l9874_sum: f64 = f64::NAN;
        v_l9874_sum = 0.0;
        v_l9874_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l9874_i;
                        v_l9874_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l9874_i) < ((self.v_frequencyData.clone()).length()) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l9874_sum = ((v_l9874_sum)
                    + (max(
                        0.0,
                        (((self.v_frequencyData.clone()).get(f64::trunc(v_l9874_i)))
                            - (self.v_soundFloor)),
                    )));
                if pb::truth(
                    (if (((v_l9874_i) + (1.0)) % (2.0)) == (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_freqAvgs.clone();
                        let key = f64::trunc(((v_l9874_i) / (2.0)));
                        let val = (((v_l9874_sum) / (2.0)) * (self.v_sens));
                        buf.set(key, val)
                    });
                    v_l9874_sum = 0.0;
                }
            }
        }
        v_l9874_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l9874_i;
                        v_l9874_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l9874_i) < (self.v_startLowMids) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_freqAvgs.clone();
                    let key = f64::trunc(v_l9874_i);
                    let val = ((buf.get(key)) * (self.v_eqBass));
                    buf.set(key, val)
                });
            }
        }
        v_l9874_i = self.v_startLowMids;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l9874_i;
                        v_l9874_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l9874_i) < (self.v_startMids) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_freqAvgs.clone();
                    let key = f64::trunc(v_l9874_i);
                    let val = ((buf.get(key)) * (self.v_eqLowMid));
                    buf.set(key, val)
                });
            }
        }
        v_l9874_i = self.v_startMids;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l9874_i;
                        v_l9874_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l9874_i) < (self.v_startTreb) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_freqAvgs.clone();
                    let key = f64::trunc(v_l9874_i);
                    let val = ((buf.get(key)) * (self.v_eqMids));
                    buf.set(key, val)
                });
            }
        }
        v_l9874_i = self.v_startTreb;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l9874_i;
                        v_l9874_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l9874_i) < ((self.v_freqAvgs.clone()).length()) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_freqAvgs.clone();
                    let key = f64::trunc(v_l9874_i);
                    let val = ((buf.get(key)) * (self.v_eqTreb));
                    buf.set(key, val)
                });
            }
        }
        v_l9874_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l9874_i;
                        v_l9874_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l9874_i) < ((self.v_freqAvgs.clone()).length()) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if ((self.v_freqAvgs.clone()).get(f64::trunc(v_l9874_i))) < (0.3) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_freqAvgs.clone();
                        let key = f64::trunc(v_l9874_i);
                        let val = 0.0;
                        buf.set(key, val)
                    });
                } else {
                    let _ = ({
                        let buf = self.v_freqAvgs.clone();
                        let key = f64::trunc(v_l9874_i);
                        let val = (((f64::trunc(
                            (((self.v_freqAvgs.clone()).get(f64::trunc(v_l9874_i))) * (100.0)),
                        )) * (0.005))
                            / (self.v_maxEnergy));
                        buf.set(key, val)
                    });
                }
            }
        }
        let _ = ({
            let buf = self.v_freqAvgs.clone();
            let key = 0.0;
            let val = pb::clamp((self.v_freqAvgs.clone()).get(0.0), 0.0, 1.0);
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_freqAvgs.clone();
            let key = 1.0;
            let val = pb::clamp((self.v_freqAvgs.clone()).get(1.0), 0.0, 1.0);
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_freqAvgs.clone();
            let key = 2.0;
            let val = pb::clamp(
                max(
                    (self.v_freqAvgs.clone()).get(3.0),
                    (self.v_freqAvgs.clone()).get(4.0),
                ),
                0.0,
                1.0,
            );
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_freqAvgs.clone();
            let key = 3.0;
            let val = pb::clamp(
                max(
                    (self.v_freqAvgs.clone()).get(5.0),
                    (self.v_freqAvgs.clone()).get(6.0),
                ),
                0.0,
                1.0,
            );
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_freqAvgs.clone();
            let key = 4.0;
            let val = pb::clamp(
                max(
                    (self.v_freqAvgs.clone()).get(7.0),
                    (self.v_freqAvgs.clone()).get(8.0),
                ),
                0.0,
                1.0,
            );
            buf.set(key, val)
        });
        let _ = ({
            v_l9874_i = 0.0;
            v_l9874_i
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l9874_i;
                        v_l9874_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l9874_i) < ((self.v_mapFreq.clone()).length()) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_mapFreq.clone();
                    let key = f64::trunc(v_l9874_i);
                    let val = ((((self.v_freqAvgs.clone()).get(f64::trunc(v_l9874_i)))
                        + (((self.v_mapFreq.clone()).get(f64::trunc(v_l9874_i)))
                            * (self.v_prevWeight)))
                        / ((self.v_prevWeight) + (1.0)));
                    buf.set(key, val)
                });
            }
        }
        let _ = ({
            let buf = self.v_mapFreq.clone();
            let key = 5.0;
            let val = max(
                (self.v_mapFreq.clone()).get(3.0),
                max(
                    (self.v_mapFreq.clone()).get(4.0),
                    (self.v_mapFreq.clone()).get(5.0),
                ),
            );
            buf.set(key, val)
        });
        return self.v_mapFreq.clone();
        Default::default()
    }
    fn f_makePIController(
        &mut self,
        mut v_l12484_kp: f64,
        mut v_l12484_ki: f64,
        mut v_l12484_start: f64,
        mut v_l12484_min: f64,
        mut v_l12484_max: f64,
    ) -> Buffer {
        let mut v_l12484_pic: Buffer = Default::default();
        v_l12484_pic = Buffer::from_vec(vec![
            v_l12484_kp,
            v_l12484_ki,
            v_l12484_start,
            v_l12484_min,
            v_l12484_max,
        ]);
        return v_l12484_pic.clone();
        Default::default()
    }
    fn f_render(&mut self, mut v_l7794_index: f64) -> f64 {
        if pb::truth((if (self.v_sections) == (3.0) { 1.0 } else { 0.0 })) {
            self.v_currSectPct = (self.v_threeSectPct.clone()).get(f64::trunc(v_l7794_index));
            self.v_currFreqBin = (self.v_threeSectFreqBin.clone()).get(f64::trunc(v_l7794_index));
        } else {
            self.v_currSectPct = (self.v_fiveSectPct.clone()).get(f64::trunc(v_l7794_index));
            self.v_currFreqBin = (self.v_fiveSectFreqBin.clone()).get(f64::trunc(v_l7794_index));
        }
        if pb::truth(
            (if (self.v_currSectPct)
                < ((self.v_mapFreq.clone()).get(f64::trunc(self.v_currFreqBin)))
            {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_v = 1.0;
        } else {
            self.v_v = 0.0;
        }
        self.v_v = (((self.v_v)
            + (((self.v_lastVal.clone()).get(f64::trunc(v_l7794_index))) * (self.v_fader)))
            / ((self.v_fader) + (1.0)));
        let _ = ({
            let buf = self.v_lastVal.clone();
            let key = f64::trunc(v_l7794_index);
            let val = self.v_v;
            buf.set(key, val)
        });
        self.v_vFeedback = ((self.v_vFeedback) + (self.v_v));
        self.v_v = pb::clamp(self.v_v, 0.0, 1.0);
        if pb::truth(
            (if (self.v_staticColor) < (1.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_h = (((self.v_hueT) + ((self.v_v) * (0.025)))
                + (((self.v_fiveSectHue.clone()).get(f64::trunc(self.v_currFreqBin)))
                    * (self.v_hueShift)));
        } else {
            if pb::truth((if (self.v_color) >= (0.0) { 1.0 } else { 0.0 })) {
                self.v_h = ((self.v_color)
                    + (((self.v_fiveSectHue.clone()).get(f64::trunc(self.v_currFreqBin)))
                        * (self.v_hueShift)));
            } else {
                self.v_h = (((self.v_hueShift) + ((1.0) - (self.v_currSectPct))) + (self.v_hueT));
            }
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sectionSetup(&mut self) -> f64 {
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
                        self.v_i = ((self.v_i) + (2.0));
                        self.v_i
                    });
                }
                initial = false;
                if !pb::truth((if (self.v_i) < (10.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_fiveSect.clone();
                    let key = f64::trunc(self.v_i);
                    let val = (((self.v_i) / (2.0)) * (self.v_sectPix));
                    buf.set(key, val)
                });
            }
        }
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
                        self.v_i = ((self.v_i) + (2.0));
                        self.v_i
                    });
                }
                initial = false;
                if !pb::truth((if (self.v_i) < (10.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_fiveSect.clone();
                    let key = f64::trunc(self.v_i);
                    let val = ((((self.v_fiveSect.clone()).get(f64::trunc(((self.v_i) - (1.0)))))
                        + (self.v_sectPix))
                        - (1.0));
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
                if !pb::truth((if (self.v_i) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(
                    (if (self.v_i) <= ((self.v_fiveSect.clone()).get(1.0)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_fiveSectFreqBin.clone();
                        let key = f64::trunc(self.v_i);
                        let val = 0.0;
                        buf.set(key, val)
                    });
                } else {
                    if pb::truth(
                        (if (self.v_i) <= ((self.v_fiveSect.clone()).get(3.0)) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        let _ = ({
                            let buf = self.v_fiveSectFreqBin.clone();
                            let key = f64::trunc(self.v_i);
                            let val = 4.0;
                            buf.set(key, val)
                        });
                    } else {
                        if pb::truth(
                            (if (self.v_i) <= ((self.v_fiveSect.clone()).get(5.0)) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            let _ = ({
                                let buf = self.v_fiveSectFreqBin.clone();
                                let key = f64::trunc(self.v_i);
                                let val = 3.0;
                                buf.set(key, val)
                            });
                        } else {
                            if pb::truth(
                                (if (self.v_i) <= ((self.v_fiveSect.clone()).get(7.0)) {
                                    1.0
                                } else {
                                    0.0
                                }),
                            ) {
                                let _ = ({
                                    let buf = self.v_fiveSectFreqBin.clone();
                                    let key = f64::trunc(self.v_i);
                                    let val = 2.0;
                                    buf.set(key, val)
                                });
                            } else {
                                if pb::truth(
                                    (if (self.v_i) <= ((self.v_fiveSect.clone()).get(9.0)) {
                                        1.0
                                    } else {
                                        0.0
                                    }),
                                ) {
                                    let _ = ({
                                        let buf = self.v_fiveSectFreqBin.clone();
                                        let key = f64::trunc(self.v_i);
                                        let val = 1.0;
                                        buf.set(key, val)
                                    });
                                }
                            }
                        }
                    }
                }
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
                if !pb::truth((if (self.v_i) < (5.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_fiveSectMid.clone();
                    let key = f64::trunc(self.v_i);
                    let val = ((f64::floor(
                        (((((self.v_fiveSect.clone())
                            .get(f64::trunc((((self.v_i) * (2.0)) + (1.0)))))
                            - ((self.v_fiveSect.clone()).get(f64::trunc(((self.v_i) * (2.0))))))
                            / (2.0))
                            + ((self.v_fiveSect.clone()).get(f64::trunc(((self.v_i) * (2.0)))))),
                    )) + (0.5));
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
                    (if (self.v_i) <= ((self.v_fiveSect.clone()).get(1.0)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_fiveSectPct.clone();
                    let key = f64::trunc(self.v_i);
                    let val = ((self.v_i)
                        / (((self.v_fiveSect.clone()).get(1.0))
                            - ((self.v_fiveSect.clone()).get(0.0))));
                    buf.set(key, val)
                });
            }
        }
        let _ = ({
            self.v_i = (self.v_fiveSect.clone()).get(2.0);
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
                    (if (self.v_i) <= ((self.v_fiveSect.clone()).get(3.0)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_fiveSectPct.clone();
                    let key = f64::trunc(self.v_i);
                    let val = f64::abs(
                        ((((self.v_fiveSectMid.clone()).get(1.0)) - (self.v_i))
                            / ((((self.v_fiveSect.clone()).get(3.0))
                                - ((self.v_fiveSect.clone()).get(2.0)))
                                / (2.0))),
                    );
                    buf.set(key, val)
                });
            }
        }
        let _ = ({
            self.v_i = (self.v_fiveSect.clone()).get(4.0);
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
                    (if (self.v_i) <= ((self.v_fiveSect.clone()).get(5.0)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_fiveSectPct.clone();
                    let key = f64::trunc(self.v_i);
                    let val = f64::abs(
                        ((((self.v_fiveSectMid.clone()).get(2.0)) - (self.v_i))
                            / ((((self.v_fiveSect.clone()).get(5.0))
                                - ((self.v_fiveSect.clone()).get(4.0)))
                                / (2.0))),
                    );
                    buf.set(key, val)
                });
            }
        }
        let _ = ({
            self.v_i = (self.v_fiveSect.clone()).get(6.0);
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
                    (if (self.v_i) <= ((self.v_fiveSect.clone()).get(7.0)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_fiveSectPct.clone();
                    let key = f64::trunc(self.v_i);
                    let val = f64::abs(
                        ((((self.v_fiveSectMid.clone()).get(3.0)) - (self.v_i))
                            / ((((self.v_fiveSect.clone()).get(7.0))
                                - ((self.v_fiveSect.clone()).get(6.0)))
                                / (2.0))),
                    );
                    buf.set(key, val)
                });
            }
        }
        let _ = ({
            self.v_i = (self.v_fiveSect.clone()).get(8.0);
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
                    (if (self.v_i) <= ((self.v_fiveSect.clone()).get(9.0)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_fiveSectPct.clone();
                    let key = f64::trunc(self.v_i);
                    let val = ((1.0)
                        - (((self.v_i) % ((self.v_fiveSect.clone()).get(8.0)))
                            / (((self.v_fiveSect.clone()).get(9.0))
                                - ((self.v_fiveSect.clone()).get(8.0)))));
                    buf.set(key, val)
                });
            }
        }
        let _ = ({
            let buf = self.v_threeSect.clone();
            let key = 0.0;
            let val = (self.v_fiveSect.clone()).get(0.0);
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_threeSect.clone();
            let key = 1.0;
            let val = (self.v_fiveSect.clone()).get(1.0);
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_threeSect.clone();
            let key = 2.0;
            let val = (((self.v_fiveSect.clone()).get(1.0)) + (1.0));
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_threeSect.clone();
            let key = 3.0;
            let val = (((self.v_fiveSect.clone()).get(8.0)) - (1.0));
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_threeSect.clone();
            let key = 4.0;
            let val = (self.v_fiveSect.clone()).get(8.0);
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_threeSect.clone();
            let key = 5.0;
            let val = (self.v_fiveSect.clone()).get(9.0);
            buf.set(key, val)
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
                if !pb::truth((if (self.v_i) < (3.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_threeSectMid.clone();
                    let key = f64::trunc(self.v_i);
                    let val = ((f64::floor(
                        (((((self.v_threeSect.clone())
                            .get(f64::trunc((((self.v_i) * (2.0)) + (1.0)))))
                            - ((self.v_threeSect.clone()).get(f64::trunc(((self.v_i) * (2.0))))))
                            / (2.0))
                            + ((self.v_threeSect.clone()).get(f64::trunc(((self.v_i) * (2.0)))))),
                    )) + (0.5));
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
                if !pb::truth((if (self.v_i) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(
                    (if (self.v_i) <= ((self.v_threeSect.clone()).get(1.0)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_threeSectFreqBin.clone();
                        let key = f64::trunc(self.v_i);
                        let val = 0.0;
                        buf.set(key, val)
                    });
                } else {
                    if pb::truth(
                        ({
                            let __lhs = (if (self.v_i) >= ((self.v_threeSect.clone()).get(2.0)) {
                                1.0
                            } else {
                                0.0
                            });
                            if pb::truth(__lhs) {
                                (if (self.v_i) <= ((self.v_threeSect.clone()).get(3.0)) {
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
                            let buf = self.v_threeSectFreqBin.clone();
                            let key = f64::trunc(self.v_i);
                            let val = 5.0;
                            buf.set(key, val)
                        });
                    } else {
                        let _ = ({
                            let buf = self.v_threeSectFreqBin.clone();
                            let key = f64::trunc(self.v_i);
                            let val = 1.0;
                            buf.set(key, val)
                        });
                    }
                }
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
                    (if (self.v_i) <= ((self.v_threeSect.clone()).get(1.0)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_threeSectPct.clone();
                    let key = f64::trunc(self.v_i);
                    let val = ((self.v_i)
                        / (((self.v_threeSect.clone()).get(1.0))
                            - ((self.v_threeSect.clone()).get(0.0))));
                    buf.set(key, val)
                });
            }
        }
        let _ = ({
            self.v_i = (self.v_threeSect.clone()).get(2.0);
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
                    (if (self.v_i) <= ((self.v_threeSect.clone()).get(3.0)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_threeSectPct.clone();
                    let key = f64::trunc(self.v_i);
                    let val = f64::abs(
                        ((((self.v_threeSectMid.clone()).get(1.0)) - (self.v_i))
                            / ((((self.v_threeSect.clone()).get(3.0))
                                - ((self.v_threeSect.clone()).get(2.0)))
                                / (2.0))),
                    );
                    buf.set(key, val)
                });
            }
        }
        let _ = ({
            self.v_i = (self.v_threeSect.clone()).get(4.0);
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
                    (if (self.v_i) <= ((self.v_threeSect.clone()).get(5.0)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_threeSectPct.clone();
                    let key = f64::trunc(self.v_i);
                    let val = ((1.0)
                        - (((self.v_i) % ((self.v_threeSect.clone()).get(4.0)))
                            / (((self.v_threeSect.clone()).get(5.0))
                                - ((self.v_threeSect.clone()).get(4.0)))));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_sliderBassBalance(&mut self, mut v_l13674_b: f64) -> f64 {
        self.v_eqBass = ((((2.0) - (0.05)) * (v_l13674_b)) + (0.05));
        f64::NAN
    }
    fn f_sliderBlending(&mut self, mut v_l14413_f: f64) -> f64 {
        self.v_fader = ((((10.0) - (0.5)) * (v_l14413_f)) + (0.5));
        f64::NAN
    }
    fn f_sliderColor(&mut self, mut v_l13078_setColor: f64) -> f64 {
        if pb::truth(
            (if (v_l13078_setColor) > (0.85) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_color = 0.685;
        } else {
            if pb::truth(
                (if (v_l13078_setColor) > (0.6) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_color = 0.635;
            } else {
                if pb::truth(
                    (if (v_l13078_setColor) > (0.35) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    self.v_color = 0.28;
                } else {
                    if pb::truth(
                        (if (v_l13078_setColor) > (0.01) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        self.v_color = 0.0;
                    } else {
                        self.v_color = (-(1.0));
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_sliderDecay(&mut self, mut v_l14619_f: f64) -> f64 {
        self.v_decay = ((((1.0) - (0.75)) * (v_l14619_f)) + (0.75));
        f64::NAN
    }
    fn f_sliderLowMidBalance(&mut self, mut v_l13814_l: f64) -> f64 {
        self.v_eqLowMid = ((((2.5) - (0.05)) * (v_l13814_l)) + (0.05));
        f64::NAN
    }
    fn f_sliderMidsBalance(&mut self, mut v_l13955_m: f64) -> f64 {
        self.v_eqMids = ((((4.0) - (0.5)) * (v_l13955_m)) + (0.5));
        f64::NAN
    }
    fn f_sliderTrebBalance(&mut self, mut v_l14090_t: f64) -> f64 {
        self.v_eqTreb = ((((8.0) - (1.0)) * (v_l14090_t)) + (1.0));
        f64::NAN
    }
    fn f_toggle3Sections(&mut self, mut v_l14237_x: f64) -> f64 {
        if pb::truth((if (v_l14237_x) > (0.0) { 1.0 } else { 0.0 })) {
            self.v_sections = 3.0;
        } else {
            self.v_sections = 5.0;
        }
        f64::NAN
    }
    fn f_toggleStaticColor(&mut self, mut v_l12954_c: f64) -> f64 {
        self.v_staticColor = v_l12954_c;
        f64::NAN
    }
}
