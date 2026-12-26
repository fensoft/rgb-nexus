// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/sCyaMqsmsrdM9JbJi
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 33a9548052a1e62bb334ce90c048dd385b9439a75b3de11f83ffdd34d651edea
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
    id: "pixelblaze:33a9548052a1e62bb334ce90c048dd385b9439a75b3de11f83ffdd34d651edea",
    name: "Example: modes and waveforms",
    source: "Pixelblaze",
    sha256: Some("33a9548052a1e62bb334ce90c048dd385b9439a75b3de11f83ffdd34d651edea"),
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
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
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
    fn f_beforeRender(&mut self, mut v_l1719_delta: f64) -> f64 {
        self.v_timer = ((self.v_timer) + (v_l1719_delta));
        if pb::truth((if (self.v_timer) > (600.0) { 1.0 } else { 0.0 })) {
            self.v_timer = ((self.v_timer) - (600.0));
            self.v_mode = (((self.v_mode) + (1.0)) % (self.v_numModes));
        }
        f64::NAN
    }
    fn f_callback_1032(&mut self, mut v_l952_f: f64) -> f64 {
        pb::square(wave(pb::triangle(v_l952_f)), 0.7)
    }
    fn f_callback_1133(&mut self, mut v_l1043_f: f64) -> f64 {
        ((wave(v_l1043_f)) * (pb::triangle(((v_l1043_f) * (1.3)))))
    }
    fn f_callback_1248(&mut self, mut v_l1140_f: f64) -> f64 {
        (((wave(((v_l1140_f) * (1.0)))) + (pb::triangle(((v_l1140_f) * (3.3))))) / (2.0))
    }
    fn f_callback_1354(&mut self, mut v_l1228_f: f64) -> f64 {
        ((pb::triangle(((v_l1228_f) * (2.0)))) - (wave(((v_l1228_f) * (1.5)))))
    }
    fn f_callback_1479(&mut self, mut v_l1335_f: f64) -> f64 {
        f64::abs(((pb::triangle(v_l1335_f)) - (wave(((v_l1335_f) * (2.0))))))
    }
    fn f_callback_443(&mut self, mut v_l443_f: f64) -> f64 {
        ((v_l443_f) % (1.0))
    }
    fn f_callback_537(&mut self, mut v_l527_f: f64) -> f64 {
        pb::triangle(v_l527_f)
    }
    fn f_callback_608(&mut self, mut v_l588_f: f64) -> f64 {
        wave(v_l588_f)
    }
    fn f_callback_690(&mut self, mut v_l660_f: f64) -> f64 {
        pb::square(v_l660_f, 0.5)
    }
    fn f_callback_789(&mut self, mut v_l749_f: f64) -> f64 {
        pb::triangle(pb::triangle(v_l749_f))
    }
    fn f_callback_898(&mut self, mut v_l848_f: f64) -> f64 {
        wave(pb::triangle(v_l848_f))
    }
    fn f_callback_944(&mut self, mut v_l884_f: f64) -> f64 {
        pb::triangle(wave(v_l884_f))
    }
    fn f_callback_990(&mut self, mut v_l920_f: f64) -> f64 {
        wave(wave(v_l920_f))
    }
    fn f_render(&mut self, mut v_l2270_index: f64) -> f64 {
        self.v_v = (match ((self.v_modes.clone()).get(self.v_mode)) as usize {
            0 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2270_index)) / (132.0));
                    self.f_callback_443(arg_0)
                })
            }
            1 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2270_index)) / (132.0));
                    self.f_callback_537(arg_0)
                })
            }
            2 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2270_index)) / (132.0));
                    self.f_callback_608(arg_0)
                })
            }
            3 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2270_index)) / (132.0));
                    self.f_callback_690(arg_0)
                })
            }
            4 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2270_index)) / (132.0));
                    self.f_callback_789(arg_0)
                })
            }
            5 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2270_index)) / (132.0));
                    self.f_callback_898(arg_0)
                })
            }
            6 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2270_index)) / (132.0));
                    self.f_callback_944(arg_0)
                })
            }
            7 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2270_index)) / (132.0));
                    self.f_callback_990(arg_0)
                })
            }
            8 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2270_index)) / (132.0));
                    self.f_callback_1032(arg_0)
                })
            }
            9 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2270_index)) / (132.0));
                    self.f_callback_1133(arg_0)
                })
            }
            10 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2270_index)) / (132.0));
                    self.f_callback_1248(arg_0)
                })
            }
            11 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2270_index)) / (132.0));
                    self.f_callback_1354(arg_0)
                })
            }
            12 => {
                ({
                    let arg_0: f64 = (((4.0) * (v_l2270_index)) / (132.0));
                    self.f_callback_1479(arg_0)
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
