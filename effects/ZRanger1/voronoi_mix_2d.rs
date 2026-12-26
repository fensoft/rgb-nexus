// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/RKuhMbPBfavML737t
// Git author: zranger1
// Git repository: https://github.com/zranger1/PixelblazePatterns
// Git commit: a8241e6af43d13c072717bcdd1e84499f86d0683
// Source: https://github.com/zranger1/PixelblazePatterns/blob/a8241e6af43d13c072717bcdd1e84499f86d0683/voronoimix2D.js
// Source SHA-256: 01e0f7660d0ab00a2539208e019905d695ebc6c964908033749d12851a8828d9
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
    id: "pixelblaze:01e0f7660d0ab00a2539208e019905d695ebc6c964908033749d12851a8828d9",
    name: "Voronoi Mix 2D",
    source: "Pixelblaze",
    sha256: Some("01e0f7660d0ab00a2539208e019905d695ebc6c964908033749d12851a8828d9"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Number Of Points", "number", 0, 100, 50),
        Parameter::new("pb1", "Distance Method", "number", 0, 100, 50),
        Parameter::new("pb2", "Drawing Mode", "number", 0, 100, 50),
        Parameter::new("pb3", "Speed", "number", 0, 100, 50),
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
    v_Points: Grid,
    v_distMethod: f64,
    v_distance: Buffer,
    v_drawMode: f64,
    v_gamma: Buffer,
    v_maxPoints: f64,
    v_numModes: f64,
    v_numPoints: f64,
    v_numRenderers: f64,
    v_speed: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_distMethod = f64::NAN;
        self.v_drawMode = f64::NAN;
        self.v_maxPoints = f64::NAN;
        self.v_numModes = f64::NAN;
        self.v_numPoints = f64::NAN;
        self.v_numRenderers = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_numModes = 6.0;
        self.v_distance = Buffer::zeros(self.v_numModes);
        let _ = (self.v_distance.clone()).set(0.0, 0.0);
        let _ = (self.v_distance.clone()).set(1.0, 1.0);
        let _ = (self.v_distance.clone()).set(2.0, 2.0);
        let _ = (self.v_distance.clone()).set(3.0, 3.0);
        let _ = (self.v_distance.clone()).set(4.0, 4.0);
        let _ = (self.v_distance.clone()).set(5.0, 5.0);
        self.v_numRenderers = 6.0;
        self.v_gamma = Buffer::zeros(self.v_numRenderers);
        let _ = (self.v_gamma.clone()).set(0.0, 0.0);
        let _ = (self.v_gamma.clone()).set(1.0, 1.0);
        let _ = (self.v_gamma.clone()).set(2.0, 2.0);
        let _ = (self.v_gamma.clone()).set(3.0, 3.0);
        let _ = (self.v_gamma.clone()).set(4.0, 4.0);
        let _ = (self.v_gamma.clone()).set(5.0, 5.0);
        self.v_maxPoints = 8.0;
        self.v_Points = Grid::zeros(self.v_maxPoints);
        self.v_numPoints = 5.0;
        self.v_speed = 0.075;
        self.v_drawMode = 0.0;
        self.v_distMethod = 0.0;
        let _ = self.f_createPoints();
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderNumberOfPoints(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderDistanceMethod(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderDrawingMode(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderSpeed(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l5380_delta: f64) -> f64 {
        let _ = self.f_bounce();
        f64::NAN
    }
    fn f_bounce(&mut self) -> f64 {
        let mut v_l3104_b: Buffer = Default::default();
        let mut v_l3104_i: f64 = f64::NAN;
        v_l3104_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l3104_i;
                        v_l3104_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l3104_i) < (self.v_numPoints) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l3104_b = (self.v_Points.clone()).row(v_l3104_i);
                let _ = ({
                    let buf = v_l3104_b.clone();
                    let key = 0.0;
                    let val = ((buf.get(key)) + ((v_l3104_b.clone()).get(2.0)));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l3104_b.clone();
                    let key = 1.0;
                    let val = ((buf.get(key)) + ((v_l3104_b.clone()).get(3.0)));
                    buf.set(key, val)
                });
                if pb::truth(
                    (if ((v_l3104_b.clone()).get(0.0)) < (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = (v_l3104_b.clone()).set(0.0, 0.0);
                    let _ = ({
                        let buf = v_l3104_b.clone();
                        let key = 2.0;
                        let val = (-((v_l3104_b.clone()).get(2.0)));
                        buf.set(key, val)
                    });
                    continue;
                }
                if pb::truth(
                    (if ((v_l3104_b.clone()).get(1.0)) < (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = (v_l3104_b.clone()).set(1.0, 0.0);
                    let _ = ({
                        let buf = v_l3104_b.clone();
                        let key = 3.0;
                        let val = (-((v_l3104_b.clone()).get(3.0)));
                        buf.set(key, val)
                    });
                    continue;
                }
                if pb::truth(
                    (if ((v_l3104_b.clone()).get(0.0)) > (1.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = (v_l3104_b.clone()).set(0.0, 1.0);
                    let _ = ({
                        let buf = v_l3104_b.clone();
                        let key = 2.0;
                        let val = (-((v_l3104_b.clone()).get(2.0)));
                        buf.set(key, val)
                    });
                    continue;
                }
                if pb::truth(
                    (if ((v_l3104_b.clone()).get(1.0)) > (1.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = (v_l3104_b.clone()).set(1.0, 1.0);
                    let _ = ({
                        let buf = v_l3104_b.clone();
                        let key = 3.0;
                        let val = (-((v_l3104_b.clone()).get(3.0)));
                        buf.set(key, val)
                    });
                    continue;
                }
            }
        }
        f64::NAN
    }
    fn f_chebyshev(&mut self, mut v_l4104_x: f64, mut v_l4104_y: f64) -> f64 {
        return max(f64::abs(v_l4104_x), f64::abs(v_l4104_y));
        f64::NAN
    }
    fn f_createPoints(&mut self) -> f64 {
        let mut v_l2922_i: f64 = f64::NAN;
        v_l2922_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2922_i;
                        v_l2922_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2922_i) < (self.v_maxPoints) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_Points.clone();
                    let key = v_l2922_i;
                    let val = Buffer::zeros(5.0);
                    buf.set(key, val)
                });
            }
        }
        let _ = self.f_initPoints();
        f64::NAN
    }
    fn f_crispyC(&mut self, mut v_l4868_d: f64, mut v_l4868_hue: f64) -> f64 {
        let _ = ({
            self.pb.hsv(((v_l4868_hue) + (v_l4868_d)), 1.0, v_l4868_d);
            f64::NAN
        });
        f64::NAN
    }
    fn f_crispyCG(&mut self, mut v_l5217_d: f64, mut v_l5217_hue: f64) -> f64 {
        let mut v_l5217_bri: f64 = f64::NAN;
        v_l5217_bri = ((((v_l5217_d) * (v_l5217_d)) * (v_l5217_d)) * (v_l5217_d));
        let _ = ({
            self.pb.hsv(((v_l5217_hue) + (v_l5217_d)), 1.0, v_l5217_bri);
            f64::NAN
        });
        f64::NAN
    }
    fn f_crispyCI(&mut self, mut v_l4974_d: f64, mut v_l4974_hue: f64) -> f64 {
        let _ = ({
            self.pb
                .hsv(((v_l4974_hue) + (v_l4974_d)), 1.0, ((1.0) - (v_l4974_d)));
            f64::NAN
        });
        f64::NAN
    }
    fn f_crispyCIG(&mut self, mut v_l5084_d: f64, mut v_l5084_hue: f64) -> f64 {
        let mut v_l5084_bri: f64 = f64::NAN;
        v_l5084_bri = ((1.0) - (v_l5084_d));
        v_l5084_bri = (((v_l5084_bri) * (v_l5084_bri)) * (v_l5084_bri));
        let _ = ({
            self.pb.hsv(((v_l5084_hue) + (v_l5084_d)), 1.0, v_l5084_bri);
            f64::NAN
        });
        f64::NAN
    }
    fn f_deviation(&mut self, mut v_l4279_x: f64, mut v_l4279_y: f64) -> f64 {
        return f64::abs(
            ((f64::sqrt((((v_l4279_x) * (v_l4279_x)) + ((v_l4279_y) * (v_l4279_y))))) - (0.52038)),
        );
        f64::NAN
    }
    fn f_eggcrate(&mut self, mut v_l4535_x: f64, mut v_l4535_y: f64) -> f64 {
        return ((1.0)
            - ((0.1) * ((f64::cos(((v_l4535_x) * (TAU)))) + (f64::sin(((v_l4535_y) * (TAU)))))));
        f64::NAN
    }
    fn f_euclidean(&mut self, mut v_l3750_x: f64, mut v_l3750_y: f64) -> f64 {
        return f64::sqrt((((v_l3750_x) * (v_l3750_x)) + ((v_l3750_y) * (v_l3750_y))));
        f64::NAN
    }
    fn f_initPoints(&mut self) -> f64 {
        let mut v_l2471_b: Buffer = Default::default();
        let mut v_l2471_h: f64 = f64::NAN;
        let mut v_l2471_i: f64 = f64::NAN;
        v_l2471_h = 0.0;
        v_l2471_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2471_i;
                        v_l2471_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2471_i) < (self.v_numPoints) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l2471_b = (self.v_Points.clone()).row(v_l2471_i);
                let _ = ({
                    let buf = v_l2471_b.clone();
                    let key = 0.0;
                    let val = self.pb.random(1.0);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l2471_b.clone();
                    let key = 1.0;
                    let val = self.pb.random(1.0);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l2471_b.clone();
                    let key = 2.0;
                    let val = ({
                        let (__arg0,) = (self.v_speed,);
                        self.pb.random(__arg0)
                    });
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l2471_b.clone();
                    let key = 3.0;
                    let val = ({
                        let (__arg0,) = (self.v_speed,);
                        self.pb.random(__arg0)
                    });
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = v_l2471_b.clone();
                    let key = 4.0;
                    let val = ((v_l2471_h) + ((v_l2471_i) / (self.v_numPoints)));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_manhattan(&mut self, mut v_l4411_x: f64, mut v_l4411_y: f64) -> f64 {
        return f64::abs(((v_l4411_x) + (v_l4411_y)));
        f64::NAN
    }
    fn f_original(&mut self, mut v_l4650_d: f64, mut v_l4650_hue: f64) -> f64 {
        let _ = ({
            self.pb.hsv(v_l4650_hue, 1.0, 1.0);
            f64::NAN
        });
        f64::NAN
    }
    fn f_originalG(&mut self, mut v_l4732_d: f64, mut v_l4732_hue: f64) -> f64 {
        let mut v_l4732_bri: f64 = f64::NAN;
        v_l4732_bri = ((1.0) - (v_l4732_d));
        v_l4732_bri = (((v_l4732_bri) * (v_l4732_bri)) * (v_l4732_bri));
        let _ = ({
            self.pb.hsv(v_l4732_hue, 1.0, v_l4732_bri);
            f64::NAN
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l5548_index: f64,
        mut v_l5548_x: f64,
        mut v_l5548_y: f64,
    ) -> f64 {
        let mut v_l5548_h: f64 = f64::NAN;
        let mut v_l5548_i: f64 = f64::NAN;
        let mut v_l5548_minDistance: f64 = f64::NAN;
        let mut v_l5548_r: f64 = f64::NAN;
        let mut v_l5548_v: f64 = f64::NAN;
        v_l5548_minDistance = 32765.0;
        let _ = ({
            v_l5548_i = 0.0;
            v_l5548_i
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l5548_i;
                        v_l5548_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l5548_i) < (self.v_numPoints) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l5548_r = (match ((self.v_distance.clone()).get(self.v_distMethod)) as usize {
                    0 => {
                        ({
                            let arg_0: f64 =
                                ((((self.v_Points.clone()).row(v_l5548_i)).get(0.0)) - (v_l5548_x));
                            let arg_1: f64 =
                                ((((self.v_Points.clone()).row(v_l5548_i)).get(1.0)) - (v_l5548_y));
                            self.f_euclidean(arg_0, arg_1)
                        })
                    }
                    1 => {
                        ({
                            let arg_0: f64 =
                                ((((self.v_Points.clone()).row(v_l5548_i)).get(0.0)) - (v_l5548_x));
                            let arg_1: f64 =
                                ((((self.v_Points.clone()).row(v_l5548_i)).get(1.0)) - (v_l5548_y));
                            self.f_wavedistance(arg_0, arg_1)
                        })
                    }
                    2 => {
                        ({
                            let arg_0: f64 =
                                ((((self.v_Points.clone()).row(v_l5548_i)).get(0.0)) - (v_l5548_x));
                            let arg_1: f64 =
                                ((((self.v_Points.clone()).row(v_l5548_i)).get(1.0)) - (v_l5548_y));
                            self.f_deviation(arg_0, arg_1)
                        })
                    }
                    3 => {
                        ({
                            let arg_0: f64 =
                                ((((self.v_Points.clone()).row(v_l5548_i)).get(0.0)) - (v_l5548_x));
                            let arg_1: f64 =
                                ((((self.v_Points.clone()).row(v_l5548_i)).get(1.0)) - (v_l5548_y));
                            self.f_chebyshev(arg_0, arg_1)
                        })
                    }
                    4 => {
                        ({
                            let arg_0: f64 =
                                ((((self.v_Points.clone()).row(v_l5548_i)).get(0.0)) - (v_l5548_x));
                            let arg_1: f64 =
                                ((((self.v_Points.clone()).row(v_l5548_i)).get(1.0)) - (v_l5548_y));
                            self.f_eggcrate(arg_0, arg_1)
                        })
                    }
                    5 => {
                        ({
                            let arg_0: f64 =
                                ((((self.v_Points.clone()).row(v_l5548_i)).get(0.0)) - (v_l5548_x));
                            let arg_1: f64 =
                                ((((self.v_Points.clone()).row(v_l5548_i)).get(1.0)) - (v_l5548_y));
                            self.f_manhattan(arg_0, arg_1)
                        })
                    }
                    _ => f64::NAN,
                });
                if pb::truth(
                    (if (v_l5548_r) < (v_l5548_minDistance) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    v_l5548_h = ((self.v_Points.clone()).row(v_l5548_i)).get(4.0);
                    v_l5548_minDistance = v_l5548_r;
                }
            }
        }
        let _ = (match ((self.v_gamma.clone()).get(self.v_drawMode)) as usize {
            0 => {
                ({
                    let arg_0: f64 = v_l5548_minDistance;
                    let arg_1: f64 = v_l5548_h;
                    self.f_original(arg_0, arg_1)
                })
            }
            1 => {
                ({
                    let arg_0: f64 = v_l5548_minDistance;
                    let arg_1: f64 = v_l5548_h;
                    self.f_originalG(arg_0, arg_1)
                })
            }
            2 => {
                ({
                    let arg_0: f64 = v_l5548_minDistance;
                    let arg_1: f64 = v_l5548_h;
                    self.f_crispyC(arg_0, arg_1)
                })
            }
            3 => {
                ({
                    let arg_0: f64 = v_l5548_minDistance;
                    let arg_1: f64 = v_l5548_h;
                    self.f_crispyCI(arg_0, arg_1)
                })
            }
            4 => {
                ({
                    let arg_0: f64 = v_l5548_minDistance;
                    let arg_1: f64 = v_l5548_h;
                    self.f_crispyCG(arg_0, arg_1)
                })
            }
            5 => {
                ({
                    let arg_0: f64 = v_l5548_minDistance;
                    let arg_1: f64 = v_l5548_h;
                    self.f_crispyCIG(arg_0, arg_1)
                })
            }
            _ => f64::NAN,
        });
        f64::NAN
    }
    fn f_sliderDistanceMethod(&mut self, mut v_l2179_v: f64) -> f64 {
        self.v_distMethod = f64::floor((((self.v_numModes) - (1.0)) * (v_l2179_v)));
        f64::NAN
    }
    fn f_sliderDrawingMode(&mut self, mut v_l2257_v: f64) -> f64 {
        self.v_drawMode = f64::floor((((self.v_numRenderers) - (1.0)) * (v_l2257_v)));
        f64::NAN
    }
    fn f_sliderNumberOfPoints(&mut self, mut v_l2093_v: f64) -> f64 {
        self.v_numPoints = f64::floor(((1.0) + ((v_l2093_v) * ((self.v_maxPoints) - (1.0)))));
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l2336_v: f64) -> f64 {
        self.v_speed = ((0.15) * (v_l2336_v));
        let _ = self.f_initPoints();
        f64::NAN
    }
    fn f_wavedistance(&mut self, mut v_l3931_x: f64, mut v_l3931_y: f64) -> f64 {
        return wave((((v_l3931_x) * (v_l3931_x)) + ((v_l3931_y) * (v_l3931_y))));
        f64::NAN
    }
}
