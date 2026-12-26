// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/7nLicYxSg6nLbZfD4
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Pattern author: Chris Miller (ChrisNZ)
// Source SHA-256: cc852a7cfdcdb4c3a49c3c6476914eeeac242ab8079fc013ba2ab0594881d2af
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
    id: "pixelblaze:cc852a7cfdcdb4c3a49c3c6476914eeeac242ab8079fc013ba2ab0594881d2af",
    name: "Sound - Spectrum Analyser",
    source: "Pixelblaze",
    sha256: Some("9d7b04a9b3f00d168861235a118bbfd4d8c84a65ff7304d473b60e5458b5df2d"),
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
    v_averageMax: f64,
    v_currentMax: f64,
    v_energyAverage: f64,
    v_frequencyData: Buffer,
    v_fy: Buffer,
    v_h: f64,
    v_height: f64,
    v_i: f64,
    v_livecount: f64,
    v_logy: f64,
    v_maxFrequency: f64,
    v_maxFrequencyMagnitude: f64,
    v_peakDropMs: f64,
    v_peaks: Buffer,
    v_pic: Buffer,
    v_powerLevel: f64,
    v_s: f64,
    v_secondcolor: f64,
    v_sensitivity: f64,
    v_t1: f64,
    v_targetMax: f64,
    v_timer: f64,
    v_v: f64,
    v_width: f64,
    v_xPixel: f64,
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
        self.v_i = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_logy = f64::NAN;
        self.v_maxFrequency = f64::NAN;
        self.v_maxFrequencyMagnitude = f64::NAN;
        self.v_peakDropMs = f64::NAN;
        self.v_powerLevel = f64::NAN;
        self.v_s = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_sensitivity = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_targetMax = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_width = f64::NAN;
        self.v_xPixel = f64::NAN;
        self.v_yPixel = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_width = 24.0;
        self.v_height = ((132.0) / (self.v_width));
        self.v_peaks = Buffer::zeros(self.v_width);
        self.v_fy = Buffer::zeros(self.v_width);
        self.v_peakDropMs = 0.0;
        self.v_targetMax = 0.9;
        self.v_averageMax = 0.0;
        self.v_pic = self.f_makePIController(0.25, 1.8, 30.0, 0.0, 200.0);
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
    fn f_beforeRender(&mut self, mut v_l1429_delta: f64) -> f64 {
        self.v_sensitivity = max(
            1.0,
            ({
                let arg_0: Buffer = self.v_pic.clone();
                let arg_1: f64 = ((self.v_targetMax) - (self.v_averageMax));
                self.f_calcPIController(arg_0, arg_1)
            }),
        );
        self.v_t1 = self.pb.time(0.01);
        self.v_peakDropMs = ((self.v_peakDropMs) + (v_l1429_delta));
        if pb::truth(
            (if (self.v_peakDropMs) > (100.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_peakDropMs = 0.0;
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
                        let val = ((buf.get(key)) - (1.0));
                        buf.set(key, val)
                    });
                }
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
                self.v_logy = f64::ln((((self.v_i) / (self.v_width)) + (1.0)));
                self.v_powerLevel = (((self.v_frequencyData.clone())
                    .get(f64::trunc(((self.v_logy) * (32.0)))))
                    * (self.v_sensitivity));
                let _ = ({
                    let buf = self.v_fy.clone();
                    let key = f64::trunc(self.v_i);
                    let val = f64::floor(((min(1.0, self.v_powerLevel)) * (self.v_height)));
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
                self.v_currentMax = max(self.v_currentMax, self.v_powerLevel);
            }
        }
        self.v_averageMax = (((self.v_averageMax) - ((self.v_averageMax) / (50.0)))
            + ((self.v_currentMax) / (50.0)));
        f64::NAN
    }
    fn f_calcPIController(&mut self, mut v_l1296_pic: Buffer, mut v_l1296_err: f64) -> f64 {
        let _ = ({
            let buf = v_l1296_pic.clone();
            let key = 2.0;
            let val = pb::clamp(
                (((v_l1296_pic.clone()).get(2.0)) + (v_l1296_err)),
                (v_l1296_pic.clone()).get(3.0),
                (v_l1296_pic.clone()).get(4.0),
            );
            buf.set(key, val)
        });
        return ((((v_l1296_pic.clone()).get(0.0)) * (v_l1296_err))
            + (((v_l1296_pic.clone()).get(1.0)) * ((v_l1296_pic.clone()).get(2.0))));
        f64::NAN
    }
    fn f_makePIController(
        &mut self,
        mut v_l1121_kp: f64,
        mut v_l1121_ki: f64,
        mut v_l1121_start: f64,
        mut v_l1121_min: f64,
        mut v_l1121_max: f64,
    ) -> Buffer {
        let mut v_l1121_pic: Buffer = Default::default();
        v_l1121_pic = Buffer::zeros(5.0);
        let _ = ({
            let buf = v_l1121_pic.clone();
            let key = 0.0;
            let val = v_l1121_kp;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l1121_pic.clone();
            let key = 1.0;
            let val = v_l1121_ki;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l1121_pic.clone();
            let key = 2.0;
            let val = v_l1121_start;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l1121_pic.clone();
            let key = 3.0;
            let val = v_l1121_min;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l1121_pic.clone();
            let key = 4.0;
            let val = v_l1121_max;
            buf.set(key, val)
        });
        return v_l1121_pic.clone();
        Default::default()
    }
    fn f_render2D(
        &mut self,
        mut v_l2427_index: f64,
        mut v_l2427_x: f64,
        mut v_l2427_y: f64,
    ) -> f64 {
        self.v_xPixel = f64::floor(((v_l2427_x) * (self.v_width)));
        self.v_yPixel = (((self.v_height) - (1.0)) - (f64::floor(((v_l2427_y) * (self.v_height)))));
        self.v_h = (((self.v_t1) + (v_l2427_x)) - (f64::floor(((self.v_t1) + (v_l2427_x)))));
        self.v_s = (if ((self.v_peaks.clone()).get(f64::trunc(self.v_xPixel))) != (self.v_yPixel) {
            1.0
        } else {
            0.0
        });
        self.v_v = ({
            let __lhs = (if ((self.v_fy.clone()).get(f64::trunc(self.v_xPixel))) > (self.v_yPixel) {
                1.0
            } else {
                0.0
            });
            if !pb::truth(__lhs) {
                (if ((self.v_peaks.clone()).get(f64::trunc(self.v_xPixel))) == (self.v_yPixel) {
                    1.0
                } else {
                    0.0
                })
            } else {
                __lhs
            }
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
