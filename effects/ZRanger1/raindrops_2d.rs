// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/RQp3pFEYDuRvwanPk
// Git author: zranger1
// Git repository: https://github.com/zranger1/PixelblazePatterns
// Git commit: 0dd297a4beae7069f68d50932f7e74b96bcd95c3
// Source: https://github.com/zranger1/PixelblazePatterns/blob/0dd297a4beae7069f68d50932f7e74b96bcd95c3/raindrops2d.js
// Source SHA-256: 124c504cae7556627ed9be8373fb4eb0161b74fcea9e394f51472a75af88424c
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
    id: "pixelblaze:124c504cae7556627ed9be8373fb4eb0161b74fcea9e394f51472a75af88424c",
    name: "Raindrops 2D",
    source: "Pixelblaze",
    sha256: Some("124c504cae7556627ed9be8373fb4eb0161b74fcea9e394f51472a75af88424c"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Raindrops", "number", 0, 100, 50),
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
    v_bgImage: Grid,
    v_bri: f64,
    v_buffer1: Grid,
    v_buffer2: Grid,
    v_damping: f64,
    v_dropTimer: f64,
    v_frameTimer: f64,
    v_height: f64,
    v_nextDrop: f64,
    v_pb1: Grid,
    v_pb2: Grid,
    v_speed: f64,
    v_width: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_bri = f64::NAN;
        self.v_damping = f64::NAN;
        self.v_dropTimer = f64::NAN;
        self.v_frameTimer = f64::NAN;
        self.v_height = f64::NAN;
        self.v_nextDrop = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_width = f64::NAN;
        self.v_width = 16.0;
        self.v_height = 16.0;
        self.v_buffer1 = Grid::zeros(self.v_height);
        self.v_buffer2 = Grid::zeros(self.v_height);
        self.v_bgImage = Grid::zeros(self.v_height);
        self.v_speed = 765.0;
        self.v_nextDrop = self.v_speed;
        self.v_damping = 0.85;
        self.v_frameTimer = 9999.0;
        self.v_dropTimer = 9999.0;
        let _ = self.f_allocateFrameBuffers();
        let _ = self.f_initBackground();
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderRaindrops(arg_0)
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
    fn f_allocateFrameBuffers(&mut self) -> f64 {
        let mut v_l1222_i: f64 = f64::NAN;
        v_l1222_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1222_i;
                        v_l1222_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l1222_i) < (self.v_height) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_buffer1.clone();
                    let key = v_l1222_i;
                    let val = Buffer::zeros(self.v_width);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_buffer2.clone();
                    let key = v_l1222_i;
                    let val = Buffer::zeros(self.v_width);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_bgImage.clone();
                    let key = v_l1222_i;
                    let val = Buffer::zeros(self.v_width);
                    buf.set(key, val)
                });
            }
        }
        self.v_pb1 = self.v_buffer1.clone();
        self.v_pb2 = self.v_buffer2.clone();
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l2730_delta: f64) -> f64 {
        let mut v_l2730_rx: f64 = f64::NAN;
        let mut v_l2730_ry: f64 = f64::NAN;
        self.v_frameTimer = ((self.v_frameTimer) + (v_l2730_delta));
        self.v_dropTimer = ((self.v_dropTimer) + (v_l2730_delta));
        if pb::truth(
            (if (self.v_dropTimer) > (self.v_nextDrop) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l2730_rx = ((1.0)
                + (f64::floor(
                    ({
                        let (__arg0,) = (((self.v_width) - (2.0)),);
                        self.pb.random(__arg0)
                    }),
                )));
            v_l2730_ry = ((1.0)
                + (f64::floor(
                    ({
                        let (__arg0,) = (((self.v_height) - (2.0)),);
                        self.pb.random(__arg0)
                    }),
                )));
            let _ = ({
                let buf = (self.v_pb1.clone()).row(v_l2730_rx);
                let key = v_l2730_ry;
                let val = 1.0;
                buf.set(key, val)
            });
            self.v_nextDrop = ({
                let (__arg0,) = (self.v_speed,);
                self.pb.random(__arg0)
            });
            self.v_dropTimer = 0.0;
        }
        if pb::truth(
            (if (self.v_frameTimer) > (30.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = self.f_doRipples();
            self.v_frameTimer = 0.0;
        }
        f64::NAN
    }
    fn f_doRipples(&mut self) -> f64 {
        let mut v_l2275_val: f64 = f64::NAN;
        let mut v_l2275_x: f64 = f64::NAN;
        let mut v_l2275_y: f64 = f64::NAN;
        let _ = self.f_swapBuffers();
        v_l2275_y = 1.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2275_y;
                        v_l2275_y += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2275_y) < ((self.v_height) - (1.0)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l2275_x = 1.0;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l2275_x;
                                v_l2275_x += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l2275_x) < ((self.v_width) - (1.0)) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        v_l2275_val = ((((((((self.v_pb1.clone()).row(((v_l2275_x) - (1.0))))
                            .get(v_l2275_y))
                            + (((self.v_pb1.clone()).row(((v_l2275_x) + (1.0))))
                                .get(v_l2275_y)))
                            + (((self.v_pb1.clone()).row(v_l2275_x))
                                .get(((v_l2275_y) - (1.0)))))
                            + (((self.v_pb1.clone()).row(v_l2275_x)).get(((v_l2275_y) + (1.0)))))
                            / (4.0))
                            - (((self.v_pb2.clone()).row(v_l2275_x)).get(v_l2275_y)));
                        let _ = ({
                            let buf = (self.v_pb2.clone()).row(v_l2275_x);
                            let key = v_l2275_y;
                            let val = ((v_l2275_val) * (self.v_damping));
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_initBackground(&mut self) -> f64 {
        let mut v_l1610_dx: f64 = f64::NAN;
        let mut v_l1610_dy: f64 = f64::NAN;
        let mut v_l1610_m1: f64 = f64::NAN;
        let mut v_l1610_val: f64 = f64::NAN;
        let mut v_l1610_x: f64 = f64::NAN;
        let mut v_l1610_x1: f64 = f64::NAN;
        let mut v_l1610_y: f64 = f64::NAN;
        let mut v_l1610_y1: f64 = f64::NAN;
        v_l1610_m1 = ((self.pb.random(8.0)) - (4.0));
        v_l1610_y = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1610_y;
                        v_l1610_y += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l1610_y) < (self.v_height) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l1610_x = 0.0;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l1610_x;
                                v_l1610_x += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l1610_x) < (self.v_width) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        v_l1610_x1 = ((v_l1610_x) / (self.v_width));
                        v_l1610_y1 = ((v_l1610_y) / (self.v_height));
                        v_l1610_dx = ((v_l1610_x) - (0.5));
                        v_l1610_dy = ((v_l1610_y) - (0.5));
                        v_l1610_val = (((((wave(((v_l1610_x1) + (v_l1610_y1))))
                            + (wave(((v_l1610_y1) * (v_l1610_m1)))))
                            + (wave(f64::sqrt(
                                (((v_l1610_x1) * (v_l1610_x1)) + ((v_l1610_y1) * (v_l1610_y1))),
                            ))))
                            + (wave(f64::sqrt(
                                (((v_l1610_dx) * (v_l1610_dx)) + ((v_l1610_dy) * (v_l1610_dy))),
                            ))))
                            / (4.0));
                        let _ = ({
                            let buf = (self.v_bgImage.clone()).row(v_l1610_x);
                            let key = v_l1610_y;
                            let val = ((0.667) + ((0.4) * ((v_l1610_val) - (0.8))));
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l3233_index: f64,
        mut v_l3233_x: f64,
        mut v_l3233_y: f64,
    ) -> f64 {
        v_l3233_x = f64::floor(((v_l3233_x) * (self.v_width)));
        v_l3233_y = f64::floor(((v_l3233_y) * (self.v_height)));
        self.v_bri = ((0.3) + (((self.v_pb2.clone()).row(v_l3233_x)).get(v_l3233_y)));
        self.v_bri = ((self.v_bri) * (self.v_bri));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ((self.v_bgImage.clone()).row(v_l3233_x)).get(v_l3233_y),
                ((1.3) - (self.v_bri)),
                self.v_bri,
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderRaindrops(&mut self, mut v_l1080_v: f64) -> f64 {
        self.v_speed = ((150.0) + ((1400.0) * ((1.0) - (v_l1080_v))));
        f64::NAN
    }
    fn f_swapBuffers(&mut self) -> f64 {
        let mut v_l2007_tmp: Grid = Default::default();
        v_l2007_tmp = self.v_pb1.clone();
        self.v_pb1 = self.v_pb2.clone();
        self.v_pb2 = v_l2007_tmp.clone();
        f64::NAN
    }
}
