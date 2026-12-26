// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/PhaWecgEjTT5yC2T9
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: a25ff4862970a078c9b0fce79fa21082fca716ac2357919edf3ded88c40875dc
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
    id: "pixelblaze:a25ff4862970a078c9b0fce79fa21082fca716ac2357919edf3ded88c40875dc",
    name: "Time Flies 2D",
    source: "Pixelblaze",
    sha256: Some("a25ff4862970a078c9b0fce79fa21082fca716ac2357919edf3ded88c40875dc"),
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
    v_FLY_VECTOR_SIZE: f64,
    v__heading: f64,
    v__hue: f64,
    v__noiseT: f64,
    v__size: f64,
    v__speed: f64,
    v__x: f64,
    v__y: f64,
    v_dx: f64,
    v_dy: f64,
    v_flies: Grid,
    v_frameTime: f64,
    v_frequency: f64,
    v_h: f64,
    v_maxSpeed: f64,
    v_maxTurn: f64,
    v_minSpeed: f64,
    v_moveTime: f64,
    v_numFlies: f64,
    v_t1: f64,
    v_t2: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_FLY_VECTOR_SIZE = f64::NAN;
        self.v__heading = f64::NAN;
        self.v__hue = f64::NAN;
        self.v__noiseT = f64::NAN;
        self.v__size = f64::NAN;
        self.v__speed = f64::NAN;
        self.v__x = f64::NAN;
        self.v__y = f64::NAN;
        self.v_dx = f64::NAN;
        self.v_dy = f64::NAN;
        self.v_frameTime = f64::NAN;
        self.v_frequency = f64::NAN;
        self.v_h = f64::NAN;
        self.v_maxSpeed = f64::NAN;
        self.v_maxTurn = f64::NAN;
        self.v_minSpeed = f64::NAN;
        self.v_moveTime = f64::NAN;
        self.v_numFlies = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_FLY_VECTOR_SIZE = 7.0;
        self.v__x = 0.0;
        self.v__y = 1.0;
        self.v__heading = 2.0;
        self.v__speed = 3.0;
        self.v__noiseT = 4.0;
        self.v__hue = 5.0;
        self.v__size = 6.0;
        self.v_frameTime = 9999.0;
        self.v_moveTime = 9999.0;
        self.v_numFlies = 7.0;
        self.v_maxTurn = 0.25;
        self.v_maxSpeed = 0.12;
        self.v_minSpeed = 0.002;
        self.v_flies = Grid::zeros(self.v_numFlies);
        self.v_frequency = 4.0;
        let _ = self.f_initFlies();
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
    fn f_beforeRender(&mut self, mut v_l2318_delta: f64) -> f64 {
        let mut v_l2318_headingChange: f64 = f64::NAN;
        self.v_t1 = self.pb.time(((15.0) / (65.535)));
        self.v_t2 = ((0.033) * (self.pb.time(0.004)));
        self.v_frameTime = ((self.v_frameTime) + (v_l2318_delta));
        self.v_moveTime = ((self.v_moveTime) + (v_l2318_delta));
        if pb::truth((if (self.v_moveTime) > (60.0) { 1.0 } else { 0.0 })) {
            v_l2318_headingChange = (if (self.v_frameTime) > (200.0) {
                1.0
            } else {
                0.0
            });
            let _ = ({
                let arg_0: f64 = v_l2318_headingChange;
                self.f_moveFlies(arg_0)
            });
            self.v_moveTime = 0.0;
            if pb::truth(v_l2318_headingChange) {
                self.v_frameTime = 0.0;
            }
        }
        f64::NAN
    }
    fn f_initFlies(&mut self) -> f64 {
        let mut v_l832_i: f64 = f64::NAN;
        v_l832_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l832_i;
                        v_l832_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l832_i) < (self.v_numFlies) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_flies.clone();
                    let key = v_l832_i;
                    let val = Buffer::zeros(self.v_FLY_VECTOR_SIZE);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = (self.v_flies.clone()).row(v_l832_i);
                    let key = self.v__x;
                    let val = self.pb.random(1.0);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = (self.v_flies.clone()).row(v_l832_i);
                    let key = self.v__y;
                    let val = self.pb.random(1.0);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = (self.v_flies.clone()).row(v_l832_i);
                    let key = self.v__heading;
                    let val = self.pb.random(1.0);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = (self.v_flies.clone()).row(v_l832_i);
                    let key = self.v__speed;
                    let val = 0.0;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = (self.v_flies.clone()).row(v_l832_i);
                    let key = self.v__noiseT;
                    let val = self.pb.random(1.0);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = (self.v_flies.clone()).row(v_l832_i);
                    let key = self.v__hue;
                    let val = ((v_l832_i) / (self.v_numFlies));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_moveFlies(&mut self, mut v_l1144_headingChange: f64) -> f64 {
        let mut v_l1144_dx: f64 = f64::NAN;
        let mut v_l1144_dy: f64 = f64::NAN;
        let mut v_l1144_i: f64 = f64::NAN;
        let mut v_l1144_t: f64 = f64::NAN;
        v_l1144_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1144_i;
                        v_l1144_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l1144_i) < (self.v_numFlies) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = (self.v_flies.clone()).row(v_l1144_i);
                    let key = self.v__noiseT;
                    let val = (((self.v_t1)
                        + (((self.v_flies.clone()).row(v_l1144_i)).get(self.v__noiseT)))
                        % (1.0));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = (self.v_flies.clone()).row(v_l1144_i);
                    let key = self.v__speed;
                    let val = pb::clamp(
                        ((((self.v_flies.clone()).row(v_l1144_i)).get(self.v__speed))
                            + ({
                                let arg_0: f64 =
                                    ((self.v_flies.clone()).row(v_l1144_i)).get(self.v__noiseT);
                                self.f_waveNoise1(arg_0)
                            })),
                        self.v_minSpeed,
                        self.v_maxSpeed,
                    );
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = (self.v_flies.clone()).row(v_l1144_i);
                    let key = self.v__x;
                    let val = pb::clamp(
                        ((((self.v_flies.clone()).row(v_l1144_i)).get(self.v__x))
                            - ((f64::cos(
                                ((((self.v_flies.clone()).row(v_l1144_i)).get(self.v__heading))
                                    * (TAU)),
                            )) * (((self.v_flies.clone()).row(v_l1144_i)).get(self.v__speed)))),
                        0.0,
                        1.0,
                    );
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = (self.v_flies.clone()).row(v_l1144_i);
                    let key = self.v__y;
                    let val = pb::clamp(
                        ((((self.v_flies.clone()).row(v_l1144_i)).get(self.v__y))
                            - ((f64::sin(
                                ((((self.v_flies.clone()).row(v_l1144_i)).get(self.v__heading))
                                    * (TAU)),
                            )) * (((self.v_flies.clone()).row(v_l1144_i)).get(self.v__speed)))),
                        0.0,
                        1.0,
                    );
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = (self.v_flies.clone()).row(v_l1144_i);
                    let key = self.v__size;
                    let val = ((0.055) + (self.v_t2));
                    buf.set(key, val)
                });
                if pb::truth(v_l1144_headingChange) {
                    v_l1144_dx = ((((self.v_flies.clone()).row(v_l1144_i)).get(self.v__x)) - (0.5));
                    v_l1144_dy = ((((self.v_flies.clone()).row(v_l1144_i)).get(self.v__y)) - (0.5));
                    v_l1144_t = hypot(v_l1144_dx, v_l1144_dy);
                    v_l1144_t = ((self.v_maxTurn) * ((6.0) * (v_l1144_t)));
                    let _ = ({
                        let buf = (self.v_flies.clone()).row(v_l1144_i);
                        let key = self.v__heading;
                        let val = pb::frac(
                            ((((self.v_flies.clone()).row(v_l1144_i)).get(self.v__heading))
                                + (({
                                    let arg_0: f64 =
                                        ((self.v_flies.clone()).row(v_l1144_i)).get(self.v__noiseT);
                                    self.f_waveNoise1(arg_0)
                                }) * (v_l1144_t))),
                        );
                        buf.set(key, val)
                    });
                }
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l2661_index: f64) -> f64 {
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l2691_index: f64,
        mut v_l2691_x: f64,
        mut v_l2691_y: f64,
    ) -> f64 {
        let mut v_l2691_i: f64 = f64::NAN;
        self.v_v = 0.0;
        self.v_h = 1.0;
        v_l2691_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2691_i;
                        v_l2691_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2691_i) < (self.v_numFlies) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_dx =
                    ((v_l2691_x) - (((self.v_flies.clone()).row(v_l2691_i)).get(self.v__x)));
                self.v_dy =
                    ((v_l2691_y) - (((self.v_flies.clone()).row(v_l2691_i)).get(self.v__y)));
                if pb::truth(
                    (if (f64::abs(((self.v_dx) + (self.v_dy))))
                        > (((self.v_flies.clone()).row(v_l2691_i)).get(self.v__size))
                    {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    continue;
                }
                self.v_h = hypot(self.v_dx, self.v_dy);
                if pb::truth(
                    (if (self.v_h) < (((self.v_flies.clone()).row(v_l2691_i)).get(self.v__size)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    self.v_v =
                        ((1.0) - (f64::from(pb::int(self.v_h).wrapping_shl(pb::int(3.0) as u32))));
                    self.v_v = (((self.v_v) * (self.v_v)) * (self.v_v));
                    self.v_h = ((self.v_flies.clone()).row(v_l2691_i)).get(self.v__hue);
                    break;
                }
            }
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_waveNoise1(&mut self, mut v_l2066_x: f64) -> f64 {
        let mut v_l2066_y: f64 = f64::NAN;
        v_l2066_y = pb::triangle(((v_l2066_x) * (self.v_frequency)));
        v_l2066_y = ((v_l2066_y) + ((wave((((v_l2066_x) * (self.v_frequency)) * (2.1)))) * (4.5)));
        v_l2066_y = ((v_l2066_y)
            + ((wave(((((v_l2066_x) * (self.v_frequency)) * (2.221)) + (0.437)))) * (5.0)));
        v_l2066_y = ((v_l2066_y)
            + ((wave(((((v_l2066_x) * (self.v_frequency)) * (5.296)) + (4.269)))) * (2.5)));
        v_l2066_y = (((v_l2066_y) * (0.19)) - (1.25));
        return v_l2066_y;
        f64::NAN
    }
}
