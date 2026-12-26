// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/ZdiR5RtHTS83MocMX
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Pattern author: Drew Macrae
// Source SHA-256: 332c246adac1978cfa9be1637ba24420d98ee16bb26ef9cf33025239f3f60516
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
    id: "pixelblaze:332c246adac1978cfa9be1637ba24420d98ee16bb26ef9cf33025239f3f60516",
    name: "Sunrise Alarm Clock 1.3",
    source: "Pixelblaze",
    sha256: Some("6f72d5ad9bc33a2257fe24dd3eb8e45ba06914f48cb92d7de54690ee13fa252b"),
    audio: false,
    clock: true,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Cloudiness", "number", 0, 100, 50),
        Parameter::new("pb1", "Vign", "number", 0, 100, 50),
        Parameter::new("pb2", "Gamma", "number", 0, 100, 50),
        Parameter::new(
            "pb3",
            "Wake (minutes after midnight)",
            "number",
            0,
            1439,
            420,
        ),
        Parameter::new(
            "pb4",
            "Weekend wake (minutes after midnight)",
            "number",
            0,
            1439,
            540,
        ),
        Parameter::new(
            "pb5",
            "Sleep (minutes after midnight)",
            "number",
            0,
            1439,
            1260,
        ),
        Parameter::new("pb6", "Sunrise duration (minutes)", "number", 1, 360, 120),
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
    v_CloudsE: Buffer,
    v_CloudsW: Buffer,
    v_DAWNE: Buffer,
    v_DAWNW: Buffer,
    v_MIDE: Buffer,
    v_MIDW: Buffer,
    v_NOONCLOUDS: Buffer,
    v_NOONSKY: Buffer,
    v_NOONSUN: Buffer,
    v_RISE: f64,
    v_SUN: Buffer,
    v_SUNWIDTH: f64,
    v_SUN_BRIGHTNESS: f64,
    v_Sky: Buffer,
    v_SkyE: Buffer,
    v_SkyPallet: Grid,
    v_SkyW: Buffer,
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
    v_livecount: f64,
    v_minutesInDay: f64,
    v_progress: f64,
    v_r: f64,
    v_secondcolor: f64,
    v_sleepTime: f64,
    v_sleepTimeHours: f64,
    v_sleepTimeMinutes: f64,
    v_sunStart: f64,
    v_sunStop: f64,
    v_timer: f64,
    v_wakeTime: f64,
    v_wakeTimeHours: f64,
    v_wakeTimeMinutes: f64,
    v_weekendWakeHours: f64,
    v_weekendWakeMinutes: f64,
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
        self.v_RISE = f64::NAN;
        self.v_SUNWIDTH = f64::NAN;
        self.v_SUN_BRIGHTNESS = f64::NAN;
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
        self.v_livecount = f64::NAN;
        self.v_minutesInDay = f64::NAN;
        self.v_progress = f64::NAN;
        self.v_r = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_sleepTime = f64::NAN;
        self.v_sleepTimeHours = f64::NAN;
        self.v_sleepTimeMinutes = f64::NAN;
        self.v_sunStart = f64::NAN;
        self.v_sunStop = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_wakeTime = f64::NAN;
        self.v_wakeTimeHours = f64::NAN;
        self.v_wakeTimeMinutes = f64::NAN;
        self.v_weekendWakeHours = f64::NAN;
        self.v_weekendWakeMinutes = f64::NAN;
        self.v_weekendWakeTime = f64::NAN;
        self.v_x = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_wakeTime = 7.0;
        self.v_wakeTimeHours = 7.0;
        self.v_wakeTimeMinutes = 0.0;
        self.v_weekendWakeTime = 9.0;
        self.v_weekendWakeHours = 9.0;
        self.v_weekendWakeMinutes = 0.0;
        self.v_sleepTime = 21.0;
        self.v_sleepTimeHours = 21.0;
        self.v_sleepTimeMinutes = 0.0;
        self.v_demo = 1.0;
        self.v_minutesInDay = 0.0;
        self.v__ms = 0.0;
        self.v__lastSecond = 0.0;
        self.v_DAWNE = Buffer::from_vec(vec![1.0, 0.0, 0.0]);
        self.v_DAWNW = Buffer::from_vec(vec![0.0, 0.0, 0.2]);
        self.v_MIDE = Buffer::from_vec(vec![1.0, 0.0, 0.0]);
        self.v_MIDW = Buffer::from_vec(vec![0.0, 0.0, 0.2]);
        self.v_currentWakeTime = 0.0;
        self.v_NOONSKY = Buffer::from_vec(vec![0.25, 0.25, 0.5]);
        self.v_SUN = Buffer::from_vec(vec![1.0, 1.0, 0.9]);
        self.v_NOONSUN = Buffer::from_vec(vec![1.0, 1.0, 0.9]);
        self.v_progress = 0.0;
        self.v_RISE = 120.0;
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
        self.v_wakeTime = controls[3];
        self.v_weekendWakeTime = controls[4];
        self.v_sleepTime = controls[5];
        self.v_RISE = controls[6];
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
            (if (self.v_minutesInDay) < ((self.v_currentWakeTime) - ((self.v_RISE) / (2.0))) {
                1.0
            } else {
                0.0
            }),
        ) {
        } else {
            if pb::truth(
                (if (self.v_minutesInDay) < ((self.v_currentWakeTime) - ((self.v_RISE) / (6.0))) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                let _ = self.f_beginSunrise();
            } else {
                if pb::truth(
                    (if (self.v_minutesInDay) < ((self.v_currentWakeTime) + ((self.v_RISE) / (6.0)))
                    {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = self.f_midSunrise();
                } else {
                    if pb::truth(
                        (if (self.v_minutesInDay)
                            < ((self.v_currentWakeTime) + ((self.v_RISE) / (2.0)))
                        {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        let _ = self.f_endSunrise();
                    } else {
                        if pb::truth(
                            (if (self.v_minutesInDay)
                                < ((self.v_sleepTime) - ((self.v_RISE) / (2.0)))
                            {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            let _ = self.f_day();
                        } else {
                            if pb::truth(
                                (if (self.v_minutesInDay)
                                    < ((self.v_sleepTime) - ((self.v_RISE) / (6.0)))
                                {
                                    1.0
                                } else {
                                    0.0
                                }),
                            ) {
                                let _ = self.f_beginSunset();
                            } else {
                                if pb::truth(
                                    (if (self.v_minutesInDay)
                                        < ((self.v_sleepTime) + ((self.v_RISE) / (6.0)))
                                    {
                                        1.0
                                    } else {
                                        0.0
                                    }),
                                ) {
                                    let _ = self.f_midSunset();
                                } else {
                                    if pb::truth(
                                        (if (self.v_minutesInDay)
                                            < ((self.v_sleepTime) + ((self.v_RISE) / (2.0)))
                                        {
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
                }
            }
        }
        if pb::truth(
            (if (self.v_minutesInDay) < (self.v_currentWakeTime) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_sunStart = (-(1.0));
            self.v_sunStop = (-(1.0));
        } else {
            if pb::truth(
                (if (self.v_minutesInDay) < (self.v_sleepTime) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_sunStart = (((((self.v_minutesInDay) - (self.v_currentWakeTime))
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
    fn f_beforeRender(&mut self, mut v_l2482_delta: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l2482_delta;
            self.f_updateMS(arg_0)
        });
        if pb::truth(self.v_demo) {
            self.v_minutesInDay =
                ((self.v_minutesInDay) + (((v_l2482_delta) / (1000.0)) * (110.0)));
            if pb::truth(
                (if (self.v_minutesInDay) > ((24.0) * (60.0)) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_demo = 0.0;
            }
        } else {
            self.v_minutesInDay = (((self.clock[0]) * (60.0))
                + ((self.clock[1])
                    + (((self.clock[2]) + ((self.f_clockMs()) / (1000.0))) / (60.0))));
        }
        let _ = self.f_ColorChoices();
        f64::NAN
    }
    fn f_beginSunrise(&mut self) -> f64 {
        self.v_progress = (((((self.v_minutesInDay) - (self.v_currentWakeTime))
            + ((self.v_RISE) / (2.0)))
            / (self.v_RISE))
            * (3.0));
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
            let val = self.v_DAWNW.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_CloudPallet.clone();
            let key = 3.0;
            let val = self.v_DAWNE.clone();
            buf.set(key, val)
        });
        let _ = ({
            let arg_0: Buffer = self.v_SUN.clone();
            let arg_1: Buffer = self.v_DAWNE.clone();
            let arg_2: Buffer = self.v_DAWNE.clone();
            self.f_mixVectors(arg_0, arg_1, arg_2, 1.0)
        });
        f64::NAN
    }
    fn f_beginSunset(&mut self) -> f64 {
        let _ = self.f_endSunrise();
        let _ = ({
            let arg_0: Grid = self.v_SkyPallet.clone();
            self.f_flip(arg_0)
        });
        let _ = ({
            let arg_0: Grid = self.v_CloudPallet.clone();
            self.f_flip(arg_0)
        });
        self.v_progress = (((((self.v_minutesInDay) - (self.v_sleepTime))
            + ((self.v_RISE) / (2.0)))
            / (self.v_RISE))
            * (3.0));
        let _ = ({
            let arg_0: Buffer = self.v_SUN.clone();
            let arg_1: Buffer = self.v_NOONSUN.clone();
            let arg_2: Buffer = self.v_MIDE.clone();
            let arg_3: f64 = self.v_progress;
            self.f_mixVectors(arg_0, arg_1, arg_2, arg_3)
        });
        f64::NAN
    }
    fn f_black(&mut self) -> f64 {
        let _ = ({
            let buf = self.v_SkyPallet.clone();
            let key = 0.0;
            let val = ({
                let buf = self.v_SkyPallet.clone();
                let key = 1.0;
                let val = ({
                    let buf = self.v_SkyPallet.clone();
                    let key = 2.0;
                    let val = ({
                        let buf = self.v_SkyPallet.clone();
                        let key = 3.0;
                        let val = self.v_BLACK.clone();
                        buf.set(key, val)
                    });
                    buf.set(key, val)
                });
                buf.set(key, val)
            });
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_CloudPallet.clone();
            let key = 0.0;
            let val = ({
                let buf = self.v_CloudPallet.clone();
                let key = 1.0;
                let val = ({
                    let buf = self.v_SkyPallet.clone();
                    let key = 2.0;
                    let val = ({
                        let buf = self.v_SkyPallet.clone();
                        let key = 3.0;
                        let val = self.v_BLACK.clone();
                        buf.set(key, val)
                    });
                    buf.set(key, val)
                });
                buf.set(key, val)
            });
            buf.set(key, val)
        });
        let _ = ({
            let arg_0: Buffer = self.v_SUN.clone();
            let arg_1: Buffer = self.v_BLACK.clone();
            let arg_2: Buffer = self.v_BLACK.clone();
            self.f_mixVectors(arg_0, arg_1, arg_2, 1.0)
        });
        f64::NAN
    }
    fn f_clockMs(&mut self) -> f64 {
        return self.v__ms;
        f64::NAN
    }
    fn f_control_0(&mut self, mut v_l1249_v: f64) -> f64 {
        self.v_wakeTimeMinutes = v_l1249_v;
        self.v_wakeTime = (((self.v_wakeTimeHours) * (60.0)) + (self.v_wakeTimeMinutes));
        if pb::truth(self.v_demo) {
            self.v_minutesInDay = ((self.v_wakeTime) - ((self.v_RISE) / (2.0)));
        }
        f64::NAN
    }
    fn f_control_1(&mut self, mut v_l1734_v: f64) -> f64 {
        self.v_weekendWakeMinutes = v_l1734_v;
        self.v_weekendWakeTime =
            (((self.v_weekendWakeHours) * (60.0)) + (self.v_weekendWakeMinutes));
        f64::NAN
    }
    fn f_control_2(&mut self, mut v_l2109_v: f64) -> f64 {
        self.v_sleepTimeMinutes = v_l2109_v;
        self.v_sleepTime = (((self.v_sleepTimeHours) * (60.0)) + (self.v_sleepTimeMinutes));
        f64::NAN
    }
    fn f_control_3(&mut self, mut v_l3671_r: f64, mut v_l3671_g: f64, mut v_l3671_b: f64) -> f64 {
        let _ = ({
            let arg_0: Buffer = self.v_MIDW.clone();
            let arg_1: f64 = v_l3671_r;
            let arg_2: f64 = v_l3671_g;
            let arg_3: f64 = v_l3671_b;
            self.f_packRGB(arg_0, arg_1, arg_2, arg_3)
        });
        f64::NAN
    }
    fn f_day(&mut self) -> f64 {
        self.v_progress = ((((self.v_minutesInDay) - (self.v_currentWakeTime))
            - ((self.v_RISE) / (2.0)))
            / (((self.v_sleepTime) - (self.v_RISE)) - (self.v_currentWakeTime)));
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
        let _ = ({
            let arg_0: Buffer = self.v_SUN.clone();
            let arg_1: Buffer = self.v_NOONSUN.clone();
            let arg_2: Buffer = self.v_NOONSUN.clone();
            self.f_mixVectors(arg_0, arg_1, arg_2, 1.0)
        });
        f64::NAN
    }
    fn f_endSunrise(&mut self) -> f64 {
        self.v_progress = (((((self.v_minutesInDay) - (self.v_currentWakeTime))
            - ((self.v_RISE) / (6.0)))
            / (self.v_RISE))
            * (3.0));
        let _ = ({
            let buf = self.v_SkyPallet.clone();
            let key = 0.0;
            let val = self.v_MIDE.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_SkyPallet.clone();
            let key = 1.0;
            let val = self.v_MIDW.clone();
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
            let val = self.v_MIDW.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_CloudPallet.clone();
            let key = 1.0;
            let val = self.v_MIDE.clone();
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
        let _ = ({
            let arg_0: Buffer = self.v_SUN.clone();
            let arg_1: Buffer = self.v_MIDE.clone();
            let arg_2: Buffer = self.v_NOONSUN.clone();
            let arg_3: f64 = self.v_progress;
            self.f_mixVectors(arg_0, arg_1, arg_2, arg_3)
        });
        f64::NAN
    }
    fn f_endSunset(&mut self) -> f64 {
        let _ = self.f_beginSunrise();
        let _ = ({
            let arg_0: Grid = self.v_SkyPallet.clone();
            self.f_flip(arg_0)
        });
        let _ = ({
            let arg_0: Grid = self.v_CloudPallet.clone();
            self.f_flip(arg_0)
        });
        self.v_progress = (((((self.v_minutesInDay) - (self.v_sleepTime))
            - ((self.v_RISE) / (6.0)))
            / (self.v_RISE))
            * (3.0));
        let _ = ({
            let arg_0: Buffer = self.v_SUN.clone();
            let arg_1: Buffer = self.v_DAWNE.clone();
            let arg_2: Buffer = self.v_DAWNE.clone();
            self.f_mixVectors(arg_0, arg_1, arg_2, 1.0)
        });
        f64::NAN
    }
    fn f_flip(&mut self, mut v_l5833_Pallet: Grid) -> f64 {
        let mut v_l5833_east: Buffer = Default::default();
        let mut v_l5833_west: Buffer = Default::default();
        v_l5833_west = (v_l5833_Pallet.clone()).row(0.0);
        v_l5833_east = (v_l5833_Pallet.clone()).row(1.0);
        let _ = ({
            let buf = v_l5833_Pallet.clone();
            let key = 0.0;
            let val = (v_l5833_Pallet.clone()).row(3.0);
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l5833_Pallet.clone();
            let key = 1.0;
            let val = (v_l5833_Pallet.clone()).row(2.0);
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l5833_Pallet.clone();
            let key = 2.0;
            let val = v_l5833_east.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l5833_Pallet.clone();
            let key = 3.0;
            let val = v_l5833_west.clone();
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_incrementByScaledVec(
        &mut self,
        mut v_l8922_Output: Buffer,
        mut v_l8922_Input: Buffer,
        mut v_l8922_scale: f64,
    ) -> f64 {
        let _ = ({
            let buf = v_l8922_Output.clone();
            let key = 0.0;
            let val = ((buf.get(key)) + (((v_l8922_Input.clone()).get(0.0)) * (v_l8922_scale)));
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l8922_Output.clone();
            let key = 1.0;
            let val = ((buf.get(key)) + (((v_l8922_Input.clone()).get(1.0)) * (v_l8922_scale)));
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l8922_Output.clone();
            let key = 2.0;
            let val = ((buf.get(key)) + (((v_l8922_Input.clone()).get(2.0)) * (v_l8922_scale)));
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_inputNumberRiseMinutes(&mut self, mut v_l4064_v: f64) -> f64 {
        self.v_RISE = v_l4064_v;
        f64::NAN
    }
    fn f_inputNumberSleep(&mut self, mut v_l2007_v: f64) -> f64 {
        self.v_sleepTimeHours = v_l2007_v;
        self.v_sleepTime = (((self.v_sleepTimeHours) * (60.0)) + (self.v_sleepTimeMinutes));
        f64::NAN
    }
    fn f_inputNumberWake(&mut self, mut v_l1095_v: f64) -> f64 {
        self.v_wakeTimeHours = v_l1095_v;
        self.v_wakeTime = (((self.v_wakeTimeHours) * (60.0)) + (self.v_wakeTimeMinutes));
        if pb::truth(self.v_demo) {
            self.v_minutesInDay = ((self.v_wakeTime) - ((self.v_RISE) / (2.0)));
        }
        f64::NAN
    }
    fn f_inputNumberWeekendWake(&mut self, mut v_l1610_v: f64) -> f64 {
        self.v_weekendWakeHours = v_l1610_v;
        self.v_weekendWakeTime =
            (((self.v_weekendWakeHours) * (60.0)) + (self.v_weekendWakeMinutes));
        f64::NAN
    }
    fn f_midSunrise(&mut self) -> f64 {
        self.v_progress = (((((self.v_minutesInDay) - (self.v_currentWakeTime))
            + ((self.v_RISE) / (6.0)))
            / (self.v_RISE))
            * (3.0));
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
            let val = self.v_MIDE.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_SkyPallet.clone();
            let key = 3.0;
            let val = self.v_MIDW.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_CloudPallet.clone();
            let key = 0.0;
            let val = self.v_DAWNW.clone();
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
            let val = self.v_MIDW.clone();
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_CloudPallet.clone();
            let key = 3.0;
            let val = self.v_MIDE.clone();
            buf.set(key, val)
        });
        let _ = ({
            let arg_0: Buffer = self.v_SUN.clone();
            let arg_1: Buffer = self.v_DAWNE.clone();
            let arg_2: Buffer = self.v_MIDE.clone();
            let arg_3: f64 = self.v_progress;
            self.f_mixVectors(arg_0, arg_1, arg_2, arg_3)
        });
        f64::NAN
    }
    fn f_midSunset(&mut self) -> f64 {
        let _ = self.f_midSunrise();
        let _ = ({
            let arg_0: Grid = self.v_SkyPallet.clone();
            self.f_flip(arg_0)
        });
        let _ = ({
            let arg_0: Grid = self.v_CloudPallet.clone();
            self.f_flip(arg_0)
        });
        self.v_progress = (((((self.v_minutesInDay) - (self.v_sleepTime))
            + ((self.v_RISE) / (6.0)))
            / (self.v_RISE))
            * (3.0));
        let _ = ({
            let arg_0: Buffer = self.v_SUN.clone();
            let arg_1: Buffer = self.v_MIDE.clone();
            let arg_2: Buffer = self.v_DAWNE.clone();
            let arg_3: f64 = self.v_progress;
            self.f_mixVectors(arg_0, arg_1, arg_2, arg_3)
        });
        f64::NAN
    }
    fn f_mix4Ways(
        &mut self,
        mut v_l8432_Output: Buffer,
        mut v_l8432_UL: Buffer,
        mut v_l8432_UR: Buffer,
        mut v_l8432_LL: Buffer,
        mut v_l8432_LR: Buffer,
        mut v_l8432__x: f64,
        mut v_l8432__y: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: Buffer = v_l8432_Output.clone();
            let arg_1: Buffer = v_l8432_UL.clone();
            let arg_2: Buffer = v_l8432_UR.clone();
            let arg_3: f64 = v_l8432__x;
            self.f_mixVectors(arg_0, arg_1, arg_2, arg_3)
        });
        let _ = ({
            let arg_0: Buffer = self.v__temp.clone();
            let arg_1: Buffer = v_l8432_LL.clone();
            let arg_2: Buffer = v_l8432_LR.clone();
            let arg_3: f64 = v_l8432__x;
            self.f_mixVectors(arg_0, arg_1, arg_2, arg_3)
        });
        let _ = ({
            let arg_0: Buffer = v_l8432_Output.clone();
            let arg_1: Buffer = v_l8432_Output.clone();
            let arg_2: Buffer = self.v__temp.clone();
            let arg_3: f64 = v_l8432__y;
            self.f_mixVectors(arg_0, arg_1, arg_2, arg_3)
        });
        f64::NAN
    }
    fn f_mixVectors(
        &mut self,
        mut v_l8577_Out: Buffer,
        mut v_l8577_L: Buffer,
        mut v_l8577_R: Buffer,
        mut v_l8577__x: f64,
    ) -> f64 {
        let _ = ({
            let buf = v_l8577_Out.clone();
            let key = 0.0;
            let val = pb::mix(
                (v_l8577_L.clone()).get(0.0),
                (v_l8577_R.clone()).get(0.0),
                v_l8577__x,
            );
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l8577_Out.clone();
            let key = 1.0;
            let val = pb::mix(
                (v_l8577_L.clone()).get(1.0),
                (v_l8577_R.clone()).get(1.0),
                v_l8577__x,
            );
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l8577_Out.clone();
            let key = 2.0;
            let val = pb::mix(
                (v_l8577_L.clone()).get(2.0),
                (v_l8577_R.clone()).get(2.0),
                v_l8577__x,
            );
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_noon(&mut self) -> f64 {
        self.v_SkyE = self.v_NOONSKY.clone();
        self.v_SkyW = self.v_NOONSKY.clone();
        self.v_CloudsE = self.v_NOONCLOUDS.clone();
        self.v_CloudsW = self.v_NOONCLOUDS.clone();
        self.v_SUN = self.v_NOONSUN.clone();
        f64::NAN
    }
    fn f_packRGB(
        &mut self,
        mut v_l8694_out: Buffer,
        mut v_l8694_r: f64,
        mut v_l8694_g: f64,
        mut v_l8694_b: f64,
    ) -> f64 {
        let _ = ({
            let buf = v_l8694_out.clone();
            let key = 0.0;
            let val = v_l8694_r;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l8694_out.clone();
            let key = 1.0;
            let val = v_l8694_g;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l8694_out.clone();
            let key = 2.0;
            let val = v_l8694_b;
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_render(&mut self, mut v_l9075_index: f64, mut v_l9075_x: f64) -> f64 {
        if pb::truth(
            ({
                let __lhs = (if (self.v_minutesInDay)
                    < ((self.v_currentWakeTime) - ((self.v_RISE) / (2.0)))
                {
                    1.0
                } else {
                    0.0
                });
                if !pb::truth(__lhs) {
                    (if (self.v_minutesInDay) > ((self.v_sleepTime) + ((self.v_RISE) / (2.0))) {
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
                let arg_5: f64 = v_l9075_x;
                let arg_6: f64 = self.v_progress;
                self.f_mix4Ways(arg_0, arg_1, arg_2, arg_3, arg_4, arg_5, arg_6)
            });
            let _ = ({
                let arg_0: Buffer = self.v_Clouds.clone();
                let arg_1: Buffer = (self.v_CloudPallet.clone()).row(0.0);
                let arg_2: Buffer = (self.v_CloudPallet.clone()).row(1.0);
                let arg_3: Buffer = (self.v_CloudPallet.clone()).row(2.0);
                let arg_4: Buffer = (self.v_CloudPallet.clone()).row(3.0);
                let arg_5: f64 = v_l9075_x;
                let arg_6: f64 = self.v_progress;
                self.f_mix4Ways(arg_0, arg_1, arg_2, arg_3, arg_4, arg_5, arg_6)
            });
        }
        let _ = ({
            let arg_0: Buffer = self.v_Clouds.clone();
            self.f_scale(arg_0, 0.5)
        });
        self.v_SUN_BRIGHTNESS = 2.0;
        if pb::truth(
            ({
                let __lhs = (if (v_l9075_index) > ((self.v_sunStart) - (1.0)) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (v_l9075_index) < ((self.v_sunStop) + (1.0)) {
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
                (if (v_l9075_index) < (self.v_sunStart) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_amountInPixel = (((v_l9075_index) - (self.v_sunStart)) + (1.0));
                let _ = ({
                    let arg_0: Buffer = self.v_Sky.clone();
                    let arg_1: Buffer = self.v_SUN.clone();
                    let arg_2: f64 = ((self.v_amountInPixel) * (self.v_SUN_BRIGHTNESS));
                    self.f_incrementByScaledVec(arg_0, arg_1, arg_2)
                });
            } else {
                if pb::truth(
                    (if (v_l9075_index) < (self.v_sunStop) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let arg_0: Buffer = self.v_Sky.clone();
                        let arg_1: Buffer = self.v_SUN.clone();
                        let arg_2: f64 = self.v_SUN_BRIGHTNESS;
                        self.f_incrementByScaledVec(arg_0, arg_1, arg_2)
                    });
                } else {
                    self.v_amountInPixel = (((self.v_sunStop) - (v_l9075_index)) + (1.0));
                    let _ = ({
                        let arg_0: Buffer = self.v_Sky.clone();
                        let arg_1: Buffer = self.v_SUN.clone();
                        let arg_2: f64 = ((self.v_amountInPixel) * (self.v_SUN_BRIGHTNESS));
                        self.f_incrementByScaledVec(arg_0, arg_1, arg_2)
                    });
                }
            }
        }
        self.v_clouds = ((((0.5)
            + ({
                let (__arg0, __arg1, __arg2, __arg3) = (
                    (((10.0) * (v_l9075_x))
                        + (((self.v_minutesInDay) / (60.0))
                            * ((5.0) + ((50.0) * ((1.0) - (self.v_demo)))))),
                    (((self.v_minutesInDay) / (60.0))
                        * ((1.0) + ((5.0) * ((1.0) - (self.v_demo))))),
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
                f64::sin(((((v_l9075_index) + (1.0)) / ((132.0) + (1.0))) * (PI))),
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
        mut v_l8023_r: f64,
        mut v_l8023_g: f64,
        mut v_l8023_b: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: Buffer = self.v_NOONCLOUDS.clone();
            let arg_1: f64 = v_l8023_r;
            let arg_2: f64 = v_l8023_g;
            let arg_3: f64 = v_l8023_b;
            self.f_packRGB(arg_0, arg_1, arg_2, arg_3)
        });
        let _ = ({
            let arg_0: Buffer = self.v_NOONCLOUDS.clone();
            self.f_scale(arg_0, 0.5)
        });
        f64::NAN
    }
    fn f_rgbPickerDW(&mut self, mut v_l3461_r: f64, mut v_l3461_g: f64, mut v_l3461_b: f64) -> f64 {
        let _ = ({
            let arg_0: Buffer = self.v_DAWNW.clone();
            let arg_1: f64 = v_l3461_r;
            let arg_2: f64 = v_l3461_g;
            let arg_3: f64 = v_l3461_b;
            self.f_packRGB(arg_0, arg_1, arg_2, arg_3)
        });
        f64::NAN
    }
    fn f_rgbPickerDawn(
        &mut self,
        mut v_l3380_r: f64,
        mut v_l3380_g: f64,
        mut v_l3380_b: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: Buffer = self.v_DAWNE.clone();
            let arg_1: f64 = v_l3380_r;
            let arg_2: f64 = v_l3380_g;
            let arg_3: f64 = v_l3380_b;
            self.f_packRGB(arg_0, arg_1, arg_2, arg_3)
        });
        f64::NAN
    }
    fn f_rgbPickerMid(
        &mut self,
        mut v_l3593_r: f64,
        mut v_l3593_g: f64,
        mut v_l3593_b: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: Buffer = self.v_MIDE.clone();
            let arg_1: f64 = v_l3593_r;
            let arg_2: f64 = v_l3593_g;
            let arg_3: f64 = v_l3593_b;
            self.f_packRGB(arg_0, arg_1, arg_2, arg_3)
        });
        f64::NAN
    }
    fn f_rgbPickerSky(
        &mut self,
        mut v_l3778_r: f64,
        mut v_l3778_g: f64,
        mut v_l3778_b: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: Buffer = self.v_NOONSKY.clone();
            let arg_1: f64 = v_l3778_r;
            let arg_2: f64 = v_l3778_g;
            let arg_3: f64 = v_l3778_b;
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
        mut v_l3903_r: f64,
        mut v_l3903_g: f64,
        mut v_l3903_b: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: Buffer = self.v_NOONSUN.clone();
            let arg_1: f64 = v_l3903_r;
            let arg_2: f64 = v_l3903_g;
            let arg_3: f64 = v_l3903_b;
            self.f_packRGB(arg_0, arg_1, arg_2, arg_3)
        });
        f64::NAN
    }
    fn f_scale(&mut self, mut v_l8827_input: Buffer, mut v_l8827_a: f64) -> f64 {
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
                    (if (self.v_x) < ((v_l8827_input.clone()).length()) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = v_l8827_input.clone();
                    let key = f64::trunc(self.v_x);
                    let val = ((buf.get(key)) * (v_l8827_a));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_sliderCloudiness(&mut self, mut v_l8111_v: f64) -> f64 {
        self.v_Cloudiness = v_l8111_v;
        f64::NAN
    }
    fn f_sliderGamma(&mut self, mut v_l8371_v: f64) -> f64 {
        self.v_gamma = ((v_l8371_v) + (1.0));
        f64::NAN
    }
    fn f_sliderVign(&mut self, mut v_l8255_v: f64) -> f64 {
        self.v_e = v_l8255_v;
        f64::NAN
    }
    fn f_triggerRunDemo(&mut self) -> f64 {
        self.v_demo = 1.0;
        self.v_minutesInDay = ((self.v_wakeTime) - (self.v_RISE));
        f64::NAN
    }
    fn f_unpackRGB(&mut self, mut v_l8758_input: Buffer) -> f64 {
        self.v_r = (v_l8758_input.clone()).get(0.0);
        self.v_g = (v_l8758_input.clone()).get(1.0);
        self.v_b = (v_l8758_input.clone()).get(2.0);
        f64::NAN
    }
    fn f_updateMS(&mut self, mut v_l3142_delta: f64) -> f64 {
        if pb::truth(
            (if (self.v__lastSecond) == (self.clock[2]) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v__ms = ((self.v__ms) + (v_l3142_delta));
        } else {
            self.v__lastSecond = self.clock[2];
            self.v__ms = min(v_l3142_delta, ((self.v__ms) % (1000.0)));
        }
        f64::NAN
    }
}
