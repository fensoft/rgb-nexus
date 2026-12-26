// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/9JMfKDQh58XeXFweR
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 4bb3ce6adb5c55d7b60450c9b46bea1ec10d255acfd61da3d8c497b6124da4b5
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
    id: "pixelblaze:4bb3ce6adb5c55d7b60450c9b46bea1ec10d255acfd61da3d8c497b6124da4b5",
    name: "Newfire",
    source: "Pixelblaze",
    sha256: Some("9a9ae55f219f9a4e88358ab942dfa890b001d077c2ce74326a32af7b19ed13af"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Flame Height", "number", 0, 100, 50),
        Parameter::new("pb1", "Heat", "number", 0, 100, 50),
        Parameter::new("pb2", "Sparks", "number", 0, 100, 50),
        Parameter::new("pb3", "Mode", "number", 0, 100, 50),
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
    v_bri: f64,
    v_cooling: f64,
    v_frameTimer: f64,
    v_heat: Buffer,
    v_hue: f64,
    v_i: f64,
    v_k: f64,
    v_livecount: f64,
    v_mapModes: Buffer,
    v_midpoint: f64,
    v_mode: f64,
    v_msPerFrame: f64,
    v_r: f64,
    v_sat: f64,
    v_secondcolor: f64,
    v_timer: f64,
    v_variability: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_bri = f64::NAN;
        self.v_cooling = f64::NAN;
        self.v_frameTimer = f64::NAN;
        self.v_hue = f64::NAN;
        self.v_i = f64::NAN;
        self.v_k = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_midpoint = f64::NAN;
        self.v_mode = f64::NAN;
        self.v_msPerFrame = f64::NAN;
        self.v_r = f64::NAN;
        self.v_sat = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_variability = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_cooling = 0.065;
        self.v_variability = 0.1;
        self.v_mode = 0.0;
        self.v_midpoint = f64::floor(((132.0) / (2.0)));
        self.v_msPerFrame = 40.0;
        self.v_frameTimer = 0.0;
        self.v_hue = 0.0;
        self.v_sat = 1.75;
        self.v_bri = 1.0;
        self.v_heat = Buffer::zeros(((132.0) + (1.0)));
        let _ = (self.v_heat.clone()).set(0.0, 1.0);
        ({
            self.v_mapModes = Buffer::from_vec(vec![0.0, 1.0, 2.0, 3.0]);
            0.0
        });
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderFlameHeight(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderHeat(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderSparks(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderMode(arg_0)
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
            self.f_render(arg_0)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l1671_delta: f64) -> f64 {
        self.v_frameTimer = ((self.v_frameTimer) + (v_l1671_delta));
        if pb::truth(
            (if (self.v_frameTimer) < (self.v_msPerFrame) {
                1.0
            } else {
                0.0
            }),
        ) {
            return f64::NAN;
        }
        self.v_frameTimer = 0.0;
        let _ = ({
            self.v_i = 132.0;
            self.v_i
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_i;
                        self.v_i -= 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (self.v_i) >= (1.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                self.v_r = ({
                    let (__arg0,) = (self.v_cooling,);
                    self.pb.random(__arg0)
                });
                self.v_k = max(0.0, ((self.v_i) - ((1.0) + (self.pb.random(1.0)))));
                let _ = ({
                    let buf = self.v_heat.clone();
                    let key = f64::trunc(self.v_i);
                    let val = max(
                        0.0,
                        (((self.v_heat.clone()).get(f64::trunc(self.v_k))) - (self.v_r)),
                    );
                    buf.set(key, val)
                });
            }
        }
        if pb::truth(
            (if (self.pb.random(1.0)) <= (self.v_variability) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_i = f64::ceil(self.pb.random(((132.0) / (8.0))));
            let _ = ({
                let buf = self.v_heat.clone();
                let key = f64::trunc(self.v_i);
                let val = min(
                    (((self.v_heat.clone()).get(f64::trunc(self.v_i)))
                        + ((self.pb.random(2.0)) - (0.5))),
                    max(0.575, (self.v_heat.clone()).get(0.0)),
                );
                buf.set(key, val)
            });
        }
        f64::NAN
    }
    fn f_hsvPickerColor(
        &mut self,
        mut v_l1363_h: f64,
        mut v_l1363_s: f64,
        mut v_l1363_v: f64,
    ) -> f64 {
        self.v_hue = v_l1363_h;
        self.v_sat = ((1.9) * (v_l1363_s));
        self.v_bri = v_l1363_v;
        f64::NAN
    }
    fn f_render(&mut self, mut v_l2815_index: f64) -> f64 {
        self.v_k = (self.v_heat.clone()).get(f64::trunc(
            (match ((self.v_mapModes.clone()).get(f64::trunc(self.v_mode))) as usize {
                0 => {
                    ({
                        let arg_0: f64 = ((v_l2815_index) + (1.0));
                        self.f_table_mapModes_0(arg_0)
                    })
                }
                1 => {
                    ({
                        let arg_0: f64 = ((v_l2815_index) + (1.0));
                        self.f_table_mapModes_1(arg_0)
                    })
                }
                2 => {
                    ({
                        let arg_0: f64 = ((v_l2815_index) + (1.0));
                        self.f_table_mapModes_2(arg_0)
                    })
                }
                3 => {
                    ({
                        let arg_0: f64 = ((v_l2815_index) + (1.0));
                        self.f_table_mapModes_3(arg_0)
                    })
                }
                _ => f64::NAN,
            }),
        ));
        self.v_k = (((self.v_k) * (self.v_k)) * (self.v_k));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ((self.v_hue) + ((0.1) * (self.v_k))),
                ((self.v_sat) - (self.v_k)),
                ((self.v_bri) * (self.v_k)),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderFlameHeight(&mut self, mut v_l1438_v: f64) -> f64 {
        self.v_cooling = pb::mix(0.025, 0.45, ((1.0) - (v_l1438_v)));
        f64::NAN
    }
    fn f_sliderHeat(&mut self, mut v_l1507_v: f64) -> f64 {
        let _ = ({
            let buf = self.v_heat.clone();
            let key = 0.0;
            let val = pb::mix(0.4, 1.0, v_l1507_v);
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_sliderMode(&mut self, mut v_l1614_v: f64) -> f64 {
        self.v_mode = f64::floor(((0.5) + ((3.0) * (v_l1614_v))));
        f64::NAN
    }
    fn f_sliderSparks(&mut self, mut v_l1561_v: f64) -> f64 {
        self.v_variability = ((v_l1561_v) / (2.0));
        f64::NAN
    }
    fn f_table_mapModes_0(&mut self, mut v_l1080_f: f64) -> f64 {
        v_l1080_f
    }
    fn f_table_mapModes_1(&mut self, mut v_l1094_f: f64) -> f64 {
        (((132.0) - (v_l1094_f)) + (1.0))
    }
    fn f_table_mapModes_2(&mut self, mut v_l1127_f: f64) -> f64 {
        (if pb::truth(
            ((2.0)
                * (if (v_l1127_f) < (self.v_midpoint) {
                    1.0
                } else {
                    0.0
                })),
        ) {
            f64::abs(((self.v_midpoint) - (v_l1127_f)))
        } else {
            ((v_l1127_f) - (self.v_midpoint))
        })
    }
    fn f_table_mapModes_3(&mut self, mut v_l1192_f: f64) -> f64 {
        (if pb::truth(
            ((2.0)
                * (if (v_l1192_f) < (self.v_midpoint) {
                    1.0
                } else {
                    0.0
                })),
        ) {
            v_l1192_f
        } else {
            (((132.0) - (v_l1192_f)) + (1.0))
        })
    }
}
