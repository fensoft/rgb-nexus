// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/7c4HhXKqqW32BG7Z9
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Pattern author: ZRanger1
// Source SHA-256: 6456de580f140a7253f6147d7dd9a0f6afa70d756957a1338a5b601dc1579020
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
    id: "pixelblaze:6456de580f140a7253f6147d7dd9a0f6afa70d756957a1338a5b601dc1579020",
    name: "Sunrise 2D",
    source: "Pixelblaze",
    sha256: Some("eb1ecc756253bb8c80b955d782c50d17e26293608a48e4e9690458d7f23e3bc9"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Make The Sun Rise", "number", 0, 100, 50),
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
    v_C: f64,
    v_MAX_PARTICLES: f64,
    v__dx: f64,
    v__dy: f64,
    v__hue: f64,
    v__x: f64,
    v__y: f64,
    v_accel_x: f64,
    v_accel_y: f64,
    v_centerX: f64,
    v_centerY: f64,
    v_drift: f64,
    v_fadeTime: f64,
    v_frameBuffer: Grid,
    v_frameTimer: f64,
    v_gravity: f64,
    v_height: f64,
    v_livecount: f64,
    v_numParticles: f64,
    v_particles: Grid,
    v_pb1: Grid,
    v_pb2: Grid,
    v_preRender: f64,
    v_r: f64,
    v_r1: f64,
    v_r2: f64,
    v_secondcolor: f64,
    v_speed: f64,
    v_sunDiameter: f64,
    v_sunMask: Buffer,
    v_sunRise: f64,
    v_sunrisePause: f64,
    v_t1: f64,
    v_timer: f64,
    v_width: f64,
    v_work_particles: Grid,
    v_y1: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_C = f64::NAN;
        self.v_MAX_PARTICLES = f64::NAN;
        self.v__dx = f64::NAN;
        self.v__dy = f64::NAN;
        self.v__hue = f64::NAN;
        self.v__x = f64::NAN;
        self.v__y = f64::NAN;
        self.v_accel_x = f64::NAN;
        self.v_accel_y = f64::NAN;
        self.v_centerX = f64::NAN;
        self.v_centerY = f64::NAN;
        self.v_drift = f64::NAN;
        self.v_fadeTime = f64::NAN;
        self.v_frameTimer = f64::NAN;
        self.v_gravity = f64::NAN;
        self.v_height = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_numParticles = f64::NAN;
        self.v_preRender = f64::NAN;
        self.v_r = f64::NAN;
        self.v_r1 = f64::NAN;
        self.v_r2 = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_sunDiameter = f64::NAN;
        self.v_sunRise = f64::NAN;
        self.v_sunrisePause = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_width = f64::NAN;
        self.v_y1 = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_width = 16.0;
        self.v_height = 16.0;
        self.v_centerX = (((self.v_width) - (1.0)) / (2.0));
        self.v_centerY = (((self.v_width) - (1.0)) / (2.0));
        self.v_sunDiameter = 5.79;
        self.v_sunMask = Buffer::zeros(132.0);
        self.v_frameBuffer = Grid::zeros(self.v_height);
        self.v_frameTimer = 9999.0;
        self.v__x = 0.0;
        self.v__y = 1.0;
        self.v__dx = 2.0;
        self.v__dy = 3.0;
        self.v__hue = 4.0;
        self.v_MAX_PARTICLES = 32.0;
        self.v_numParticles = 24.0;
        self.v_gravity = (-(155.0));
        self.v_drift = 0.0;
        self.v_sunRise = ((self.v_height) - (1.0));
        self.v_speed = 80.0;
        self.v_C = 3.25;
        self.v_r1 = 0.0;
        self.v_r2 = 0.0;
        self.v_t1 = 0.0;
        self.v_pb1 = Grid::zeros(self.v_MAX_PARTICLES);
        self.v_pb2 = Grid::zeros(self.v_MAX_PARTICLES);
        self.v_preRender = 1.0;
        let _ = self.f_allocateFrameBuffer();
        let _ = self.f_allocateParticleLists();
        let _ = self.f_initSunMask();
        let _ = self.f_initParticles();
        self.v_fadeTime = 0.0;
        self.v_sunrisePause = 0.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderMakeTheSunRise(arg_0)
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
    fn f_allocateFrameBuffer(&mut self) -> f64 {
        let mut v_l2844_i: f64 = f64::NAN;
        v_l2844_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2844_i;
                        v_l2844_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2844_i) < (self.v_height) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_frameBuffer.clone();
                    let key = f64::trunc(v_l2844_i);
                    let val = Buffer::zeros(self.v_width);
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_allocateParticleLists(&mut self) -> f64 {
        let mut v_l3387_i: f64 = f64::NAN;
        v_l3387_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l3387_i;
                        v_l3387_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l3387_i) < (self.v_MAX_PARTICLES) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pb1.clone();
                    let key = f64::trunc(v_l3387_i);
                    let val = Buffer::zeros(5.0);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_pb2.clone();
                    let key = f64::trunc(v_l3387_i);
                    let val = Buffer::zeros(5.0);
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l8080_delta: f64) -> f64 {
        let _ = (match (self.v_preRender) as usize {
            1 => {
                ({
                    let arg_0: f64 = v_l8080_delta;
                    self.f_doSunrise(arg_0)
                })
            }
            2 => {
                ({
                    let arg_0: f64 = v_l8080_delta;
                    self.f_doFadeout(arg_0)
                })
            }
            3 => {
                ({
                    let arg_0: f64 = v_l8080_delta;
                    self.f_doSunrise(arg_0)
                })
            }
            4 => {
                ({
                    let arg_0: f64 = v_l8080_delta;
                    self.f_doActiveSun(arg_0)
                })
            }
            _ => f64::NAN,
        });
        f64::NAN
    }
    fn f_coolFrameBuffer(&mut self) -> f64 {
        let mut v_l3022_n: f64 = f64::NAN;
        let mut v_l3022_x: f64 = f64::NAN;
        let mut v_l3022_y: f64 = f64::NAN;
        v_l3022_y = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l3022_y;
                        v_l3022_y += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l3022_y) < (self.v_height) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l3022_x = 0.0;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l3022_x;
                                v_l3022_x += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l3022_x) < (self.v_width) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        v_l3022_n = ((((self.v_frameBuffer.clone()).row(f64::trunc(v_l3022_x)))
                            .get(f64::trunc(v_l3022_y)))
                            % (1.0));
                        if pb::truth((if !pb::truth(v_l3022_n) { 1.0 } else { 0.0 })) {
                            continue;
                        }
                        let _ = ({
                            let buf = (self.v_frameBuffer.clone()).row(f64::trunc(v_l3022_x));
                            let key = f64::trunc(v_l3022_y);
                            let val = ((f64::floor(
                                ((self.v_frameBuffer.clone()).row(f64::trunc(v_l3022_x)))
                                    .get(f64::trunc(v_l3022_y)),
                            )) + (max(0.0, ((v_l3022_n) - (0.081)))));
                            buf.set(key, val)
                        });
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_doActiveSun(&mut self, mut v_l7821_delta: f64) -> f64 {
        self.v_frameTimer = ((self.v_frameTimer) + (v_l7821_delta));
        self.v_r1 = wave(self.pb.time(0.064));
        self.v_r2 = wave(self.pb.time(0.035));
        self.v_t1 = ((0.05) * (self.pb.time(0.08)));
        if pb::truth(
            (if (self.v_frameTimer) > (self.v_speed) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = self.f_coolFrameBuffer();
            let _ = self.f_renderSunMask();
            let _ = self.f_moveParticles();
            self.v_frameTimer = 0.0;
        }
        f64::NAN
    }
    fn f_doFadeout(&mut self, mut v_l6908_delta: f64) -> f64 {
        self.v_frameTimer = ((self.v_frameTimer) + (v_l6908_delta));
        self.v_fadeTime = ((self.v_fadeTime) + (v_l6908_delta));
        if pb::truth(
            (if (self.v_frameTimer) > (self.v_speed) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = self.f_coolFrameBuffer();
            self.v_frameTimer = 0.0;
        }
        if pb::truth(
            (if (self.v_fadeTime) > (1500.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_fadeTime = 0.0;
            self.v_sunRise = ((self.v_height) - (1.0));
            self.v_preRender = 3.0;
        }
        f64::NAN
    }
    fn f_doSunrise(&mut self, mut v_l7296_delta: f64) -> f64 {
        self.v_frameTimer = ((self.v_frameTimer) + (v_l7296_delta));
        self.v_sunRise = max(0.0, ((self.v_sunRise) - ((v_l7296_delta) * (0.007))));
        if pb::truth((if (self.v_sunRise) == (0.0) { 1.0 } else { 0.0 })) {
            self.v_sunrisePause = ((self.v_sunrisePause) + (v_l7296_delta));
        }
        self.v_r1 = wave(self.pb.time(0.064));
        self.v_r2 = wave(self.pb.time(0.035));
        self.v_t1 = ((0.05) * (self.pb.time(0.08)));
        if pb::truth(
            (if (self.v_frameTimer) > (self.v_speed) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = self.f_coolFrameBuffer();
            let _ = self.f_renderSunMask();
            self.v_frameTimer = 0.0;
        }
        if pb::truth(
            (if (self.v_sunrisePause) > (2500.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_sunrisePause = 0.0;
            self.v_preRender = 4.0;
        }
        f64::NAN
    }
    fn f_initParticles(&mut self) -> f64 {
        let mut v_l3643_i: f64 = f64::NAN;
        let mut v_l3643_sunRadius: f64 = f64::NAN;
        self.v_particles = self.v_pb1.clone();
        self.v_work_particles = self.v_pb2.clone();
        v_l3643_sunRadius = ((-(self.v_sunDiameter)) / (2.0));
        v_l3643_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l3643_i;
                        v_l3643_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l3643_i) < (self.v_MAX_PARTICLES) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = (self.v_particles.clone()).row(f64::trunc(v_l3643_i));
                    let key = f64::trunc(self.v__x);
                    let val = (((self.v_centerX) + (v_l3643_sunRadius))
                        + ({
                            let (__arg0,) = (self.v_sunDiameter,);
                            self.pb.random(__arg0)
                        }));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = (self.v_particles.clone()).row(f64::trunc(v_l3643_i));
                    let key = f64::trunc(self.v__y);
                    let val = (((self.v_centerY) + (v_l3643_sunRadius))
                        + ({
                            let (__arg0,) = (self.v_sunDiameter,);
                            self.pb.random(__arg0)
                        }));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = (self.v_particles.clone()).row(f64::trunc(v_l3643_i));
                    let key = f64::trunc(self.v__dx);
                    let val = 0.0;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = (self.v_particles.clone()).row(f64::trunc(v_l3643_i));
                    let key = f64::trunc(self.v__dy);
                    let val = 0.0;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = (self.v_particles.clone()).row(f64::trunc(v_l3643_i));
                    let key = f64::trunc(self.v__hue);
                    let val = self.pb.random(0.06);
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_initSunMask(&mut self) -> f64 {
        let mut v_l1849_dx: f64 = f64::NAN;
        let mut v_l1849_i: f64 = f64::NAN;
        let mut v_l1849_x: f64 = f64::NAN;
        let mut v_l1849_y: f64 = f64::NAN;
        v_l1849_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1849_i;
                        v_l1849_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1849_i) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                v_l1849_x = ((v_l1849_i) % (self.v_width));
                v_l1849_y = f64::floor(((v_l1849_i) / (self.v_width)));
                v_l1849_x = ((self.v_centerX) - (v_l1849_x));
                v_l1849_y = ((self.v_centerY) - (v_l1849_y));
                v_l1849_dx = f64::sqrt((((v_l1849_x) * (v_l1849_x)) + ((v_l1849_y) * (v_l1849_y))));
                v_l1849_dx = ((if (v_l1849_dx) < (self.v_sunDiameter) {
                    1.0
                } else {
                    0.0
                }) * ((1.0) - ((v_l1849_dx) / (self.v_sunDiameter))));
                let _ = ({
                    let buf = self.v_sunMask.clone();
                    let key = f64::trunc(v_l1849_i);
                    let val = v_l1849_dx;
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_moveParticles(&mut self) -> f64 {
        let mut v_l4523_bri: f64 = f64::NAN;
        let mut v_l4523_dx: f64 = f64::NAN;
        let mut v_l4523_dy: f64 = f64::NAN;
        let mut v_l4523_f: f64 = f64::NAN;
        let mut v_l4523_i: f64 = f64::NAN;
        self.v_drift = ((self.pb.random(2.0)) - (1.0));
        v_l4523_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l4523_i;
                        v_l4523_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l4523_i) < (self.v_numParticles) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l4523_dx = ((((self.v_particles.clone()).row(f64::trunc(v_l4523_i)))
                    .get(f64::trunc(self.v__x)))
                    - ((self.v_centerX) + (self.v_drift)));
                v_l4523_dy = ((((self.v_particles.clone()).row(f64::trunc(v_l4523_i)))
                    .get(f64::trunc(self.v__y)))
                    - ((self.v_centerY) + (self.v_drift)));
                self.v_r =
                    f64::sqrt((((v_l4523_dx) * (v_l4523_dx)) + ((v_l4523_dy) * (v_l4523_dy))));
                v_l4523_f = (if pb::truth((if (self.v_r) > (1.0) { 1.0 } else { 0.0 })) {
                    (((self.v_gravity) / (self.v_r)) * (self.v_r))
                } else {
                    self.v_gravity
                });
                self.v_accel_x = (((v_l4523_f) * (v_l4523_dx)) / (self.v_r));
                self.v_accel_y = (((v_l4523_f) * (v_l4523_dy)) / (self.v_r));
                let _ = ({
                    let buf = (self.v_work_particles.clone()).row(f64::trunc(v_l4523_i));
                    let key = f64::trunc(self.v__dx);
                    let val = pb::clamp(
                        ((((self.v_particles.clone()).row(f64::trunc(v_l4523_i)))
                            .get(f64::trunc(self.v__dx)))
                            + ((self.v_accel_x) / (100.0))),
                        (-(self.v_C)),
                        self.v_C,
                    );
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = (self.v_work_particles.clone()).row(f64::trunc(v_l4523_i));
                    let key = f64::trunc(self.v__dy);
                    let val = pb::clamp(
                        ((((self.v_particles.clone()).row(f64::trunc(v_l4523_i)))
                            .get(f64::trunc(self.v__dy)))
                            + ((self.v_accel_y) / (100.0))),
                        (-(self.v_C)),
                        self.v_C,
                    );
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = (self.v_work_particles.clone()).row(f64::trunc(v_l4523_i));
                    let key = f64::trunc(self.v__x);
                    let val = ((((self.v_particles.clone()).row(f64::trunc(v_l4523_i)))
                        .get(f64::trunc(self.v__x)))
                        + (((self.v_work_particles.clone()).row(f64::trunc(v_l4523_i)))
                            .get(f64::trunc(self.v__dx))));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = (self.v_work_particles.clone()).row(f64::trunc(v_l4523_i));
                    let key = f64::trunc(self.v__y);
                    let val = ((((self.v_particles.clone()).row(f64::trunc(v_l4523_i)))
                        .get(f64::trunc(self.v__y)))
                        + (((self.v_work_particles.clone()).row(f64::trunc(v_l4523_i)))
                            .get(f64::trunc(self.v__dy))));
                    buf.set(key, val)
                });
                if pb::truth(
                    ({
                        let __lhs = (if (((self.v_work_particles.clone())
                            .row(f64::trunc(v_l4523_i)))
                        .get(f64::trunc(self.v__x)))
                            < (0.0)
                        {
                            1.0
                        } else {
                            0.0
                        });
                        if !pb::truth(__lhs) {
                            (if (((self.v_work_particles.clone()).row(f64::trunc(v_l4523_i)))
                                .get(f64::trunc(self.v__x)))
                                >= (self.v_width)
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
                    continue;
                }
                if pb::truth(
                    ({
                        let __lhs = (if (((self.v_work_particles.clone())
                            .row(f64::trunc(v_l4523_i)))
                        .get(f64::trunc(self.v__y)))
                            < (0.0)
                        {
                            1.0
                        } else {
                            0.0
                        });
                        if !pb::truth(__lhs) {
                            (if (((self.v_work_particles.clone()).row(f64::trunc(v_l4523_i)))
                                .get(f64::trunc(self.v__y)))
                                >= (self.v_height)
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
                    continue;
                }
                if pb::truth(
                    (if (self.v_r) >= ((self.v_sunDiameter) * (0.9)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = (self.v_work_particles.clone()).row(f64::trunc(v_l4523_i));
                        let key = f64::trunc(self.v__hue);
                        let val = ((self.v_particles.clone()).row(f64::trunc(v_l4523_i)))
                            .get(f64::trunc(self.v__hue));
                        buf.set(key, val)
                    });
                    v_l4523_bri = ((((self.v_frameBuffer.clone()).row(f64::trunc(
                        ((self.v_work_particles.clone()).row(f64::trunc(v_l4523_i)))
                            .get(f64::trunc(self.v__x)),
                    )))
                    .get(f64::trunc(
                        ((self.v_work_particles.clone()).row(f64::trunc(v_l4523_i)))
                            .get(f64::trunc(self.v__y)),
                    ))) % (1.0));
                    v_l4523_bri = (if pb::truth(v_l4523_bri) {
                        v_l4523_bri
                    } else {
                        0.5
                    });
                    let _ = ({
                        let buf = (self.v_frameBuffer.clone()).row(f64::trunc(
                            ((self.v_work_particles.clone()).row(f64::trunc(v_l4523_i)))
                                .get(f64::trunc(self.v__x)),
                        ));
                        let key = f64::trunc(
                            ((self.v_work_particles.clone()).row(f64::trunc(v_l4523_i)))
                                .get(f64::trunc(self.v__y)),
                        );
                        let val = ((f64::floor(
                            (((((self.v_work_particles.clone()).row(f64::trunc(v_l4523_i)))
                                .get(f64::trunc(self.v__hue)))
                                + (self.v_t1))
                                * (1000.0)),
                        )) + (v_l4523_bri));
                        buf.set(key, val)
                    });
                }
            }
        }
        let _ = self.f_swapParticleBuffers();
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l8134_index: f64,
        mut v_l8134_x: f64,
        mut v_l8134_y: f64,
    ) -> f64 {
        let mut v_l8134_h: f64 = f64::NAN;
        let mut v_l8134_v: f64 = f64::NAN;
        let mut v_l8134_x1: f64 = f64::NAN;
        let mut v_l8134_x2: f64 = f64::NAN;
        v_l8134_x1 = 0.0;
        v_l8134_x2 = 0.0;
        v_l8134_v = 0.0;
        v_l8134_h = 0.0;
        v_l8134_x1 = f64::floor(((v_l8134_x) * (self.v_width)));
        self.v_y1 = f64::floor(((v_l8134_y) * (self.v_height)));
        v_l8134_v =
            ((self.v_frameBuffer.clone()).row(f64::trunc(v_l8134_x1))).get(f64::trunc(self.v_y1));
        v_l8134_h = ((f64::floor(v_l8134_v)) / (1000.0));
        v_l8134_v = ((v_l8134_v) % (1.0));
        let _ = ({
            self.pb.hsv(v_l8134_h, 1.0, v_l8134_v);
            f64::NAN
        });
        f64::NAN
    }
    fn f_renderSunMask(&mut self) -> f64 {
        let mut v_l2342_v1: f64 = f64::NAN;
        let mut v_l2342_v2: f64 = f64::NAN;
        let mut v_l2342_x: f64 = f64::NAN;
        let mut v_l2342_x1: f64 = f64::NAN;
        let mut v_l2342_y: f64 = f64::NAN;
        let mut v_l2342_y1: f64 = f64::NAN;
        v_l2342_y1 = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l2342_y1;
                        v_l2342_y1 += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l2342_y1) < (self.v_height) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if ((v_l2342_y1) + (self.v_sunRise)) >= (self.v_height) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                v_l2342_x1 = 0.0;
                {
                    let mut initial = true;
                    while self.fuel > 0 {
                        self.fuel -= 1;
                        if !initial {
                            let _ = ({
                                let old = v_l2342_x1;
                                v_l2342_x1 += 1.0;
                                old
                            });
                        }
                        initial = false;
                        if !pb::truth(
                            (if (v_l2342_x1) < (self.v_width) {
                                1.0
                            } else {
                                0.0
                            }),
                        ) {
                            break;
                        }
                        v_l2342_v2 = (self.v_sunMask.clone())
                            .get(f64::trunc(((v_l2342_x1) + ((v_l2342_y1) * (self.v_width)))));
                        if pb::truth(v_l2342_v2) {
                            v_l2342_x = ((v_l2342_x1) / (self.v_width));
                            v_l2342_y = ((v_l2342_y1) / (self.v_height));
                            v_l2342_v1 = (((wave((((v_l2342_x) * (self.v_r1)) + (v_l2342_y))))
                                + (pb::triangle(((v_l2342_x) - ((v_l2342_y) * (self.v_r2))))))
                                + (wave(v_l2342_v2)));
                            v_l2342_v1 = ((v_l2342_v1) / (3.0));
                            v_l2342_v1 = (((v_l2342_v1) * (v_l2342_v1)) * (v_l2342_v1));
                            let _ = ({
                                let buf = (self.v_frameBuffer.clone()).row(f64::trunc(v_l2342_x1));
                                let key = f64::trunc(((v_l2342_y1) + (self.v_sunRise)));
                                let val = ((f64::floor((((0.2) * (v_l2342_v1)) * (1000.0))))
                                    + (((v_l2342_v2) * (v_l2342_v1)) * (4.0)));
                                buf.set(key, val)
                            });
                        }
                    }
                }
            }
        }
        f64::NAN
    }
    fn f_sliderMakeTheSunRise(&mut self, mut v_l1650_v: f64) -> f64 {
        self.v_preRender = 2.0;
        f64::NAN
    }
    fn f_swapParticleBuffers(&mut self) -> f64 {
        let mut v_l4148_tmp: Grid = Default::default();
        v_l4148_tmp = self.v_work_particles.clone();
        self.v_work_particles = self.v_particles.clone();
        self.v_particles = v_l4148_tmp.clone();
        f64::NAN
    }
}
