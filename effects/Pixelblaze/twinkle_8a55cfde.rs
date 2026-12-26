// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/JbvEwtvph5WWdvbM5
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 8a55cfde3f74990d34f25c87ad830ae2c44b9d8a9984a40b0b17ad6e44c1f4aa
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
    id: "pixelblaze:8a55cfde3f74990d34f25c87ad830ae2c44b9d8a9984a40b0b17ad6e44c1f4aa",
    name: "Twinkle",
    source: "Pixelblaze",
    sha256: Some("a9f7b04c1b6af3c96300fdef7b28887d9a8d9779abcb6a3684613de6f25b2ef1"),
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
    v_a: f64,
    v_graph_factor: f64,
    v_h: f64,
    v_i: f64,
    v_livecount: f64,
    v_max_new: f64,
    v_numnew: f64,
    v_px: f64,
    v_pxTime: Buffer,
    v_s: f64,
    v_secondcolor: f64,
    v_seg_len: f64,
    v_segct: f64,
    v_segments: f64,
    v_spawn_ct: f64,
    v_spawn_interval: f64,
    v_timer: f64,
    v_twinkle_len: f64,
    v_v: Buffer,
    v_x: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_a = f64::NAN;
        self.v_graph_factor = f64::NAN;
        self.v_h = f64::NAN;
        self.v_i = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_max_new = f64::NAN;
        self.v_numnew = f64::NAN;
        self.v_px = f64::NAN;
        self.v_s = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_seg_len = f64::NAN;
        self.v_segct = f64::NAN;
        self.v_segments = f64::NAN;
        self.v_spawn_ct = f64::NAN;
        self.v_spawn_interval = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_twinkle_len = f64::NAN;
        self.v_x = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_twinkle_len = 1800.0;
        self.v_spawn_interval = 160.0;
        self.v_max_new = 16.0;
        self.v_segments = self.v_max_new;
        self.v_graph_factor = 8.0;
        self.v_spawn_ct = 0.0;
        self.v_segct = 0.0;
        self.v_seg_len = ((132.0) / (self.v_segments));
        self.v_v = Buffer::zeros(132.0);
        self.v_pxTime = Buffer::zeros(132.0);
        let _ = ({
            self.v_x = 0.0;
            self.v_x
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_x;
                        self.v_x += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (self.v_x) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_v.clone();
                    let key = self.v_x;
                    let val = 0.0;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_pxTime.clone();
                    let key = self.v_x;
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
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
    fn f_beforeRender(&mut self, mut v_l504_delta: f64) -> f64 {
        let _ = ({
            self.v_a = 0.0;
            self.v_a
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = self.v_a;
                        self.v_a += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (self.v_a) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth(
                    (if ((self.v_pxTime.clone()).get(self.v_a)) > (self.v_twinkle_len) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_pxTime.clone();
                        let key = self.v_a;
                        let val = 0.0;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_v.clone();
                        let key = self.v_a;
                        let val = 0.0;
                        buf.set(key, val)
                    });
                }
                if pb::truth(
                    (if ((self.v_pxTime.clone()).get(self.v_a)) > (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_v.clone();
                        let key = self.v_a;
                        let val = ({
                            let arg_0: f64 = ({
                                let arg_0: f64 = (self.v_pxTime.clone()).get(self.v_a);
                                self.f_timeToX(arg_0)
                            });
                            self.f_pixelVal(arg_0)
                        });
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_pxTime.clone();
                        let key = self.v_a;
                        let val = ((buf.get(key)) + (v_l504_delta));
                        buf.set(key, val)
                    });
                }
            }
        }
        if pb::truth(
            (if (self.v_spawn_ct) > (self.v_spawn_interval) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_numnew = pb::round(
                ({
                    let (__arg0,) = (self.v_max_new,);
                    self.pb.random(__arg0)
                }),
            );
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
                        (if (self.v_i) < (self.v_numnew) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        break;
                    }
                    self.v_px = pb::round(
                        (({
                            let (__arg0,) = (self.v_seg_len,);
                            self.pb.random(__arg0)
                        }) + ((self.v_seg_len) * (self.v_segct))),
                    );
                    if pb::truth((if (self.v_px) < (132.0) { 1.0 } else { 0.0 })) {
                        let _ = ({
                            let buf = self.v_pxTime.clone();
                            let key = self.v_px;
                            let val = v_l504_delta;
                            buf.set(key, val)
                        });
                    }
                    if pb::truth(
                        (if (self.v_segct) < ((self.v_segments) - (1.0)) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        let _ = ({
                            let old = self.v_segct;
                            self.v_segct += 1.0;
                            old
                        });
                    } else {
                        self.v_segct = 0.0;
                    }
                }
            }
            self.v_spawn_ct = 0.0;
        } else {
            self.v_spawn_ct = ((self.v_spawn_ct) + (v_l504_delta));
        }
        f64::NAN
    }
    fn f_pixelVal(&mut self, mut v_l382_xval: f64) -> f64 {
        return (((2.2)
            * ({
                let (__x, __y): (f64, f64) = (((1.2) * (v_l382_xval)), 2.0);
                if __x.abs() == 1.0 && !__y.is_finite() {
                    f64::NAN
                } else {
                    pow(__x, __y)
                }
            }))
            * ({
                let (__x, __y): (f64, f64) =
                    (std::f64::consts::E, ((-(1.0)) * ((1.2) * (v_l382_xval))));
                if __x.abs() == 1.0 && !__y.is_finite() {
                    f64::NAN
                } else {
                    pow(__x, __y)
                }
            }));
        f64::NAN
    }
    fn f_render(&mut self, mut v_l1353_index: f64) -> f64 {
        self.v_h = 0.66;
        self.v_s = 0.2;
        let _ = ({
            let (__arg0, __arg1, __arg2) =
                (self.v_h, self.v_s, (self.v_v.clone()).get(v_l1353_index));
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_timeToX(&mut self, mut v_l315_time: f64) -> f64 {
        return (((v_l315_time) / (self.v_twinkle_len)) * (self.v_graph_factor));
        f64::NAN
    }
}
