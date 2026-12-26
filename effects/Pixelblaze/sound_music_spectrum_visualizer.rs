// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/c9zzTbPSHHPzcQy4H
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Pattern author: jborcha
// Source SHA-256: b06c574a7cac0da7f54f5a824ebd3a3471fc99b896330d3d4c1274718f7ef06e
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
    id: "pixelblaze:b06c574a7cac0da7f54f5a824ebd3a3471fc99b896330d3d4c1274718f7ef06e",
    name: "Sound & Music Spectrum Visualizer",
    source: "Pixelblaze",
    sha256: Some("1490e260577de80bbc89e559f98410a785344fdea5f7bbcbff136c9b8c651eb8"),
    audio: true,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Rainbow", "number", 0, 100, 50),
        Parameter::new("pb1", "Color Shift", "number", 0, 100, 50),
        Parameter::new("pb2", "Color", "number", 0, 100, 50),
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
    v_bassAdjust: f64,
    v_color: f64,
    v_colorShift: f64,
    v_endSection: Buffer,
    v_energyAverage: f64,
    v_freqAvgs: Buffer,
    v_frequencyData: Buffer,
    v_hue: f64,
    v_hueT: f64,
    v_i: f64,
    v_lastVal: Buffer,
    v_livecount: f64,
    v_maxFrequency: f64,
    v_maxFrequencyMagnitude: f64,
    v_midHigh: f64,
    v_midHighAdjust: f64,
    v_midLow: f64,
    v_midLowAdjust: f64,
    v_pic: Buffer,
    v_pixels: Buffer,
    v_rainbow: f64,
    v_refreshRate: f64,
    v_s: f64,
    v_sat: f64,
    v_secondcolor: f64,
    v_sectPixels: f64,
    v_sections: f64,
    v_sens: f64,
    v_startSection: Buffer,
    v_targetMax: f64,
    v_timer: f64,
    v_trebAdjust: f64,
    v_trebStart: f64,
    v_v: f64,
    v_vFeedback: f64,
    v_x: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_bassAdjust = f64::NAN;
        self.v_color = f64::NAN;
        self.v_colorShift = f64::NAN;
        self.v_energyAverage = f64::NAN;
        self.v_hue = f64::NAN;
        self.v_hueT = f64::NAN;
        self.v_i = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_maxFrequency = f64::NAN;
        self.v_maxFrequencyMagnitude = f64::NAN;
        self.v_midHigh = f64::NAN;
        self.v_midHighAdjust = f64::NAN;
        self.v_midLow = f64::NAN;
        self.v_midLowAdjust = f64::NAN;
        self.v_rainbow = f64::NAN;
        self.v_refreshRate = f64::NAN;
        self.v_s = f64::NAN;
        self.v_sat = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_sectPixels = f64::NAN;
        self.v_sections = f64::NAN;
        self.v_sens = f64::NAN;
        self.v_targetMax = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_trebAdjust = f64::NAN;
        self.v_trebStart = f64::NAN;
        self.v_v = f64::NAN;
        self.v_vFeedback = f64::NAN;
        self.v_x = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_sections = 10.0;
        self.v_sectPixels = ((132.0) / (self.v_sections));
        self.v_refreshRate = 180.0;
        self.v_targetMax = 0.2;
        self.v_bassAdjust = 0.05;
        self.v_midLowAdjust = 1.0;
        self.v_midHighAdjust = 1.75;
        self.v_trebAdjust = 2.0;
        self.v_midLow = f64::ceil(((self.v_sections) * (0.2)));
        self.v_midHigh = f64::ceil(((self.v_sections) * (0.3)));
        self.v_trebStart = f64::ceil(((self.v_sections) * (0.7)));
        self.v_timer = 0.0;
        self.v_sat = 1.0;
        self.v_hue = 0.0;
        self.v_freqAvgs = Buffer::zeros(16.0);
        self.v_pixels = Buffer::zeros(((132.0) + (1.0)));
        self.v_lastVal = Buffer::zeros(((132.0) + (1.0)));
        self.v_startSection = Buffer::zeros(self.v_sections);
        self.v_endSection = Buffer::zeros(self.v_sections);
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
                    (if (self.v_i) < (self.v_sections) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_startSection.clone();
                    let key = f64::trunc(self.v_i);
                    let val = pb::round(((self.v_sectPixels) * (self.v_i)));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_endSection.clone();
                    let key = f64::trunc(self.v_i);
                    let val = pb::round(
                        ((((self.v_startSection.clone()).get(f64::trunc(self.v_i)))
                            + (self.v_sectPixels))
                            - (1.0)),
                    );
                    buf.set(key, val)
                });
            }
        }
        self.v_rainbow = 1.0;
        self.v_colorShift = 0.0;
        self.v_color = 0.667;
        self.v_sens = 0.0;
        self.v_vFeedback = 0.0;
        self.v_pic = self.f_makePIController(0.0125, 2.0, 500.0, 0.0, 700.0);
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderRainbow(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderColorShift(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderColor(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l5043_delta: f64) -> f64 {
        self.v_timer = ((self.v_timer) + (v_l5043_delta));
        self.v_hueT = pb::triangle(self.pb.time(0.5));
        self.v_sens = ({
            let arg_0: Buffer = self.v_pic.clone();
            let arg_1: f64 = ((self.v_targetMax) - ((self.v_vFeedback) / (132.0)));
            self.f_calcPIController(arg_0, arg_1)
        });
        self.v_vFeedback = 0.0;
        if pb::truth(
            (if (self.v_timer) > (self.v_refreshRate) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_freqAvgs = ({
                let arg_0: f64 = self.v_sens;
                self.f_getFreqs(arg_0)
            });
            self.v_timer = 0.0;
        }
        let _ = ({
            self.v_s = 0.0;
            self.v_s
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_s;
                        self.v_s += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_s) < (self.v_sections) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    self.v_x = (self.v_startSection.clone()).get(f64::trunc(self.v_s));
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
                        if !pb::truth(
                            (if (self.v_x)
                                <= ((self.v_endSection.clone()).get(f64::trunc(self.v_s)))
                            {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        let _ = ({
                            let buf = self.v_pixels.clone();
                            let key = f64::trunc(self.v_x);
                            let val = ((((self.v_freqAvgs.clone()).get(f64::trunc(self.v_s)))
                                + (((self.v_lastVal.clone()).get(f64::trunc(self.v_x))) * (4.0)))
                                / (5.0));
                            buf.set(key, val)
                        });
                        let _ = ({
                            let buf = self.v_lastVal.clone();
                            let key = f64::trunc(self.v_x);
                            let val = (self.v_pixels.clone()).get(f64::trunc(self.v_x));
                            buf.set(key, val)
                        });
                        self.v_vFeedback = ((self.v_vFeedback)
                            + ((self.v_pixels.clone()).get(f64::trunc(self.v_x))));
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_calcPIController(&mut self, mut v_l3701_pic: Buffer, mut v_l3701_err: f64) -> f64 {
        let _ = ({
            let buf = v_l3701_pic.clone();
            let key = 2.0;
            let val = pb::clamp(
                (((v_l3701_pic.clone()).get(2.0)) + (v_l3701_err)),
                (v_l3701_pic.clone()).get(3.0),
                (v_l3701_pic.clone()).get(4.0),
            );
            buf.set(key, val)
        });
        return max(
            ((((v_l3701_pic.clone()).get(0.0)) * (v_l3701_err))
                + (((v_l3701_pic.clone()).get(1.0)) * ((v_l3701_pic.clone()).get(2.0)))),
            0.3,
        );
        f64::NAN
    }
    fn f_getFreqs(&mut self, mut v_l3947_sens: f64) -> Buffer {
        let mut v_l3947_i: f64 = f64::NAN;
        let mut v_l3947_sum: f64 = f64::NAN;
        v_l3947_sum = 0.0;
        v_l3947_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l3947_i;
                        v_l3947_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l3947_i) < ((self.v_frequencyData.clone()).length()) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l3947_sum =
                    ((v_l3947_sum) + ((self.v_frequencyData.clone()).get(f64::trunc(v_l3947_i))));
                if pb::truth(
                    (if (((v_l3947_i) + (1.0)) % (2.0)) == (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_freqAvgs.clone();
                        let key = f64::trunc(((v_l3947_i) / (2.0)));
                        let val = (((v_l3947_sum) / (2.0)) * (v_l3947_sens));
                        buf.set(key, val)
                    });
                    v_l3947_sum = 0.0;
                }
            }
        }
        v_l3947_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l3947_i;
                        v_l3947_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l3947_i) < (self.v_midLow) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_freqAvgs.clone();
                    let key = f64::trunc(v_l3947_i);
                    let val = ((buf.get(key)) * (self.v_bassAdjust));
                    buf.set(key, val)
                });
            }
        }
        v_l3947_i = self.v_midLow;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l3947_i;
                        v_l3947_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l3947_i) < (self.v_midHigh) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_freqAvgs.clone();
                    let key = f64::trunc(v_l3947_i);
                    let val = ((buf.get(key)) * (self.v_midLowAdjust));
                    buf.set(key, val)
                });
            }
        }
        v_l3947_i = self.v_midHigh;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l3947_i;
                        v_l3947_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l3947_i) < (self.v_trebStart) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_freqAvgs.clone();
                    let key = f64::trunc(v_l3947_i);
                    let val = ((buf.get(key)) * (self.v_midHighAdjust));
                    buf.set(key, val)
                });
            }
        }
        v_l3947_i = self.v_trebStart;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l3947_i;
                        v_l3947_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l3947_i) <= (self.v_sections) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_freqAvgs.clone();
                    let key = f64::trunc(v_l3947_i);
                    let val = ((buf.get(key)) * (self.v_trebAdjust));
                    buf.set(key, val)
                });
            }
        }
        v_l3947_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l3947_i;
                        v_l3947_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l3947_i) < ((self.v_freqAvgs.clone()).length()) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if ((self.v_freqAvgs.clone()).get(f64::trunc(v_l3947_i))) < (1.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_freqAvgs.clone();
                        let key = f64::trunc(v_l3947_i);
                        let val = 0.0;
                        buf.set(key, val)
                    });
                } else {
                    let _ = ({
                        let buf = self.v_freqAvgs.clone();
                        let key = f64::trunc(v_l3947_i);
                        let val = ((pb::clamp(
                            f64::ceil((self.v_freqAvgs.clone()).get(f64::trunc(v_l3947_i))),
                            0.0,
                            10.0,
                        )) * (0.5));
                        buf.set(key, val)
                    });
                }
            }
        }
        return self.v_freqAvgs.clone();
        Default::default()
    }
    fn f_makePIController(
        &mut self,
        mut v_l3519_kp: f64,
        mut v_l3519_ki: f64,
        mut v_l3519_start: f64,
        mut v_l3519_min: f64,
        mut v_l3519_max: f64,
    ) -> Buffer {
        let mut v_l3519_pic: Buffer = Default::default();
        v_l3519_pic = Buffer::zeros(5.0);
        let _ = ({
            let buf = v_l3519_pic.clone();
            let key = 0.0;
            let val = v_l3519_kp;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l3519_pic.clone();
            let key = 1.0;
            let val = v_l3519_ki;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l3519_pic.clone();
            let key = 2.0;
            let val = v_l3519_start;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l3519_pic.clone();
            let key = 3.0;
            let val = v_l3519_min;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l3519_pic.clone();
            let key = 4.0;
            let val = v_l3519_max;
            buf.set(key, val)
        });
        return v_l3519_pic.clone();
        Default::default()
    }
    fn f_render(&mut self, mut v_l6091_index: f64) -> f64 {
        self.v_v = (self.v_pixels.clone()).get(f64::trunc(v_l6091_index));
        self.v_v = pb::clamp(self.v_v, 0.0, 1.0);
        if pb::truth((if (self.v_rainbow) > (0.0) { 1.0 } else { 0.0 })) {
            self.v_hue = ((1.0)
                - ((pb::triangle(
                    ((((self.v_sections) / ((self.v_sections) * (1.75))) * (v_l6091_index))
                        / (132.0)),
                )) + (self.v_hueT)));
        } else {
            if pb::truth(
                (if (self.v_colorShift) > (0.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_hue =
                    (((pb::triangle(((((self.v_sections) / (4.0)) * (v_l6091_index)) / (132.0))))
                        * (0.02))
                        + (self.v_hueT));
            } else {
                self.v_hue = self.v_color;
            }
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_hue, self.v_sat, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderColor(&mut self, mut v_l2810_setColor: f64) -> f64 {
        if pb::truth((if (v_l2810_setColor) > (0.8) { 1.0 } else { 0.0 })) {
            self.v_color = 0.9;
        } else {
            if pb::truth((if (v_l2810_setColor) > (0.6) { 1.0 } else { 0.0 })) {
                self.v_color = 0.695;
            } else {
                if pb::truth(
                    (if (v_l2810_setColor) > (0.35) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    self.v_color = 0.667;
                } else {
                    if pb::truth(
                        (if (v_l2810_setColor) > (0.15) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        self.v_color = 0.334;
                    } else {
                        self.v_color = 0.0;
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_sliderColorShift(&mut self, mut v_l2660_setColorShift: f64) -> f64 {
        self.v_colorShift = (if (v_l2660_setColorShift) > (0.2) {
            1.0
        } else {
            0.0
        });
        f64::NAN
    }
    fn f_sliderRainbow(&mut self, mut v_l2434_setRainbow: f64) -> f64 {
        self.v_rainbow = (if (v_l2434_setRainbow) > (0.2) {
            1.0
        } else {
            0.0
        });
        f64::NAN
    }
}
