// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/AvayCBDKbhHvM3RJG
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: ee8f0867df3634d6e5ed6ca9e1b20a0a94c3a7caefea72f86a65f0a6b3ef5c0f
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
    id: "pixelblaze:ee8f0867df3634d6e5ed6ca9e1b20a0a94c3a7caefea72f86a65f0a6b3ef5c0f",
    name: "lightning ZAP!",
    source: "Pixelblaze",
    sha256: Some("ee8f0867df3634d6e5ed6ca9e1b20a0a94c3a7caefea72f86a65f0a6b3ef5c0f"),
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
    v_boltMax: f64,
    v_boltMin: f64,
    v_boltSize: f64,
    v_delayFactor: f64,
    v_fade: f64,
    v_i: f64,
    v_pixels: Buffer,
    v_resetDelayFactor: f64,
    v_timer: f64,
    v_v: f64,
    v_x: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_boltMax = f64::NAN;
        self.v_boltMin = f64::NAN;
        self.v_boltSize = f64::NAN;
        self.v_delayFactor = f64::NAN;
        self.v_fade = f64::NAN;
        self.v_i = f64::NAN;
        self.v_resetDelayFactor = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_x = f64::NAN;
        self.v_boltMin = f64::floor(((132.0) / (15.0)));
        self.v_boltMax = f64::ceil(((132.0) / (6.0)));
        self.v_delayFactor = 15.0;
        self.v_resetDelayFactor = 1000.0;
        self.v_fade = 15.0;
        self.v_pixels = Buffer::zeros(132.0);
        self.v_x = 0.0;
        self.v_timer = 0.0;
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
    fn f_beforeRender(&mut self, mut v_l156_delta: f64) -> f64 {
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
                    let buf = self.v_pixels.clone();
                    let key = self.v_i;
                    let val = ((buf.get(key))
                        - (((((self.v_pixels.clone()).get(self.v_i)) * (self.v_fade))
                            * ((v_l156_delta) / (1000.0)))
                            + (f64::from(pb::int(1.0).wrapping_shr(pb::int(16.0) as u32)))));
                    buf.set(key, val)
                });
            }
        }
        self.v_timer = ((self.v_timer) - (v_l156_delta));
        if pb::truth((if (self.v_timer) <= (0.0) { 1.0 } else { 0.0 })) {
            self.v_boltSize = ((self.v_boltMin)
                + ({
                    let (__arg0,) = (((self.v_boltMax) - (self.v_boltMin)),);
                    self.pb.random(__arg0)
                }));
            {
                let mut initial = true;
                while self.fuel > 0 {
                    self.fuel -= 1;
                    if !pb::truth(
                        ({
                            let __lhs = (if ({
                                let old = self.v_boltSize;
                                self.v_boltSize -= 1.0;
                                old
                            }) > (0.0)
                            {
                                1.0
                            } else {
                                0.0
                            });
                            if pb::truth(__lhs) {
                                (if (self.v_x) < (132.0) { 1.0 } else { 0.0 })
                            } else {
                                __lhs
                            }
                        }),
                    ) {
                        break;
                    }
                    let _ = ({
                        let buf = self.v_pixels.clone();
                        let key = ({
                            let old = self.v_x;
                            self.v_x += 1.0;
                            old
                        });
                        let val = 1.0;
                        buf.set(key, val)
                    });
                }
            }
            self.v_timer = (({
                let (__arg0,) = (self.v_delayFactor,);
                self.pb.random(__arg0)
            }) + ((self.v_delayFactor) / (5.0)));
            self.v_timer = ((self.v_timer) * (self.v_timer));
            if pb::truth((if (self.v_x) >= (132.0) { 1.0 } else { 0.0 })) {
                self.v_x = 0.0;
                self.v_timer = (({
                    let (__arg0,) = (self.v_resetDelayFactor,);
                    self.pb.random(__arg0)
                }) + ((self.v_resetDelayFactor) / (3.0)));
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l643_index: f64) -> f64 {
        self.v_v = (self.v_pixels.clone()).get(v_l643_index);
        let _ = ({
            let (__arg0, __arg1, __arg2) = (((2.0) / (3.0)), 0.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
