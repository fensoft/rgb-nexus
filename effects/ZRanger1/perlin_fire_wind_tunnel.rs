// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/gHXWPveywRt8Eo2fF
// Git author: ZRanger1
// Git repository: https://github.com/zranger1/PixelblazePatterns
// Git commit: 037ca0c886975ddf10c1c6682987df739fa944bd
// Source: https://github.com/zranger1/PixelblazePatterns/blob/037ca0c886975ddf10c1c6682987df739fa944bd/Experimental/perlin-fire-wind-tunnel.js
// Source SHA-256: 028111058fee4bab06687d5de839ebacb7e93806089248777ce206ce096e6ec3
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
    id: "pixelblaze:028111058fee4bab06687d5de839ebacb7e93806089248777ce206ce096e6ec3",
    name: "perlin fire wind tunnel",
    source: "Pixelblaze",
    sha256: Some("00334e29d2ce66c447efd957ea21ccc8e7d16436e9e1de5671e6e7f40eed255b"),
    audio: false,
    clock: false,
    parameters: &[
        Parameter::new("hubTempo", "Tempo (%)", "number", 1, 300, 100),
        Parameter::new("pb0", "Hue", "number", 0, 100, 50),
        Parameter::new("pb1", "Mode", "number", 0, 100, 50),
        Parameter::new("pb2", "density", "number", 0, 100, 50),
        Parameter::new("pb3", "Wind", "number", 0, 100, 50),
        Parameter::new("pb4", "Speed", "number", 0, 100, 50),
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
    v_density: f64,
    v_hue: f64,
    v_livecount: f64,
    v_mode: f64,
    v_modeFn: f64,
    v_modes: Buffer,
    v_noiseTime: f64,
    v_noiseYTime: f64,
    v_secondcolor: f64,
    v_speed: f64,
    v_t1: f64,
    v_t2: f64,
    v_t3: f64,
    v_theta: f64,
    v_timer: f64,
    v_v: f64,
    v_wind: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_density = f64::NAN;
        self.v_hue = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_mode = f64::NAN;
        self.v_modeFn = f64::NAN;
        self.v_noiseTime = f64::NAN;
        self.v_noiseYTime = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_t3 = f64::NAN;
        self.v_theta = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_wind = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        ({
            self.v_modes = Buffer::from_vec(vec![0.0, 1.0, 2.0, 3.0]);
            0.0
        });
        self.v_mode = 1.0;
        self.v_density = 1.0;
        self.v_speed = 5.0;
        self.v_wind = 0.25;
        self.v_hue = 0.0;
        let _ = ({
            let arg_0: f64 = ((controls[0]) / (100.0));
            self.f_sliderHue(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[1]) / (100.0));
            self.f_sliderMode(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[2]) / (100.0));
            self.f_sliderdensity(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[3]) / (100.0));
            self.f_sliderWind(arg_0)
        });
        let _ = ({
            let arg_0: f64 = ((controls[4]) / (100.0));
            self.f_sliderSpeed(arg_0)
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
            let arg_1: f64 = x;
            let arg_2: f64 = y;
            self.f_render2D(arg_0, arg_1, arg_2)
        });
    }
}
impl Kernel {
    fn f_beforeRender(&mut self, mut v_l728_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(0.1);
        self.v_t2 = self.pb.time(0.07);
        self.v_t3 = self.pb.time(0.133);
        self.v_noiseTime = ((self.pb.time(8.0)) * (256.0));
        self.v_noiseYTime = (({
            let (__arg0,) = (((1.0) + (self.v_speed)),);
            self.pb.time(__arg0)
        }) * (256.0));
        self.v_modeFn = (self.v_modes.clone()).get(self.v_mode);
        let _ = ({
            self.pb.reset_transform();
            f64::NAN
        });
        let _ = ({
            self.pb.translate((-(0.5)), (-(0.5)));
            f64::NAN
        });
        let _ = ({
            let (__arg0, __arg1) = (self.v_density, self.v_density);
            self.pb.scale(__arg0, __arg1);
            f64::NAN
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l1226_index: f64,
        mut v_l1226_x: f64,
        mut v_l1226_y: f64,
    ) -> f64 {
        let mut v_l1226_cosT: f64 = f64::NAN;
        let mut v_l1226_sinT: f64 = f64::NAN;
        let mut v_l1226_wobble: f64 = f64::NAN;
        let mut v_l1226_x1: f64 = f64::NAN;
        let mut v_l1226_y1: f64 = f64::NAN;
        v_l1226_wobble = ((((self.v_wind)
            * (f64::sin(
                ((((((v_l1226_y) - (0.5)) / (self.v_density)) + (self.v_t2)) + (wave(self.v_t3)))
                    * (TAU)),
            )))
            * (0.15))
            * ((self.v_density) - (v_l1226_y)));
        v_l1226_x = ((v_l1226_x) + (v_l1226_wobble));
        self.v_theta = (((self.v_t1) * (TAU)) + ((self.v_density) / (hypot(v_l1226_x, v_l1226_y))));
        v_l1226_cosT = f64::cos(self.v_theta);
        v_l1226_sinT = f64::sin(self.v_theta);
        v_l1226_x1 = v_l1226_x;
        v_l1226_y1 = v_l1226_y;
        v_l1226_x = (((v_l1226_cosT) * (v_l1226_x1)) - ((v_l1226_sinT) * (v_l1226_y1)));
        v_l1226_y = (((v_l1226_sinT) * (v_l1226_x1)) + ((v_l1226_cosT) * (v_l1226_y1)));
        self.v_v = (match (self.v_modeFn) as usize {
            0 => {
                ({
                    let arg_0: f64 = v_l1226_x;
                    let arg_1: f64 = (((v_l1226_y) / (2.0)) + (self.v_noiseYTime));
                    let arg_2: f64 = self.v_noiseTime;
                    self.f_table_modes_0(arg_0, arg_1, arg_2)
                })
            }
            1 => {
                ({
                    let arg_0: f64 = v_l1226_x;
                    let arg_1: f64 = (((v_l1226_y) / (2.0)) + (self.v_noiseYTime));
                    let arg_2: f64 = self.v_noiseTime;
                    self.f_table_modes_1(arg_0, arg_1, arg_2)
                })
            }
            2 => {
                ({
                    let arg_0: f64 = v_l1226_x;
                    let arg_1: f64 = (((v_l1226_y) / (2.0)) + (self.v_noiseYTime));
                    let arg_2: f64 = self.v_noiseTime;
                    self.f_table_modes_2(arg_0, arg_1, arg_2)
                })
            }
            3 => {
                ({
                    let arg_0: f64 = v_l1226_x;
                    let arg_1: f64 = (((v_l1226_y) / (2.0)) + (self.v_noiseYTime));
                    let arg_2: f64 = self.v_noiseTime;
                    self.f_table_modes_3(arg_0, arg_1, arg_2)
                })
            }
            _ => f64::NAN,
        });
        self.v_v = pb::clamp(self.v_v, 0.0, 1.0);
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                ((self.v_hue) + ((0.1) * (self.v_v))),
                ((1.75) - (self.v_v)),
                (((self.v_v) * (self.v_v)) * (self.v_v)),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_showNumberMode(&mut self) -> f64 {
        return self.v_mode;
        f64::NAN
    }
    fn f_sliderHue(&mut self, mut v_l443_v: f64) -> f64 {
        self.v_hue = v_l443_v;
        f64::NAN
    }
    fn f_sliderMode(&mut self, mut v_l482_v: f64) -> f64 {
        self.v_mode = f64::floor(((v_l482_v) * (((self.v_modes.clone()).length()) - (1.0))));
        f64::NAN
    }
    fn f_sliderSpeed(&mut self, mut v_l681_v: f64) -> f64 {
        self.v_speed = ((8.0) - ((v_l681_v) * (8.0)));
        f64::NAN
    }
    fn f_sliderWind(&mut self, mut v_l642_v: f64) -> f64 {
        self.v_wind = v_l642_v;
        f64::NAN
    }
    fn f_sliderdensity(&mut self, mut v_l588_v: f64) -> f64 {
        self.v_density = ((0.25) + ((v_l588_v) * (3.0)));
        f64::NAN
    }
    fn f_table_modes_0(&mut self, mut v_l162_x: f64, mut v_l162_y: f64, mut v_l162_z: f64) -> f64 {
        ((2.0)
            * (f64::abs(
                ({
                    let (__arg0, __arg1, __arg2, __arg3) = (v_l162_x, v_l162_y, v_l162_z, 0.0);
                    self.pb.perlin(__arg0, __arg1, __arg2)
                }),
            )))
    }
    fn f_table_modes_1(&mut self, mut v_l206_x: f64, mut v_l206_y: f64, mut v_l206_z: f64) -> f64 {
        f64::abs(
            self.pb
                .perlin_ridge(v_l206_x, v_l206_y, v_l206_z, 1.75, 0.75, 1.0, 3.0),
        )
    }
    fn f_table_modes_2(&mut self, mut v_l263_x: f64, mut v_l263_y: f64, mut v_l263_z: f64) -> f64 {
        f64::abs(
            self.pb
                .perlin_fbm(v_l263_x, v_l263_y, v_l263_z, 1.5, 1.0, 3.0),
        )
    }
    fn f_table_modes_3(&mut self, mut v_l312_x: f64, mut v_l312_y: f64, mut v_l312_z: f64) -> f64 {
        f64::abs(
            self.pb
                .perlin_turbulence(v_l312_x, v_l312_y, v_l312_z, 1.65, 0.78, 3.0),
        )
    }
}
