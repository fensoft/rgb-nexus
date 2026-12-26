// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/7YfuKn9oeMv6GuRx6
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 842cad3cb0e0f7025b6e3032ccea162bcd25f08ae0e138dccf52d53d0714755e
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
    id: "pixelblaze:842cad3cb0e0f7025b6e3032ccea162bcd25f08ae0e138dccf52d53d0714755e",
    name: "Nano Orbital",
    source: "Pixelblaze",
    sha256: Some("842cad3cb0e0f7025b6e3032ccea162bcd25f08ae0e138dccf52d53d0714755e"),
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
    v_h: f64,
    v_i: f64,
    v_idx: f64,
    v_numPanels: f64,
    v_pixPerPanel: f64,
    v_pixels: Buffer,
    v_s: f64,
    v_t1: f64,
    v_v: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_h = f64::NAN;
        self.v_i = f64::NAN;
        self.v_idx = f64::NAN;
        self.v_numPanels = f64::NAN;
        self.v_pixPerPanel = f64::NAN;
        self.v_s = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_pixels = Buffer::zeros(132.0);
        self.v_numPanels = 12.0;
        self.v_pixPerPanel = 12.0;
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
    fn f_beforeRender(&mut self, mut v_l514_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(((1.0) / (65.536)));
        self.v_idx = f64::trunc(((self.v_t1) * (self.v_numPanels)));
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
                    let val = 0.0;
                    buf.set(key, val)
                });
            }
        }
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
                    (if (self.v_i) < (self.v_numPanels) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pixels.clone();
                    let key = (((self.v_i) * (self.v_pixPerPanel)) + (self.v_idx));
                    let val = 1.0;
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_render(&mut self, mut v_l733_index: f64) -> f64 {
        self.v_h = ((self.v_t1) + ((v_l733_index) / (132.0)));
        self.v_s = 1.0;
        self.v_v = (self.v_pixels.clone()).get(v_l733_index);
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
