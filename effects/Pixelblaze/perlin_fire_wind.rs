// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/C7BgpG7f4zHx92hs6
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 10937dc8aba088624d217a76996ec7c3a8abcad538220da85b274776d81d3456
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
    id: "pixelblaze:10937dc8aba088624d217a76996ec7c3a8abcad538220da85b274776d81d3456",
    name: "perlin fire wind",
    source: "Pixelblaze",
    sha256: Some("ef9d172e04cfc2209791bf6406d500eb3ab3be137f6341f83bb336be8bad86bd"),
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
    v_livecount: f64,
    v_mode: f64,
    v_modeFn: f64,
    v_modes: Buffer,
    v_noiseTime: f64,
    v_noiseYTime: f64,
    v_rgbGradient: Buffer,
    v_s: f64,
    v_secondcolor: f64,
    v_t1: f64,
    v_t2: f64,
    v_t3: f64,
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
        self.v_livecount = f64::NAN;
        self.v_mode = f64::NAN;
        self.v_modeFn = f64::NAN;
        self.v_noiseTime = f64::NAN;
        self.v_noiseYTime = f64::NAN;
        self.v_s = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_t3 = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_rgbGradient = Buffer::from_vec(vec![
            0.0, 0.0, 0.0, 0.0, 0.2, 1.0, 0.0, 0.0, 0.9, 1.0, 0.6, 0.0, 1.0, 1.0, 0.8, 0.3,
        ]);
        let _ = ({
            self.palette = Some(self.v_rgbGradient.clone());
            f64::NAN
        });
        ({
            self.v_modes = Buffer::from_vec(vec![0.0, 1.0, 2.0, 3.0]);
            0.0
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
    fn f_beforeRender(&mut self, mut v_l564_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(0.1);
        self.v_t2 = self.pb.time(0.07);
        self.v_t3 = self.pb.time(0.133);
        self.v_noiseTime = ((self.pb.time(8.0)) * (256.0));
        self.v_noiseYTime = ((self.pb.time(1.6)) * (256.0));
        self.v_mode = f64::floor(((self.pb.time(0.3)) * ((self.v_modes.clone()).length())));
        self.v_mode = 3.0;
        self.v_modeFn = (self.v_modes.clone()).get(self.v_mode);
        let _ = ({
            self.pb.reset_transform();
            f64::NAN
        });
        self.v_s = 2.0;
        let _ = ({
            self.pb.translate((-(0.5)), 0.0);
            f64::NAN
        });
        let _ = ({
            let (__arg0, __arg1) = (self.v_s, self.v_s);
            self.pb.scale(__arg0, __arg1);
            f64::NAN
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l1099_index: f64,
        mut v_l1099_x: f64,
        mut v_l1099_y: f64,
    ) -> f64 {
        let mut v_l1099_wobble: f64 = f64::NAN;
        v_l1099_wobble = (((f64::sin(
            ((((((v_l1099_y) - (0.5)) / (self.v_s)) + (self.v_t2)) + (wave(self.v_t3))) * (TAU)),
        )) * (0.15))
            * ((self.v_s) - (v_l1099_y)));
        v_l1099_x = ((v_l1099_x) + (v_l1099_wobble));
        self.v_v = ((match (self.v_modeFn) as usize {
            0 => {
                ({
                    let arg_0: f64 = v_l1099_x;
                    let arg_1: f64 = (((v_l1099_y) / (2.0)) + (self.v_noiseYTime));
                    let arg_2: f64 = self.v_noiseTime;
                    self.f_table_modes_0(arg_0, arg_1, arg_2)
                })
            }
            1 => {
                ({
                    let arg_0: f64 = v_l1099_x;
                    let arg_1: f64 = (((v_l1099_y) / (2.0)) + (self.v_noiseYTime));
                    let arg_2: f64 = self.v_noiseTime;
                    self.f_table_modes_1(arg_0, arg_1, arg_2)
                })
            }
            2 => {
                ({
                    let arg_0: f64 = v_l1099_x;
                    let arg_1: f64 = (((v_l1099_y) / (2.0)) + (self.v_noiseYTime));
                    let arg_2: f64 = self.v_noiseTime;
                    self.f_table_modes_2(arg_0, arg_1, arg_2)
                })
            }
            3 => {
                ({
                    let arg_0: f64 = v_l1099_x;
                    let arg_1: f64 = (((v_l1099_y) / (2.0)) + (self.v_noiseYTime));
                    let arg_2: f64 = self.v_noiseTime;
                    self.f_table_modes_3(arg_0, arg_1, arg_2)
                })
            }
            _ => f64::NAN,
        }) * (2.0));
        self.v_v =
            ((self.v_v) * (((pb::triangle(((0.5) + ((v_l1099_x) / (self.v_s))))) * (1.0)) - (0.0)));
        self.v_v = max(0.0, self.v_v);
        self.v_v = (((self.v_v) * (v_l1099_y)) / (self.v_s));
        self.v_v = min(self.v_v, 1.0);
        let _ = ({
            let (__arg0, __arg1) = (self.v_v, ((self.v_v) * (self.v_v)));
            self.pb.paint(__arg0, __arg1);
            f64::NAN
        });
        f64::NAN
    }
    fn f_showNumberMode(&mut self) -> f64 {
        return self.v_mode;
        f64::NAN
    }
    fn f_table_modes_0(&mut self, mut v_l320_x: f64, mut v_l320_y: f64, mut v_l320_z: f64) -> f64 {
        ((({
            let (__arg0, __arg1, __arg2, __arg3) = (v_l320_x, v_l320_y, v_l320_z, 0.0);
            self.pb.perlin(__arg0, __arg1, __arg2)
        }) + (1.0))
            / (2.0))
    }
    fn f_table_modes_1(&mut self, mut v_l361_x: f64, mut v_l361_y: f64, mut v_l361_z: f64) -> f64 {
        self.pb
            .perlin_ridge(v_l361_x, v_l361_y, v_l361_z, 2.0, 0.5, 1.1, 3.0)
    }
    fn f_table_modes_2(&mut self, mut v_l411_x: f64, mut v_l411_y: f64, mut v_l411_z: f64) -> f64 {
        (((self
            .pb
            .perlin_fbm(v_l411_x, v_l411_y, v_l411_z, 2.0, 0.5, 3.0))
            + (1.0))
            / (2.0))
    }
    fn f_table_modes_3(&mut self, mut v_l460_x: f64, mut v_l460_y: f64, mut v_l460_z: f64) -> f64 {
        self.pb
            .perlin_turbulence(v_l460_x, v_l460_y, v_l460_z, 2.0, 0.5, 3.0)
    }
}
