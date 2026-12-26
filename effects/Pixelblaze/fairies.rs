// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/Mbd5ms4DRX7wLCP8b
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 9c4abaea1a2ba031b76bbc488766ec7c8a3718f519a324820d9eb9bb1b82ad87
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
    id: "pixelblaze:9c4abaea1a2ba031b76bbc488766ec7c8a3718f519a324820d9eb9bb1b82ad87",
    name: "_Fairies",
    source: "Pixelblaze",
    sha256: Some("812b81df0e8b46a518843e1a7af391bd33d028e81fdef542fbc1556135730eff"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Speed", "number", 0, 100, 50),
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
    v_base_sparklife: f64,
    v_decay_this_round: f64,
    v_i: f64,
    v_livecount: f64,
    v_numFairies: f64,
    v_numSparks: f64,
    v_numTotal: f64,
    v_pixels: Buffer,
    v_pixels_sat: Buffer,
    v_ptr: f64,
    v_sat: f64,
    v_secondcolor: f64,
    v_sparkColor: Buffer,
    v_sparkHue: f64,
    v_sparkX: Buffer,
    v_sparklife: Buffer,
    v_sparks: Buffer,
    v_timer: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_base_sparklife = f64::NAN;
        self.v_decay_this_round = f64::NAN;
        self.v_i = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_numFairies = f64::NAN;
        self.v_numSparks = f64::NAN;
        self.v_numTotal = f64::NAN;
        self.v_ptr = f64::NAN;
        self.v_sat = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_sparkHue = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_sparkHue = 0.85;
        self.v_numFairies = f64::floor(((1.0) + ((132.0) / (2.0))));
        self.v_numSparks = f64::floor(((1.0) + ((132.0) / (16.0))));
        self.v_numTotal = ((self.v_numFairies) + (self.v_numSparks));
        self.v_sparks = Buffer::zeros(self.v_numTotal);
        self.v_sparkX = Buffer::zeros(self.v_numTotal);
        self.v_sparklife = Buffer::zeros(self.v_numTotal);
        self.v_sparkColor = Buffer::zeros(self.v_numTotal);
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
                    (if (self.v_i) < (self.v_numTotal) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                if pb::truth(
                    (if (self.v_i) < (self.v_numFairies) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_sparkColor.clone();
                        let key = f64::trunc(self.v_i);
                        let val = 0.0;
                        buf.set(key, val)
                    });
                } else {
                    let _ = ({
                        let buf = self.v_sparkColor.clone();
                        let key = f64::trunc(self.v_i);
                        let val = 1.0;
                        buf.set(key, val)
                    });
                }
            }
        }
        self.v_pixels = Buffer::zeros(132.0);
        self.v_pixels_sat = Buffer::zeros(132.0);
        self.v_base_sparklife = 4000.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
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
            self.f_render(arg_0)
        });
    }
}
impl Kernel {
    fn f__map(
        &mut self,
        mut v_l1232_x: f64,
        mut v_l1232_in_min: f64,
        mut v_l1232_in_max: f64,
        mut v_l1232_out_min: f64,
        mut v_l1232_out_max: f64,
    ) -> f64 {
        return (((((v_l1232_x) - (v_l1232_in_min)) * ((v_l1232_out_max) - (v_l1232_out_min)))
            / ((v_l1232_in_max) - (v_l1232_in_min)))
            + (v_l1232_out_min));
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l1363_delta: f64) -> f64 {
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
                    (if (self.v_i) < (self.v_numTotal) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                self.v_decay_this_round = ({
                    let arg_0: f64 = v_l1363_delta;
                    let arg_2: f64 = (self.v_sparklife.clone()).get(f64::trunc(self.v_i));
                    self.f__map(arg_0, 0.0, arg_2, 0.0, 1.0)
                });
                if pb::truth(
                    (if ((self.v_sparks.clone()).get(f64::trunc(self.v_i))) <= (0.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_sparkX.clone();
                        let key = f64::trunc(self.v_i);
                        let val = self.pb.random(132.0);
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_sparks.clone();
                        let key = f64::trunc(self.v_i);
                        let val = 1.0;
                        buf.set(key, val)
                    });
                    if pb::truth(
                        (if ((self.v_sparkColor.clone()).get(f64::trunc(self.v_i))) < (1.0) {
                            1.0
                        } else {
                            0.0
                        }),
                    ) {
                        let _ = ({
                            let buf = self.v_sparklife.clone();
                            let key = f64::trunc(self.v_i);
                            let val = ({
                                let arg_0: f64 = self.pb.random(1.0);
                                let arg_3: f64 = ((self.v_base_sparklife) * (0.8));
                                let arg_4: f64 = ((self.v_base_sparklife) * (1.2));
                                self.f__map(arg_0, 0.0, 1.0, arg_3, arg_4)
                            });
                            buf.set(key, val)
                        });
                    } else {
                        let _ = ({
                            let buf = self.v_sparklife.clone();
                            let key = f64::trunc(self.v_i);
                            let val = ({
                                let arg_0: f64 = self.pb.random(1.0);
                                let arg_3: f64 = ((self.v_base_sparklife) * (0.2));
                                let arg_4: f64 = ((self.v_base_sparklife) * (0.4));
                                self.f__map(arg_0, 0.0, 1.0, arg_3, arg_4)
                            });
                            buf.set(key, val)
                        });
                    }
                } else {
                    let _ = ({
                        let buf = self.v_sparks.clone();
                        let key = f64::trunc(self.v_i);
                        let val = ((buf.get(key)) - (self.v_decay_this_round));
                        buf.set(key, val)
                    });
                }
                self.v_ptr = (self.v_sparkX.clone()).get(f64::trunc(self.v_i));
                if pb::truth(
                    (if ((self.v_sparkColor.clone()).get(f64::trunc(self.v_i))) < (1.0) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    let _ = ({
                        let buf = self.v_pixels.clone();
                        let key = f64::trunc(self.v_ptr);
                        let val = (self.v_sparks.clone()).get(f64::trunc(self.v_i));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_pixels_sat.clone();
                        let key = f64::trunc(self.v_ptr);
                        let val = 1.0;
                        buf.set(key, val)
                    });
                } else {
                    let _ = ({
                        let buf = self.v_pixels.clone();
                        let key = f64::trunc(self.v_ptr);
                        let val = (self.v_sparks.clone()).get(f64::trunc(self.v_i));
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_pixels_sat.clone();
                        let key = f64::trunc(self.v_ptr);
                        let val = 0.0;
                        buf.set(key, val)
                    });
                }
            }
        }
        f64::NAN
    }
    fn f_hsvPickerPrimaryColor(
        &mut self,
        mut v_l412_h: f64,
        mut v_l412_s: f64,
        mut v_l412_v: f64,
    ) -> f64 {
        self.v_sparkHue = v_l412_h;
        f64::NAN
    }
    fn f_render(&mut self, mut v_l2261_index: f64) -> f64 {
        self.v_v = (self.v_pixels.clone()).get(f64::trunc(v_l2261_index));
        self.v_sat = (self.v_pixels_sat.clone()).get(f64::trunc(v_l2261_index));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_sparkHue, self.v_sat, ((self.v_v) * (self.v_v)));
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_seed(&mut self) -> f64 {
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
                    (if (self.v_i) < (self.v_numSparks) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_sparkX.clone();
                    let key = f64::trunc(self.v_i);
                    let val = self.pb.random(132.0);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_sparks.clone();
                    let key = f64::trunc(self.v_i);
                    let val = self.pb.random(1.0);
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_sparklife.clone();
                    let key = f64::trunc(self.v_i);
                    let val = ({
                        let (__arg0,) = (self.v_base_sparklife,);
                        self.pb.random(__arg0)
                    });
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l956_v: f64) -> f64 {
        self.v_base_sparklife = ({
            let arg_0: f64 = v_l956_v;
            self.f__map(arg_0, 0.0, 1.0, 1500.0, 8000.0)
        });
        f64::NAN
    }
}
