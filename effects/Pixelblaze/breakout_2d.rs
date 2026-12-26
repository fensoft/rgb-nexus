// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/92wsuZDBB8juyRDFZ
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 80b8411db845e7a3b8b4850f7523494f507d6d3b6a6ab04363ef84bac2da8b1c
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
    id: "pixelblaze:80b8411db845e7a3b8b4850f7523494f507d6d3b6a6ab04363ef84bac2da8b1c",
    name: "Breakout 2D",
    source: "Pixelblaze",
    sha256: Some("087146a35c7e8e9fe9770ded967f6f1fdff56f892b12c4e6a9e3a967510ab4b3"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Paddle", "number", 0, 100, 50),
        Parameter::new("pb1", "Paddle Width", "number", 0, 100, 50),
        Parameter::new("pb2", "Demo Mode", "number", 0, 100, 50),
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
    v_ballCol: f64,
    v_ballRow: f64,
    v_ballX: f64,
    v_ballY: f64,
    v_blocks: Grid,
    v_blocksHeight: f64,
    v_brickShimmer: f64,
    v_clockSpeed: f64,
    v_col: f64,
    v_demoMode: f64,
    v_direction: f64,
    v_dist: f64,
    v_elapsedTime: f64,
    v_livecount: f64,
    v_matrixHeight: f64,
    v_matrixWidth: f64,
    v_paddleCenter: f64,
    v_paddleDelta: f64,
    v_paddlePrevious: f64,
    v_paddleRow: f64,
    v_paddleWidth: f64,
    v_row: f64,
    v_secondcolor: f64,
    v_sum: f64,
    v_timer: f64,
    v_velocity: f64,
    v_velocityX: f64,
    v_velocityY: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_ballCol = f64::NAN;
        self.v_ballRow = f64::NAN;
        self.v_ballX = f64::NAN;
        self.v_ballY = f64::NAN;
        self.v_blocksHeight = f64::NAN;
        self.v_brickShimmer = f64::NAN;
        self.v_clockSpeed = f64::NAN;
        self.v_col = f64::NAN;
        self.v_demoMode = f64::NAN;
        self.v_direction = f64::NAN;
        self.v_dist = f64::NAN;
        self.v_elapsedTime = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_matrixHeight = f64::NAN;
        self.v_matrixWidth = f64::NAN;
        self.v_paddleCenter = f64::NAN;
        self.v_paddleDelta = f64::NAN;
        self.v_paddlePrevious = f64::NAN;
        self.v_paddleRow = f64::NAN;
        self.v_paddleWidth = f64::NAN;
        self.v_row = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_sum = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_velocity = f64::NAN;
        self.v_velocityX = f64::NAN;
        self.v_velocityY = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_matrixHeight = f64::sqrt(132.0);
        self.v_matrixWidth = f64::sqrt(132.0);
        self.v_blocksHeight = pb::round(((self.v_matrixHeight) / (3.0)));
        self.v_blocks = Grid::zeros(self.v_blocksHeight);
        let _ = ({
            let items = self.v_blocks.clone();
            let dest = items.clone();
            for ix in 0..items.length() as usize {
                let mut v_l213_v = items.row(ix as f64);
                let next = Buffer::zeros(self.v_matrixWidth);
                dest.set(ix as f64, next);
            }
            f64::NAN
        });
        let _ = self.f_resetBlocks();
        self.v_paddleRow = ((self.v_matrixHeight) - (1.0));
        self.v_paddleCenter = 0.5;
        self.v_paddlePrevious = 0.0;
        self.v_paddleDelta = 0.0;
        self.v_paddleWidth = 0.3;
        self.v_demoMode = 1.0;
        self.v_velocity = 0.08;
        let _ = self.f_resetBall();
        self.v_elapsedTime = 0.0;
        self.v_clockSpeed = 100.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderPaddle(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderPaddleWidth(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderDemoMode(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l2627_delta: f64) -> f64 {
        self.v_elapsedTime = ((self.v_elapsedTime) + (v_l2627_delta));
        if pb::truth(
            (if (self.v_elapsedTime) > (self.v_clockSpeed) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_elapsedTime = ((self.v_elapsedTime) - (self.v_clockSpeed));
            self.v_paddleDelta = ((self.v_paddleCenter) - (self.v_paddlePrevious));
            self.v_paddlePrevious = self.v_paddleCenter;
            if pb::truth(self.v_demoMode) {
                self.v_paddleCenter = ((self.v_ballX)
                    - ({
                        let (__arg0,) = (((1.0) / (self.v_matrixWidth)),);
                        self.pb.random(__arg0)
                    }));
            }
            self.v_ballX = ((self.v_ballX) + (self.v_velocityX));
            self.v_ballY = ((self.v_ballY) + (self.v_velocityY));
            let _ = self.f_hitTest();
        }
        self.v_brickShimmer = pb::triangle(self.pb.time(0.1));
        f64::NAN
    }
    fn f_countBlocks(&mut self) -> f64 {
        self.v_sum = 0.0;
        let _ = ({
            self.v_row = 0.0;
            self.v_row
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_row;
                        self.v_row += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_row) < (self.v_blocksHeight) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    self.v_col = 0.0;
                    self.v_col
                });
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = self.v_col;
                                self.v_col += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (self.v_col) < (self.v_matrixWidth) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        self.v_sum = ((self.v_sum)
                            + (((self.v_blocks.clone()).row(self.v_row)).get(self.v_col)));
                    }
                }
            }
        }
        return self.v_sum;
        f64::NAN
    }
    fn f_hitTest(&mut self) -> f64 {
        self.v_ballRow = f64::floor(((self.v_ballY) * (self.v_matrixWidth)));
        if pb::truth((if (self.v_ballY) > (1.0) { 1.0 } else { 0.0 })) {
            let _ = self.f_resetBall();
        } else {
            if pb::truth((if (self.v_ballY) < (0.0) { 1.0 } else { 0.0 })) {
                self.v_ballX = ((self.v_ballX) - (self.v_velocityX));
                self.v_ballY = ((self.v_ballY) - (self.v_velocityY));
                self.v_velocityY = (-(self.v_velocityY));
            } else {
                if pb::truth(
                    ({
                        let __lhs = (if (self.v_ballX) < (0.0) { 1.0 } else { 0.0 });
                        if !pb::truth(__lhs) {
                            (if (self.v_ballX) > (1.0) { 1.0 } else { 0.0 })
                        } else {
                            __lhs
                        }
                    }),
                ) {
                    self.v_ballX = ((self.v_ballX) - (self.v_velocityX));
                    self.v_ballY = ((self.v_ballY) - (self.v_velocityY));
                    self.v_velocityX = (-(self.v_velocityX));
                } else {
                    if pb::truth(
                        (if (self.v_ballRow) == (self.v_paddleRow) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        if pb::truth(
                            (if (f64::abs(((self.v_paddleCenter) - (self.v_ballX))))
                                < (self.v_paddleWidth)
                            {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            self.v_ballX = ((self.v_ballX) - (self.v_velocityX));
                            self.v_ballY = ((self.v_ballY) - (self.v_velocityY));
                            self.v_velocityY = (-(self.v_velocityY));
                            self.v_velocityX =
                                ((self.v_velocityX) - ((0.1) * (self.v_paddleDelta)));
                        }
                    } else {
                        if pb::truth(
                            (if (self.v_ballRow) < (self.v_blocksHeight) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            self.v_ballCol = f64::floor(((self.v_ballX) * (self.v_matrixHeight)));
                            if pb::truth(
                                (if (((self.v_blocks.clone()).row(self.v_ballRow))
                                    .get(self.v_ballCol))
                                    == (1.0)
                                {
                                    1.0
                                } else {
                                    0.0
                                }),
                            ) {
                                let _ = ({
                                    let buf = (self.v_blocks.clone()).row(self.v_ballRow);
                                    let key = self.v_ballCol;
                                    let val = 0.0;
                                    buf.set(key, val)
                                });
                                if pb::truth(
                                    (if (self.f_countBlocks()) == (0.0) {
                                        1.0
                                    } else {
                                        0.0
                                    }),
                                ) {
                                    let _ = self.f_resetBlocks();
                                    let _ = self.f_resetBall();
                                }
                                self.v_ballX = ((self.v_ballX) - (self.v_velocityX));
                                self.v_ballY = ((self.v_ballY) - (self.v_velocityY));
                                self.v_velocityY = (-(self.v_velocityY));
                            }
                        }
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l3304_index: f64,
        mut v_l3304_x: f64,
        mut v_l3304_y: f64,
    ) -> f64 {
        self.v_row = f64::floor(((v_l3304_y) * (self.v_matrixHeight)));
        self.v_col = f64::floor(((v_l3304_x) * (self.v_matrixWidth)));
        self.v_dist = ((f64::sqrt(
            (({
                let (__x, __y): (f64, f64) = (((self.v_ballX) - (v_l3304_x)), 2.0);
                if __x.abs() == 1.0 && !__y.is_finite() {
                    f64::NAN
                } else {
                    pow(__x, __y)
                }
            }) + ({
                let (__x, __y): (f64, f64) = (((self.v_ballY) - (v_l3304_y)), 2.0);
                if __x.abs() == 1.0 && !__y.is_finite() {
                    f64::NAN
                } else {
                    pow(__x, __y)
                }
            })),
        )) * (self.v_matrixWidth));
        if pb::truth(
            (if (self.v_row) == (self.v_paddleRow) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_dist = f64::abs(((self.v_paddleCenter) - (v_l3304_x)));
            if pb::truth(
                (if (self.v_dist) < (self.v_paddleWidth) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                let _ = ({
                    let (__arg0, __arg1, __arg2) = (
                        ((1.0) - (self.v_dist)),
                        ((1.0) - (self.v_dist)),
                        ((1.0) - (self.v_dist)),
                    );
                    self.pb.rgb(__arg0, __arg1, __arg2);
                    f64::NAN
                });
            } else {
                let _ = ({
                    self.pb.rgb(0.0, 0.0, 0.0);
                    f64::NAN
                });
            }
        } else {
            if pb::truth(
                (if (self.v_row) < (self.v_blocksHeight) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                if pb::truth(
                    (if (((self.v_blocks.clone()).row(self.v_row)).get(self.v_col)) > (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let (__arg0, __arg1, __arg2) = (
                            (((self.v_row) / (self.v_matrixHeight))
                                + ((self.v_brickShimmer) / (3.0))),
                            1.0,
                            1.0,
                        );
                        self.pb.hsv(__arg0, __arg1, __arg2);
                        f64::NAN
                    });
                } else {
                    if pb::truth((if (self.v_dist) < (0.7) { 1.0 } else { 0.0 })) {
                        let _ = ({
                            let (__arg0, __arg1, __arg2) = (
                                ((1.0) - (self.v_dist)),
                                ((1.0) - (self.v_dist)),
                                ((1.0) - (self.v_dist)),
                            );
                            self.pb.rgb(__arg0, __arg1, __arg2);
                            f64::NAN
                        });
                    } else {
                        let _ = ({
                            self.pb.rgb(0.0, 0.0, 0.0);
                            f64::NAN
                        });
                    }
                }
            } else {
                if pb::truth((if (self.v_dist) < (0.7) { 1.0 } else { 0.0 })) {
                    let _ = ({
                        let (__arg0, __arg1, __arg2) = (
                            ((1.0) - (self.v_dist)),
                            ((1.0) - (self.v_dist)),
                            ((1.0) - (self.v_dist)),
                        );
                        self.pb.rgb(__arg0, __arg1, __arg2);
                        f64::NAN
                    });
                } else {
                    let _ = ({
                        self.pb.rgb(0.0, 0.0, 0.0);
                        f64::NAN
                    });
                }
            }
        }
        f64::NAN
    }
    fn f_resetBall(&mut self) -> f64 {
        self.v_ballY = ((self.v_blocksHeight) / (self.v_matrixHeight));
        self.v_ballX = self.pb.random(1.0);
        self.v_direction = ((PI) * ((1.5) + (self.pb.random(0.25))));
        self.v_velocityX = ((self.v_velocity) * (f64::sin(self.v_direction)));
        self.v_velocityY = ((self.v_velocity) * (f64::cos(self.v_direction)));
        f64::NAN
    }
    fn f_resetBlocks(&mut self) -> f64 {
        let _ = ({
            self.v_row = 0.0;
            self.v_row
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_row;
                        self.v_row += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_row) < (self.v_blocksHeight) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    self.v_col = 0.0;
                    self.v_col
                });
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = self.v_col;
                                self.v_col += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (self.v_col) < (self.v_matrixWidth) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        let _ = ({
                            let buf = (self.v_blocks.clone()).row(self.v_row);
                            let key = self.v_col;
                            let val = 1.0;
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_sliderDemoMode(&mut self, mut v_l847_v: f64) -> f64 {
        self.v_demoMode = (if pb::truth((if (v_l847_v) > (0.0) { 1.0 } else { 0.0 })) {
            1.0
        } else {
            0.0
        });
        f64::NAN
    }
    fn f_sliderPaddle(&mut self, mut v_l695_v: f64) -> f64 {
        self.v_paddleCenter = v_l695_v;
        f64::NAN
    }
    fn f_sliderPaddleWidth(&mut self, mut v_l765_v: f64) -> f64 {
        self.v_paddleWidth = ((0.2) + ((0.4) * (v_l765_v)));
        f64::NAN
    }
}
