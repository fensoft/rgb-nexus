// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/BxgkrQTHPkhcM6a24
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 01d02159ed11043787ad2c51ea2d1ad7a9a2e0e42783e90ad0f324c6822d2f43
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
    id: "pixelblaze:01d02159ed11043787ad2c51ea2d1ad7a9a2e0e42783e90ad0f324c6822d2f43",
    name: "KITT (w/ color picker)",
    source: "Pixelblaze",
    sha256: Some("e16e98ced5d28585c989df739f2a258730862a4b09a839a6e48798c14a1f8aca"),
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
    v_hue: f64,
    v_i: f64,
    v_lastLeader: f64,
    v_leader: f64,
    v_livecount: f64,
    v_pixels: Buffer,
    v_saturation: f64,
    v_secondcolor: f64,
    v_speed: f64,
    v_timer: f64,
    v_up: f64,
    v_v: f64,
    v_value: f64,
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
        self.v_hue = f64::NAN;
        self.v_i = f64::NAN;
        self.v_lastLeader = f64::NAN;
        self.v_leader = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_saturation = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_up = f64::NAN;
        self.v_v = f64::NAN;
        self.v_value = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_hue = 0.0;
        self.v_leader = 0.0;
        self.v_direction = 1.0;
        self.v_pixels = Buffer::zeros(132.0);
        self.v_speed = ((132.0) / (230.0));
        self.v_fade = 0.01;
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
    fn f_beforeRender(&mut self, mut v_l433_delta: f64) -> f64 {
        self.v_lastLeader = f64::floor(self.v_leader);
        self.v_leader =
            ((self.v_leader) + (((self.v_direction) * (v_l433_delta)) * (self.v_speed)));
        if pb::truth((if (self.v_leader) >= (132.0) { 1.0 } else { 0.0 })) {
            self.v_direction = (-(self.v_direction));
            self.v_leader = ((132.0) - (1.0));
        }
        if pb::truth((if (self.v_leader) < (0.0) { 1.0 } else { 0.0 })) {
            self.v_direction = (-(self.v_direction));
            self.v_leader = 0.0;
        }
        self.v_up = (if (self.v_lastLeader) < (self.v_leader) {
            1.0
        } else {
            0.0
        });
        let _ = ({
            self.v_i = self.v_lastLeader;
            self.v_i
        });
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = (if pb::truth(self.v_up) {
                        ({
                            let old = self.v_i;
                            self.v_i += 1.0;
                            old
                        })
                    } else {
                        ({
                            let old = self.v_i;
                            self.v_i -= 1.0;
                            old
                        })
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (self.v_i) != (f64::floor(self.v_leader)) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pixels.clone();
                    let key = f64::trunc(self.v_i);
                    let val = 1.0;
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
                if !pb::truth((if (self.v_i) < (132.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_pixels.clone();
                    let key = f64::trunc(self.v_i);
                    let val = ((buf.get(key)) - ((v_l433_delta) * (self.v_fade)));
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_pixels.clone();
                    let key = f64::trunc(self.v_i);
                    let val = max(0.0, (self.v_pixels.clone()).get(f64::trunc(self.v_i)));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_hsvPickerPrimaryColor(
        &mut self,
        mut v_l353_h: f64,
        mut v_l353_s: f64,
        mut v_l353_v: f64,
    ) -> f64 {
        self.v_hue = v_l353_h;
        self.v_saturation = v_l353_s;
        self.v_value = v_l353_v;
        f64::NAN
    }
    fn f_render(&mut self, mut v_l1037_index: f64) -> f64 {
        self.v_v = (self.v_pixels.clone()).get(f64::trunc(v_l1037_index));
        self.v_v = (((self.v_v) * (self.v_v)) * (self.v_v));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_hue, 1.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
