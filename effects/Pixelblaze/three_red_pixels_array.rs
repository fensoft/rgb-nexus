// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/dSW5GmKuNqBLiXB6L
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 26ef02f5bce5ec1f34f8eae4c1b55c9231c952483623310dc77e481315e251c4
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
    id: "pixelblaze:26ef02f5bce5ec1f34f8eae4c1b55c9231c952483623310dc77e481315e251c4",
    name: "Three Red Pixels (array)",
    source: "Pixelblaze",
    sha256: Some("26ef02f5bce5ec1f34f8eae4c1b55c9231c952483623310dc77e481315e251c4"),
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
    v_blueHue: f64,
    v_h: f64,
    v_pixels: Buffer,
    v_position: f64,
    v_redHue: f64,
    v_s: f64,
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
        self.v_blueHue = f64::NAN;
        self.v_h = f64::NAN;
        self.v_position = f64::NAN;
        self.v_redHue = f64::NAN;
        self.v_s = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_v = f64::NAN;
        self.v_pixels = Buffer::zeros(132.0);
        self.v_position = 0.0;
        self.v_speed = 10.0;
        self.v_blueHue = ((2.0) / (3.0));
        self.v_redHue = ((0.0) / (3.0));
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
    fn f_beforeRender(&mut self, mut v_l515_delta: f64) -> f64 {
        let mut v_l515_i: f64 = f64::NAN;
        let mut v_l515_pixelIndex: f64 = f64::NAN;
        let _ = ({
            let arg_0: f64 = self.v_blueHue;
            self.f_setStrip(arg_0)
        });
        self.v_position = ((self.v_position) + (((self.v_speed) * (v_l515_delta)) / (1000.0)));
        self.v_position = ((self.v_position) % (132.0));
        let _ = ({
            v_l515_i = 0.0;
            v_l515_i
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l515_i;
                        v_l515_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l515_i) < (3.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                v_l515_pixelIndex =
                    f64::floor(((self.v_position) + (((v_l515_i) * (132.0)) / (3.0))));
                v_l515_pixelIndex = ((v_l515_pixelIndex) % (132.0));
                let _ = ({
                    let arg_0: f64 = v_l515_pixelIndex;
                    let arg_1: f64 = self.v_redHue;
                    self.f_setPixel(arg_0, arg_1)
                });
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l1864_index: f64) -> f64 {
        self.v_h = (self.v_pixels.clone()).get(v_l1864_index);
        self.v_s = 1.0;
        self.v_v = 1.0;
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_setPixel(&mut self, mut v_l265_index: f64, mut v_l265_color: f64) -> f64 {
        let _ = ({
            let buf = self.v_pixels.clone();
            let key = v_l265_index;
            let val = v_l265_color;
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_setStrip(&mut self, mut v_l359_color: f64) -> f64 {
        let mut v_l359_i: f64 = f64::NAN;
        let _ = ({
            v_l359_i = 0.0;
            v_l359_i
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l359_i;
                        v_l359_i += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth((if (v_l359_i) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let arg_0: f64 = v_l359_i;
                    let arg_1: f64 = v_l359_color;
                    self.f_setPixel(arg_0, arg_1)
                });
            }
        }
        f64::NAN
    }
}
