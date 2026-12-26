// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/xhyAAKfFDzaywiqDc
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 709a19d84f5ee53d2234100d6f3ec174ceca844fa2407e83a5c1d209fa7461e8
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
    id: "pixelblaze:709a19d84f5ee53d2234100d6f3ec174ceca844fa2407e83a5c1d209fa7461e8",
    name: "KITT",
    source: "Pixelblaze",
    sha256: Some("709a19d84f5ee53d2234100d6f3ec174ceca844fa2407e83a5c1d209fa7461e8"),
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
    v_direction: f64,
    v_fade: f64,
    v_i: f64,
    v_leader: f64,
    v_pixels: Buffer,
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
        self.v_direction = f64::NAN;
        self.v_fade = f64::NAN;
        self.v_i = f64::NAN;
        self.v_leader = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_v = f64::NAN;
        self.v_leader = 0.0;
        self.v_direction = 1.0;
        self.v_pixels = Buffer::zeros(132.0);
        self.v_speed = ((132.0) / (800.0));
        self.v_fade = 0.0007;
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
    fn f_beforeRender(&mut self, mut v_l91_delta: f64) -> f64 {
        self.v_leader = ((self.v_leader) + (((self.v_direction) * (v_l91_delta)) * (self.v_speed)));
        if pb::truth((if (self.v_leader) >= (132.0) { 1.0 } else { 0.0 })) {
            self.v_direction = (-(self.v_direction));
            self.v_leader = ((132.0) - (1.0));
        }
        if pb::truth((if (self.v_leader) < (0.0) { 1.0 } else { 0.0 })) {
            self.v_direction = (-(self.v_direction));
            self.v_leader = 0.0;
        }
        let _ = ({
            let buf = self.v_pixels.clone();
            let key = f64::floor(self.v_leader);
            let val = 1.0;
            buf.set(key, val)
        });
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
                    let val = ((buf.get(key)) - ((v_l91_delta) * (self.v_fade)));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_pixels.clone();
                    let key = self.v_i;
                    let val = max(0.0, (self.v_pixels.clone()).get(self.v_i));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l453_index: f64) -> f64 {
        self.v_v = (self.v_pixels.clone()).get(v_l453_index);
        self.v_v = (((self.v_v) * (self.v_v)) * (self.v_v));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (0.0, 1.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
