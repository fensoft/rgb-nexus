// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/hRKrNtdnFHfEpLAyp
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Pattern author: Scott Balay
// Source SHA-256: 019b0f0e6adfaf12173ac76d283d619a1b791d7907e80020b1cf6b64451d6c6d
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
    id: "pixelblaze:019b0f0e6adfaf12173ac76d283d619a1b791d7907e80020b1cf6b64451d6c6d",
    name: "Pew-Pew-Pew!",
    source: "Pixelblaze",
    sha256: Some("019b0f0e6adfaf12173ac76d283d619a1b791d7907e80020b1cf6b64451d6c6d"),
    audio: false,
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
    v_ambientB: f64,
    v_ambientG: f64,
    v_ambientR: f64,
    v_arr: Buffer,
    v_currentLaserPosition: f64,
    v_fadeFactor: f64,
    v_i: f64,
    v_index: f64,
    v_isForwardDirection: f64,
    v_laserCount: f64,
    v_laserIndex: f64,
    v_laserPositions: Buffer,
    v_laserRGBs: Buffer,
    v_laserVelocities: Buffer,
    v_nextLaserPosition: f64,
    v_numPaletteRGBs: f64,
    v_paletteRGBs: Buffer,
    v_pixelIndex: f64,
    v_pixelRGBs: Buffer,
    v_speedFactor: f64,
    v_useBlueLightning: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_ambientB = f64::NAN;
        self.v_ambientG = f64::NAN;
        self.v_ambientR = f64::NAN;
        self.v_currentLaserPosition = f64::NAN;
        self.v_fadeFactor = f64::NAN;
        self.v_i = f64::NAN;
        self.v_index = f64::NAN;
        self.v_isForwardDirection = f64::NAN;
        self.v_laserCount = f64::NAN;
        self.v_laserIndex = f64::NAN;
        self.v_nextLaserPosition = f64::NAN;
        self.v_numPaletteRGBs = f64::NAN;
        self.v_pixelIndex = f64::NAN;
        self.v_speedFactor = f64::NAN;
        self.v_useBlueLightning = f64::NAN;
        self.v_isForwardDirection = 1.0;
        self.v_laserCount = 10.0;
        self.v_fadeFactor = 0.8;
        self.v_speedFactor = 0.01;
        self.v_useBlueLightning = 1.0;
        self.v_numPaletteRGBs = 5.0;
        self.v_paletteRGBs = Buffer::zeros(self.v_numPaletteRGBs);
        let _ = ({
            let buf = self.v_paletteRGBs.clone();
            let key = 0.0;
            let val = self.f_packRGB(255.0, 13.0, 107.0);
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_paletteRGBs.clone();
            let key = 1.0;
            let val = self.f_packRGB(232.0, 12.0, 208.0);
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_paletteRGBs.clone();
            let key = 2.0;
            let val = self.f_packRGB(200.0, 0.0, 255.0);
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_paletteRGBs.clone();
            let key = 3.0;
            let val = self.f_packRGB(124.0, 12.0, 232.0);
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_paletteRGBs.clone();
            let key = 4.0;
            let val = self.f_packRGB(70.0, 13.0, 255.0);
            buf.set(key, val)
        });
        self.v_ambientR = 15.0;
        self.v_ambientG = 0.0;
        self.v_ambientB = 0.0;
        self.v_laserRGBs = ({
            let arg_0: f64 = self.v_laserCount;
            self.f_createArray(arg_0, 1.0, 1.0)
        });
        self.v_laserPositions = ({
            let arg_0: f64 = self.v_laserCount;
            self.f_createArray(arg_0, 2.0, 1.0)
        });
        self.v_laserVelocities = ({
            let arg_0: f64 = self.v_laserCount;
            self.f_createArray(arg_0, 3.0, 1.0)
        });
        self.v_pixelRGBs = ({
            let arg_1: f64 = f64::NAN;
            let arg_2: f64 = f64::NAN;
            self.f_createArray(132.0, arg_1, arg_2)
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
    fn f__getFirstComponent(&mut self, mut v_l3920_value: f64) -> f64 {
        return f64::from(
            pb::int(f64::from(
                pb::int(v_l3920_value).wrapping_shr(pb::int(8.0) as u32),
            )) & pb::int(255.0),
        );
        f64::NAN
    }
    fn f__getSecondComponent(&mut self, mut v_l3994_value: f64) -> f64 {
        return f64::from(pb::int(v_l3994_value) & pb::int(255.0));
        f64::NAN
    }
    fn f__getThirdComponent(&mut self, mut v_l4064_value: f64) -> f64 {
        return f64::from(
            pb::int(f64::from(
                pb::int(v_l4064_value).wrapping_shl(pb::int(8.0) as u32),
            )) & pb::int(255.0),
        );
        f64::NAN
    }
    fn f__packColor(&mut self, mut v_l3860_a: f64, mut v_l3860_b: f64, mut v_l3860_c: f64) -> f64 {
        return (((f64::from(pb::int(v_l3860_a).wrapping_shl(pb::int(8.0) as u32))) + (v_l3860_b))
            + (f64::from(pb::int(v_l3860_c).wrapping_shr(pb::int(8.0) as u32))));
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l1285_delta: f64) -> f64 {
        let _ = ({
            self.v_pixelIndex = 0.0;
            self.v_pixelIndex
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_pixelIndex;
                        self.v_pixelIndex += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_pixelIndex) < (132.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pixelRGBs.clone();
                    let key = self.v_pixelIndex;
                    let val = ({
                        let arg_0: f64 = f64::floor(
                            (({
                                let arg_0: f64 = (self.v_pixelRGBs.clone()).get(self.v_pixelIndex);
                                self.f_getR(arg_0)
                            }) * (self.v_fadeFactor)),
                        );
                        let arg_1: f64 = f64::floor(
                            (({
                                let arg_0: f64 = (self.v_pixelRGBs.clone()).get(self.v_pixelIndex);
                                self.f_getG(arg_0)
                            }) * (self.v_fadeFactor)),
                        );
                        let arg_2: f64 = f64::floor(
                            (({
                                let arg_0: f64 = (self.v_pixelRGBs.clone()).get(self.v_pixelIndex);
                                self.f_getB(arg_0)
                            }) * (self.v_fadeFactor)),
                        );
                        self.f_packRGB(arg_0, arg_1, arg_2)
                    });
                    buf.set(key, val)
                });
            }
        }
        let _ = ({
            self.v_laserIndex = 0.0;
            self.v_laserIndex
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_laserIndex;
                        self.v_laserIndex += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_laserIndex) < (self.v_laserCount) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_currentLaserPosition =
                    (self.v_laserPositions.clone()).get(self.v_laserIndex);
                self.v_nextLaserPosition = ((self.v_currentLaserPosition)
                    + (((v_l1285_delta) * (self.v_speedFactor))
                        * ((self.v_laserVelocities.clone()).get(self.v_laserIndex))));
                let _ = ({
                    self.v_pixelIndex = f64::floor(self.v_nextLaserPosition);
                    self.v_pixelIndex
                });
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = self.v_pixelIndex;
                                self.v_pixelIndex -= 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (self.v_pixelIndex) >= (self.v_currentLaserPosition) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        if pb::truth(
                            (if (self.v_pixelIndex) < (132.0) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            let _ = ({
                                let buf = self.v_pixelRGBs.clone();
                                let key = self.v_pixelIndex;
                                let val = ({
                                    let arg_0: f64 = min(
                                        255.0,
                                        (({
                                            let arg_0: f64 =
                                                (self.v_pixelRGBs.clone()).get(self.v_pixelIndex);
                                            self.f_getR(arg_0)
                                        }) + ({
                                            let arg_0: f64 =
                                                (self.v_laserRGBs.clone()).get(self.v_laserIndex);
                                            self.f_getR(arg_0)
                                        })),
                                    );
                                    let arg_1: f64 = min(
                                        255.0,
                                        (({
                                            let arg_0: f64 =
                                                (self.v_pixelRGBs.clone()).get(self.v_pixelIndex);
                                            self.f_getG(arg_0)
                                        }) + ({
                                            let arg_0: f64 =
                                                (self.v_laserRGBs.clone()).get(self.v_laserIndex);
                                            self.f_getG(arg_0)
                                        })),
                                    );
                                    let arg_2: f64 = min(
                                        255.0,
                                        (({
                                            let arg_0: f64 =
                                                (self.v_pixelRGBs.clone()).get(self.v_pixelIndex);
                                            self.f_getB(arg_0)
                                        }) + ({
                                            let arg_0: f64 =
                                                (self.v_laserRGBs.clone()).get(self.v_laserIndex);
                                            self.f_getB(arg_0)
                                        })),
                                    );
                                    self.f_packRGB(arg_0, arg_1, arg_2)
                                });
                                buf.set(key, val)
                            });
                        }
                    }
                }
                let _ = ({
                    let buf = self.v_laserPositions.clone();
                    let key = self.v_laserIndex;
                    let val = self.v_nextLaserPosition;
                    buf.set(key, val)
                });
                if pb::truth(
                    (if ((self.v_laserPositions.clone()).get(self.v_laserIndex)) >= (132.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_laserPositions.clone();
                        let key = self.v_laserIndex;
                        let val = 0.0;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_laserVelocities.clone();
                        let key = self.v_laserIndex;
                        let val = self.f_getRandomVelocity();
                        buf.set(key, val)
                    });
                }
            }
        }
        f64::NAN
    }
    fn f_createArray(
        &mut self,
        mut v_l2987_size: f64,
        mut v_l2987_valueOrFn: f64,
        mut v_l2987_isFn: f64,
    ) -> Buffer {
        self.v_arr = Buffer::zeros(v_l2987_size);
        if pb::truth(
            (if !pb::truth(v_l2987_valueOrFn) {
                1.0
            } else {
                0.0
            }),
        ) {
            return self.v_arr.clone();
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
                    (if (self.v_i) < (v_l2987_size) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_arr.clone();
                    let key = self.v_i;
                    let val = (if pb::truth(v_l2987_isFn) {
                        (match (v_l2987_valueOrFn) as usize {
                            1 => {
                                ({
                                    let arg_0: f64 = self.v_i;
                                    self.f_lambda_893(arg_0)
                                })
                            }
                            2 => self.f_lambda_1059(),
                            3 => self.f_lambda_1179(),
                            _ => f64::NAN,
                        })
                    } else {
                        v_l2987_valueOrFn
                    });
                    buf.set(key, val)
                });
            }
        }
        return self.v_arr.clone();
        Default::default()
    }
    fn f_getB(&mut self, mut v_l3420_value: f64) -> f64 {
        return ({
            let arg_0: f64 = v_l3420_value;
            self.f__getThirdComponent(arg_0)
        });
        f64::NAN
    }
    fn f_getG(&mut self, mut v_l3361_value: f64) -> f64 {
        return ({
            let arg_0: f64 = v_l3361_value;
            self.f__getSecondComponent(arg_0)
        });
        f64::NAN
    }
    fn f_getH(&mut self, mut v_l3604_value: f64) -> f64 {
        return ({
            let arg_0: f64 = v_l3604_value;
            self.f__getFirstComponent(arg_0)
        });
        f64::NAN
    }
    fn f_getR(&mut self, mut v_l3303_value: f64) -> f64 {
        return ({
            let arg_0: f64 = v_l3303_value;
            self.f__getFirstComponent(arg_0)
        });
        f64::NAN
    }
    fn f_getRandomVelocity(&mut self) -> f64 {
        return ((self.pb.random(4.0)) + (3.0));
        f64::NAN
    }
    fn f_getS(&mut self, mut v_l3662_value: f64) -> f64 {
        return ({
            let arg_0: f64 = v_l3662_value;
            self.f__getSecondComponent(arg_0)
        });
        f64::NAN
    }
    fn f_getV(&mut self, mut v_l3721_value: f64) -> f64 {
        return ({
            let arg_0: f64 = v_l3721_value;
            self.f__getThirdComponent(arg_0)
        });
        f64::NAN
    }
    fn f_lambda_1059(&mut self) -> f64 {
        return self.pb.random(132.0);
        f64::NAN
    }
    fn f_lambda_1179(&mut self) -> f64 {
        return self.f_getRandomVelocity();
        f64::NAN
    }
    fn f_lambda_893(&mut self, mut v_l893_i: f64) -> f64 {
        return (self.v_paletteRGBs.clone()).get(((v_l893_i) % (self.v_numPaletteRGBs)));
        f64::NAN
    }
    fn f_packHSV(&mut self, mut v_l3547_h: f64, mut v_l3547_s: f64, mut v_l3547_v: f64) -> f64 {
        return ({
            let arg_0: f64 = v_l3547_h;
            let arg_1: f64 = v_l3547_s;
            let arg_2: f64 = v_l3547_v;
            self.f__packColor(arg_0, arg_1, arg_2)
        });
        f64::NAN
    }
    fn f_packRGB(&mut self, mut v_l3246_r: f64, mut v_l3246_g: f64, mut v_l3246_b: f64) -> f64 {
        return ({
            let arg_0: f64 = v_l3246_r;
            let arg_1: f64 = v_l3246_g;
            let arg_2: f64 = v_l3246_b;
            self.f__packColor(arg_0, arg_1, arg_2)
        });
        f64::NAN
    }
    fn f_render(&mut self, mut v_l2628_rawIndex: f64) -> f64 {
        self.v_index = (if pb::truth(self.v_isForwardDirection) {
            v_l2628_rawIndex
        } else {
            (((132.0) - (v_l2628_rawIndex)) - (1.0))
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                pb::clamp(
                    ((({
                        let arg_0: f64 = (self.v_pixelRGBs.clone()).get(self.v_index);
                        self.f_getR(arg_0)
                    }) + (self.v_ambientR))
                        / (255.0)),
                    0.0,
                    1.0,
                ),
                pb::clamp(
                    ((({
                        let arg_0: f64 = (self.v_pixelRGBs.clone()).get(self.v_index);
                        self.f_getG(arg_0)
                    }) + (self.v_ambientG))
                        / (255.0)),
                    0.0,
                    1.0,
                ),
                pb::clamp(
                    ((({
                        let arg_0: f64 = (self.v_pixelRGBs.clone()).get(
                            (if pb::truth(self.v_useBlueLightning) {
                                0.0
                            } else {
                                self.v_index
                            }),
                        );
                        self.f_getB(arg_0)
                    }) + (self.v_ambientB))
                        / (255.0)),
                    0.0,
                    1.0,
                ),
            );
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
