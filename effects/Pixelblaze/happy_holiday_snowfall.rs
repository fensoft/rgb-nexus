// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/BGPnrRtNqzLT7d6Aw
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 9e03f088e579f051c0f8f90461fc663e5481cd6cae628070226c6a407290580a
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
    id: "pixelblaze:9e03f088e579f051c0f8f90461fc663e5481cd6cae628070226c6a407290580a",
    name: "Happy Holiday Snowfall",
    source: "Pixelblaze",
    sha256: Some("9e03f088e579f051c0f8f90461fc663e5481cd6cae628070226c6a407290580a"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Snow Speed", "number", 0, 100, 50),
        Parameter::new("pb1", "Fall Rate", "number", 0, 100, 50),
        Parameter::new("pb2", "Scroll Speed", "number", 0, 100, 50),
        Parameter::new("pb3", "Max Flake Weight", "number", 0, 100, 50),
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
    v_baseScrollStepMs: f64,
    v_charSpacing: f64,
    v_charWidth: f64,
    v_fallRateMult: f64,
    v_flakeActive: Buffer,
    v_flakeInterval: Buffer,
    v_flakeTimer: Buffer,
    v_flakeW: Buffer,
    v_flakeX: Buffer,
    v_flakeY: Buffer,
    v_fontCols: Buffer,
    v_fullPixelThreshold: f64,
    v_height: f64,
    v_maxFlakeWeight: f64,
    v_maxFlakes: f64,
    v_maxScrollRepeats: f64,
    v_msg: Buffer,
    v_msgPixelWidth: f64,
    v_nextSpawnMs: f64,
    v_scrollRepeats: f64,
    v_scrollSpeedMult: f64,
    v_scrollTimer: f64,
    v_scrollX: f64,
    v_simState: f64,
    v_snowSpeedMult: f64,
    v_snowWeight: Buffer,
    v_spawnTimer: f64,
    v_stateScrolling: f64,
    v_stateSnowing: f64,
    v_textProgress: f64,
    v_width: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_baseScrollStepMs = f64::NAN;
        self.v_charSpacing = f64::NAN;
        self.v_charWidth = f64::NAN;
        self.v_fallRateMult = f64::NAN;
        self.v_fullPixelThreshold = f64::NAN;
        self.v_height = f64::NAN;
        self.v_maxFlakeWeight = f64::NAN;
        self.v_maxFlakes = f64::NAN;
        self.v_maxScrollRepeats = f64::NAN;
        self.v_msgPixelWidth = f64::NAN;
        self.v_nextSpawnMs = f64::NAN;
        self.v_scrollRepeats = f64::NAN;
        self.v_scrollSpeedMult = f64::NAN;
        self.v_scrollTimer = f64::NAN;
        self.v_scrollX = f64::NAN;
        self.v_simState = f64::NAN;
        self.v_snowSpeedMult = f64::NAN;
        self.v_spawnTimer = f64::NAN;
        self.v_stateScrolling = f64::NAN;
        self.v_stateSnowing = f64::NAN;
        self.v_textProgress = f64::NAN;
        self.v_width = f64::NAN;
        self.v_msg = Buffer::from_vec(vec![
            72.0, 97.0, 112.0, 112.0, 121.0, 32.0, 72.0, 111.0, 108.0, 105.0, 100.0, 97.0, 121.0,
            115.0, 32.0, 102.0, 114.0, 111.0, 109.0, 32.0, 80.0, 105.0, 120.0, 101.0, 108.0, 98.0,
            108.0, 97.0, 122.0, 101.0,
        ]);
        self.v_width = f64::trunc(f64::sqrt(132.0));
        self.v_height = f64::trunc(((132.0) / (self.v_width)));
        self.v_snowWeight = Buffer::zeros(((self.v_width) * (self.v_height)));
        self.v_maxFlakeWeight = 16.0;
        self.v_fullPixelThreshold = 256.0;
        self.v_maxFlakes = max(10.0, f64::trunc(((self.v_width) * (1.25))));
        self.v_flakeX = Buffer::zeros(self.v_maxFlakes);
        self.v_flakeY = Buffer::zeros(self.v_maxFlakes);
        self.v_flakeW = Buffer::zeros(self.v_maxFlakes);
        self.v_flakeTimer = Buffer::zeros(self.v_maxFlakes);
        self.v_flakeInterval = Buffer::zeros(self.v_maxFlakes);
        self.v_flakeActive = Buffer::zeros(self.v_maxFlakes);
        self.v_stateSnowing = 0.0;
        self.v_stateScrolling = 1.0;
        self.v_simState = self.v_stateSnowing;
        self.v_spawnTimer = 0.0;
        self.v_nextSpawnMs = 70.0;
        self.v_snowSpeedMult = 1.0;
        self.v_fallRateMult = 1.0;
        self.v_scrollX = 0.0;
        self.v_scrollTimer = 0.0;
        self.v_baseScrollStepMs = 55.0;
        self.v_scrollSpeedMult = 1.0;
        self.v_textProgress = 0.0;
        self.v_scrollRepeats = 0.0;
        self.v_maxScrollRepeats = 3.0;
        self.v_fontCols = Buffer::from_vec(vec![
            0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 95.0, 0.0, 0.0, 0.0, 7.0, 0.0, 7.0, 0.0, 20.0,
            127.0, 20.0, 127.0, 20.0, 36.0, 42.0, 127.0, 42.0, 18.0, 35.0, 19.0, 8.0, 100.0, 98.0,
            54.0, 73.0, 85.0, 34.0, 80.0, 0.0, 5.0, 3.0, 0.0, 0.0, 0.0, 28.0, 34.0, 65.0, 0.0, 0.0,
            65.0, 34.0, 28.0, 0.0, 20.0, 8.0, 62.0, 8.0, 20.0, 8.0, 8.0, 62.0, 8.0, 8.0, 0.0, 80.0,
            48.0, 0.0, 0.0, 8.0, 8.0, 8.0, 8.0, 8.0, 0.0, 96.0, 96.0, 0.0, 0.0, 32.0, 16.0, 8.0,
            4.0, 2.0, 62.0, 81.0, 73.0, 69.0, 62.0, 0.0, 66.0, 127.0, 64.0, 0.0, 66.0, 97.0, 81.0,
            73.0, 70.0, 33.0, 65.0, 69.0, 75.0, 49.0, 24.0, 20.0, 18.0, 127.0, 16.0, 39.0, 69.0,
            69.0, 69.0, 57.0, 60.0, 74.0, 73.0, 73.0, 48.0, 1.0, 113.0, 9.0, 5.0, 3.0, 54.0, 73.0,
            73.0, 73.0, 54.0, 6.0, 73.0, 73.0, 41.0, 30.0, 0.0, 54.0, 54.0, 0.0, 0.0, 0.0, 86.0,
            54.0, 0.0, 0.0, 8.0, 20.0, 34.0, 65.0, 0.0, 20.0, 20.0, 20.0, 20.0, 20.0, 0.0, 65.0,
            34.0, 20.0, 8.0, 2.0, 1.0, 81.0, 9.0, 6.0, 50.0, 73.0, 121.0, 65.0, 62.0, 126.0, 17.0,
            17.0, 17.0, 126.0, 127.0, 73.0, 73.0, 73.0, 54.0, 62.0, 65.0, 65.0, 65.0, 34.0, 127.0,
            65.0, 65.0, 34.0, 28.0, 127.0, 73.0, 73.0, 73.0, 65.0, 127.0, 9.0, 9.0, 9.0, 1.0, 62.0,
            65.0, 73.0, 73.0, 122.0, 127.0, 8.0, 8.0, 8.0, 127.0, 0.0, 65.0, 127.0, 65.0, 0.0,
            32.0, 64.0, 65.0, 63.0, 1.0, 127.0, 8.0, 20.0, 34.0, 65.0, 127.0, 64.0, 64.0, 64.0,
            64.0, 127.0, 2.0, 12.0, 2.0, 127.0, 127.0, 4.0, 8.0, 16.0, 127.0, 62.0, 65.0, 65.0,
            65.0, 62.0, 127.0, 9.0, 9.0, 9.0, 6.0, 62.0, 65.0, 81.0, 33.0, 94.0, 127.0, 9.0, 25.0,
            41.0, 70.0, 70.0, 73.0, 73.0, 73.0, 49.0, 1.0, 1.0, 127.0, 1.0, 1.0, 63.0, 64.0, 64.0,
            64.0, 63.0, 31.0, 32.0, 64.0, 32.0, 31.0, 63.0, 64.0, 56.0, 64.0, 63.0, 99.0, 20.0,
            8.0, 20.0, 99.0, 7.0, 8.0, 112.0, 8.0, 7.0, 97.0, 81.0, 73.0, 69.0, 67.0, 0.0, 127.0,
            65.0, 65.0, 0.0, 2.0, 4.0, 8.0, 16.0, 32.0, 0.0, 65.0, 65.0, 127.0, 0.0, 4.0, 2.0, 1.0,
            2.0, 4.0, 64.0, 64.0, 64.0, 64.0, 64.0, 0.0, 1.0, 2.0, 4.0, 0.0, 32.0, 84.0, 84.0,
            84.0, 120.0, 127.0, 72.0, 68.0, 68.0, 56.0, 56.0, 68.0, 68.0, 68.0, 32.0, 56.0, 68.0,
            68.0, 72.0, 127.0, 56.0, 84.0, 84.0, 84.0, 24.0, 8.0, 126.0, 9.0, 1.0, 2.0, 12.0, 82.0,
            82.0, 82.0, 62.0, 127.0, 8.0, 4.0, 4.0, 120.0, 0.0, 68.0, 125.0, 64.0, 0.0, 32.0, 64.0,
            68.0, 61.0, 0.0, 127.0, 16.0, 40.0, 68.0, 0.0, 0.0, 65.0, 127.0, 64.0, 0.0, 124.0, 4.0,
            24.0, 4.0, 120.0, 124.0, 8.0, 4.0, 4.0, 120.0, 56.0, 68.0, 68.0, 68.0, 56.0, 124.0,
            20.0, 20.0, 20.0, 8.0, 8.0, 20.0, 20.0, 24.0, 124.0, 124.0, 8.0, 4.0, 4.0, 8.0, 72.0,
            84.0, 84.0, 84.0, 32.0, 4.0, 63.0, 68.0, 64.0, 32.0, 60.0, 64.0, 64.0, 32.0, 124.0,
            28.0, 32.0, 64.0, 32.0, 28.0, 60.0, 64.0, 48.0, 64.0, 60.0, 68.0, 40.0, 16.0, 40.0,
            68.0, 12.0, 80.0, 80.0, 80.0, 60.0, 68.0, 100.0, 84.0, 76.0, 68.0, 0.0, 8.0, 54.0,
            65.0, 0.0, 0.0, 0.0, 127.0, 0.0, 0.0, 0.0, 65.0, 54.0, 8.0, 0.0, 16.0, 8.0, 8.0, 16.0,
            8.0,
        ]);
        self.v_charWidth = 5.0;
        self.v_charSpacing = 2.0;
        self.v_msgPixelWidth =
            (((self.v_msg.clone()).length()) * ((self.v_charWidth) + (self.v_charSpacing)));
        let _ = self.f_clearSimulation();
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSnowSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderFallRate(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderScrollSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderMaxFlakeWeight(arg_0)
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
            let arg_2: f64 = y;
            self.f_render2D(arg_0, arg_1, arg_2)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l9364_delta: f64) -> f64 {
        let mut v_l9364_totalTravel: f64 = f64::NAN;
        if pb::truth(
            (if (self.v_simState) == (self.v_stateSnowing) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let arg_0: f64 = ((v_l9364_delta) * (self.v_snowSpeedMult));
                self.f_updateSnow(arg_0)
            });
        } else {
            self.v_scrollTimer =
                ((self.v_scrollTimer) + ((v_l9364_delta) * (self.v_scrollSpeedMult)));
            if pb::truth(
                (if (self.v_scrollTimer) >= (self.v_baseScrollStepMs) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                self.v_scrollTimer = ((self.v_scrollTimer) % (self.v_baseScrollStepMs));
                let _ = ({
                    let old = self.v_scrollX;
                    self.v_scrollX -= 1.0;
                    old
                });
                v_l9364_totalTravel = ((self.v_width) + (self.v_msgPixelWidth));
                self.v_textProgress = pb::clamp(
                    (((self.v_width) - (self.v_scrollX)) / (v_l9364_totalTravel)),
                    0.0,
                    1.0,
                );
                if pb::truth(
                    (if (self.v_scrollX) < (-(self.v_msgPixelWidth)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let old = self.v_scrollRepeats;
                        self.v_scrollRepeats += 1.0;
                        old
                    });
                    if pb::truth(
                        (if (self.v_scrollRepeats) >= (self.v_maxScrollRepeats) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        let _ = self.f_clearSimulation();
                    } else {
                        self.v_scrollX = self.v_width;
                        self.v_textProgress = 0.0;
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_clearSimulation(&mut self) -> f64 {
        let mut v_l6204_f: f64 = f64::NAN;
        let mut v_l6204_i: f64 = f64::NAN;
        v_l6204_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l6204_i;
                        v_l6204_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l6204_i) < ((self.v_snowWeight.clone()).length()) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_snowWeight.clone();
                    let key = v_l6204_i;
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        v_l6204_f = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l6204_f;
                        v_l6204_f += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l6204_f) < (self.v_maxFlakes) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_flakeActive.clone();
                    let key = v_l6204_f;
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
        self.v_simState = self.v_stateSnowing;
        self.v_spawnTimer = 0.0;
        self.v_nextSpawnMs = ((30.0) + (self.pb.random(90.0)));
        self.v_scrollRepeats = 0.0;
        f64::NAN
    }
    fn f_getBannerBit(&mut self, mut v_l8204_px: f64, mut v_l8204_py: f64) -> f64 {
        let mut v_l8204_asciiCode: f64 = f64::NAN;
        let mut v_l8204_bandHeight: f64 = f64::NAN;
        let mut v_l8204_bottomBound: f64 = f64::NAN;
        let mut v_l8204_charSlot: f64 = f64::NAN;
        let mut v_l8204_colInChar: f64 = f64::NAN;
        let mut v_l8204_colMask: f64 = f64::NAN;
        let mut v_l8204_fontY: f64 = f64::NAN;
        let mut v_l8204_glyphIdx: f64 = f64::NAN;
        let mut v_l8204_msgX: f64 = f64::NAN;
        let mut v_l8204_stride: f64 = f64::NAN;
        let mut v_l8204_topBound: f64 = f64::NAN;
        v_l8204_topBound = f64::floor(((self.v_height) / (6.0)));
        v_l8204_bottomBound = ((self.v_height) - (v_l8204_topBound));
        if pb::truth(
            ({
                let __lhs = (if (v_l8204_py) < (v_l8204_topBound) {
                    1.0
                } else {
                    0.0
                });
                if !pb::truth(__lhs) {
                    (if (v_l8204_py) >= (v_l8204_bottomBound) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            return 0.0;
        }
        v_l8204_bandHeight = ((v_l8204_bottomBound) - (v_l8204_topBound));
        v_l8204_fontY =
            f64::floor(((((v_l8204_py) - (v_l8204_topBound)) / (v_l8204_bandHeight)) * (7.0)));
        if pb::truth(
            ({
                let __lhs = (if (v_l8204_fontY) < (0.0) { 1.0 } else { 0.0 });
                if !pb::truth(__lhs) {
                    (if (v_l8204_fontY) >= (7.0) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            }),
        ) {
            return 0.0;
        }
        v_l8204_msgX = ((v_l8204_px) - (self.v_scrollX));
        if pb::truth(
            ({
                let __lhs = (if (v_l8204_msgX) < (0.0) { 1.0 } else { 0.0 });
                if !pb::truth(__lhs) {
                    (if (v_l8204_msgX) >= (self.v_msgPixelWidth) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            return 0.0;
        }
        v_l8204_stride = ((self.v_charWidth) + (self.v_charSpacing));
        v_l8204_charSlot = f64::trunc(((v_l8204_msgX) / (v_l8204_stride)));
        v_l8204_colInChar = ((v_l8204_msgX) % (v_l8204_stride));
        if pb::truth(
            (if (v_l8204_colInChar) >= (self.v_charWidth) {
                1.0
            } else {
                0.0
            }),
        ) {
            return 0.0;
        }
        v_l8204_asciiCode = (self.v_msg.clone()).get(v_l8204_charSlot);
        v_l8204_glyphIdx = (if pb::truth(
            ({
                let __lhs = (if (v_l8204_asciiCode) >= (32.0) {
                    1.0
                } else {
                    0.0
                });
                if pb::truth(__lhs) {
                    (if (v_l8204_asciiCode) <= (126.0) {
                        1.0
                    } else {
                        0.0
                    })
                } else {
                    __lhs
                }
            }),
        ) {
            ((v_l8204_asciiCode) - (32.0))
        } else {
            0.0
        });
        v_l8204_colMask = (self.v_fontCols.clone())
            .get((((v_l8204_glyphIdx) * (self.v_charWidth)) + (v_l8204_colInChar)));
        return f64::from(
            pb::int(f64::from(
                pb::int(v_l8204_colMask).wrapping_shr(pb::int(v_l8204_fontY) as u32),
            )) & pb::int(1.0),
        );
        f64::NAN
    }
    fn f_isBannerOutline(&mut self, mut v_l9107_px: f64, mut v_l9107_py: f64) -> f64 {
        let mut v_l9107_dx: f64 = f64::NAN;
        let mut v_l9107_dy: f64 = f64::NAN;
        v_l9107_dy = (-(1.0));
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l9107_dy;
                        v_l9107_dy += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l9107_dy) <= (1.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                v_l9107_dx = (-(1.0));
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l9107_dx;
                                v_l9107_dx += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth((if (v_l9107_dx) <= (1.0) { 1.0 } else { 0.0 })) {
                            break;
                        }
                        if pb::truth(
                            ({
                                let __lhs = (if (v_l9107_dx) == (0.0) { 1.0 } else { 0.0 });
                                if pb::truth(__lhs) {
                                    (if (v_l9107_dy) == (0.0) { 1.0 } else { 0.0 })
                                } else {
                                    __lhs
                                }
                            }),
                        ) {
                            continue;
                        }
                        if pb::truth(
                            ({
                                let arg_0: f64 = ((v_l9107_px) + (v_l9107_dx));
                                let arg_1: f64 = ((v_l9107_py) + (v_l9107_dy));
                                self.f_getBannerBit(arg_0, arg_1)
                            }),
                        ) {
                            return 1.0;
                        }
                    }
                }
            }
        }
        return 0.0;
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l9959_index: f64,
        mut v_l9959_x: f64,
        mut v_l9959_y: f64,
    ) -> f64 {
        let mut v_l9959_brightness: f64 = f64::NAN;
        let mut v_l9959_f: f64 = f64::NAN;
        let mut v_l9959_hue: f64 = f64::NAN;
        let mut v_l9959_normW: f64 = f64::NAN;
        let mut v_l9959_px: f64 = f64::NAN;
        let mut v_l9959_py: f64 = f64::NAN;
        let mut v_l9959_w: f64 = f64::NAN;
        v_l9959_px = pb::clamp(
            pb::round(((v_l9959_x) * ((self.v_width) - (1.0)))),
            0.0,
            ((self.v_width) - (1.0)),
        );
        v_l9959_py = pb::clamp(
            pb::round(((v_l9959_y) * ((self.v_height) - (1.0)))),
            0.0,
            ((self.v_height) - (1.0)),
        );
        if pb::truth(
            (if (self.v_simState) == (self.v_stateScrolling) {
                1.0
            } else {
                0.0
            }),
        ) {
            if pb::truth(
                ({
                    let arg_0: f64 = v_l9959_px;
                    let arg_1: f64 = v_l9959_py;
                    self.f_getBannerBit(arg_0, arg_1)
                }),
            ) {
                v_l9959_hue = (((1.0) - (self.v_textProgress)) * (0.333));
                let _ = ({
                    self.pb.hsv(v_l9959_hue, 1.0, 1.0);
                    f64::NAN
                });
                return f64::NAN;
            }
            if pb::truth(
                ({
                    let arg_0: f64 = v_l9959_px;
                    let arg_1: f64 = v_l9959_py;
                    self.f_isBannerOutline(arg_0, arg_1)
                }),
            ) {
                let _ = ({
                    self.pb.rgb(0.0, 0.0, 0.0);
                    f64::NAN
                });
                return f64::NAN;
            }
        }
        v_l9959_w =
            (self.v_snowWeight.clone()).get((((v_l9959_py) * (self.v_width)) + (v_l9959_px)));
        if pb::truth(
            (if (self.v_simState) == (self.v_stateSnowing) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l9959_f = 0.0;
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !initial {
                        let _ = ({
                            let old = v_l9959_f;
                            v_l9959_f += 1.0;
                            old
                        });
                    }
                    initial = false;
                    if !pb::truth(
                        (if (v_l9959_f) < (self.v_maxFlakes) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        break;
                    }
                    if pb::truth(
                        ({
                            let __lhs = ({
                                let __lhs = (self.v_flakeActive.clone()).get(v_l9959_f);
                                if pb::truth(__lhs) {
                                    (if ((self.v_flakeX.clone()).get(v_l9959_f)) == (v_l9959_px) {
                                        1.0
                                    } else {
                                        0.0
                                    })
                                } else {
                                    __lhs
                                }
                            });
                            if pb::truth(__lhs) {
                                (if ((self.v_flakeY.clone()).get(v_l9959_f)) == (v_l9959_py) {
                                    1.0
                                } else {
                                    0.0
                                })
                            } else {
                                __lhs
                            }
                        }),
                    ) {
                        v_l9959_w = ((v_l9959_w) + ((self.v_flakeW.clone()).get(v_l9959_f)));
                    }
                }
            }
        }
        if pb::truth((if (v_l9959_w) <= (0.0) { 1.0 } else { 0.0 })) {
            let _ = ({
                self.pb.rgb(0.0, 0.0, 0.0);
                f64::NAN
            });
        } else {
            v_l9959_normW = pb::clamp(((v_l9959_w) / (self.v_fullPixelThreshold)), 0.0, 1.0);
            v_l9959_brightness = ((0.04) + ((0.96) * (v_l9959_normW)));
            let _ = ({
                self.pb.hsv(0.58, 0.12, v_l9959_brightness);
                f64::NAN
            });
        }
        f64::NAN
    }
    fn f_sliderFallRate(&mut self, mut v_l1755_v: f64) -> f64 {
        self.v_fallRateMult = ((0.5) + ((v_l1755_v) * (1.0)));
        f64::NAN
    }
    fn f_sliderMaxFlakeWeight(&mut self, mut v_l1889_v: f64) -> f64 {
        self.v_maxFlakeWeight = pb::round(((4.0) + ((v_l1889_v) * (28.0))));
        f64::NAN
    }
    fn f_sliderScrollSpeed(&mut self, mut v_l1818_v: f64) -> f64 {
        self.v_scrollSpeedMult = ((0.25) + ((v_l1818_v) * (2.75)));
        f64::NAN
    }
    fn f_sliderSnowSpeed(&mut self, mut v_l1688_v: f64) -> f64 {
        self.v_snowSpeedMult = ((0.25) + ((v_l1688_v) * (2.75)));
        f64::NAN
    }
    fn f_spawnFlake(&mut self) -> f64 {
        let mut v_l6471_col: f64 = f64::NAN;
        let mut v_l6471_f: f64 = f64::NAN;
        let mut v_l6471_w: f64 = f64::NAN;
        v_l6471_f = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l6471_f;
                        v_l6471_f += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l6471_f) < (self.v_maxFlakes) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if !pb::truth((self.v_flakeActive.clone()).get(v_l6471_f)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    v_l6471_col = f64::floor(
                        ({
                            let (__arg0,) = (self.v_width,);
                            self.pb.random(__arg0)
                        }),
                    );
                    if pb::truth(
                        (if ((self.v_snowWeight.clone()).get(v_l6471_col))
                            <= (self.v_fullPixelThreshold)
                        {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        v_l6471_w = ((1.0)
                            + (f64::floor(
                                ({
                                    let (__arg0,) = (self.v_maxFlakeWeight,);
                                    self.pb.random(__arg0)
                                }),
                            )));
                        let _ = ({
                            let buf = self.v_flakeX.clone();
                            let key = v_l6471_f;
                            let val = v_l6471_col;
                            buf.set(key, val)
                        });
                        let _ = ({
                            let buf = self.v_flakeY.clone();
                            let key = v_l6471_f;
                            let val = 0.0;
                            buf.set(key, val)
                        });
                        let _ = ({
                            let buf = self.v_flakeW.clone();
                            let key = v_l6471_f;
                            let val = v_l6471_w;
                            buf.set(key, val)
                        });
                        let _ = ({
                            let buf = self.v_flakeTimer.clone();
                            let key = v_l6471_f;
                            let val = 0.0;
                            buf.set(key, val)
                        });
                        let _ = ({
                            let buf = self.v_flakeInterval.clone();
                            let key = v_l6471_f;
                            let val = pb::clamp(
                                (((85.0) - ((v_l6471_w) * (1.4))) + (self.pb.random(35.0))),
                                25.0,
                                115.0,
                            );
                            buf.set(key, val)
                        });
                        let _ = ({
                            let buf = self.v_flakeActive.clone();
                            let key = v_l6471_f;
                            let val = 1.0;
                            buf.set(key, val)
                        });
                    }
                    return f64::NAN;
                }
            }
        }
        f64::NAN
    }
    fn f_updateSnow(&mut self, mut v_l6926_scaledSnowDelta: f64) -> f64 {
        let mut v_l6926_cx: f64 = f64::NAN;
        let mut v_l6926_cy: f64 = f64::NAN;
        let mut v_l6926_f: f64 = f64::NAN;
        let mut v_l6926_fallDelta: f64 = f64::NAN;
        let mut v_l6926_hitBottom: f64 = f64::NAN;
        let mut v_l6926_hitPackedSnow: f64 = f64::NAN;
        let mut v_l6926_idx: f64 = f64::NAN;
        let mut v_l6926_nextY: f64 = f64::NAN;
        v_l6926_fallDelta = ((v_l6926_scaledSnowDelta) * (self.v_fallRateMult));
        v_l6926_f = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l6926_f;
                        v_l6926_f += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l6926_f) < (self.v_maxFlakes) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if !pb::truth((self.v_flakeActive.clone()).get(v_l6926_f)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    continue;
                }
                let _ = ({
                    let buf = self.v_flakeTimer.clone();
                    let key = v_l6926_f;
                    let val = ((buf.get(key)) + (v_l6926_fallDelta));
                    buf.set(key, val)
                });
                if pb::truth(
                    (if ((self.v_flakeTimer.clone()).get(v_l6926_f))
                        < ((self.v_flakeInterval.clone()).get(v_l6926_f))
                    {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    continue;
                }
                let _ = ({
                    let buf = self.v_flakeTimer.clone();
                    let key = v_l6926_f;
                    let val = ((buf.get(key)) % ((self.v_flakeInterval.clone()).get(v_l6926_f)));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_flakeInterval.clone();
                    let key = v_l6926_f;
                    let val = pb::clamp(
                        (((self.v_flakeInterval.clone()).get(v_l6926_f))
                            + ((self.pb.random(20.0)) - (10.0))),
                        25.0,
                        120.0,
                    );
                    buf.set(key, val)
                });
                v_l6926_cx = (self.v_flakeX.clone()).get(v_l6926_f);
                v_l6926_cy = (self.v_flakeY.clone()).get(v_l6926_f);
                v_l6926_nextY = ((v_l6926_cy) + (1.0));
                v_l6926_hitBottom = (if (v_l6926_nextY) >= (self.v_height) {
                    1.0
                } else {
                    0.0
                });
                v_l6926_hitPackedSnow = ({
                    let __lhs = (if !pb::truth(v_l6926_hitBottom) {
                        1.0
                    } else {
                        0.0
                    });
                    if pb::truth(__lhs) {
                        (if ((self.v_snowWeight.clone())
                            .get((((v_l6926_nextY) * (self.v_width)) + (v_l6926_cx))))
                            > (self.v_fullPixelThreshold)
                        {
                            1.0
                        } else {
                            0.0
                        })
                    } else {
                        __lhs
                    }
                });
                if pb::truth(
                    ({
                        let __lhs = v_l6926_hitBottom;
                        if !pb::truth(__lhs) {
                            v_l6926_hitPackedSnow
                        } else {
                            __lhs
                        }
                    }),
                ) {
                    v_l6926_idx = (((v_l6926_cy) * (self.v_width)) + (v_l6926_cx));
                    let _ = ({
                        let buf = self.v_snowWeight.clone();
                        let key = v_l6926_idx;
                        let val = ((buf.get(key)) + ((self.v_flakeW.clone()).get(v_l6926_f)));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_flakeActive.clone();
                        let key = v_l6926_f;
                        let val = 0.0;
                        buf.set(key, val)
                    });
                    if pb::truth(
                        ({
                            let __lhs = (if (v_l6926_cy) == (0.0) { 1.0 } else { 0.0 });
                            if pb::truth(__lhs) {
                                (if ((self.v_snowWeight.clone()).get(v_l6926_idx))
                                    > (self.v_fullPixelThreshold)
                                {
                                    1.0
                                } else {
                                    0.0
                                })
                            } else {
                                __lhs
                            }
                        }),
                    ) {
                        self.v_simState = self.v_stateScrolling;
                        self.v_scrollX = self.v_width;
                        self.v_scrollTimer = 0.0;
                        self.v_textProgress = 0.0;
                        self.v_scrollRepeats = 0.0;
                        return f64::NAN;
                    }
                } else {
                    let _ = ({
                        let buf = self.v_flakeY.clone();
                        let key = v_l6926_f;
                        let val = v_l6926_nextY;
                        buf.set(key, val)
                    });
                }
            }
        }
        self.v_spawnTimer = ((self.v_spawnTimer) + (v_l6926_scaledSnowDelta));
        if pb::truth(
            (if (self.v_spawnTimer) >= (self.v_nextSpawnMs) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_spawnTimer = 0.0;
            self.v_nextSpawnMs = ((15.0) + (self.pb.random(125.0)));
            let _ = self.f_spawnFlake();
        }
        f64::NAN
    }
}
