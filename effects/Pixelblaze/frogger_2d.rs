// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/RfPnGJiJuqeruAFXx
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 60f5cb9b24ce24b9cb87fbeec9c176c4e31108a31786eb01e0c2dbfff329b9a4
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
    id: "pixelblaze:60f5cb9b24ce24b9cb87fbeec9c176c4e31108a31786eb01e0c2dbfff329b9a4",
    name: "Frogger 2D",
    source: "Pixelblaze",
    sha256: Some("60f5cb9b24ce24b9cb87fbeec9c176c4e31108a31786eb01e0c2dbfff329b9a4"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Line Width", "number", 0, 100, 50),
        Parameter::new("pb1", "Rotation Speed", "number", 0, 100, 50),
        Parameter::new("pb2", "Color Speed", "number", 0, 100, 50),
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
    v_ABx: f64,
    v_ABy: f64,
    v_APx: f64,
    v_APy: f64,
    v_BPx: f64,
    v_BPy: f64,
    v_colorSpeed: f64,
    v_distance: f64,
    v_line: f64,
    v_lineCenter: f64,
    v_lineHue: Buffer,
    v_lineOffset: Buffer,
    v_lineSpeed: Buffer,
    v_lineWidth: f64,
    v_matrixWidth: f64,
    v_maxLines: f64,
    v_newColor: f64,
    v_numLines: f64,
    v_rotationSpeed: f64,
    v_xBegin: Buffer,
    v_xEnd: Buffer,
    v_yBegin: Buffer,
    v_yEnd: Buffer,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_ABx = f64::NAN;
        self.v_ABy = f64::NAN;
        self.v_APx = f64::NAN;
        self.v_APy = f64::NAN;
        self.v_BPx = f64::NAN;
        self.v_BPy = f64::NAN;
        self.v_colorSpeed = f64::NAN;
        self.v_distance = f64::NAN;
        self.v_line = f64::NAN;
        self.v_lineCenter = f64::NAN;
        self.v_lineWidth = f64::NAN;
        self.v_matrixWidth = f64::NAN;
        self.v_maxLines = f64::NAN;
        self.v_newColor = f64::NAN;
        self.v_numLines = f64::NAN;
        self.v_rotationSpeed = f64::NAN;
        self.v_matrixWidth = f64::sqrt(132.0);
        self.v_maxLines = self.v_matrixWidth;
        self.v_numLines = self.v_matrixWidth;
        self.v_lineWidth = ((0.1) / (self.v_matrixWidth));
        self.v_rotationSpeed = 0.031;
        self.v_colorSpeed = 0.2;
        self.v_xBegin = Buffer::zeros(self.v_maxLines);
        self.v_yBegin = Buffer::zeros(self.v_maxLines);
        self.v_xEnd = Buffer::zeros(self.v_maxLines);
        self.v_yEnd = Buffer::zeros(self.v_maxLines);
        self.v_lineHue = Buffer::zeros(self.v_maxLines);
        self.v_lineOffset = Buffer::zeros(self.v_maxLines);
        self.v_lineSpeed = Buffer::zeros(self.v_maxLines);
        let _ = ({
            self.v_line = 0.0;
            self.v_line
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_line;
                        self.v_line += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_line) < (self.v_numLines) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_lineOffset.clone();
                    let key = self.v_line;
                    let val = self.pb.random(0.9);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_lineSpeed.clone();
                    let key = self.v_line;
                    let val = ((0.5) + ((2.0) * (self.pb.random(1.0))));
                    buf.set(key, val)
                });
            }
        }
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderLineWidth(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderRotationSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderColorSpeed(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l1437_delta: f64) -> f64 {
        self.v_newColor = ({
            let (__arg0,) = (self.v_colorSpeed,);
            self.pb.time(__arg0)
        });
        let _ = ({
            self.v_line = 0.0;
            self.v_line
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_line;
                        self.v_line += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_line) < (self.v_numLines) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_lineHue.clone();
                    let key = self.v_line;
                    let val = (((self.v_newColor) + ((self.v_line) / (self.v_numLines))) % (1.0));
                    buf.set(key, val)
                });
                self.v_lineCenter = (((pb::triangle(
                    ({
                        let (__arg0,) = (((self.v_rotationSpeed)
                            * ((self.v_lineSpeed.clone()).get(self.v_line))),);
                        self.pb.time(__arg0)
                    }),
                )) * (4.0))
                    - (1.5));
                let _ = ({
                    let buf = self.v_xBegin.clone();
                    let key = self.v_line;
                    let val = ((self.v_lineCenter) - (0.4));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_xEnd.clone();
                    let key = self.v_line;
                    let val = ((self.v_lineCenter) + (0.4));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_yBegin.clone();
                    let key = self.v_line;
                    let val = (((self.v_line) / (self.v_numLines)) + ((0.5) / (self.v_numLines)));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_yEnd.clone();
                    let key = self.v_line;
                    let val = (self.v_yBegin.clone()).get(self.v_line);
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_newLineWidth(&mut self, mut v_l597_v: f64) -> f64 {
        return (((0.01) + (((self.v_matrixWidth) / (self.v_numLines)) * (v_l597_v)))
            / (self.v_matrixWidth));
        f64::NAN
    }
    fn f_pointDistanceFromLine(
        &mut self,
        mut v_l1891_Px: f64,
        mut v_l1891_Py: f64,
        mut v_l1891_Ax: f64,
        mut v_l1891_Ay: f64,
        mut v_l1891_Bx: f64,
        mut v_l1891_By: f64,
    ) -> f64 {
        self.v_ABx = ((v_l1891_Bx) - (v_l1891_Ax));
        self.v_ABy = ((v_l1891_By) - (v_l1891_Ay));
        self.v_BPx = ((v_l1891_Px) - (v_l1891_Bx));
        self.v_BPy = ((v_l1891_Py) - (v_l1891_By));
        self.v_APx = ((v_l1891_Px) - (v_l1891_Ax));
        self.v_APy = ((v_l1891_Py) - (v_l1891_Ay));
        if pb::truth(
            (if (((self.v_ABx) * (self.v_APx)) + ((self.v_ABy) * (self.v_APy))) < (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            return f64::sqrt((((self.v_APx) * (self.v_APx)) + ((self.v_APy) * (self.v_APy))));
        } else {
            if pb::truth(
                (if (((self.v_ABx) * (self.v_BPx)) + ((self.v_ABy) * (self.v_BPy))) > (0.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                return f64::sqrt((((self.v_BPx) * (self.v_BPx)) + ((self.v_BPy) * (self.v_BPy))));
            } else {
                return ((f64::abs(
                    (((self.v_ABx) * (self.v_APy)) - ((self.v_ABy) * (self.v_APx))),
                )) / (f64::sqrt(
                    (((self.v_ABx) * (self.v_ABx)) + ((self.v_ABy) * (self.v_ABy))),
                )));
            }
        }
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l2527_index: f64,
        mut v_l2527_xPoint: f64,
        mut v_l2527_yPoint: f64,
    ) -> f64 {
        let _ = ({
            self.v_line = 0.0;
            self.v_line
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_line;
                        self.v_line += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_line) < (self.v_numLines) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_distance = ({
                    let arg_0: f64 = v_l2527_xPoint;
                    let arg_1: f64 = v_l2527_yPoint;
                    let arg_2: f64 = (self.v_xBegin.clone()).get(self.v_line);
                    let arg_3: f64 = (self.v_yBegin.clone()).get(self.v_line);
                    let arg_4: f64 = (self.v_xEnd.clone()).get(self.v_line);
                    let arg_5: f64 = (self.v_yEnd.clone()).get(self.v_line);
                    self.f_pointDistanceFromLine(arg_0, arg_1, arg_2, arg_3, arg_4, arg_5)
                });
                if pb::truth(
                    (if (self.v_distance) < (self.v_lineWidth) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let (__arg0, __arg1, __arg2) = (
                            (self.v_lineHue.clone()).get(self.v_line),
                            1.0,
                            ((1.0) - ((self.v_distance) / (self.v_lineWidth))),
                        );
                        self.pb.hsv(__arg0, __arg1, __arg2);
                        f64::NAN
                    });
                    return f64::NAN;
                }
            }
        }
        let _ = ({
            self.pb.hsv(0.0, 0.0, 0.0);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderColorSpeed(&mut self, mut v_l874_v: f64) -> f64 {
        self.v_colorSpeed = ((0.01) + (((0.39) * ((1.0) - (v_l874_v))) * ((1.0) - (v_l874_v))));
        f64::NAN
    }
    fn f_sliderLineWidth(&mut self, mut v_l536_v: f64) -> f64 {
        self.v_lineWidth = ({
            let arg_0: f64 = v_l536_v;
            self.f_newLineWidth(arg_0)
        });
        f64::NAN
    }
    fn f_sliderRotationSpeed(&mut self, mut v_l741_v: f64) -> f64 {
        self.v_rotationSpeed =
            ((0.005) + (((0.045) * ((1.0) - (v_l741_v))) * ((1.0) - (v_l741_v))));
        f64::NAN
    }
}
