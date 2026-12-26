// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/Eb5ieNq4Zit92SoQb
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 9c8e6695436d1636639daf76122e8ffb117161539efb4b4e38b6f900bf9cb6b4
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
    id: "pixelblaze:9c8e6695436d1636639daf76122e8ffb117161539efb4b4e38b6f900bf9cb6b4",
    name: "Complements 3D",
    source: "Pixelblaze",
    sha256: Some("9c8e6695436d1636639daf76122e8ffb117161539efb4b4e38b6f900bf9cb6b4"),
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
    v_colorPercent: f64,
    v_i: f64,
    v_percentDim: f64,
    v_position: f64,
    v_rgb1: Buffer,
    v_rgb2: Buffer,
    v_speed: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_colorPercent = f64::NAN;
        self.v_i = f64::NAN;
        self.v_percentDim = f64::NAN;
        self.v_position = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_speed = 10000.0;
        self.v_colorPercent = ((1.0) / (2.0));
        self.v_percentDim = 0.7;
        self.v_position = 0.0;
        self.v_rgb1 = Buffer::zeros(3.0);
        self.v_rgb2 = Buffer::zeros(3.0);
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
    fn f_beforeRender(&mut self, mut v_l1100_delta: f64) -> f64 {
        self.v_position = ((self.v_position) + ((v_l1100_delta) / (self.v_speed)));
        if pb::truth((if (self.v_position) > (1.0) { 1.0 } else { 0.0 })) {
            self.v_position = 0.0;
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l1205_index: f64) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l1205_index;
            let arg_1: f64 = ((v_l1205_index) / (132.0));
            let arg_2: f64 = ((v_l1205_index) / (132.0));
            let arg_3: f64 = ((v_l1205_index) / (132.0));
            self.f_render3D(arg_0, arg_1, arg_2, arg_3)
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l1305_index: f64,
        mut v_l1305_x: f64,
        mut v_l1305_y: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l1305_index;
            let arg_1: f64 = v_l1305_x;
            let arg_2: f64 = v_l1305_x;
            let arg_3: f64 = v_l1305_y;
            self.f_render3D(arg_0, arg_1, arg_2, arg_3)
        });
        f64::NAN
    }
    fn f_render3D(
        &mut self,
        mut v_l1368_index: f64,
        mut v_l1368_x: f64,
        mut v_l1368_y: f64,
        mut v_l1368_z: f64,
    ) -> f64 {
        let mut v_l1368_i: f64 = f64::NAN;
        let _ = ({
            let arg_0: f64 = self.v_position;
            self.f_rgb2hsv(arg_0, 1.0, 1.0)
        });
        v_l1368_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1368_i;
                        v_l1368_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1368_i) < (3.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_rgb2.clone();
                    let key = v_l1368_i;
                    let val = (self.v_rgb1.clone()).get(v_l1368_i);
                    buf.set(key, val)
                });
            }
        }
        let _ = ({
            let arg_0: f64 = ((self.v_position) + (self.v_colorPercent));
            self.f_rgb2hsv(arg_0, 1.0, 1.0)
        });
        v_l1368_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1368_i;
                        v_l1368_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1368_i) < (3.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_rgb1.clone();
                    let key = v_l1368_i;
                    let val = (((self.v_rgb2.clone()).get(v_l1368_i))
                        + ((((self.v_rgb1.clone()).get(v_l1368_i))
                            - ((self.v_rgb2.clone()).get(v_l1368_i)))
                            * (v_l1368_z)));
                    buf.set(key, val)
                });
            }
        }
        v_l1368_i = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1368_i;
                        v_l1368_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l1368_i) < (3.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                if pb::truth((if (v_l1368_z) < (0.5) { 1.0 } else { 0.0 })) {
                    let _ = ({
                        let buf = self.v_rgb1.clone();
                        let key = v_l1368_i;
                        let val = ((buf.get(key))
                            * ((1.0) - (((v_l1368_z) * (2.0)) * (self.v_percentDim))));
                        buf.set(key, val)
                    });
                } else {
                    let _ = ({
                        let buf = self.v_rgb1.clone();
                        let key = v_l1368_i;
                        let val = ((buf.get(key))
                            * (((1.0) - (self.v_percentDim))
                                + (((v_l1368_z) - (0.5))
                                    * (((v_l1368_z) * (2.0)) * (self.v_percentDim)))));
                        buf.set(key, val)
                    });
                }
            }
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                (self.v_rgb1.clone()).get(0.0),
                (self.v_rgb1.clone()).get(1.0),
                (self.v_rgb1.clone()).get(2.0),
            );
            self.pb.rgb(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_rgb2hsv(&mut self, mut v_l334_h: f64, mut v_l334_s: f64, mut v_l334_v: f64) -> f64 {
        let mut v_l334_d0: f64 = f64::NAN;
        let mut v_l334_d1: f64 = f64::NAN;
        let mut v_l334_d2: f64 = f64::NAN;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !pb::truth((if (v_l334_h) < (0.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let old = v_l334_h;
                    v_l334_h += 1.0;
                    old
                });
            }
        }
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !pb::truth((if (v_l334_h) >= (1.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let old = v_l334_h;
                    v_l334_h -= 1.0;
                    old
                });
            }
        }
        if pb::truth((if (v_l334_s) == (0.0) { 1.0 } else { 0.0 })) {
            let _ = ({
                let buf = self.v_rgb1.clone();
                let key = 0.0;
                let val = v_l334_v;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_rgb1.clone();
                let key = 1.0;
                let val = v_l334_v;
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_rgb1.clone();
                let key = 2.0;
                let val = v_l334_v;
                buf.set(key, val)
            });
        } else {
            v_l334_h = ((v_l334_h) * (6.0));
            self.v_i = f64::floor(v_l334_h);
            v_l334_d0 = ((v_l334_v) * ((1.0) - (v_l334_s)));
            v_l334_d1 = ((v_l334_v) * ((1.0) - ((v_l334_s) * ((v_l334_h) - (self.v_i)))));
            v_l334_d2 = ((v_l334_v) * ((1.0) - ((v_l334_s) * ((1.0) - ((v_l334_h) - (self.v_i))))));
            if pb::truth((if (self.v_i) == (0.0) { 1.0 } else { 0.0 })) {
                let _ = ({
                    let buf = self.v_rgb1.clone();
                    let key = 0.0;
                    let val = v_l334_v;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_rgb1.clone();
                    let key = 1.0;
                    let val = v_l334_d2;
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_rgb1.clone();
                    let key = 2.0;
                    let val = v_l334_d0;
                    buf.set(key, val)
                });
            } else {
                if pb::truth((if (self.v_i) == (1.0) { 1.0 } else { 0.0 })) {
                    let _ = ({
                        let buf = self.v_rgb1.clone();
                        let key = 0.0;
                        let val = v_l334_d1;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_rgb1.clone();
                        let key = 1.0;
                        let val = v_l334_v;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_rgb1.clone();
                        let key = 2.0;
                        let val = v_l334_d0;
                        buf.set(key, val)
                    });
                } else {
                    if pb::truth((if (self.v_i) == (2.0) { 1.0 } else { 0.0 })) {
                        let _ = ({
                            let buf = self.v_rgb1.clone();
                            let key = 0.0;
                            let val = v_l334_d0;
                            buf.set(key, val)
                        });
                        let _ = ({
                            let buf = self.v_rgb1.clone();
                            let key = 1.0;
                            let val = v_l334_v;
                            buf.set(key, val)
                        });
                        let _ = ({
                            let buf = self.v_rgb1.clone();
                            let key = 2.0;
                            let val = v_l334_d2;
                            buf.set(key, val)
                        });
                    } else {
                        if pb::truth((if (self.v_i) == (3.0) { 1.0 } else { 0.0 })) {
                            let _ = ({
                                let buf = self.v_rgb1.clone();
                                let key = 0.0;
                                let val = v_l334_d0;
                                buf.set(key, val)
                            });
                            let _ = ({
                                let buf = self.v_rgb1.clone();
                                let key = 1.0;
                                let val = v_l334_d1;
                                buf.set(key, val)
                            });
                            let _ = ({
                                let buf = self.v_rgb1.clone();
                                let key = 2.0;
                                let val = v_l334_v;
                                buf.set(key, val)
                            });
                        } else {
                            if pb::truth((if (self.v_i) == (4.0) { 1.0 } else { 0.0 })) {
                                let _ = ({
                                    let buf = self.v_rgb1.clone();
                                    let key = 0.0;
                                    let val = v_l334_d2;
                                    buf.set(key, val)
                                });
                                let _ = ({
                                    let buf = self.v_rgb1.clone();
                                    let key = 1.0;
                                    let val = v_l334_d0;
                                    buf.set(key, val)
                                });
                                let _ = ({
                                    let buf = self.v_rgb1.clone();
                                    let key = 2.0;
                                    let val = v_l334_v;
                                    buf.set(key, val)
                                });
                            } else {
                                let _ = ({
                                    let buf = self.v_rgb1.clone();
                                    let key = 0.0;
                                    let val = v_l334_v;
                                    buf.set(key, val)
                                });
                                let _ = ({
                                    let buf = self.v_rgb1.clone();
                                    let key = 1.0;
                                    let val = v_l334_d0;
                                    buf.set(key, val)
                                });
                                let _ = ({
                                    let buf = self.v_rgb1.clone();
                                    let key = 2.0;
                                    let val = v_l334_d1;
                                    buf.set(key, val)
                                });
                            }
                        }
                    }
                }
            }
        }
        f64::NAN
    }
}
