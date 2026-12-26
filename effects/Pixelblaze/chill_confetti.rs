// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/vm9GxbDsrmnxedBKJ
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: a8865a9a2673e06789a2c3088925353e57f4a0a9fdebd8ef53d2717f71f8d63c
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
    id: "pixelblaze:a8865a9a2673e06789a2c3088925353e57f4a0a9fdebd8ef53d2717f71f8d63c",
    name: "chill confetti",
    source: "Pixelblaze",
    sha256: Some("a8865a9a2673e06789a2c3088925353e57f4a0a9fdebd8ef53d2717f71f8d63c"),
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
    v_currentHue: f64,
    v_drawDelay: f64,
    v_drawTimer: f64,
    v_fadeDelay: f64,
    v_fadeTimer: f64,
    v_fadeValue: f64,
    v_hueStep: f64,
    v_i: f64,
    v_pixel_h: Buffer,
    v_pixel_v: Buffer,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_currentHue = f64::NAN;
        self.v_drawDelay = f64::NAN;
        self.v_drawTimer = f64::NAN;
        self.v_fadeDelay = f64::NAN;
        self.v_fadeTimer = f64::NAN;
        self.v_fadeValue = f64::NAN;
        self.v_hueStep = f64::NAN;
        self.v_i = f64::NAN;
        self.v_pixel_h = Buffer::zeros(132.0);
        self.v_pixel_v = Buffer::zeros(132.0);
        self.v_fadeDelay = 100.0;
        self.v_fadeTimer = 0.0;
        self.v_fadeValue = 0.85;
        self.v_drawDelay = 75.0;
        self.v_drawTimer = 0.0;
        self.v_hueStep = 0.004;
        self.v_currentHue = self.pb.random(1.0);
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
    fn f_beforeRender(&mut self, mut v_l402_delta: f64) -> f64 {
        self.v_fadeTimer = ((self.v_fadeTimer) + (v_l402_delta));
        if pb::truth(
            (if (self.v_fadeTimer) > (self.v_fadeDelay) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_fadeTimer = 0.0;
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
                    if !pb::truth((if (self.v_i) < (132.0) { 1.0 } else { 0.0 })) {
                        break;
                    }
                    let _ = ({
                        let buf = self.v_pixel_v.clone();
                        let key = self.v_i;
                        let val = (((self.v_pixel_v.clone()).get(self.v_i)) * (self.v_fadeValue));
                        buf.set(key, val)
                    });
                }
            }
        }
        self.v_drawTimer = ((self.v_drawTimer) + (v_l402_delta));
        if pb::truth(
            (if (self.v_drawTimer) > (self.v_drawDelay) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_drawTimer = 0.0;
            self.v_i = f64::floor(self.pb.random(132.0));
            let _ = ({
                let buf = self.v_pixel_h.clone();
                let key = self.v_i;
                let val = ((((self.v_currentHue) + (self.pb.random(0.1))) - (0.05)) % (1.0));
                buf.set(key, val)
            });
            let _ = ({
                let buf = self.v_pixel_v.clone();
                let key = self.v_i;
                let val = 1.0;
                buf.set(key, val)
            });
            self.v_currentHue = ((self.v_currentHue) + (self.v_hueStep));
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l905_index: f64) -> f64 {
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                (self.v_pixel_h.clone()).get(v_l905_index),
                1.0,
                (self.v_pixel_v.clone()).get(v_l905_index),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
