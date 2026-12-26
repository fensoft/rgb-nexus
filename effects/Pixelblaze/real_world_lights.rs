// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/MRbBTYfptRQ2zesqv
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: da04f8dc2b2c82153c78b1bc3cfbc3b7b9b0ff5a157459e4c2413bac27c7007f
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
    id: "pixelblaze:da04f8dc2b2c82153c78b1bc3cfbc3b7b9b0ff5a157459e4c2413bac27c7007f",
    name: "Real World Lights",
    source: "Pixelblaze",
    sha256: Some("da04f8dc2b2c82153c78b1bc3cfbc3b7b9b0ff5a157459e4c2413bac27c7007f"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Light Type", "number", 0, 100, 50),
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
    v_b: f64,
    v_candle: f64,
    v_cherenkov: f64,
    v_cool_fl: f64,
    v_cool_white: f64,
    v_fl_grow: f64,
    v_g: f64,
    v_h: f64,
    v_hp_sodium: f64,
    v_mercury: f64,
    v_nCurrentLight: f64,
    v_nLights: f64,
    v_preLight: Buffer,
    v_r: f64,
    v_renderLight: Buffer,
    v_s: f64,
    v_sodium_vapor: f64,
    v_soft_white: f64,
    v_speed: f64,
    v_t1: f64,
    v_t2: f64,
    v_t3: f64,
    v_t4: f64,
    v_ultraviolet: f64,
    v_uranium_glass: f64,
    v_v: f64,
    v_warm_fl: f64,
    v_warm_white: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_b = f64::NAN;
        self.v_candle = f64::NAN;
        self.v_cherenkov = f64::NAN;
        self.v_cool_fl = f64::NAN;
        self.v_cool_white = f64::NAN;
        self.v_fl_grow = f64::NAN;
        self.v_g = f64::NAN;
        self.v_h = f64::NAN;
        self.v_hp_sodium = f64::NAN;
        self.v_mercury = f64::NAN;
        self.v_nCurrentLight = f64::NAN;
        self.v_nLights = f64::NAN;
        self.v_r = f64::NAN;
        self.v_s = f64::NAN;
        self.v_sodium_vapor = f64::NAN;
        self.v_soft_white = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_t3 = f64::NAN;
        self.v_t4 = f64::NAN;
        self.v_ultraviolet = f64::NAN;
        self.v_uranium_glass = f64::NAN;
        self.v_v = f64::NAN;
        self.v_warm_fl = f64::NAN;
        self.v_warm_white = f64::NAN;
        self.v_candle = 0.0;
        self.v_warm_white = 1.0;
        self.v_soft_white = 2.0;
        self.v_cool_white = 3.0;
        self.v_uranium_glass = 4.0;
        self.v_hp_sodium = 5.0;
        self.v_mercury = 6.0;
        self.v_sodium_vapor = 7.0;
        self.v_warm_fl = 8.0;
        self.v_cool_fl = 9.0;
        self.v_fl_grow = 10.0;
        self.v_ultraviolet = 11.0;
        self.v_cherenkov = 12.0;
        self.v_nLights = 13.0;
        self.v_preLight = Buffer::zeros(self.v_nLights);
        self.v_renderLight = Buffer::zeros(self.v_nLights);
        let _ = ({
            let buf = self.v_preLight.clone();
            let key = self.v_cool_white;
            let val = 0.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_renderLight.clone();
            let key = self.v_cool_white;
            let val = 0.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_preLight.clone();
            let key = self.v_warm_white;
            let val = 1.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_renderLight.clone();
            let key = self.v_warm_white;
            let val = 1.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_preLight.clone();
            let key = self.v_soft_white;
            let val = 2.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_renderLight.clone();
            let key = self.v_soft_white;
            let val = 2.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_preLight.clone();
            let key = self.v_fl_grow;
            let val = 3.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_renderLight.clone();
            let key = self.v_fl_grow;
            let val = 3.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_preLight.clone();
            let key = self.v_warm_fl;
            let val = 4.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_renderLight.clone();
            let key = self.v_warm_fl;
            let val = 4.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_preLight.clone();
            let key = self.v_cool_fl;
            let val = 5.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_renderLight.clone();
            let key = self.v_cool_fl;
            let val = 5.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_preLight.clone();
            let key = self.v_ultraviolet;
            let val = 6.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_renderLight.clone();
            let key = self.v_ultraviolet;
            let val = 6.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_preLight.clone();
            let key = self.v_mercury;
            let val = 7.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_renderLight.clone();
            let key = self.v_mercury;
            let val = 7.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_preLight.clone();
            let key = self.v_uranium_glass;
            let val = 8.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_renderLight.clone();
            let key = self.v_uranium_glass;
            let val = 8.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_preLight.clone();
            let key = self.v_sodium_vapor;
            let val = 9.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_renderLight.clone();
            let key = self.v_sodium_vapor;
            let val = 9.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_preLight.clone();
            let key = self.v_candle;
            let val = 10.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_renderLight.clone();
            let key = self.v_candle;
            let val = 10.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_preLight.clone();
            let key = self.v_hp_sodium;
            let val = 11.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_renderLight.clone();
            let key = self.v_hp_sodium;
            let val = 11.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_preLight.clone();
            let key = self.v_cherenkov;
            let val = 12.0;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_renderLight.clone();
            let key = self.v_cherenkov;
            let val = 12.0;
            buf.set(key, val)
        });
        self.v_nCurrentLight = 0.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderLightType(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l4690_delta: f64) -> f64 {
        self.v_t1 = ({
            let (__arg0,) = (((self.v_speed) * (0.16)),);
            self.pb.time(__arg0)
        });
        self.v_t2 = ({
            let (__arg0,) = (((self.v_speed) * (0.1)),);
            self.pb.time(__arg0)
        });
        self.v_t3 = ({
            let (__arg0,) = (((self.v_speed) * (0.14)),);
            self.pb.time(__arg0)
        });
        self.v_t4 = ({
            let (__arg0,) = (((self.v_speed) * (0.11)),);
            self.pb.time(__arg0)
        });
        let _ = (match ((self.v_preLight.clone()).get(self.v_nCurrentLight)) as usize {
            0 => {
                ({
                    let arg_0: f64 = v_l4690_delta;
                    self.f_callback_1539(arg_0)
                })
            }
            1 => {
                ({
                    let arg_0: f64 = v_l4690_delta;
                    self.f_callback_1677(arg_0)
                })
            }
            2 => {
                ({
                    let arg_0: f64 = v_l4690_delta;
                    self.f_callback_1815(arg_0)
                })
            }
            3 => {
                ({
                    let arg_0: f64 = v_l4690_delta;
                    self.f_callback_1950(arg_0)
                })
            }
            4 => {
                ({
                    let arg_0: f64 = v_l4690_delta;
                    self.f_callback_2062(arg_0)
                })
            }
            5 => {
                ({
                    let arg_0: f64 = v_l4690_delta;
                    self.f_callback_2199(arg_0)
                })
            }
            6 => {
                ({
                    let arg_0: f64 = v_l4690_delta;
                    self.f_callback_2343(arg_0)
                })
            }
            7 => {
                ({
                    let arg_0: f64 = v_l4690_delta;
                    self.f_callback_2478(arg_0)
                })
            }
            8 => {
                ({
                    let arg_0: f64 = v_l4690_delta;
                    self.f_callback_2619(arg_0)
                })
            }
            9 => {
                ({
                    let arg_0: f64 = v_l4690_delta;
                    self.f_callback_2754(arg_0)
                })
            }
            10 => {
                ({
                    let arg_0: f64 = v_l4690_delta;
                    self.f_callback_2888(arg_0)
                })
            }
            11 => {
                ({
                    let arg_0: f64 = v_l4690_delta;
                    self.f_callback_3013(arg_0)
                })
            }
            12 => {
                ({
                    let arg_0: f64 = v_l4690_delta;
                    self.f_callback_3154(arg_0)
                })
            }
            _ => f64::NAN,
        });
        f64::NAN
    }
    fn f_callback_1539(&mut self, mut v_l1539_delta: f64) -> f64 {
        self.f_ctToRGB(66.0)
    }
    fn f_callback_1624(&mut self, mut v_l1618_index: f64) -> f64 {
        ({
            let (__arg0, __arg1, __arg2) = (self.v_r, self.v_g, self.v_b);
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        })
    }
    fn f_callback_1677(&mut self, mut v_l1665_delta: f64) -> f64 {
        self.f_ctToRGB(29.0)
    }
    fn f_callback_1762(&mut self, mut v_l1744_index: f64) -> f64 {
        ({
            let (__arg0, __arg1, __arg2) = (self.v_r, self.v_g, self.v_b);
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        })
    }
    fn f_callback_1815(&mut self, mut v_l1791_delta: f64) -> f64 {
        self.f_ctToRGB(40.0)
    }
    fn f_callback_1900(&mut self, mut v_l1870_index: f64) -> f64 {
        ({
            let (__arg0, __arg1, __arg2) = (self.v_r, self.v_g, self.v_b);
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        })
    }
    fn f_callback_1950(&mut self, mut v_l1914_delta: f64) -> f64 {
        f64::NAN
    }
    fn f_callback_2062(&mut self, mut v_l2020_delta: f64) -> f64 {
        self.v_r = 1.0;
        self.v_g = 0.8;
        self.v_b = 0.8;
        f64::NAN
    }
    fn f_callback_2149(&mut self, mut v_l2101_index: f64) -> f64 {
        ({
            let (__arg0, __arg1, __arg2) = (self.v_r, self.v_g, self.v_b);
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        })
    }
    fn f_callback_2199(&mut self, mut v_l2145_delta: f64) -> f64 {
        self.v_r = 0.831;
        self.v_g = 0.922;
        self.v_b = 1.0;
        f64::NAN
    }
    fn f_callback_2289(&mut self, mut v_l2229_index: f64) -> f64 {
        ({
            let (__arg0, __arg1, __arg2) = (self.v_r, self.v_g, self.v_b);
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        })
    }
    fn f_callback_2343(&mut self, mut v_l2277_delta: f64) -> f64 {
        self.v_r = 0.655;
        self.v_g = 0.0;
        self.v_b = 1.0;
        f64::NAN
    }
    fn f_callback_2428(&mut self, mut v_l2356_index: f64) -> f64 {
        ({
            let (__arg0, __arg1, __arg2) = (self.v_r, self.v_g, self.v_b);
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        })
    }
    fn f_callback_2478(&mut self, mut v_l2400_delta: f64) -> f64 {
        self.v_r = 0.55;
        self.v_g = 1.0;
        self.v_b = 0.58;
        f64::NAN
    }
    fn f_callback_2563(&mut self, mut v_l2479_index: f64) -> f64 {
        ({
            let (__arg0, __arg1, __arg2) = (self.v_r, self.v_g, self.v_b);
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        })
    }
    fn f_callback_2619(&mut self, mut v_l2529_delta: f64) -> f64 {
        self.v_speed = 0.85;
        self.v_h = 0.2673;
        self.v_s = 1.0;
        self.v_v = 1.0;
        f64::NAN
    }
    fn f_callback_2754(&mut self, mut v_l2658_delta: f64) -> f64 {
        self.v_h = 0.08;
        self.v_s = 0.902;
        f64::NAN
    }
    fn f_callback_2839(&mut self, mut v_l2737_index: f64) -> f64 {
        ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, 1.0);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        })
    }
    fn f_callback_2888(&mut self, mut v_l2780_delta: f64) -> f64 {
        self.v_speed = 0.4;
        self.v_h = 0.05;
        self.v_s = 0.98;
        self.v_v = 1.0;
        f64::NAN
    }
    fn f_callback_3013(&mut self, mut v_l2899_delta: f64) -> f64 {
        self.v_h = 0.04;
        self.v_s = 0.969;
        f64::NAN
    }
    fn f_callback_3102(&mut self, mut v_l2982_index: f64) -> f64 {
        ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, 1.0);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        })
    }
    fn f_callback_3154(&mut self, mut v_l3028_delta: f64) -> f64 {
        self.v_speed = 0.85;
        self.v_h = 0.591;
        self.v_s = 0.997;
        self.v_v = 1.0;
        f64::NAN
    }
    fn f_ctToRGB(&mut self, mut v_l4288_ct: f64) -> f64 {
        if pb::truth((if (v_l4288_ct) < (67.0) { 1.0 } else { 0.0 })) {
            self.v_r = 1.0;
            self.v_g = (((0.5313) * (f64::ln(v_l4288_ct))) - (1.2909));
            if pb::truth((if (v_l4288_ct) <= (19.0) { 1.0 } else { 0.0 })) {
                self.v_b = 0.0;
            } else {
                self.v_b = (((0.0223) * (v_l4288_ct)) - (0.5063));
            }
        } else {
            self.v_r = ((38.309)
                * ({
                    let (__x, __y): (f64, f64) = (v_l4288_ct, (-(0.886)));
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                }));
            self.v_g = ((10.771)
                * ({
                    let (__x, __y): (f64, f64) = (v_l4288_ct, (-(0.588)));
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                }));
            self.v_b = 1.0;
        }
        self.v_r = pb::clamp(self.v_r, 0.0, 1.0);
        self.v_g = pb::clamp(self.v_g, 0.0, 1.0);
        self.v_b = pb::clamp(self.v_b, 0.0, 1.0);
        f64::NAN
    }
    fn f_noise(&mut self, mut v_l3319_index: f64) -> f64 {
        let mut v_l3319_v: f64 = f64::NAN;
        let mut v_l3319_x: f64 = f64::NAN;
        v_l3319_x = ((v_l3319_index) / (132.0));
        v_l3319_v = f64::from(
            pb::int(((wave((((33.0) * (v_l3319_x)) - (self.v_t1)))) - (0.5)))
                .wrapping_shl(pb::int(1.0) as u32),
        );
        v_l3319_v = ((v_l3319_v)
            + (f64::from(
                pb::int(((wave((((45.0) * (v_l3319_x)) + (self.v_t2)))) - (0.5)))
                    .wrapping_shl(pb::int(1.0) as u32),
            )));
        v_l3319_v = ((v_l3319_v)
            + (f64::from(
                pb::int(((wave((((21.0) * (v_l3319_x)) + (self.v_t3)))) - (0.5)))
                    .wrapping_shl(pb::int(1.0) as u32),
            )));
        v_l3319_v = ((v_l3319_v)
            + (f64::from(
                pb::int(((wave((((15.0) * (v_l3319_x)) - (self.v_t4)))) - (0.5)))
                    .wrapping_shl(pb::int(1.0) as u32),
            )));
        return f64::from(pb::int(v_l3319_v).wrapping_shr(pb::int(2.0) as u32));
        f64::NAN
    }
    fn f_preCandle(&mut self, mut v_l3607_delta: f64) -> f64 {
        self.v_speed = 0.5;
        self.v_h = 0.05;
        self.v_s = 0.98;
        f64::NAN
    }
    fn f_render(&mut self, mut v_l4917_index: f64) -> f64 {
        let _ = (match ((self.v_renderLight.clone()).get(self.v_nCurrentLight)) as usize {
            0 => {
                ({
                    let arg_0: f64 = v_l4917_index;
                    self.f_callback_1624(arg_0)
                })
            }
            1 => {
                ({
                    let arg_0: f64 = v_l4917_index;
                    self.f_callback_1762(arg_0)
                })
            }
            2 => {
                ({
                    let arg_0: f64 = v_l4917_index;
                    self.f_callback_1900(arg_0)
                })
            }
            3 => {
                ({
                    let arg_0: f64 = v_l4917_index;
                    self.f_renderGrowLight(arg_0)
                })
            }
            4 => {
                ({
                    let arg_0: f64 = v_l4917_index;
                    self.f_callback_2149(arg_0)
                })
            }
            5 => {
                ({
                    let arg_0: f64 = v_l4917_index;
                    self.f_callback_2289(arg_0)
                })
            }
            6 => {
                ({
                    let arg_0: f64 = v_l4917_index;
                    self.f_callback_2428(arg_0)
                })
            }
            7 => {
                ({
                    let arg_0: f64 = v_l4917_index;
                    self.f_callback_2563(arg_0)
                })
            }
            8 => {
                ({
                    let arg_0: f64 = v_l4917_index;
                    self.f_renderUraniumGlass(arg_0)
                })
            }
            9 => {
                ({
                    let arg_0: f64 = v_l4917_index;
                    self.f_callback_2839(arg_0)
                })
            }
            10 => {
                ({
                    let arg_0: f64 = v_l4917_index;
                    self.f_renderCandle(arg_0)
                })
            }
            11 => {
                ({
                    let arg_0: f64 = v_l4917_index;
                    self.f_callback_3102(arg_0)
                })
            }
            12 => {
                ({
                    let arg_0: f64 = v_l4917_index;
                    self.f_renderCherenkov(arg_0)
                })
            }
            _ => f64::NAN,
        });
        f64::NAN
    }
    fn f_renderCandle(&mut self, mut v_l3673_index: f64) -> f64 {
        let mut v_l3673_v: f64 = f64::NAN;
        v_l3673_v = ({
            let arg_0: f64 = v_l3673_index;
            self.f_noise(arg_0)
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ((self.v_h)
                    - ((0.015) * (pb::triangle(((v_l3673_v) + ((v_l3673_index) / (132.0))))))),
                self.v_s,
                max(0.35, v_l3673_v),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_renderCherenkov(&mut self, mut v_l4148_index: f64) -> f64 {
        let mut v_l4148_n: f64 = f64::NAN;
        v_l4148_n = ({
            let arg_0: f64 = ((v_l4148_index) / (3.0));
            self.f_noise(arg_0)
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, max(0.2, v_l4148_n));
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_renderGrowLight(&mut self, mut v_l3841_index: f64) -> f64 {
        let mut v_l3841_pct: f64 = f64::NAN;
        v_l3841_pct = wave((((v_l3841_index) / (132.0)) * (60.0)));
        v_l3841_pct = (((0.33) * (v_l3841_pct)) * (v_l3841_pct));
        let _ = ({
            self.pb.hsv(((0.65) + (v_l3841_pct)), 1.0, 1.0);
            f64::NAN
        });
        f64::NAN
    }
    fn f_renderUraniumGlass(&mut self, mut v_l4023_index: f64) -> f64 {
        let mut v_l4023_v: f64 = f64::NAN;
        v_l4023_v = ({
            let arg_0: f64 = v_l4023_index;
            self.f_noise(arg_0)
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, max(0.25, v_l4023_v));
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderLightType(&mut self, mut v_l3167_v: f64) -> f64 {
        self.v_nCurrentLight = f64::floor(((v_l3167_v) * ((self.v_nLights) - (1.0))));
        f64::NAN
    }
}
