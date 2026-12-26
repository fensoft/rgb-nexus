// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/MXwTvKYeRnv5cS5oL
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: a394dd457ac45c596cb33b49a126cf967e831fb71350bed4d723b5ec516eec1d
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
    id: "pixelblaze:a394dd457ac45c596cb33b49a126cf967e831fb71350bed4d723b5ec516eec1d",
    name: "Chasing Rainbows & HSLuv",
    source: "Pixelblaze",
    sha256: Some("097ab5356c51b5a5c774f34800ac062bddbc6bdccccaf8f68bc620e9a3d9bc60"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Speed", "number", 0, 100, 50),
        Parameter::new("pb1", "Color Shift", "number", 0, 100, 50),
        Parameter::new("pb2", "Gain Param", "number", 0, 100, 50),
        Parameter::new("pb3", "Gain Hue To Stretch", "number", 0, 100, 50),
        Parameter::new("pb4", "Hsluv Saturation", "number", 0, 100, 50),
        Parameter::new("pb5", "Hsluv Luminosity", "number", 0, 100, 50),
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
    v_FLED: f64,
    v_FLEDRGB: f64,
    v_FLEDRainbowStops: Grid,
    v_FLEDRainbowStopsHSV: Grid,
    v_GAIN: f64,
    v_HALF_SIN: f64,
    v_HSLUV: f64,
    v_HSV: f64,
    v__max: f64,
    v__min: f64,
    v__p1: f64,
    v__p2: f64,
    v__p3: f64,
    v__w1: f64,
    v__w2: f64,
    v__w3: f64,
    v_blues: Buffer,
    v_boundResult: Grid,
    v_elapsed: f64,
    v_epsilon: f64,
    v_equivBrighness: f64,
    v_gainOffset: f64,
    v_gainParam: f64,
    v_greens: Buffer,
    v_hpluvResult: Buffer,
    v_hsluv: Buffer,
    v_hsluvResult: Buffer,
    v_hsvResult: Buffer,
    v_i: f64,
    v_kappa: f64,
    v_lchResult: Buffer,
    v_livecount: f64,
    v_luminosity: f64,
    v_luvResult: Buffer,
    v_m: Grid,
    v_maxStopsIdx: f64,
    v_minv: Grid,
    v_mode: f64,
    v_numModes: f64,
    v_reds: Buffer,
    v_refU: f64,
    v_refV: f64,
    v_refY: f64,
    v_rgbResult: Buffer,
    v_rgbl: Buffer,
    v_saturation: f64,
    v_secondcolor: f64,
    v_shift: f64,
    v_speed: f64,
    v_t1: f64,
    v_timer: f64,
    v_xyzResult: Buffer,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_FLED = f64::NAN;
        self.v_FLEDRGB = f64::NAN;
        self.v_GAIN = f64::NAN;
        self.v_HALF_SIN = f64::NAN;
        self.v_HSLUV = f64::NAN;
        self.v_HSV = f64::NAN;
        self.v__max = f64::NAN;
        self.v__min = f64::NAN;
        self.v__p1 = f64::NAN;
        self.v__p2 = f64::NAN;
        self.v__p3 = f64::NAN;
        self.v__w1 = f64::NAN;
        self.v__w2 = f64::NAN;
        self.v__w3 = f64::NAN;
        self.v_elapsed = f64::NAN;
        self.v_epsilon = f64::NAN;
        self.v_equivBrighness = f64::NAN;
        self.v_gainOffset = f64::NAN;
        self.v_gainParam = f64::NAN;
        self.v_i = f64::NAN;
        self.v_kappa = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_luminosity = f64::NAN;
        self.v_maxStopsIdx = f64::NAN;
        self.v_mode = f64::NAN;
        self.v_numModes = f64::NAN;
        self.v_refU = f64::NAN;
        self.v_refV = f64::NAN;
        self.v_refY = f64::NAN;
        self.v_saturation = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_shift = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v__w1 = (-(1.0));
        self.v__w2 = (-(1.0));
        self.v__w3 = (-(1.0));
        self.v__min = (((32767.0)
            + (f64::from(pb::int(32767.0).wrapping_shr(pb::int(15.0) as u32))))
            + (f64::from(pb::int(1.0).wrapping_shr(pb::int(16.0) as u32))));
        self.v__max = f64::from(pb::int(1.0).wrapping_shl(pb::int(15.0) as u32));
        0.0;
        0.0;
        0.0;
        0.0;
        self.v_numModes = 6.0;
        self.v_HSV = 0.0;
        self.v_HALF_SIN = 1.0;
        self.v_GAIN = 2.0;
        self.v_FLED = 3.0;
        self.v_FLEDRGB = 4.0;
        self.v_HSLUV = 5.0;
        self.v_mode = 0.0;
        self.v_speed = 0.0;
        self.v_shift = 1.0;
        self.v_elapsed = 0.0;
        self.v_hsvResult = Buffer::zeros(3.0);
        self.v_rgbResult = Buffer::zeros(3.0);
        self.v_equivBrighness = 0.7;
        self.v_gainParam = 1.0;
        self.v_gainOffset = 0.0;
        self.v_FLEDRainbowStops = Grid::from_vec(vec![
            Buffer::from_vec(vec![((255.0) / (255.0)), 0.0, 0.0]),
            Buffer::from_vec(vec![((171.0) / (255.0)), ((85.0) / (255.0)), 0.0]),
            Buffer::from_vec(vec![((171.0) / (255.0)), ((171.0) / (255.0)), 0.0]),
            Buffer::from_vec(vec![0.0, ((255.0) / (255.0)), 0.0]),
            Buffer::from_vec(vec![0.0, ((171.0) / (255.0)), ((85.0) / (255.0))]),
            Buffer::from_vec(vec![0.0, 0.0, ((255.0) / (255.0))]),
            Buffer::from_vec(vec![((85.0) / (255.0)), 0.0, ((171.0) / (255.0))]),
            Buffer::from_vec(vec![((171.0) / (255.0)), 0.0, ((85.0) / (255.0))]),
            Buffer::from_vec(vec![((255.0) / (255.0)), 0.0, 0.0001]),
        ]);
        self.v_FLEDRainbowStopsHSV = Grid::zeros((self.v_FLEDRainbowStops.clone()).length());
        let _ = ({
            let items = self.v_FLEDRainbowStops.clone();
            let dest = self.v_FLEDRainbowStopsHSV.clone();
            for ix in 0..items.length() as usize {
                let mut v_l6441_rgb = items.row(ix as f64);
                let next = (|| -> Buffer {
                    let _ = ({
                        let arg_0: f64 = (v_l6441_rgb.clone()).get(0.0);
                        let arg_1: f64 = (v_l6441_rgb.clone()).get(1.0);
                        let arg_2: f64 = (v_l6441_rgb.clone()).get(2.0);
                        self.f_rgb2hsv(arg_0, arg_1, arg_2)
                    });
                    return Buffer::from_vec(vec![
                        (self.v_hsvResult.clone()).get(0.0),
                        (self.v_hsvResult.clone()).get(1.0),
                        (self.v_hsvResult.clone()).get(2.0),
                    ]);
                    Default::default()
                })();
                dest.set(ix as f64, next);
            }
            f64::NAN
        });
        self.v_maxStopsIdx = (((self.v_FLEDRainbowStopsHSV.clone()).length()) - (1.0));
        self.v_maxStopsIdx = (((self.v_FLEDRainbowStops.clone()).length()) - (1.0));
        self.v_saturation = 1.0;
        self.v_luminosity = 0.5;
        self.v_reds = Buffer::zeros(132.0);
        self.v_greens = Buffer::zeros(132.0);
        self.v_blues = Buffer::zeros(132.0);
        self.v_m = Grid::zeros(3.0);
        let _ = ({
            let items = self.v_m.clone();
            let dest = items.clone();
            for ix in 0..items.length() as usize {
                let next = Buffer::zeros(3.0);
                dest.set(ix as f64, next);
            }
            f64::NAN
        });
        let _ = ((self.v_m.clone()).row(0.0)).set(0.0, 3.240969941904521);
        let _ = ({
            let buf = (self.v_m.clone()).row(0.0);
            let key = 1.0;
            let val = (-(1.537383177570093));
            buf.set(key, val)
        });
        let _ = ({
            let buf = (self.v_m.clone()).row(0.0);
            let key = 2.0;
            let val = (-(0.498610760293));
            buf.set(key, val)
        });
        let _ = ({
            let buf = (self.v_m.clone()).row(1.0);
            let key = 0.0;
            let val = (-(0.96924363628087));
            buf.set(key, val)
        });
        let _ = ((self.v_m.clone()).row(1.0)).set(1.0, 1.87596750150772);
        let _ = ((self.v_m.clone()).row(1.0)).set(2.0, 0.041555057407175);
        let _ = ((self.v_m.clone()).row(2.0)).set(0.0, 0.055630079696993);
        let _ = ({
            let buf = (self.v_m.clone()).row(2.0);
            let key = 1.0;
            let val = (-(0.20397695888897));
            buf.set(key, val)
        });
        let _ = ((self.v_m.clone()).row(2.0)).set(2.0, 1.056971514242878);
        self.v_minv = Grid::zeros(3.0);
        let _ = ({
            let items = self.v_minv.clone();
            let dest = items.clone();
            for ix in 0..items.length() as usize {
                let next = Buffer::zeros(3.0);
                dest.set(ix as f64, next);
            }
            f64::NAN
        });
        let _ = ((self.v_minv.clone()).row(0.0)).set(0.0, 0.41239079926595);
        let _ = ((self.v_minv.clone()).row(0.0)).set(1.0, 0.35758433938387);
        let _ = ((self.v_minv.clone()).row(0.0)).set(2.0, 0.18048078840183);
        let _ = ((self.v_minv.clone()).row(1.0)).set(0.0, 0.21263900587151);
        let _ = ((self.v_minv.clone()).row(1.0)).set(1.0, 0.71516867876775);
        let _ = ((self.v_minv.clone()).row(1.0)).set(2.0, 0.072192315360733);
        let _ = ((self.v_minv.clone()).row(2.0)).set(0.0, 0.019330818715591);
        let _ = ((self.v_minv.clone()).row(2.0)).set(1.0, 0.11919477979462);
        let _ = ((self.v_minv.clone()).row(2.0)).set(2.0, 0.95053215224966);
        self.v_refY = 1.0;
        self.v_refU = 0.19783000664283;
        self.v_refV = 0.46831999493879;
        self.v_kappa = 903.2962962;
        self.v_epsilon = 0.0088564516;
        self.v_boundResult = Grid::zeros(6.0);
        let _ = ({
            let items = self.v_boundResult.clone();
            let dest = items.clone();
            for ix in 0..items.length() as usize {
                let next = Buffer::zeros(2.0);
                dest.set(ix as f64, next);
            }
            f64::NAN
        });
        self.v_rgbResult = Buffer::zeros(3.0);
        self.v_xyzResult = Buffer::zeros(3.0);
        self.v_rgbl = Buffer::zeros(3.0);
        self.v_luvResult = Buffer::zeros(3.0);
        self.v_xyzResult = Buffer::zeros(3.0);
        self.v_lchResult = Buffer::zeros(3.0);
        self.v_luvResult = Buffer::zeros(3.0);
        self.v_lchResult = Buffer::zeros(3.0);
        self.v_hsluvResult = Buffer::zeros(3.0);
        self.v_lchResult = Buffer::zeros(3.0);
        self.v_hpluvResult = Buffer::zeros(3.0);
        self.v_hsluv = Buffer::zeros(3.0);
        let _ = self.f_computeHSLuv();
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderColorShift(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderGainParam(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderGainHueToStretch(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[4]) / (100.0));
            self.f_sliderHsluvSaturation(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[5]) / (100.0));
            self.f_sliderHsluvLuminosity(arg_0)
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
    fn f_FLEDRainbow(&mut self, mut v_l6729_h: f64) -> Buffer {
        let mut v_l6729_colorStop0: f64 = f64::NAN;
        let mut v_l6729_hsv0: Buffer = Default::default();
        let mut v_l6729_hsv1: Buffer = Default::default();
        let mut v_l6729_indexDecimal: f64 = f64::NAN;
        let mut v_l6729_t: f64 = f64::NAN;
        v_l6729_indexDecimal = ((v_l6729_h) * (self.v_maxStopsIdx));
        v_l6729_t = pb::frac(v_l6729_indexDecimal);
        v_l6729_colorStop0 = f64::floor(v_l6729_indexDecimal);
        v_l6729_hsv0 = (self.v_FLEDRainbowStopsHSV.clone()).row(v_l6729_colorStop0);
        v_l6729_hsv1 = (self.v_FLEDRainbowStopsHSV.clone()).row(((v_l6729_colorStop0) + (1.0)));
        let _ = ({
            let buf = self.v_hsvResult.clone();
            let key = 0.0;
            let val = ({
                let arg_0: f64 = (v_l6729_hsv0.clone()).get(0.0);
                let arg_1: f64 = (v_l6729_hsv1.clone()).get(0.0);
                let arg_2: f64 = v_l6729_t;
                self.f_lerp(arg_0, arg_1, arg_2)
            });
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_hsvResult.clone();
            let key = 1.0;
            let val = ({
                let arg_0: f64 = (v_l6729_hsv0.clone()).get(1.0);
                let arg_1: f64 = (v_l6729_hsv1.clone()).get(1.0);
                let arg_2: f64 = v_l6729_t;
                self.f_lerp(arg_0, arg_1, arg_2)
            });
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_hsvResult.clone();
            let key = 2.0;
            let val = ({
                let arg_0: f64 = (v_l6729_hsv0.clone()).get(2.0);
                let arg_1: f64 = (v_l6729_hsv1.clone()).get(2.0);
                let arg_2: f64 = v_l6729_t;
                self.f_lerp(arg_0, arg_1, arg_2)
            });
            buf.set(key, val)
        });
        return self.v_hsvResult.clone();
        Default::default()
    }
    fn f_FLEDRainbowRGB(&mut self, mut v_l7172_h: f64) -> Buffer {
        let mut v_l7172_colorStop0: f64 = f64::NAN;
        let mut v_l7172_indexDecimal: f64 = f64::NAN;
        let mut v_l7172_rgb0: Buffer = Default::default();
        let mut v_l7172_rgb1: Buffer = Default::default();
        let mut v_l7172_t: f64 = f64::NAN;
        v_l7172_indexDecimal = ((v_l7172_h) * (self.v_maxStopsIdx));
        v_l7172_t = pb::frac(v_l7172_indexDecimal);
        v_l7172_colorStop0 = f64::floor(v_l7172_indexDecimal);
        v_l7172_rgb0 = (self.v_FLEDRainbowStops.clone()).row(v_l7172_colorStop0);
        v_l7172_rgb1 = (self.v_FLEDRainbowStops.clone()).row(((v_l7172_colorStop0) + (1.0)));
        let _ = ({
            let buf = self.v_rgbResult.clone();
            let key = 0.0;
            let val = ({
                let arg_0: f64 = (v_l7172_rgb0.clone()).get(0.0);
                let arg_1: f64 = (v_l7172_rgb1.clone()).get(0.0);
                let arg_2: f64 = v_l7172_t;
                self.f_lerp(arg_0, arg_1, arg_2)
            });
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_rgbResult.clone();
            let key = 1.0;
            let val = ({
                let arg_0: f64 = (v_l7172_rgb0.clone()).get(1.0);
                let arg_1: f64 = (v_l7172_rgb1.clone()).get(1.0);
                let arg_2: f64 = v_l7172_t;
                self.f_lerp(arg_0, arg_1, arg_2)
            });
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_rgbResult.clone();
            let key = 2.0;
            let val = ({
                let arg_0: f64 = (v_l7172_rgb0.clone()).get(2.0);
                let arg_1: f64 = (v_l7172_rgb1.clone()).get(2.0);
                let arg_2: f64 = v_l7172_t;
                self.f_lerp(arg_0, arg_1, arg_2)
            });
            buf.set(key, val)
        });
        return self.v_rgbResult.clone();
        Default::default()
    }
    fn f_beforeRender(&mut self, mut v_l2960_delta: f64) -> f64 {
        self.v_t1 = (if pb::truth((if (self.v_speed) < (0.001) { 1.0 } else { 0.0 })) {
            0.0
        } else {
            ({
                let (__arg0,) = (((0.02) / (self.v_speed)),);
                self.pb.time(__arg0)
            })
        });
        if pb::truth(
            (if (self.v_mode) == (self.v_HSLUV) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_elapsed = ((self.v_elapsed) + (v_l2960_delta));
            if pb::truth((if (self.v_elapsed) > (100.0) { 1.0 } else { 0.0 })) {
                let _ = self.f_computeHSLuv();
                self.v_elapsed = ((self.v_elapsed) - (100.0));
            }
        }
        f64::NAN
    }
    fn f_computeHSLuv(&mut self) -> f64 {
        let _ = ({
            let buf = self.v_hsluv.clone();
            let key = 1.0;
            let val = ((100.0) * (self.v_saturation));
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_hsluv.clone();
            let key = 2.0;
            let val = ((100.0) * (self.v_luminosity));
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
                if !pb::truth((if (self.v_i) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_hsluv.clone();
                    let key = 0.0;
                    let val = (((self.v_i) / (132.0)) * (360.0));
                    buf.set(key, val)
                });
                self.v_rgbResult = ({
                    let arg_0: Buffer = self.v_hsluv.clone();
                    self.f_hsluvToRgb(arg_0)
                });
                let _ = ({
                    let buf = self.v_reds.clone();
                    let key = self.v_i;
                    let val = (self.v_rgbResult.clone()).get(0.0);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_greens.clone();
                    let key = self.v_i;
                    let val = (self.v_rgbResult.clone()).get(1.0);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_blues.clone();
                    let key = self.v_i;
                    let val = (self.v_rgbResult.clone()).get(2.0);
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_dotProduct(&mut self, mut v_l10553_a: Buffer, mut v_l10553_b: Buffer) -> f64 {
        let mut v_l10553_i: f64 = f64::NAN;
        let mut v_l10553_sum: f64 = f64::NAN;
        v_l10553_sum = 0.0;
        v_l10553_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l10553_i;
                        v_l10553_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l10553_i) < ((v_l10553_a.clone()).length()) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l10553_sum = ((v_l10553_sum)
                    + (((v_l10553_a.clone()).get(v_l10553_i))
                        * ((v_l10553_b.clone()).get(v_l10553_i))));
            }
        }
        return v_l10553_sum;
        f64::NAN
    }
    fn f_fixH(&mut self, mut v_l4287_pH: f64) -> f64 {
        return wave((((pb::modulo(v_l4287_pH, 1.0)) - (0.5)) / (2.0)));
        f64::NAN
    }
    fn f_fromLinear(&mut self, mut v_l10694_c: f64) -> f64 {
        return (if pb::truth(
            (if (v_l10694_c) <= (0.0031308) {
                1.0
            } else {
                0.0
            }),
        ) {
            ((12.92) * (v_l10694_c))
        } else {
            (((1.055)
                * ({
                    let (__x, __y): (f64, f64) = (v_l10694_c, 0.4166666666666667);
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                }))
                - (0.055))
        });
        f64::NAN
    }
    fn f_gain(&mut self, mut v_l4695_x: f64, mut v_l4695_k: f64) -> f64 {
        let mut v_l4695_a: f64 = f64::NAN;
        v_l4695_x = pb::clamp(v_l4695_x, 0.0, 1.0);
        v_l4695_a = ((0.5)
            * ({
                let (__x, __y): (f64, f64) = (
                    ((2.0)
                        * (if pb::truth((if (v_l4695_x) < (0.5) { 1.0 } else { 0.0 })) {
                            v_l4695_x
                        } else {
                            ((1.0) - (v_l4695_x))
                        })),
                    v_l4695_k,
                );
                if __x.abs() == 1.0 && !__y.is_finite() {
                    f64::NAN
                } else {
                    pow(__x, __y)
                }
            }));
        return (if pb::truth((if (v_l4695_x) < (0.5) { 1.0 } else { 0.0 })) {
            v_l4695_a
        } else {
            ((1.0) - (v_l4695_a))
        });
        f64::NAN
    }
    fn f_getBounds(&mut self, mut v_l9019_L: f64) -> Grid {
        let mut v_l9019_bottom: f64 = f64::NAN;
        let mut v_l9019_c: f64 = f64::NAN;
        let mut v_l9019_m1: f64 = f64::NAN;
        let mut v_l9019_m2: f64 = f64::NAN;
        let mut v_l9019_m3: f64 = f64::NAN;
        let mut v_l9019_sub1: f64 = f64::NAN;
        let mut v_l9019_sub2: f64 = f64::NAN;
        let mut v_l9019_t: f64 = f64::NAN;
        let mut v_l9019_top1: f64 = f64::NAN;
        let mut v_l9019_top2: f64 = f64::NAN;
        v_l9019_sub1 = ({
            let (__x, __y): (f64, f64) = ((((v_l9019_L) + (16.0)) / (116.0)), 3.0);
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        });
        v_l9019_sub2 = (if pb::truth(
            (if (v_l9019_sub1) > (self.v_epsilon) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l9019_sub1
        } else {
            ((v_l9019_L) / (self.v_kappa))
        });
        v_l9019_c = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l9019_c;
                        v_l9019_c += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l9019_c) < (3.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                v_l9019_m1 = ((self.v_m.clone()).row(v_l9019_c)).get(0.0);
                v_l9019_m2 = ((self.v_m.clone()).row(v_l9019_c)).get(1.0);
                v_l9019_m3 = ((self.v_m.clone()).row(v_l9019_c)).get(2.0);
                v_l9019_t = 0.0;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l9019_t;
                                v_l9019_t += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth((if (v_l9019_t) < (2.0) { 1.0 } else { 0.0 })) {
                            break;
                        }
                        v_l9019_top1 = ((((28.4517) * (v_l9019_m1)) - ((9.4839) * (v_l9019_m3)))
                            * (v_l9019_sub2));
                        v_l9019_top2 = (((((((83.8422) * (v_l9019_m3))
                            + ((76.986) * (v_l9019_m2)))
                            + ((73.1718) * (v_l9019_m1)))
                            * (v_l9019_L))
                            * (v_l9019_sub2))
                            - (((76.986) * (v_l9019_t)) * (v_l9019_L)));
                        v_l9019_bottom = (((((63.226) * (v_l9019_m3))
                            - ((12.6452) * (v_l9019_m2)))
                            * (v_l9019_sub2))
                            + ((12.6452) * (v_l9019_t)));
                        let _ = ({
                            let buf = (self.v_boundResult.clone())
                                .row((((v_l9019_c) * (2.0)) + (v_l9019_t)));
                            let key = 0.0;
                            let val = ((v_l9019_top1) / (v_l9019_bottom));
                            buf.set(key, val)
                        });
                        let _ = ({
                            let buf = (self.v_boundResult.clone())
                                .row((((v_l9019_c) * (2.0)) + (v_l9019_t)));
                            let key = 1.0;
                            let val = ((v_l9019_top2) / (v_l9019_bottom));
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        return self.v_boundResult.clone();
        Default::default()
    }
    fn f_hpluvToLch(&mut self, mut v_l15422_hpluv: Buffer) -> Buffer {
        let mut v_l15422_H: f64 = f64::NAN;
        let mut v_l15422_L: f64 = f64::NAN;
        let mut v_l15422_S: f64 = f64::NAN;
        v_l15422_H = (v_l15422_hpluv.clone()).get(0.0);
        v_l15422_S = (v_l15422_hpluv.clone()).get(1.0);
        v_l15422_L = (v_l15422_hpluv.clone()).get(2.0);
        let _ = (self.v_lchResult.clone()).set(1.0, 0.0);
        let _ = ({
            let buf = self.v_lchResult.clone();
            let key = 2.0;
            let val = v_l15422_H;
            buf.set(key, val)
        });
        if pb::truth((if (v_l15422_L) > (99.99999) { 1.0 } else { 0.0 })) {
            let _ = (self.v_lchResult.clone()).set(0.0, 100.0);
            return self.v_lchResult.clone();
        }
        if pb::truth((if (v_l15422_L) < (0.0001) { 1.0 } else { 0.0 })) {
            let _ = (self.v_lchResult.clone()).set(0.0, 0.0);
            return self.v_lchResult.clone();
        }
        let _ = ({
            let buf = self.v_lchResult.clone();
            let key = 0.0;
            let val = v_l15422_L;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_lchResult.clone();
            let key = 1.0;
            let val = ((({
                let arg_0: f64 = v_l15422_L;
                self.f_maxSafeChromaForL(arg_0)
            }) / (100.0))
                * (v_l15422_S));
            buf.set(key, val)
        });
        return self.v_lchResult.clone();
        Default::default()
    }
    fn f_hpluvToRgb(&mut self, mut v_l17311_hpluv: Buffer) -> Buffer {
        return ({
            let arg_0: Buffer = ({
                let arg_0: Buffer = v_l17311_hpluv.clone();
                self.f_hpluvToLch(arg_0)
            });
            self.f_lchToRgb(arg_0)
        });
        Default::default()
    }
    fn f_hsluvToLch(&mut self, mut v_l14242_hsluv: Buffer) -> Buffer {
        let mut v_l14242_H: f64 = f64::NAN;
        let mut v_l14242_L: f64 = f64::NAN;
        let mut v_l14242_S: f64 = f64::NAN;
        v_l14242_H = (v_l14242_hsluv.clone()).get(0.0);
        v_l14242_S = (v_l14242_hsluv.clone()).get(1.0);
        v_l14242_L = (v_l14242_hsluv.clone()).get(2.0);
        let _ = (self.v_lchResult.clone()).set(1.0, 0.0);
        let _ = ({
            let buf = self.v_lchResult.clone();
            let key = 2.0;
            let val = v_l14242_H;
            buf.set(key, val)
        });
        if pb::truth((if (v_l14242_L) > (99.9999) { 1.0 } else { 0.0 })) {
            let _ = (self.v_lchResult.clone()).set(0.0, 100.0);
            return self.v_lchResult.clone();
        }
        if pb::truth((if (v_l14242_L) < (0.001) { 1.0 } else { 0.0 })) {
            let _ = (self.v_lchResult.clone()).set(0.0, 0.0);
            return self.v_lchResult.clone();
        }
        let _ = ({
            let buf = self.v_lchResult.clone();
            let key = 0.0;
            let val = v_l14242_L;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_lchResult.clone();
            let key = 1.0;
            let val = ((({
                let arg_0: f64 = v_l14242_L;
                let arg_1: f64 = v_l14242_H;
                self.f_maxChromaForLH(arg_0, arg_1)
            }) / (100.0))
                * (v_l14242_S));
            buf.set(key, val)
        });
        return self.v_lchResult.clone();
        Default::default()
    }
    fn f_hsluvToRgb(&mut self, mut v_l17184_hsluv: Buffer) -> Buffer {
        return ({
            let arg_0: Buffer = ({
                let arg_0: Buffer = v_l17184_hsluv.clone();
                self.f_hsluvToLch(arg_0)
            });
            self.f_lchToRgb(arg_0)
        });
        Default::default()
    }
    fn f_inputNumberRainbowMode(&mut self, mut v_l2604_n: f64) -> f64 {
        self.v_mode = v_l2604_n;
        f64::NAN
    }
    fn f_l4923_diffc(
        &mut self,
        mut v_l5064_v: f64,
        mut v_l5064_diff: f64,
        mut v_l5064_c: f64,
    ) -> f64 {
        (((((v_l5064_v) - (v_l5064_c)) / (6.0)) / (v_l5064_diff)) + ((1.0) / (2.0)))
    }
    fn f_lchToHpluv(&mut self, mut v_l16002_lch: Buffer) -> Buffer {
        let mut v_l16002_C: f64 = f64::NAN;
        let mut v_l16002_H: f64 = f64::NAN;
        let mut v_l16002_L: f64 = f64::NAN;
        v_l16002_L = (v_l16002_lch.clone()).get(0.0);
        v_l16002_C = (v_l16002_lch.clone()).get(1.0);
        v_l16002_H = (v_l16002_lch.clone()).get(2.0);
        let _ = ({
            let buf = self.v_hpluvResult.clone();
            let key = 0.0;
            let val = v_l16002_H;
            buf.set(key, val)
        });
        let _ = (self.v_hpluvResult.clone()).set(1.0, 0.0);
        let _ = ({
            let buf = self.v_hpluvResult.clone();
            let key = 2.0;
            let val = v_l16002_L;
            buf.set(key, val)
        });
        if pb::truth((if (v_l16002_L) > (99.9999) { 1.0 } else { 0.0 })) {
            let _ = (self.v_hpluvResult.clone()).set(2.0, 100.0);
            return self.v_hpluvResult.clone();
        }
        if pb::truth((if (v_l16002_L) < (0.0001) { 1.0 } else { 0.0 })) {
            let _ = (self.v_hpluvResult.clone()).set(2.0, 0.0);
            return self.v_hpluvResult.clone();
        }
        let _ = ({
            let buf = self.v_hpluvResult.clone();
            let key = 1.0;
            let val = (((v_l16002_C)
                / ({
                    let arg_0: f64 = v_l16002_L;
                    self.f_maxSafeChromaForL(arg_0)
                }))
                * (100.0));
            buf.set(key, val)
        });
        return self.v_hpluvResult.clone();
        Default::default()
    }
    fn f_lchToHsluv(&mut self, mut v_l14841_lch: Buffer) -> Buffer {
        let mut v_l14841_C: f64 = f64::NAN;
        let mut v_l14841_H: f64 = f64::NAN;
        let mut v_l14841_L: f64 = f64::NAN;
        v_l14841_L = (v_l14841_lch.clone()).get(0.0);
        v_l14841_C = (v_l14841_lch.clone()).get(1.0);
        v_l14841_H = (v_l14841_lch.clone()).get(2.0);
        let _ = ({
            let buf = self.v_hsluvResult.clone();
            let key = 0.0;
            let val = v_l14841_H;
            buf.set(key, val)
        });
        let _ = (self.v_hsluvResult.clone()).set(1.0, 0.0);
        if pb::truth((if (v_l14841_L) > (99.9999) { 1.0 } else { 0.0 })) {
            let _ = (self.v_hsluvResult.clone()).set(2.0, 100.0);
            return self.v_hsluvResult.clone();
        }
        if pb::truth((if (v_l14841_L) < (0.0001) { 1.0 } else { 0.0 })) {
            let _ = (self.v_hsluvResult.clone()).set(2.0, 0.0);
            return self.v_hsluvResult.clone();
        }
        let _ = ({
            let buf = self.v_hsluvResult.clone();
            let key = 1.0;
            let val = (((v_l14841_C)
                / ({
                    let arg_0: f64 = v_l14841_L;
                    let arg_1: f64 = v_l14841_H;
                    self.f_maxChromaForLH(arg_0, arg_1)
                }))
                * (100.0));
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_hsluvResult.clone();
            let key = 2.0;
            let val = v_l14841_L;
            buf.set(key, val)
        });
        return self.v_hsluvResult.clone();
        Default::default()
    }
    fn f_lchToLuv(&mut self, mut v_l13809_lch: Buffer) -> Buffer {
        let mut v_l13809_C: f64 = f64::NAN;
        let mut v_l13809_H: f64 = f64::NAN;
        let mut v_l13809_L: f64 = f64::NAN;
        let mut v_l13809_hrad: f64 = f64::NAN;
        v_l13809_L = (v_l13809_lch.clone()).get(0.0);
        v_l13809_C = (v_l13809_lch.clone()).get(1.0);
        v_l13809_H = (v_l13809_lch.clone()).get(2.0);
        v_l13809_hrad = (((v_l13809_H) / (360.0)) * (TAU));
        let _ = ({
            let buf = self.v_luvResult.clone();
            let key = 0.0;
            let val = v_l13809_L;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_luvResult.clone();
            let key = 1.0;
            let val = ((f64::cos(v_l13809_hrad)) * (v_l13809_C));
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_luvResult.clone();
            let key = 2.0;
            let val = ((f64::sin(v_l13809_hrad)) * (v_l13809_C));
            buf.set(key, val)
        });
        return self.v_luvResult.clone();
        Default::default()
    }
    fn f_lchToRgb(&mut self, mut v_l16632_lch: Buffer) -> Buffer {
        return ({
            let arg_0: Buffer = ({
                let arg_0: Buffer = ({
                    let arg_0: Buffer = v_l16632_lch.clone();
                    self.f_lchToLuv(arg_0)
                });
                self.f_luvToXyz(arg_0)
            });
            self.f_xyzToRgb(arg_0)
        });
        Default::default()
    }
    fn f_lerp(&mut self, mut v_l6549_a: f64, mut v_l6549_b: f64, mut v_l6549_t: f64) -> f64 {
        return (((v_l6549_a) * ((1.0) - (v_l6549_t))) + ((v_l6549_b) * (v_l6549_t)));
        f64::NAN
    }
    fn f_luvToLch(&mut self, mut v_l13335_luv: Buffer) -> Buffer {
        let mut v_l13335_C: f64 = f64::NAN;
        let mut v_l13335_H: f64 = f64::NAN;
        let mut v_l13335_U: f64 = f64::NAN;
        let mut v_l13335_V: f64 = f64::NAN;
        let mut v_l13335_hrad: f64 = f64::NAN;
        v_l13335_U = (v_l13335_luv.clone()).get(1.0);
        v_l13335_V = (v_l13335_luv.clone()).get(2.0);
        v_l13335_C = hypot(v_l13335_U, v_l13335_V);
        if pb::truth((if (v_l13335_C) < (0.0001) { 1.0 } else { 0.0 })) {
            v_l13335_H = 0.0;
        } else {
            v_l13335_hrad = atan2(v_l13335_V, v_l13335_U);
            v_l13335_H = (((v_l13335_hrad) * (180.0)) / (PI));
            if pb::truth((if (v_l13335_H) < (0.0) { 1.0 } else { 0.0 })) {
                v_l13335_H = ((v_l13335_H) + (360.0));
            }
        }
        let _ = ({
            let buf = self.v_lchResult.clone();
            let key = 0.0;
            let val = (v_l13335_luv.clone()).get(0.0);
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_lchResult.clone();
            let key = 1.0;
            let val = v_l13335_C;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_lchResult.clone();
            let key = 2.0;
            let val = v_l13335_H;
            buf.set(key, val)
        });
        return self.v_lchResult.clone();
        Default::default()
    }
    fn f_luvToXyz(&mut self, mut v_l12662_luv: Buffer) -> Buffer {
        let mut v_l12662_L: f64 = f64::NAN;
        let mut v_l12662_U: f64 = f64::NAN;
        let mut v_l12662_V: f64 = f64::NAN;
        let mut v_l12662_X: f64 = f64::NAN;
        let mut v_l12662_Y: f64 = f64::NAN;
        let mut v_l12662_varU: f64 = f64::NAN;
        let mut v_l12662_varV: f64 = f64::NAN;
        v_l12662_L = (v_l12662_luv.clone()).get(0.0);
        v_l12662_U = (v_l12662_luv.clone()).get(1.0);
        v_l12662_V = (v_l12662_luv.clone()).get(2.0);
        if pb::truth((if (v_l12662_L) == (0.0) { 1.0 } else { 0.0 })) {
            let _ = ({
                let buf = self.v_xyzResult.clone();
                let key = 0.0;
                let val = ({
                    let buf = self.v_xyzResult.clone();
                    let key = 1.0;
                    let val = (self.v_xyzResult.clone()).set(2.0, 0.0);
                    buf.set(key, val)
                });
                buf.set(key, val)
            });
            return self.v_xyzResult.clone();
        }
        v_l12662_varU = (((v_l12662_U) / ((13.0) * (v_l12662_L))) + (self.v_refU));
        v_l12662_varV = (((v_l12662_V) / ((13.0) * (v_l12662_L))) + (self.v_refV));
        if pb::truth((if (v_l12662_L) <= (8.0) { 1.0 } else { 0.0 })) {
            v_l12662_Y = (((self.v_refY) * (v_l12662_L)) / (self.v_kappa));
        } else {
            v_l12662_Y = ((self.v_refY)
                * ({
                    let (__x, __y): (f64, f64) = ((((v_l12662_L) + (16.0)) / (116.0)), 3.0);
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                }));
        }
        v_l12662_X = ({
            let buf = self.v_xyzResult.clone();
            let key = 0.0;
            let val = ((-(((9.0) * (v_l12662_Y)) * (v_l12662_varU)))
                / ((((v_l12662_varU) - (4.0)) * (v_l12662_varV))
                    - ((v_l12662_varU) * (v_l12662_varV))));
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_xyzResult.clone();
            let key = 1.0;
            let val = v_l12662_Y;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_xyzResult.clone();
            let key = 2.0;
            let val = (((((9.0) * (v_l12662_Y)) - (((15.0) * (v_l12662_varV)) * (v_l12662_Y)))
                - ((v_l12662_varV) * (v_l12662_X)))
                / ((3.0) * (v_l12662_varV)));
            buf.set(key, val)
        });
        return self.v_xyzResult.clone();
        Default::default()
    }
    fn f_maxChromaForLH(&mut self, mut v_l10144_L: f64, mut v_l10144_H: f64) -> f64 {
        let mut v_l10144_bound: f64 = f64::NAN;
        let mut v_l10144_bounds: Grid = Default::default();
        let mut v_l10144_hrad: f64 = f64::NAN;
        let mut v_l10144_intercept: f64 = f64::NAN;
        let mut v_l10144_length: f64 = f64::NAN;
        let mut v_l10144_minResult: f64 = f64::NAN;
        let mut v_l10144_slope: f64 = f64::NAN;
        v_l10144_hrad = (((v_l10144_H) / (360.0)) * (TAU));
        v_l10144_bounds = ({
            let arg_0: f64 = v_l10144_L;
            self.f_getBounds(arg_0)
        });
        v_l10144_minResult = 32767.0;
        v_l10144_bound = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l10144_bound;
                        v_l10144_bound += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l10144_bound) < ((v_l10144_bounds.clone()).length()) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l10144_slope = ((v_l10144_bounds.clone()).row(v_l10144_bound)).get(0.0);
                v_l10144_intercept = ((v_l10144_bounds.clone()).row(v_l10144_bound)).get(1.0);
                v_l10144_length = ((v_l10144_intercept)
                    / ((f64::sin(v_l10144_hrad)) - ((v_l10144_slope) * (f64::cos(v_l10144_hrad)))));
                if pb::truth((if (v_l10144_length) >= (0.0) { 1.0 } else { 0.0 })) {
                    v_l10144_minResult = min(v_l10144_minResult, v_l10144_length);
                }
            }
        }
        return v_l10144_minResult;
        f64::NAN
    }
    fn f_maxSafeChromaForL(&mut self, mut v_l9778_L: f64) -> f64 {
        let mut v_l9778_bound: f64 = f64::NAN;
        let mut v_l9778_bounds: Grid = Default::default();
        let mut v_l9778_intercept: f64 = f64::NAN;
        let mut v_l9778_length: f64 = f64::NAN;
        let mut v_l9778_minResult: f64 = f64::NAN;
        let mut v_l9778_slope: f64 = f64::NAN;
        v_l9778_bounds = ({
            let arg_0: f64 = v_l9778_L;
            self.f_getBounds(arg_0)
        });
        v_l9778_minResult = 32767.0;
        v_l9778_bound = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l9778_bound;
                        v_l9778_bound += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l9778_bound) < ((v_l9778_bounds.clone()).length()) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l9778_slope = ((v_l9778_bounds.clone()).row(v_l9778_bound)).get(0.0);
                v_l9778_intercept = ((v_l9778_bounds.clone()).row(v_l9778_bound)).get(1.0);
                v_l9778_length = ((f64::abs(v_l9778_slope))
                    / (f64::sqrt((((v_l9778_intercept) * (v_l9778_intercept)) + (1.0)))));
                v_l9778_minResult = min(v_l9778_minResult, v_l9778_length);
            }
        }
        return v_l9778_minResult;
        f64::NAN
    }
    fn f_render(&mut self, mut v_l3302_index: f64) -> f64 {
        let mut v_l3302_animIndex: f64 = f64::NAN;
        let mut v_l3302_h: f64 = f64::NAN;
        v_l3302_h =
            ((((((v_l3302_index) / (132.0)) - (self.v_t1)) - (self.v_shift)) + (2.0)) % (1.0));
        if pb::truth(
            (if (self.v_mode) == (self.v_HSV) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (v_l3302_h, 1.0, self.v_equivBrighness);
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        } else {
            if pb::truth(
                (if (self.v_mode) == (self.v_HALF_SIN) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                let _ = ({
                    let (__arg0, __arg1, __arg2) = (
                        ({
                            let arg_0: f64 = v_l3302_h;
                            self.f_fixH(arg_0)
                        }),
                        1.0,
                        self.v_equivBrighness,
                    );
                    self.pb.hsv(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            } else {
                if pb::truth(
                    (if (self.v_mode) == (self.v_GAIN) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let (__arg0, __arg1, __arg2) = (
                            pb::modulo(
                                (({
                                    let arg_0: f64 = v_l3302_h;
                                    let arg_1: f64 = self.v_gainParam;
                                    self.f_gain(arg_0, arg_1)
                                }) + (self.v_gainOffset)),
                                1.0,
                            ),
                            1.0,
                            self.v_equivBrighness,
                        );
                        self.pb.hsv(__arg0, __arg1, __arg2);
                        f64::NAN
                    });
                } else {
                    if pb::truth(
                        (if (self.v_mode) == (self.v_FLED) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        let _ = ({
                            let arg_0: f64 = v_l3302_h;
                            self.f_FLEDRainbow(arg_0)
                        });
                        let _ = ({
                            let (__arg0, __arg1, __arg2) = (
                                (self.v_hsvResult.clone()).get(0.0),
                                (self.v_hsvResult.clone()).get(1.0),
                                (((self.v_hsvResult.clone()).get(2.0)) * (self.v_equivBrighness)),
                            );
                            self.pb.hsv(__arg0, __arg1, __arg2);
                            f64::NAN
                        });
                    } else {
                        if pb::truth(
                            (if (self.v_mode) == (self.v_FLEDRGB) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            let _ = ({
                                let arg_0: f64 = v_l3302_h;
                                self.f_FLEDRainbowRGB(arg_0)
                            });
                            let _ = ({
                                let (__arg0, __arg1, __arg2) = (
                                    (((self.v_rgbResult.clone()).get(0.0))
                                        * (self.v_equivBrighness)),
                                    (((self.v_rgbResult.clone()).get(1.0))
                                        * (self.v_equivBrighness)),
                                    (((self.v_rgbResult.clone()).get(2.0))
                                        * (self.v_equivBrighness)),
                                );
                                self.pb.rgb(__arg0, __arg1, __arg2);
                                f64::NAN
                            });
                        } else {
                            if pb::truth(
                                (if (self.v_mode) == (self.v_HSLUV) {
                                    1.0
                                } else {
                                    0.0
                                }),
                            ) {
                                v_l3302_animIndex = f64::floor(((v_l3302_h) * (132.0)));
                                let _ = ({
                                    let (__arg0, __arg1, __arg2) = (
                                        (self.v_reds.clone()).get(v_l3302_animIndex),
                                        (self.v_greens.clone()).get(v_l3302_animIndex),
                                        (self.v_blues.clone()).get(v_l3302_animIndex),
                                    );
                                    self.pb.rgb(__arg0, __arg1, __arg2);
                                    f64::NAN
                                });
                            }
                        }
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_rgb2hsv(&mut self, mut v_l4923_r: f64, mut v_l4923_g: f64, mut v_l4923_b: f64) -> Buffer {
        let mut v_l4923_bb: f64 = f64::NAN;
        let mut v_l4923_diff: f64 = f64::NAN;
        let mut v_l4923_diffc: f64 = f64::NAN;
        let mut v_l4923_gg: f64 = f64::NAN;
        let mut v_l4923_h: f64 = f64::NAN;
        let mut v_l4923_rr: f64 = f64::NAN;
        let mut v_l4923_s: f64 = f64::NAN;
        let mut v_l4923_v: f64 = f64::NAN;
        v_l4923_v = max(max(v_l4923_r, v_l4923_g), v_l4923_b);
        v_l4923_diff = ((v_l4923_v) - (min(min(v_l4923_r, v_l4923_g), v_l4923_b)));
        0.0;
        if pb::truth((if (v_l4923_diff) == (0.0) { 1.0 } else { 0.0 })) {
            v_l4923_h = ({
                v_l4923_s = 0.0;
                v_l4923_s
            });
        } else {
            v_l4923_s = ((v_l4923_diff) / (v_l4923_v));
            v_l4923_rr = ({
                let arg_0: f64 = v_l4923_v;
                let arg_1: f64 = v_l4923_diff;
                let arg_2: f64 = v_l4923_r;
                self.f_l4923_diffc(arg_0, arg_1, arg_2)
            });
            v_l4923_gg = ({
                let arg_0: f64 = v_l4923_v;
                let arg_1: f64 = v_l4923_diff;
                let arg_2: f64 = v_l4923_g;
                self.f_l4923_diffc(arg_0, arg_1, arg_2)
            });
            v_l4923_bb = ({
                let arg_0: f64 = v_l4923_v;
                let arg_1: f64 = v_l4923_diff;
                let arg_2: f64 = v_l4923_b;
                self.f_l4923_diffc(arg_0, arg_1, arg_2)
            });
            if pb::truth((if (v_l4923_r) == (v_l4923_v) { 1.0 } else { 0.0 })) {
                v_l4923_h = ((v_l4923_bb) - (v_l4923_gg));
            } else {
                if pb::truth((if (v_l4923_g) == (v_l4923_v) { 1.0 } else { 0.0 })) {
                    v_l4923_h = ((((1.0) / (3.0)) + (v_l4923_rr)) - (v_l4923_bb));
                } else {
                    if pb::truth((if (v_l4923_b) == (v_l4923_v) { 1.0 } else { 0.0 })) {
                        v_l4923_h = ((((2.0) / (3.0)) + (v_l4923_gg)) - (v_l4923_rr));
                    }
                }
            }
            if pb::truth((if (v_l4923_h) < (0.0) { 1.0 } else { 0.0 })) {
                v_l4923_h = ((v_l4923_h) + (1.0));
            } else {
                if pb::truth((if (v_l4923_h) > (1.0) { 1.0 } else { 0.0 })) {
                    v_l4923_h = ((v_l4923_h) - (1.0));
                }
            }
        }
        let _ = ({
            let buf = self.v_hsvResult.clone();
            let key = 0.0;
            let val = v_l4923_h;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_hsvResult.clone();
            let key = 1.0;
            let val = v_l4923_s;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_hsvResult.clone();
            let key = 2.0;
            let val = v_l4923_v;
            buf.set(key, val)
        });
        return self.v_hsvResult.clone();
        Default::default()
    }
    fn f_rgbToHpluv(&mut self, mut v_l17376_rgb: Buffer) -> Buffer {
        return ({
            let arg_0: Buffer = ({
                let arg_0: Buffer = v_l17376_rgb.clone();
                self.f_rgbToLch(arg_0)
            });
            self.f_lchToHpluv(arg_0)
        });
        Default::default()
    }
    fn f_rgbToHsluv(&mut self, mut v_l17250_rgb: Buffer) -> Buffer {
        return ({
            let arg_0: Buffer = ({
                let arg_0: Buffer = v_l17250_rgb.clone();
                self.f_rgbToLch(arg_0)
            });
            self.f_lchToHsluv(arg_0)
        });
        Default::default()
    }
    fn f_rgbToLch(&mut self, mut v_l16865_rgb: Buffer) -> Buffer {
        return ({
            let arg_0: Buffer = ({
                let arg_0: Buffer = ({
                    let arg_0: Buffer = v_l16865_rgb.clone();
                    self.f_rgbToXyz(arg_0)
                });
                self.f_xyzToLuv(arg_0)
            });
            self.f_luvToLch(arg_0)
        });
        Default::default()
    }
    fn f_rgbToXyz(&mut self, mut v_l11497_rgb: Buffer) -> Buffer {
        let _ = ({
            let items = v_l11497_rgb.clone();
            let dest = self.v_rgbl.clone();
            for ix in 0..items.length() as usize {
                let mut v_l11540_v = items.get(ix as f64);
                let next = ({
                    let arg_0: f64 = v_l11540_v;
                    self.f_toLinear(arg_0)
                });
                dest.set(ix as f64, next);
            }
            f64::NAN
        });
        let _ = ({
            let items = self.v_rgbl.clone();
            let dest = self.v_xyzResult.clone();
            for ix in 0..items.length() as usize {
                let mut v_l11587_v = items.get(ix as f64);
                let mut v_l11587_i = ix as f64;
                let mut v_l11587_arr = items.clone();
                let next = (|| -> f64 {
                    let _ = ({
                        let arg_0: Buffer = (self.v_minv.clone()).row(v_l11587_i);
                        let arg_1: Buffer = v_l11587_arr.clone();
                        self.f_dotProduct(arg_0, arg_1)
                    });
                    f64::NAN
                })();
                dest.set(ix as f64, next);
            }
            f64::NAN
        });
        return self.v_xyzResult.clone();
        Default::default()
    }
    fn f_sliderColorShift(&mut self, mut v_l2730__v: f64) -> f64 {
        self.v_shift = v_l2730__v;
        f64::NAN
    }
    fn f_sliderGainHueToStretch(&mut self, mut v_l4562__v: f64) -> f64 {
        self.v_gainOffset = v_l4562__v;
        f64::NAN
    }
    fn f_sliderGainParam(&mut self, mut v_l4442__v: f64) -> f64 {
        self.v_gainParam = ((1.0) + ((2.0) * (v_l4442__v)));
        f64::NAN
    }
    fn f_sliderHsluvLuminosity(&mut self, mut v_l7732__v: f64) -> f64 {
        self.v_luminosity = v_l7732__v;
        f64::NAN
    }
    fn f_sliderHsluvSaturation(&mut self, mut v_l7677__v: f64) -> f64 {
        self.v_saturation = v_l7677__v;
        f64::NAN
    }
    fn f_sliderP1(&mut self, mut v_l1877_v: f64) -> f64 {
        ({
            self.v__p1 = v_l1877_v;
            self.v__p1
        })
    }
    fn f_sliderP2(&mut self, mut v_l1906_v: f64) -> f64 {
        ({
            self.v__p2 = v_l1906_v;
            self.v__p2
        })
    }
    fn f_sliderP3(&mut self, mut v_l1934_v: f64) -> f64 {
        ({
            self.v__p3 = v_l1934_v;
            self.v__p3
        })
    }
    fn f_sliderSpeed(&mut self, mut v_l2667__v: f64) -> f64 {
        self.v_speed = ((0.0001) + (v_l2667__v));
        f64::NAN
    }
    fn f_toLinear(&mut self, mut v_l10800_c: f64) -> f64 {
        return (if pb::truth((if (v_l10800_c) > (0.04045) { 1.0 } else { 0.0 })) {
            ({
                let (__x, __y): (f64, f64) = ((((v_l10800_c) + (0.055)) / (1.055)), 2.4);
                if __x.abs() == 1.0 && !__y.is_finite() {
                    f64::NAN
                } else {
                    pow(__x, __y)
                }
            })
        } else {
            ((v_l10800_c) / (12.92))
        });
        f64::NAN
    }
    fn f_trackMinMax(&mut self, mut v_l1762_v: f64) -> f64 {
        self.v__min = min(self.v__min, v_l1762_v);
        self.v__max = max(self.v__max, v_l1762_v);
        f64::NAN
    }
    fn f_xyzToLuv(&mut self, mut v_l11863_xyz: Buffer) -> Buffer {
        let mut v_l11863_L: f64 = f64::NAN;
        let mut v_l11863_X: f64 = f64::NAN;
        let mut v_l11863_Y: f64 = f64::NAN;
        let mut v_l11863_Z: f64 = f64::NAN;
        let mut v_l11863_divider: f64 = f64::NAN;
        let mut v_l11863_varU: f64 = f64::NAN;
        let mut v_l11863_varV: f64 = f64::NAN;
        v_l11863_X = (v_l11863_xyz.clone()).get(0.0);
        v_l11863_Y = (v_l11863_xyz.clone()).get(1.0);
        v_l11863_Z = (v_l11863_xyz.clone()).get(2.0);
        v_l11863_divider = (((v_l11863_X) + ((15.0) * (v_l11863_Y))) + ((3.0) * (v_l11863_Z)));
        v_l11863_varU = (((4.0) * (v_l11863_X)) / (v_l11863_divider));
        v_l11863_varV = (((9.0) * (v_l11863_Y)) / (v_l11863_divider));
        if pb::truth(
            (if (v_l11863_Y) <= (self.v_epsilon) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l11863_L = (((v_l11863_Y) / (self.v_refY)) * (self.v_kappa));
        } else {
            v_l11863_L = (((116.0)
                * ({
                    let (__x, __y): (f64, f64) = (((v_l11863_Y) / (self.v_refY)), ((1.0) / (3.0)));
                    if __x.abs() == 1.0 && !__y.is_finite() {
                        f64::NAN
                    } else {
                        pow(__x, __y)
                    }
                }))
                - (16.0));
        }
        if pb::truth((if (v_l11863_L) == (0.0) { 1.0 } else { 0.0 })) {
            let _ = ({
                let buf = self.v_luvResult.clone();
                let key = 0.0;
                let val = ({
                    let buf = self.v_luvResult.clone();
                    let key = 1.0;
                    let val = (self.v_luvResult.clone()).set(2.0, 0.0);
                    buf.set(key, val)
                });
                buf.set(key, val)
            });
            return self.v_luvResult.clone();
        }
        let _ = ({
            let buf = self.v_luvResult.clone();
            let key = 0.0;
            let val = v_l11863_L;
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_luvResult.clone();
            let key = 1.0;
            let val = (((13.0) * (v_l11863_L)) * ((v_l11863_varU) - (self.v_refU)));
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_luvResult.clone();
            let key = 2.0;
            let val = (((13.0) * (v_l11863_L)) * ((v_l11863_varV) - (self.v_refV)));
            buf.set(key, val)
        });
        return self.v_luvResult.clone();
        Default::default()
    }
    fn f_xyzToRgb(&mut self, mut v_l11127_xyz: Buffer) -> Buffer {
        let _ = ({
            let items = v_l11127_xyz.clone();
            let dest = self.v_rgbResult.clone();
            for ix in 0..items.length() as usize {
                let mut v_l11174_v = items.get(ix as f64);
                let mut v_l11174_i = ix as f64;
                let mut v_l11174_arr = items.clone();
                let next = ({
                    let arg_0: f64 = ({
                        let arg_0: Buffer = (self.v_m.clone()).row(v_l11174_i);
                        let arg_1: Buffer = v_l11174_arr.clone();
                        self.f_dotProduct(arg_0, arg_1)
                    });
                    self.f_fromLinear(arg_0)
                });
                dest.set(ix as f64, next);
            }
            f64::NAN
        });
        return self.v_rgbResult.clone();
        Default::default()
    }
}
