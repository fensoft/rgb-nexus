// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/HMHMSME9qxS4CzbMv
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 88466ad069aa00f6fa3286df561df057d9c7568a5e22fc71f0cd9238b7a631c4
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
    id: "pixelblaze:88466ad069aa00f6fa3286df561df057d9c7568a5e22fc71f0cd9238b7a631c4",
    name: "Example: time and animation",
    source: "Pixelblaze",
    sha256: Some("88466ad069aa00f6fa3286df561df057d9c7568a5e22fc71f0cd9238b7a631c4"),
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
    v_mode: f64,
    v_modes: Buffer,
    v_numModes: f64,
    v_t: f64,
    v_t2: f64,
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
        self.v_mode = f64::NAN;
        self.v_numModes = f64::NAN;
        self.v_t = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_numModes = 14.0;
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
        let _ = (self.v_modes.clone()).set(13.0, 13.0);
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
    fn f_beforeRender(&mut self, mut v_l1872_delta: f64) -> f64 {
        self.v_t = self.pb.time(0.05);
        self.v_t2 = self.pb.time(0.03);
        self.v_timer = ((self.v_timer) + (v_l1872_delta));
        if pb::truth((if (self.v_timer) > (600.0) { 1.0 } else { 0.0 })) {
            self.v_timer = ((self.v_timer) - (600.0));
            self.v_mode = (((self.v_mode) + (1.0)) % (self.v_numModes));
        }
        f64::NAN
    }
    fn f_callback_1019(&mut self, mut v_l894_f: f64, mut v_l894_t: f64) -> f64 {
        (((v_l894_f) + (wave(wave(v_l894_t)))) % (1.0))
    }
    fn f_callback_1105(&mut self, mut v_l960_f: f64, mut v_l960_t: f64) -> f64 {
        pb::square(((pb::triangle(wave(v_l960_t))) + (v_l960_f)), 0.5)
    }
    fn f_callback_1192(&mut self, mut v_l1027_f: f64, mut v_l1027_t: f64) -> f64 {
        ((wave(((v_l1027_f) + (v_l1027_t)))) * (wave(((v_l1027_f) + (self.v_t2)))))
    }
    fn f_callback_1345(&mut self, mut v_l1150_f: f64, mut v_l1150_t: f64) -> f64 {
        wave(
            ((((wave(((v_l1150_f) + (v_l1150_t)))) + (wave(((v_l1150_f) - (self.v_t2)))))
                + (v_l1150_f))
                - (v_l1150_t)),
        )
    }
    fn f_callback_1466(&mut self, mut v_l1229_f: f64, mut v_l1229_t: f64) -> f64 {
        wave(((v_l1229_f) + (wave(((wave(v_l1229_t)) + ((v_l1229_f) / (4.0)))))))
    }
    fn f_callback_1568(&mut self, mut v_l1301_f: f64, mut v_l1301_t: f64) -> f64 {
        ((wave((((v_l1301_f) - (2.0)) * ((1.0) + (wave(v_l1301_t))))))
            * (wave(((wave(self.v_t2)) + (v_l1301_f)))))
    }
    fn f_callback_1693(&mut self, mut v_l1396_f: f64, mut v_l1396_t: f64) -> f64 {
        (((2.0) * (pb::triangle(((v_l1396_f) + (wave(v_l1396_t))))))
            - (wave((((v_l1396_f) * (0.75)) + (wave(self.v_t2))))))
    }
    fn f_callback_1809(&mut self, mut v_l1482_f: f64, mut v_l1482_t: f64) -> f64 {
        f64::abs(
            ((pb::triangle(((v_l1482_f) - (pb::triangle(self.v_t2)))))
                - (wave((((v_l1482_f) * (2.0)) + (pb::triangle(v_l1482_t)))))),
        )
    }
    fn f_callback_491(&mut self, mut v_l491_f: f64, mut v_l491_t: f64) -> f64 {
        (((v_l491_f) + (v_l491_t)) % (1.0))
    }
    fn f_callback_559(&mut self, mut v_l539_f: f64, mut v_l539_t: f64) -> f64 {
        ((((1.0) + (v_l539_f)) - (v_l539_t)) % (1.0))
    }
    fn f_callback_632(&mut self, mut v_l592_f: f64, mut v_l592_t: f64) -> f64 {
        (((v_l592_f) + (pb::triangle(v_l592_t))) % (1.0))
    }
    fn f_callback_720(&mut self, mut v_l660_f: f64, mut v_l660_t: f64) -> f64 {
        (((v_l660_f) + (wave(v_l660_t))) % (1.0))
    }
    fn f_callback_806(&mut self, mut v_l726_f: f64, mut v_l726_t: f64) -> f64 {
        pb::square(((v_l726_f) + (v_l726_t)), 0.5)
    }
    fn f_callback_878(&mut self, mut v_l778_f: f64, mut v_l778_t: f64) -> f64 {
        (((v_l778_f) + (pb::triangle(((pb::triangle(v_l778_t)) * (v_l778_t))))) % (1.0))
    }
    fn f_render(&mut self, mut v_l2456_index: f64) -> f64 {
        self.v_v = (match ((self.v_modes.clone()).get(self.v_mode)) as usize {
            0 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2456_index)) / (132.0));
                    let arg_1: f64 = self.v_t;
                    self.f_callback_491(arg_0, arg_1)
                })
            }
            1 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2456_index)) / (132.0));
                    let arg_1: f64 = self.v_t;
                    self.f_callback_559(arg_0, arg_1)
                })
            }
            2 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2456_index)) / (132.0));
                    let arg_1: f64 = self.v_t;
                    self.f_callback_632(arg_0, arg_1)
                })
            }
            3 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2456_index)) / (132.0));
                    let arg_1: f64 = self.v_t;
                    self.f_callback_720(arg_0, arg_1)
                })
            }
            4 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2456_index)) / (132.0));
                    let arg_1: f64 = self.v_t;
                    self.f_callback_806(arg_0, arg_1)
                })
            }
            5 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2456_index)) / (132.0));
                    let arg_1: f64 = self.v_t;
                    self.f_callback_878(arg_0, arg_1)
                })
            }
            6 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2456_index)) / (132.0));
                    let arg_1: f64 = self.v_t;
                    self.f_callback_1019(arg_0, arg_1)
                })
            }
            7 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2456_index)) / (132.0));
                    let arg_1: f64 = self.v_t;
                    self.f_callback_1105(arg_0, arg_1)
                })
            }
            8 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2456_index)) / (132.0));
                    let arg_1: f64 = self.v_t;
                    self.f_callback_1192(arg_0, arg_1)
                })
            }
            9 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2456_index)) / (132.0));
                    let arg_1: f64 = self.v_t;
                    self.f_callback_1345(arg_0, arg_1)
                })
            }
            10 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2456_index)) / (132.0));
                    let arg_1: f64 = self.v_t;
                    self.f_callback_1466(arg_0, arg_1)
                })
            }
            11 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2456_index)) / (132.0));
                    let arg_1: f64 = self.v_t;
                    self.f_callback_1568(arg_0, arg_1)
                })
            }
            12 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2456_index)) / (132.0));
                    let arg_1: f64 = self.v_t;
                    self.f_callback_1693(arg_0, arg_1)
                })
            }
            13 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2456_index)) / (132.0));
                    let arg_1: f64 = self.v_t;
                    self.f_callback_1809(arg_0, arg_1)
                })
            }
            _ => f64::NAN,
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (0.0, 0.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
