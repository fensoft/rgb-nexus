// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/HrdcZhjotup8rx7L8
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: e70b369cd61af7e48a291c1de64e8f5f19908801f4b4ef977a6f0288e17b46f3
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
    id: "pixelblaze:e70b369cd61af7e48a291c1de64e8f5f19908801f4b4ef977a6f0288e17b46f3",
    name: "Example: color hues",
    source: "Pixelblaze",
    sha256: Some("e70b369cd61af7e48a291c1de64e8f5f19908801f4b4ef977a6f0288e17b46f3"),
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
    v_mode: f64,
    v_modes: Buffer,
    v_numModes: f64,
    v_timer: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_h = f64::NAN;
        self.v_mode = f64::NAN;
        self.v_numModes = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_numModes = 13.0;
        self.v_modes = Buffer::zeros(self.v_numModes);
        let _ = (self.v_modes.clone()).set(0.0, 0.0);
        let _ = (self.v_modes.clone()).set(1.0, 1.0);
        let _ = (self.v_modes.clone()).set(2.0, 2.0);
        let _ = (self.v_modes.clone()).set(3.0, 3.0);
        let _ = (self.v_modes.clone()).set(4.0, 4.0);
        let _ = (self.v_modes.clone()).set(5.0, 5.0);
        let _ = (self.v_modes.clone()).set(6.0, 6.0);
        let _ = (self.v_modes.clone()).set(7.0, 7.0);
        let _ = (self.v_modes.clone()).set(8.0, 8.0);
        let _ = (self.v_modes.clone()).set(9.0, 9.0);
        let _ = (self.v_modes.clone()).set(10.0, 10.0);
        let _ = (self.v_modes.clone()).set(11.0, 11.0);
        let _ = (self.v_modes.clone()).set(12.0, 12.0);
        self.v_timer = 0.0;
        self.v_mode = 0.0;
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
    fn f_beforeRender(&mut self, mut v_l1550_delta: f64) -> f64 {
        self.v_timer = ((self.v_timer) + (v_l1550_delta));
        if pb::truth((if (self.v_timer) > (800.0) { 1.0 } else { 0.0 })) {
            self.v_timer = ((self.v_timer) - (800.0));
            self.v_mode = (((self.v_mode) + (1.0)) % (self.v_numModes));
        }
        f64::NAN
    }
    fn f_callback_1061(&mut self, mut v_l991_f: f64) -> f64 {
        (((wave(v_l991_f)) * (pb::triangle(((v_l991_f) * (4.0))))) * (0.2))
    }
    fn f_callback_1165(&mut self, mut v_l1080_f: f64) -> f64 {
        (((((wave(v_l1080_f)) * (0.5)) % (0.2)) - ((pb::triangle(v_l1080_f)) * (0.2))) + (0.66))
    }
    fn f_callback_1259(&mut self, mut v_l1156_f: f64) -> f64 {
        (((v_l1156_f) + ((v_l1156_f) % (0.2))) * (0.5))
    }
    fn f_callback_1335(&mut self, mut v_l1214_f: f64) -> f64 {
        ((f64::abs((((v_l1214_f) * (0.25)) - (0.5)))) * (2.0))
    }
    fn f_callback_425(&mut self, mut v_l425_f: f64) -> f64 {
        v_l425_f
    }
    fn f_callback_497(&mut self, mut v_l487_f: f64) -> f64 {
        0.0
    }
    fn f_callback_552(&mut self, mut v_l537_f: f64) -> f64 {
        ((1.0) / (3.0))
    }
    fn f_callback_608(&mut self, mut v_l588_f: f64) -> f64 {
        ((2.0) / (3.0))
    }
    fn f_callback_654(&mut self, mut v_l629_f: f64) -> f64 {
        1.0
    }
    fn f_callback_712(&mut self, mut v_l682_f: f64) -> f64 {
        (((v_l682_f) * (0.2)) % (0.2))
    }
    fn f_callback_807(&mut self, mut v_l767_f: f64) -> f64 {
        ((pb::triangle(v_l767_f)) * (0.2))
    }
    fn f_callback_902(&mut self, mut v_l852_f: f64) -> f64 {
        ((wave(v_l852_f)) * (0.2))
    }
    fn f_callback_981(&mut self, mut v_l921_f: f64) -> f64 {
        (((pb::square(v_l921_f, 0.5)) * (0.5)) + (0.33))
    }
    fn f_render(&mut self, mut v_l2101_index: f64) -> f64 {
        self.v_h = (match ((self.v_modes.clone()).get(self.v_mode)) as usize {
            0 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2101_index)) / (132.0));
                    self.f_callback_425(arg_0)
                })
            }
            1 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2101_index)) / (132.0));
                    self.f_callback_497(arg_0)
                })
            }
            2 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2101_index)) / (132.0));
                    self.f_callback_552(arg_0)
                })
            }
            3 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2101_index)) / (132.0));
                    self.f_callback_608(arg_0)
                })
            }
            4 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2101_index)) / (132.0));
                    self.f_callback_654(arg_0)
                })
            }
            5 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2101_index)) / (132.0));
                    self.f_callback_712(arg_0)
                })
            }
            6 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2101_index)) / (132.0));
                    self.f_callback_807(arg_0)
                })
            }
            7 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2101_index)) / (132.0));
                    self.f_callback_902(arg_0)
                })
            }
            8 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2101_index)) / (132.0));
                    self.f_callback_981(arg_0)
                })
            }
            9 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2101_index)) / (132.0));
                    self.f_callback_1061(arg_0)
                })
            }
            10 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2101_index)) / (132.0));
                    self.f_callback_1165(arg_0)
                })
            }
            11 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2101_index)) / (132.0));
                    self.f_callback_1259(arg_0)
                })
            }
            12 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2101_index)) / (132.0));
                    self.f_callback_1335(arg_0)
                })
            }
            _ => f64::NAN,
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, 1.0);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
