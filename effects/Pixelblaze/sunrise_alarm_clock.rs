// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/5d3WQKjDJtPwJnyqr
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Pattern author: Drew Macrae
// Source SHA-256: 2f3a0062e9e18a6b81563324fded709bfd0174ca021d6eb2f0b3cb624c654b0b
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
    id: "pixelblaze:2f3a0062e9e18a6b81563324fded709bfd0174ca021d6eb2f0b3cb624c654b0b",
    name: "Sunrise Alarm Clock",
    source: "Pixelblaze",
    sha256: Some("e49a9b27431107028bd6df0daca6ee6f5ede3c5fd734f4787106682241e86b0e"),
    audio: false,
    clock: true,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Cloudiness", "number", 0, 100, 50),
        Parameter::new("pb1", "Vign", "number", 0, 100, 50),
        Parameter::new("pb2", "Gamma", "number", 0, 100, 50),
    ],
    create: || Box::new(Pattern::<Kernel>::new(true)),
};

#[derive(Default)]
struct Kernel {
    pb: pb::Runtime,
    palette: Option<Buffer>,
    clock: [f64; 4],
    fuel: u32,
    depth: u8,
    v_BLACK: Buffer,
    v_CloudPallet: Grid,
    v_Cloudiness: f64,
    v_Clouds: Buffer,
    v_DAWNE: Buffer,
    v_DAWNW: Buffer,
    v_HALFRISE: f64,
    v_NOONCLOUDS: Buffer,
    v_NOONSKY: Buffer,
    v_SUN: Buffer,
    v_SUNWIDTH: f64,
    v_Sky: Buffer,
    v_SkyPallet: Grid,
    v__lastSecond: f64,
    v__ms: f64,
    v__temp: Buffer,
    v_amountInPixel: f64,
    v_b: f64,
    v_clouds: f64,
    v_currentWakeTime: f64,
    v_demo: f64,
    v_e: f64,
    v_env: f64,
    v_g: f64,
    v_gamma: f64,
    v_hoursInDay: f64,
    v_livecount: f64,
    v_progress: f64,
    v_r: f64,
    v_secondcolor: f64,
    v_sleepTime: f64,
    v_sunStart: f64,
    v_sunStop: f64,
    v_timer: f64,
    v_wakeTime: f64,
    v_weekendWakeTime: f64,
    v_x: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_Cloudiness = f64::NAN;
        self.v_HALFRISE = f64::NAN;
        self.v_SUNWIDTH = f64::NAN;
        self.v__lastSecond = f64::NAN;
        self.v__ms = f64::NAN;
        self.v_amountInPixel = f64::NAN;
        self.v_b = f64::NAN;
        self.v_clouds = f64::NAN;
        self.v_currentWakeTime = f64::NAN;
        self.v_demo = f64::NAN;
        self.v_e = f64::NAN;
        self.v_env = f64::NAN;
        self.v_g = f64::NAN;
        self.v_gamma = f64::NAN;
        self.v_hoursInDay = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_progress = f64::NAN;
        self.v_r = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_sleepTime = f64::NAN;
        self.v_sunStart = f64::NAN;
        self.v_sunStop = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_wakeTime = f64::NAN;
        self.v_weekendWakeTime = f64::NAN;
        self.v_x = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_demo = 1.0;
        self.v_hoursInDay = ((7.0) - (0.5));
        self.v__ms = 0.0;
        self.v__lastSecond = 0.0;
        self.v_DAWNE = Buffer::from_vec(vec![1.0, 0.0, 0.0]);
        self.v_DAWNW = Buffer::from_vec(vec![0.0, 0.0, 0.2]);
        self.v_wakeTime = 7.0;
        self.v_weekendWakeTime = 9.0;
        self.v_currentWakeTime = 0.0;
        self.v_NOONSKY = Buffer::from_vec(vec![0.25, 0.25, 0.5]);
        self.v_SUN = Buffer::from_vec(vec![1.0, 1.0, 0.9]);
        self.v_sleepTime = 21.0;
        self.v_progress = 0.0;
        self.v_HALFRISE = 0.5;
        self.v_BLACK = Buffer::from_vec(vec![0.0, 0.0, 0.0]);
        self.v_SkyPallet = Grid::from_vec(vec![
            self.v_BLACK.clone(),
            self.v_BLACK.clone(),
            self.v_BLACK.clone(),
            self.v_BLACK.clone(),
        ]);
        self.v_CloudPallet = Grid::from_vec(vec![
            self.v_BLACK.clone(),
            self.v_BLACK.clone(),
            self.v_BLACK.clone(),
            self.v_BLACK.clone(),
        ]);
        self.v_SUNWIDTH = 2.0;
        self.v_sunStart = 0.0;
        self.v_sunStop = 0.0;
        self.v_NOONCLOUDS = Buffer::from_vec(vec![0.5, 0.5, 0.5]);
        self.v_Clouds = Buffer::zeros(3.0);
        self.v_gamma = 0.0;
        self.v__temp = Buffer::zeros(3.0);
        self.v_Sky = Buffer::zeros(3.0);
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderCloudiness(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderVign(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderGamma(arg_0)
        });
    }
    fn advance(&mut self, dt: f64, ctx: &Context, clock: [f64; 4]) {
        self.fuel = 1000000;
        self.clock = clock;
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
            self.f_render(arg_0, arg_1)
        });
    }
}
impl Kernel {
    fn f_ColorChoices(&mut self) -> f64 {
        if pb::truth(
            ({
                let __lhs = (if !pb::truth(self.v_demo) { 1.0 } else { 0.0 });
                if pb::truth(__lhs) {
                    ({
                        let __lhs = (if (self.clock[3]) == (1.0) { 1.0 } else { 0.0 });
                        if !pb::truth(__lhs) {
                            (if (self.clock[3]) == (7.0) { 1.0 } else { 0.0 })
                        } else {
                            __lhs
                        }
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            self.v_currentWakeTime = self.v_weekendWakeTime;
        } else {
            self.v_currentWakeTime = self.v_wakeTime;
        }
        if pb::truth(
            (if (self.v_hoursInDay) < (self.v_currentWakeTime) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = self.f_beginSunrise();
        } else {
            if pb::truth(
                (if (self.v_hoursInDay) < ((self.v_currentWakeTime) + (self.v_HALFRISE)) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                let _ = self.f_endSunrise();
            } else {
                if pb::truth(
                    (if (self.v_hoursInDay) < ((self.v_sleepTime) - (self.v_HALFRISE)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = self.f_day();
                } else {
                    if pb::truth(
                        (if (self.v_hoursInDay) < (self.v_sleepTime) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        let _ = self.f_beginSunset();
                    } else {
                        if pb::truth(
                            (if (self.v_hoursInDay) < ((self.v_sleepTime) + (self.v_HALFRISE)) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            let _ = self.f_endSunset();
                        }
                    }
                }
            }
        }
        if pb::truth(
            (if (self.v_hoursInDay) < (self.v_currentWakeTime) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_sunStart = (-(1.0));
            self.v_sunStop = (-(1.0));
        } else {
            if pb::truth(
                (if (self.v_hoursInDay) < (self.v_sleepTime) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_sunStart = (((((self.v_hoursInDay) - (self.v_currentWakeTime))
                    / ((self.v_sleepTime) - (self.v_currentWakeTime)))
                    * (132.0))
                    - ((self.v_SUNWIDTH) / (2.0)));
                self.v_sunStop = ((self.v_sunStart) + (self.v_SUNWIDTH));
            } else {
                self.v_sunStart = ((132.0) + (1.0));
                self.v_sunStop = ((132.0) + (1.0));
            }
        }
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l981_delta: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l981_delta;
            self.f_updateMS(arg_0)
        });
        if pb::truth(self.v_demo) {
            self.v_hoursInDay = ((self.v_hoursInDay) + ((v_l981_delta) / (1000.0)));
            if pb::truth(
                (if (self.v_hoursInDay) > (24.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_demo = 0.0;
            }
        } else {
            self.v_hoursInDay = ((self.clock[0])
                + (((self.clock[1])
                    + (((self.clock[2]) + ((self.f_clockMs()) / (1000.0))) / (60.0)))
                    / (60.0)));
        }
        let _ = self.f_ColorChoices();
        f64::NAN
    }
    fn f_beginSunrise(&mut self) -> f64 {
        self.v_progress = ((((self.v_hoursInDay) - (self.v_currentWakeTime)) + (self.v_HALFRISE))
            / (self.v_HALFRISE));
        let _ = ({
            let buf = self.v_SkyPallet.clone();
            let key = 0.0;
            let val = self.v_BLACK.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_SkyPallet.clone();
            let key = 1.0;
            let val = self.v_BLACK.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_SkyPallet.clone();
            let key = 2.0;
            let val = self.v_DAWNE.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_SkyPallet.clone();
            let key = 3.0;
            let val = self.v_DAWNW.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_CloudPallet.clone();
            let key = 0.0;
            let val = self.v_BLACK.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_CloudPallet.clone();
            let key = 1.0;
            let val = self.v_BLACK.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_CloudPallet.clone();
            let key = 2.0;
            let val = self.v_BLACK.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_CloudPallet.clone();
            let key = 3.0;
            let val = self.v_DAWNE.clone();
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_beginSunset(&mut self) -> f64 {
        self.v_progress =
            ((((self.v_hoursInDay) - (self.v_sleepTime)) + (self.v_HALFRISE)) / (self.v_HALFRISE));
        let _ = ({
            let buf = self.v_SkyPallet.clone();
            let key = 0.0;
            let val = self.v_NOONSKY.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_SkyPallet.clone();
            let key = 1.0;
            let val = self.v_NOONSKY.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_SkyPallet.clone();
            let key = 2.0;
            let val = self.v_DAWNW.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_SkyPallet.clone();
            let key = 3.0;
            let val = self.v_DAWNE.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_CloudPallet.clone();
            let key = 0.0;
            let val = self.v_NOONCLOUDS.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_CloudPallet.clone();
            let key = 1.0;
            let val = self.v_NOONCLOUDS.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_CloudPallet.clone();
            let key = 2.0;
            let val = self.v_DAWNE.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_CloudPallet.clone();
            let key = 3.0;
            let val = self.v_BLACK.clone();
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_clockMs(&mut self) -> f64 {
        return self.v__ms;
        f64::NAN
    }
    fn f_day(&mut self) -> f64 {
        self.v_progress = ((((self.v_hoursInDay) - (self.v_currentWakeTime)) - (self.v_HALFRISE))
            / (((self.v_sleepTime) - ((2.0) * (self.v_HALFRISE))) - (self.v_currentWakeTime)));
        let _ = ({
            let buf = self.v_SkyPallet.clone();
            let key = 0.0;
            let val = self.v_NOONSKY.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_SkyPallet.clone();
            let key = 1.0;
            let val = self.v_NOONSKY.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_SkyPallet.clone();
            let key = 2.0;
            let val = self.v_NOONSKY.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_SkyPallet.clone();
            let key = 3.0;
            let val = self.v_NOONSKY.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_CloudPallet.clone();
            let key = 0.0;
            let val = self.v_NOONCLOUDS.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_CloudPallet.clone();
            let key = 1.0;
            let val = self.v_NOONCLOUDS.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_CloudPallet.clone();
            let key = 2.0;
            let val = self.v_NOONCLOUDS.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_CloudPallet.clone();
            let key = 3.0;
            let val = self.v_NOONCLOUDS.clone();
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_endSunrise(&mut self) -> f64 {
        self.v_progress = (((self.v_hoursInDay) - (self.v_currentWakeTime)) / (self.v_HALFRISE));
        let _ = ({
            let buf = self.v_SkyPallet.clone();
            let key = 0.0;
            let val = self.v_DAWNE.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_SkyPallet.clone();
            let key = 1.0;
            let val = self.v_DAWNW.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_SkyPallet.clone();
            let key = 2.0;
            let val = self.v_NOONSKY.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_SkyPallet.clone();
            let key = 3.0;
            let val = self.v_NOONSKY.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_CloudPallet.clone();
            let key = 0.0;
            let val = self.v_BLACK.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_CloudPallet.clone();
            let key = 1.0;
            let val = self.v_DAWNE.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_CloudPallet.clone();
            let key = 2.0;
            let val = self.v_NOONCLOUDS.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_CloudPallet.clone();
            let key = 3.0;
            let val = self.v_NOONCLOUDS.clone();
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_endSunset(&mut self) -> f64 {
        self.v_progress = (((self.v_hoursInDay) - (self.v_sleepTime)) / (self.v_HALFRISE));
        let _ = ({
            let buf = self.v_SkyPallet.clone();
            let key = 0.0;
            let val = self.v_DAWNW.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_SkyPallet.clone();
            let key = 1.0;
            let val = self.v_DAWNE.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_SkyPallet.clone();
            let key = 2.0;
            let val = self.v_BLACK.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_SkyPallet.clone();
            let key = 3.0;
            let val = self.v_BLACK.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_CloudPallet.clone();
            let key = 0.0;
            let val = self.v_DAWNE.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_CloudPallet.clone();
            let key = 1.0;
            let val = self.v_BLACK.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_CloudPallet.clone();
            let key = 2.0;
            let val = self.v_BLACK.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_CloudPallet.clone();
            let key = 3.0;
            let val = self.v_BLACK.clone();
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_incrementByScaledVec(
        &mut self,
        mut v_l6370_Output: Buffer,
        mut v_l6370_Input: Buffer,
        mut v_l6370_scale: f64,
    ) -> f64 {
        let _ = ({
            let buf = v_l6370_Output.clone();
            let key = 0.0;
            let val = ((buf.get(key)) + (((v_l6370_Input.clone()).get(0.0)) * (v_l6370_scale)));
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l6370_Output.clone();
            let key = 1.0;
            let val = ((buf.get(key)) + (((v_l6370_Input.clone()).get(1.0)) * (v_l6370_scale)));
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l6370_Output.clone();
            let key = 2.0;
            let val = ((buf.get(key)) + (((v_l6370_Input.clone()).get(2.0)) * (v_l6370_scale)));
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_inputNumberSleepTime(&mut self, mut v_l2600_v: f64) -> f64 {
        self.v_sleepTime = v_l2600_v;
        f64::NAN
    }
    fn f_inputNumberWakeTime(&mut self, mut v_l2074_v: f64) -> f64 {
        self.v_wakeTime = v_l2074_v;
        if pb::truth(self.v_demo) {
            self.v_hoursInDay = ((self.v_wakeTime) - ((1.5) * (self.v_HALFRISE)));
        }
        f64::NAN
    }
    fn f_inputNumberWeekendWakeTime(&mut self, mut v_l2286_v: f64) -> f64 {
        self.v_weekendWakeTime = v_l2286_v;
        f64::NAN
    }
    fn f_mix4Ways(
        &mut self,
        mut v_l5880_Output: Buffer,
        mut v_l5880_UL: Buffer,
        mut v_l5880_UR: Buffer,
        mut v_l5880_LL: Buffer,
        mut v_l5880_LR: Buffer,
        mut v_l5880__x: f64,
        mut v_l5880__y: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: Buffer = v_l5880_Output.clone();
            let arg_1: Buffer = v_l5880_UL.clone();
            let arg_2: Buffer = v_l5880_UR.clone();
            let arg_3: f64 = v_l5880__x;
            self.f_mixVectors(arg_0, arg_1, arg_2, arg_3)
        });
        let _ = ({
            let arg_0: Buffer = self.v__temp.clone();
            let arg_1: Buffer = v_l5880_LL.clone();
            let arg_2: Buffer = v_l5880_LR.clone();
            let arg_3: f64 = v_l5880__x;
            self.f_mixVectors(arg_0, arg_1, arg_2, arg_3)
        });
        let _ = ({
            let arg_0: Buffer = v_l5880_Output.clone();
            let arg_1: Buffer = v_l5880_Output.clone();
            let arg_2: Buffer = self.v__temp.clone();
            let arg_3: f64 = v_l5880__y;
            self.f_mixVectors(arg_0, arg_1, arg_2, arg_3)
        });
        f64::NAN
    }
    fn f_mixVectors(
        &mut self,
        mut v_l6025_Out: Buffer,
        mut v_l6025_L: Buffer,
        mut v_l6025_R: Buffer,
        mut v_l6025__x: f64,
    ) -> f64 {
        let _ = ({
            let buf = v_l6025_Out.clone();
            let key = 0.0;
            let val = pb::mix(
                (v_l6025_L.clone()).get(0.0),
                (v_l6025_R.clone()).get(0.0),
                v_l6025__x,
            );
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l6025_Out.clone();
            let key = 1.0;
            let val = pb::mix(
                (v_l6025_L.clone()).get(1.0),
                (v_l6025_R.clone()).get(1.0),
                v_l6025__x,
            );
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l6025_Out.clone();
            let key = 2.0;
            let val = pb::mix(
                (v_l6025_L.clone()).get(2.0),
                (v_l6025_R.clone()).get(2.0),
                v_l6025__x,
            );
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_packRGB(
        &mut self,
        mut v_l6142_out: Buffer,
        mut v_l6142_r: f64,
        mut v_l6142_g: f64,
        mut v_l6142_b: f64,
    ) -> f64 {
        let _ = ({
            let buf = v_l6142_out.clone();
            let key = 0.0;
            let val = v_l6142_r;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l6142_out.clone();
            let key = 1.0;
            let val = v_l6142_g;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l6142_out.clone();
            let key = 2.0;
            let val = v_l6142_b;
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_render(&mut self, mut v_l6523_index: f64, mut v_l6523_x: f64) -> f64 {
        if pb::truth(
            ({
                let __lhs = (if (self.v_hoursInDay) < ((self.v_currentWakeTime) - (self.v_HALFRISE))
                {
                    1.0
                } else {
                    0.0
                });
                if !pb::truth(__lhs) {
                    (if (self.v_hoursInDay) > ((self.v_sleepTime) + (self.v_HALFRISE)) {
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
                self.pb.rgb(0.0, 0.0, 0.0);
                f64::NAN
            });
            return f64::NAN;
        } else {
            let _ = ({
                let arg_0: Buffer = self.v_Sky.clone();
                let arg_1: Buffer = (self.v_SkyPallet.clone()).row(0.0);
                let arg_2: Buffer = (self.v_SkyPallet.clone()).row(1.0);
                let arg_3: Buffer = (self.v_SkyPallet.clone()).row(2.0);
                let arg_4: Buffer = (self.v_SkyPallet.clone()).row(3.0);
                let arg_5: f64 = v_l6523_x;
                let arg_6: f64 = self.v_progress;
                self.f_mix4Ways(arg_0, arg_1, arg_2, arg_3, arg_4, arg_5, arg_6)
            });
            let _ = ({
                let arg_0: Buffer = self.v_Clouds.clone();
                let arg_1: Buffer = (self.v_CloudPallet.clone()).row(0.0);
                let arg_2: Buffer = (self.v_CloudPallet.clone()).row(1.0);
                let arg_3: Buffer = (self.v_CloudPallet.clone()).row(2.0);
                let arg_4: Buffer = (self.v_CloudPallet.clone()).row(3.0);
                let arg_5: f64 = v_l6523_x;
                let arg_6: f64 = self.v_progress;
                self.f_mix4Ways(arg_0, arg_1, arg_2, arg_3, arg_4, arg_5, arg_6)
            });
        }
        if pb::truth(
            ({
                let __lhs = (if (v_l6523_index) > ((self.v_sunStart) - (1.0)) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (v_l6523_index) < ((self.v_sunStop) + (1.0)) {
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
                (if (v_l6523_index) < (self.v_sunStart) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_amountInPixel = (((v_l6523_index) - (self.v_sunStart)) + (1.0));
                let _ = ({
                    let arg_0: Buffer = self.v_Sky.clone();
                    let arg_1: Buffer = self.v_SUN.clone();
                    let arg_2: f64 = ((self.v_amountInPixel) * (2.0));
                    self.f_incrementByScaledVec(arg_0, arg_1, arg_2)
                });
            } else {
                if pb::truth(
                    (if (v_l6523_index) < (self.v_sunStop) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let arg_0: Buffer = self.v_Sky.clone();
                        let arg_1: Buffer = self.v_SUN.clone();
                        self.f_incrementByScaledVec(arg_0, arg_1, 2.0)
                    });
                } else {
                    self.v_amountInPixel = (((self.v_sunStop) - (v_l6523_index)) + (1.0));
                    let _ = ({
                        let arg_0: Buffer = self.v_Sky.clone();
                        let arg_1: Buffer = self.v_SUN.clone();
                        let arg_2: f64 = ((self.v_amountInPixel) * (2.0));
                        self.f_incrementByScaledVec(arg_0, arg_1, arg_2)
                    });
                }
            }
        }
        self.v_clouds = ((((0.5)
            + ({
                let (__arg0, __arg1, __arg2, __arg3) = (
                    (((10.0) * (v_l6523_x))
                        + ((self.v_hoursInDay) * ((5.0) + ((50.0) * ((1.0) - (self.v_demo)))))),
                    ((self.v_hoursInDay) * ((1.0) + ((5.0) * ((1.0) - (self.v_demo))))),
                    0.0,
                    0.0,
                );
                self.pb.perlin(__arg0, __arg1, __arg2)
            }))
            * (self.v_Cloudiness))
            * (2.0));
        self.v_clouds = pb::clamp(self.v_clouds, 0.0, 1.0);
        let _ = ({
            let arg_0: Buffer = self.v_Sky.clone();
            let arg_1: Buffer = self.v_Sky.clone();
            let arg_2: Buffer = self.v_Clouds.clone();
            let arg_3: f64 = self.v_clouds;
            self.f_mixVectors(arg_0, arg_1, arg_2, arg_3)
        });
        let _ = ({
            let arg_0: Buffer = self.v_Sky.clone();
            self.f_unpackRGB(arg_0)
        });
        self.v_env = ({
            let (__x, __y): (f64, f64) = (
                f64::sin(((((v_l6523_index) + (1.0)) / ((132.0) + (1.0))) * (PI))),
                self.v_e,
            );
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                (({
                    let (__x, __y): (f64, f64) = (self.v_r, self.v_gamma);
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                }) * (self.v_env)),
                (({
                    let (__x, __y): (f64, f64) = (self.v_g, self.v_gamma);
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                }) * (self.v_env)),
                (({
                    let (__x, __y): (f64, f64) = (self.v_b, self.v_gamma);
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                }) * (self.v_env)),
            );
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_rgbPickerClouds(
        &mut self,
        mut v_l5471_r: f64,
        mut v_l5471_g: f64,
        mut v_l5471_b: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: Buffer = self.v_NOONCLOUDS.clone();
            let arg_1: f64 = v_l5471_r;
            let arg_2: f64 = v_l5471_g;
            let arg_3: f64 = v_l5471_b;
            self.f_packRGB(arg_0, arg_1, arg_2, arg_3)
        });
        let _ = ({
            let arg_0: Buffer = self.v_NOONCLOUDS.clone();
            self.f_scale(arg_0, 0.5)
        });
        f64::NAN
    }
    fn f_rgbPickerDawnE(
        &mut self,
        mut v_l1835_r: f64,
        mut v_l1835_g: f64,
        mut v_l1835_b: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: Buffer = self.v_DAWNE.clone();
            let arg_1: f64 = v_l1835_r;
            let arg_2: f64 = v_l1835_g;
            let arg_3: f64 = v_l1835_b;
            self.f_packRGB(arg_0, arg_1, arg_2, arg_3)
        });
        f64::NAN
    }
    fn f_rgbPickerDawnW(
        &mut self,
        mut v_l1917_r: f64,
        mut v_l1917_g: f64,
        mut v_l1917_b: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: Buffer = self.v_DAWNW.clone();
            let arg_1: f64 = v_l1917_r;
            let arg_2: f64 = v_l1917_g;
            let arg_3: f64 = v_l1917_b;
            self.f_packRGB(arg_0, arg_1, arg_2, arg_3)
        });
        f64::NAN
    }
    fn f_rgbPickerNoon(
        &mut self,
        mut v_l2406_r: f64,
        mut v_l2406_g: f64,
        mut v_l2406_b: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: Buffer = self.v_NOONSKY.clone();
            let arg_1: f64 = v_l2406_r;
            let arg_2: f64 = v_l2406_g;
            let arg_3: f64 = v_l2406_b;
            self.f_packRGB(arg_0, arg_1, arg_2, arg_3)
        });
        let _ = ({
            let arg_0: Buffer = self.v_NOONSKY.clone();
            self.f_scale(arg_0, 0.5)
        });
        f64::NAN
    }
    fn f_rgbPickerSun(
        &mut self,
        mut v_l2508_r: f64,
        mut v_l2508_g: f64,
        mut v_l2508_b: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: Buffer = self.v_SUN.clone();
            let arg_1: f64 = v_l2508_r;
            let arg_2: f64 = v_l2508_g;
            let arg_3: f64 = v_l2508_b;
            self.f_packRGB(arg_0, arg_1, arg_2, arg_3)
        });
        f64::NAN
    }
    fn f_scale(&mut self, mut v_l6275_input: Buffer, mut v_l6275_a: f64) -> f64 {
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
                if !pb::truth(
                    (if (self.v_x) < ((v_l6275_input.clone()).length()) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = v_l6275_input.clone();
                    let key = f64::trunc(self.v_x);
                    let val = ((buf.get(key)) * (v_l6275_a));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_sliderCloudiness(&mut self, mut v_l5559_v: f64) -> f64 {
        self.v_Cloudiness = v_l5559_v;
        f64::NAN
    }
    fn f_sliderGamma(&mut self, mut v_l5819_v: f64) -> f64 {
        self.v_gamma = ((v_l5819_v) + (1.0));
        f64::NAN
    }
    fn f_sliderVign(&mut self, mut v_l5703_v: f64) -> f64 {
        self.v_e = v_l5703_v;
        f64::NAN
    }
    fn f_unpackRGB(&mut self, mut v_l6206_input: Buffer) -> f64 {
        self.v_r = (v_l6206_input.clone()).get(0.0);
        self.v_g = (v_l6206_input.clone()).get(1.0);
        self.v_b = (v_l6206_input.clone()).get(2.0);
        f64::NAN
    }
    fn f_updateMS(&mut self, mut v_l1597_delta: f64) -> f64 {
        if pb::truth(
            (if (self.v__lastSecond) == (self.clock[2]) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v__ms = ((self.v__ms) + (v_l1597_delta));
        } else {
            self.v__lastSecond = self.clock[2];
            self.v__ms = min(v_l1597_delta, ((self.v__ms) % (1000.0)));
        }
        f64::NAN
    }
}
