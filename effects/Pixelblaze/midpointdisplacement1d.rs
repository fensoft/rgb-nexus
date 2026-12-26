// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/W54s33wayfPttiiEr
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 3691af2aa5a17acd8513f76af970543dea90899b72abf2efa3ffc3db00f094bb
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
    id: "pixelblaze:3691af2aa5a17acd8513f76af970543dea90899b72abf2efa3ffc3db00f094bb",
    name: "MidpointDisplacement1D",
    source: "Pixelblaze",
    sha256: Some("3691af2aa5a17acd8513f76af970543dea90899b72abf2efa3ffc3db00f094bb"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Max Level", "number", 0, 100, 50),
        Parameter::new("pb1", "map Lifetime", "number", 0, 100, 50),
        Parameter::new("pb2", "Speed", "number", 0, 100, 50),
        Parameter::new("pb3", "Palette Width", "number", 0, 100, 50),
        Parameter::new("pb4", "Palette Offset", "number", 0, 100, 50),
        Parameter::new("pb5", "Roughness", "number", 0, 100, 50),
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
    v_c: f64,
    v_heightMap: Buffer,
    v_mapLifetime: f64,
    v_mapTimer: f64,
    v_maxDisplacement: f64,
    v_maxLevel: f64,
    v_paletteOffset: f64,
    v_paletteWidth: f64,
    v_roughness: f64,
    v_speed: f64,
    v_t1: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_c = f64::NAN;
        self.v_mapLifetime = f64::NAN;
        self.v_mapTimer = f64::NAN;
        self.v_maxDisplacement = f64::NAN;
        self.v_maxLevel = f64::NAN;
        self.v_paletteOffset = f64::NAN;
        self.v_paletteWidth = f64::NAN;
        self.v_roughness = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_heightMap = Buffer::zeros(132.0);
        self.v_maxDisplacement = 10.0;
        self.v_speed = 0.03;
        self.v_roughness = 1.4;
        self.v_paletteWidth = 0.15;
        self.v_paletteOffset = 0.0;
        self.v_mapLifetime = 5000.0;
        self.v_maxLevel = self.f_calcMaxRecursionDepth();
        self.v_mapTimer = 0.0;
        let _ = self.f_initialize();
        let _ = self.f_subdivide(0.0, 132.0, 1.0);
        let _ = self.f_normalize();
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderMaxLevel(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_slidermapLifetime(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderPaletteWidth(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[4]) / (100.0));
            self.f_sliderPaletteOffset(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[5]) / (100.0));
            self.f_sliderRoughness(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l3348_delta: f64) -> f64 {
        self.v_mapTimer = ((self.v_mapTimer) + (v_l3348_delta));
        self.v_t1 = ({
            let (__arg0,) = (self.v_speed,);
            self.pb.time(__arg0)
        });
        if pb::truth(
            ({
                let __lhs = self.v_mapLifetime;
                if pb::truth(__lhs) {
                    (if (self.v_mapTimer) > (self.v_mapLifetime) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            self.v_mapTimer = 0.0;
            let _ = self.f_initialize();
            let _ = self.f_subdivide(0.0, 132.0, 1.0);
            let _ = self.f_normalize();
        }
        f64::NAN
    }
    fn f_calcMaxRecursionDepth(&mut self) -> f64 {
        return min(7.0, f64::floor(f64::log2(132.0)));
        f64::NAN
    }
    fn f_displace(&mut self, mut v_l1593_level: f64) -> f64 {
        let mut v_l1593_d: f64 = f64::NAN;
        v_l1593_d = (((2.0) * (self.v_maxDisplacement))
            / ({
                let (__x, __y): (f64, f64) = (self.v_roughness, v_l1593_level);
                if __x.abs() == 1.0 && !__y.is_finite() {
                    f64::NAN
                } else {
                    pow(__x, __y)
                }
            }));
        return ((v_l1593_d) - (self.pb.random(((2.0) * (v_l1593_d)))));
        f64::NAN
    }
    fn f_initialize(&mut self) -> f64 {
        let _ = ({
            let buf = self.v_heightMap.clone();
            let key = 0.0;
            let val = self.f_displace(1.0);
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_heightMap.clone();
            let key = ((132.0) - (1.0));
            let val = self.f_displace(1.0);
            buf.set(key, val)
        });
        let _ = self.f_interpolate(0.0, 132.0);
        f64::NAN
    }
    fn f_interpolate(&mut self, mut v_l2347_start: f64, mut v_l2347_nPix: f64) -> f64 {
        let mut v_l2347_m: f64 = f64::NAN;
        v_l2347_m = ((((self.v_heightMap.clone())
            .get((((v_l2347_start) + (v_l2347_nPix)) - (1.0))))
            - ((self.v_heightMap.clone()).get(v_l2347_start)))
            / (v_l2347_nPix));
        let _ = ({
            self.v_c = 1.0;
            self.v_c
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_c;
                        self.v_c += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_c) < (v_l2347_nPix) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_heightMap.clone();
                    let key = ((self.v_c) + (v_l2347_start));
                    let val = (((self.v_heightMap.clone()).get(v_l2347_start))
                        + ((v_l2347_m) * (self.v_c)));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_normalize(&mut self) -> f64 {
        let mut v_l1950_hMax: f64 = f64::NAN;
        let mut v_l1950_hMin: f64 = f64::NAN;
        let mut v_l1950_i: f64 = f64::NAN;
        let mut v_l1950_range: f64 = f64::NAN;
        v_l1950_hMax = (-(32000.0));
        v_l1950_hMin = 32000.0;
        let _ = ({
            v_l1950_i = 0.0;
            v_l1950_i
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1950_i;
                        v_l1950_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1950_i) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(
                    (if ((self.v_heightMap.clone()).get(v_l1950_i)) > (v_l1950_hMax) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    v_l1950_hMax = (self.v_heightMap.clone()).get(v_l1950_i);
                }
                if pb::truth(
                    (if ((self.v_heightMap.clone()).get(v_l1950_i)) < (v_l1950_hMin) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    v_l1950_hMin = (self.v_heightMap.clone()).get(v_l1950_i);
                }
            }
        }
        v_l1950_range = ((v_l1950_hMax) - (v_l1950_hMin));
        let _ = ({
            v_l1950_i = 0.0;
            v_l1950_i
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1950_i;
                        v_l1950_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1950_i) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_heightMap.clone();
                    let key = v_l1950_i;
                    let val = ((((self.v_heightMap.clone()).get(v_l1950_i)) - (v_l1950_hMin))
                        / (v_l1950_range));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l3742_index: f64) -> f64 {
        let mut v_l3742_h: f64 = f64::NAN;
        v_l3742_h = ((((self.v_heightMap.clone()).get(v_l3742_index)) + (self.v_t1)) % (1.0));
        v_l3742_h = ((self.v_paletteOffset) + ((v_l3742_h) * (self.v_paletteWidth)));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                v_l3742_h,
                1.0,
                (self.v_heightMap.clone()).get(v_l3742_index),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderMaxLevel(&mut self, mut v_l1098_v: f64) -> f64 {
        self.v_maxLevel = f64::floor(((self.f_calcMaxRecursionDepth()) * (v_l1098_v)));
        let _ = self.f_triggerNewMap();
        f64::NAN
    }
    fn f_sliderPaletteOffset(&mut self, mut v_l1394_v: f64) -> f64 {
        self.v_paletteOffset = v_l1394_v;
        f64::NAN
    }
    fn f_sliderPaletteWidth(&mut self, mut v_l1338_v: f64) -> f64 {
        self.v_paletteWidth = v_l1338_v;
        f64::NAN
    }
    fn f_sliderRoughness(&mut self, mut v_l1452_v: f64) -> f64 {
        self.v_roughness = ((0.3) + ((2.7) * (v_l1452_v)));
        let _ = self.f_triggerNewMap();
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l1286_v: f64) -> f64 {
        self.v_speed = ((0.1) * ((1.0) - (v_l1286_v)));
        f64::NAN
    }
    fn f_slidermapLifetime(&mut self, mut v_l1198_v: f64) -> f64 {
        self.v_mapLifetime = f64::floor(((30000.0) * (v_l1198_v)));
        let _ = self.f_triggerNewMap();
        f64::NAN
    }
    fn f_subdivide(
        &mut self,
        mut v_l2641_indexStart: f64,
        mut v_l2641_nPix: f64,
        mut v_l2641_level: f64,
    ) -> f64 {
        if self.depth >= 16 || self.fuel == 0 {
            return f64::NAN;
        }
        self.fuel -= 1;
        self.depth += 1;
        let value = (|| {
            let mut v_l2641_i: f64 = f64::NAN;
            let mut v_l2641_indexMid: f64 = f64::NAN;
            let mut v_l2641_newLen: f64 = f64::NAN;
            if pb::truth(
                (if (v_l2641_level) > (self.v_maxLevel) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                return f64::NAN;
            }
            v_l2641_newLen = f64::floor(((v_l2641_nPix) / (2.0)));
            v_l2641_indexMid = (((v_l2641_indexStart) + (v_l2641_newLen)) - (1.0));
            let _ = ({
                let buf = self.v_heightMap.clone();
                let key = v_l2641_indexMid;
                let val = ((buf.get(key))
                    + ({
                        let arg_0: f64 = v_l2641_level;
                        self.f_displace(arg_0)
                    }));
                buf.set(key, val)
            });
            let _ = ({
                let arg_0: f64 = v_l2641_indexStart;
                let arg_1: f64 = v_l2641_newLen;
                self.f_interpolate(arg_0, arg_1)
            });
            let _ = ({
                let arg_0: f64 = v_l2641_indexMid;
                let arg_1: f64 = (((1.0) + (v_l2641_nPix)) - (v_l2641_newLen));
                self.f_interpolate(arg_0, arg_1)
            });
            v_l2641_level = ((v_l2641_level) + (1.0));
            let _ = ({
                let arg_0: f64 = v_l2641_indexStart;
                let arg_1: f64 = v_l2641_newLen;
                let arg_2: f64 = v_l2641_level;
                self.f_subdivide(arg_0, arg_1, arg_2)
            });
            let _ = ({
                let arg_0: f64 = v_l2641_indexMid;
                let arg_1: f64 = (((1.0) + (v_l2641_nPix)) - (v_l2641_newLen));
                let arg_2: f64 = v_l2641_level;
                self.f_subdivide(arg_0, arg_1, arg_2)
            });
            f64::NAN
        })();
        self.depth -= 1;
        value
    }
    fn f_triggerNewMap(&mut self) -> f64 {
        self.v_mapTimer = self.v_mapLifetime;
        f64::NAN
    }
}
