// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/wvCvKzC3y24NsDvWP
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: f1efb83f48bbd5f47a013964ce73700a94fec6b7f40d26e09e1861174948c620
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
    id: "pixelblaze:f1efb83f48bbd5f47a013964ce73700a94fec6b7f40d26e09e1861174948c620",
    name: "Rainbow Comet",
    source: "Pixelblaze",
    sha256: Some("f1efb83f48bbd5f47a013964ce73700a94fec6b7f40d26e09e1861174948c620"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Speed", "number", 0, 100, 50),
        Parameter::new("pb1", "Fade", "number", 0, 100, 50),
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
    v_end: f64,
    v_fade: f64,
    v_hue: f64,
    v_i: f64,
    v_idx: f64,
    v_lastidx: f64,
    v_pixelshue: Buffer,
    v_pixelssat: Buffer,
    v_pixelsval: Buffer,
    v_pos: f64,
    v_speed: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_end = f64::NAN;
        self.v_fade = f64::NAN;
        self.v_hue = f64::NAN;
        self.v_i = f64::NAN;
        self.v_idx = f64::NAN;
        self.v_lastidx = f64::NAN;
        self.v_pos = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_v = f64::NAN;
        self.v_pixelsval = Buffer::zeros(132.0);
        self.v_pixelshue = Buffer::zeros(132.0);
        self.v_pixelssat = Buffer::zeros(132.0);
        self.v_speed = 0.06;
        self.v_fade = 0.9;
        self.v_lastidx = 0.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderSpeed(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderFade(arg_0)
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
    fn f_beforeRender(&mut self, mut v_l234_delta: f64) -> f64 {
        self.v_hue = self.pb.time(0.14);
        self.v_pos = pb::triangle(
            ({
                let (__arg0,) = (self.v_speed,);
                self.pb.time(__arg0)
            }),
        );
        self.v_idx = f64::floor(((self.v_pos) * (132.0)));
        self.v_i = min(self.v_lastidx, self.v_idx);
        self.v_end = max(self.v_lastidx, self.v_idx);
        if pb::truth(
            (if ((self.v_end) - (self.v_i)) < ((132.0) - (3.0)) {
                1.0
            } else {
                0.0
            }),
        ) {
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !pb::truth((if (self.v_i) <= (self.v_end) { 1.0 } else { 0.0 })) {
                        break;
                    }
                    let _ = ({
                        let buf = self.v_pixelsval.clone();
                        let key = self.v_i;
                        let val = 1.0;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_pixelshue.clone();
                        let key = self.v_i;
                        let val = self.v_hue;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let buf = self.v_pixelssat.clone();
                        let key = self.v_i;
                        let val = 0.8;
                        buf.set(key, val)
                    });
                    let _ = ({
                        let old = self.v_i;
                        self.v_i += 1.0;
                        old
                    });
                }
            }
        }
        self.v_lastidx = self.v_idx;
        f64::NAN
    }
    fn f_render(&mut self, mut v_l807_index: f64) -> f64 {
        self.v_v = (self.v_pixelsval.clone()).get(v_l807_index);
        self.v_v = ((self.v_v) * (self.v_v));
        let _ = ({
            let buf = self.v_pixelshue.clone();
            let key = v_l807_index;
            let val = ((buf.get(key)) - (0.01));
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_pixelssat.clone();
            let key = v_l807_index;
            let val = ((buf.get(key)) * (1.1));
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_pixelssat.clone();
            let key = v_l807_index;
            let val = (if pb::truth(
                (if ((self.v_pixelssat.clone()).get(v_l807_index)) > (1.0) {
                    1.0
                } else {
                    0.0
                }),
            ) {
                1.0
            } else {
                (self.v_pixelssat.clone()).get(v_l807_index)
            });
            buf.set(key, val)
        });
        let _ = ({
            let buf = self.v_pixelsval.clone();
            let key = v_l807_index;
            let val = max(
                0.0,
                (((self.v_pixelsval.clone()).get(v_l807_index)) * (self.v_fade)),
            );
            buf.set(key, val)
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                (self.v_pixelshue.clone()).get(v_l807_index),
                (self.v_pixelssat.clone()).get(v_l807_index),
                self.v_v,
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_sliderFade(&mut self, mut v_l177_v: f64) -> f64 {
        self.v_fade = ((1.0) - ((v_l177_v) / (20.0)));
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l129_v: f64) -> f64 {
        self.v_speed = (((1.1) - (v_l129_v)) / (3.0));
        f64::NAN
    }
}
