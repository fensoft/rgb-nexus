// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/28J9KEWXqR62JJeyK
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: d4ba7b85effabf6e6add33b94206a58b76d8bbf764110b274b9411b921226225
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
    id: "pixelblaze:d4ba7b85effabf6e6add33b94206a58b76d8bbf764110b274b9411b921226225",
    name: "Shimmer Crossfade 2D",
    source: "Pixelblaze",
    sha256: Some("d4ba7b85effabf6e6add33b94206a58b76d8bbf764110b274b9411b921226225"),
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
    v__x: f64,
    v__y: f64,
    v_angle: f64,
    v_beforeRenders: Buffer,
    v_blocks: f64,
    v_distance: f64,
    v_h: f64,
    v_m: f64,
    v_modeCount: f64,
    v_modeTime: f64,
    v_pctIntoXfFade: f64,
    v_phi: f64,
    v_renderers: Buffer,
    v_secondsPerMode: f64,
    v_skew: f64,
    v_t1: f64,
    v_t2: f64,
    v_t20: f64,
    v_thisPixelMode: f64,
    v_v: f64,
    v_x0: f64,
    v_xFadePct: f64,
    v_y0: f64,
    v_z: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v__x = f64::NAN;
        self.v__y = f64::NAN;
        self.v_angle = f64::NAN;
        self.v_blocks = f64::NAN;
        self.v_distance = f64::NAN;
        self.v_h = f64::NAN;
        self.v_m = f64::NAN;
        self.v_modeCount = f64::NAN;
        self.v_modeTime = f64::NAN;
        self.v_pctIntoXfFade = f64::NAN;
        self.v_phi = f64::NAN;
        self.v_secondsPerMode = f64::NAN;
        self.v_skew = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_t20 = f64::NAN;
        self.v_thisPixelMode = f64::NAN;
        self.v_v = f64::NAN;
        self.v_x0 = f64::NAN;
        self.v_xFadePct = f64::NAN;
        self.v_y0 = f64::NAN;
        self.v_z = f64::NAN;
        self.v_secondsPerMode = 5.0;
        self.v_xFadePct = 0.3;
        self.v_modeCount = 3.0;
        self.v_beforeRenders = Buffer::zeros(self.v_modeCount);
        self.v_renderers = Buffer::zeros(self.v_modeCount);
        let _ = (self.v_beforeRenders.clone()).set(0.0, 0.0);
        let _ = (self.v_renderers.clone()).set(0.0, 0.0);
        let _ = (self.v_beforeRenders.clone()).set(1.0, 1.0);
        let _ = (self.v_renderers.clone()).set(1.0, 1.0);
        let _ = (self.v_beforeRenders.clone()).set(2.0, 2.0);
        let _ = (self.v_renderers.clone()).set(2.0, 2.0);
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
    fn f_beforeRender(&mut self, mut v_l1174_delta: f64) -> f64 {
        let mut v_l1174_m: f64 = f64::NAN;
        self.v_modeTime = (({
            let (__arg0,) = ((((self.v_secondsPerMode) * (self.v_modeCount)) / (65.536)),);
            self.pb.time(__arg0)
        }) * (self.v_modeCount));
        self.v_pctIntoXfFade = max(
            ((((self.v_modeTime) % (1.0)) - ((1.0) - (self.v_xFadePct))) / (self.v_xFadePct)),
            0.0,
        );
        v_l1174_m = 0.0;
        {
            let mut initial = true;
            while self.fuel > 0 {
                self.fuel -= 1;
                if !initial {
                    let _ = ({
                        let old = v_l1174_m;
                        v_l1174_m += 1.0;
                        old
                    });
                }
                initial = false;
                if !pb::truth(
                    (if (v_l1174_m) < (self.v_modeCount) {
                        1.0
                    } else {
                        0.0
                    }),
                ) {
                    break;
                }
                let _ = (match ((self.v_beforeRenders.clone()).get(v_l1174_m)) as usize {
                    0 => {
                        ({
                            let arg_0: f64 = v_l1174_delta;
                            self.f_callback_2201(arg_0)
                        })
                    }
                    1 => {
                        ({
                            let arg_0: f64 = v_l1174_delta;
                            self.f_callback_2598(arg_0)
                        })
                    }
                    2 => {
                        ({
                            let arg_0: f64 = v_l1174_delta;
                            self.f_callback_2925(arg_0)
                        })
                    }
                    _ => f64::NAN,
                });
            }
        }
        f64::NAN
    }
    fn f_callback_2201(&mut self, mut v_l2129_delta: f64) -> f64 {
        self.v_angle = (({
            let (__arg0,) = (((self.v_secondsPerMode) / (65.536)),);
            self.pb.time(__arg0)
        }) * (TAU));
        self.v_m = f64::tan(self.v_angle);
        self.v_m = pb::clamp(self.v_m, (-(180.0)), 180.0);
        f64::NAN
    }
    fn f_callback_2368(
        &mut self,
        mut v_l2290_index: f64,
        mut v_l2290_x: f64,
        mut v_l2290_y: f64,
    ) -> f64 {
        self.v_distance = ((f64::abs(
            ((((-(self.v_m)) * (v_l2290_x)) + (v_l2290_y)) + (((self.v_m) - (1.0)) / (2.0))),
        )) / (f64::sqrt((((self.v_m) * (self.v_m)) + (1.0)))));
        self.v_v = pb::clamp((((0.2) - (self.v_distance)) / (0.2)), 0.0, 1.0);
        let _ = ({
            let (__arg0, __arg1, __arg2) = (0.0, 0.0, ((self.v_v) * (self.v_v)));
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_callback_2598(&mut self, mut v_l2490_delta: f64) -> f64 {
        self.v_t1 = ((self.pb.time(((3.3) / (65.536)))) * (TAU));
        self.v_t2 = ((self.pb.time(((6.0) / (65.536)))) * (TAU));
        self.v_z = ((1.0) + ((wave(self.pb.time(((13.0) / (65.536))))) * (5.0)));
        f64::NAN
    }
    fn f_callback_2737(
        &mut self,
        mut v_l2623_index: f64,
        mut v_l2623_x: f64,
        mut v_l2623_y: f64,
    ) -> f64 {
        self.v_v = ({
            self.v_h = ((((1.0) + (f64::sin((((v_l2623_x) * (self.v_z)) + (self.v_t1)))))
                + (f64::cos((((v_l2623_y) * (self.v_z)) + (self.v_t2)))))
                * (0.5));
            self.v_h
        });
        self.v_v = ((((self.v_v) * (self.v_v)) * (self.v_v)) / (2.0));
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_callback_2925(&mut self, mut v_l2781_delta: f64) -> f64 {
        f64::NAN
    }
    fn f_callback_2966(
        &mut self,
        mut v_l2816_index: f64,
        mut v_l2816_x: f64,
        mut v_l2816_y: f64,
    ) -> f64 {
        self.v_phi = ((TAU) * (self.pb.time(((8.0) / (65.536)))));
        self.v_x0 = 0.5;
        self.v_y0 = 0.5;
        v_l2816_x = ((v_l2816_x) - (self.v_x0));
        v_l2816_y = ((v_l2816_y) - (self.v_y0));
        self.v__x = ((((v_l2816_x) * (f64::cos(self.v_phi)))
            - ((v_l2816_y) * (f64::sin(self.v_phi))))
            + ((3.0) * (self.v_x0)));
        self.v__y = ((((v_l2816_y) * (f64::cos(self.v_phi)))
            + ((v_l2816_x) * (f64::sin(self.v_phi))))
            + ((2.0) * (self.v_y0)));
        self.v_t20 = self.pb.time(((3.0) / (65.536)));
        self.v_blocks = ((0.5) + ((2.0) * (wave(self.v_t20))));
        self.v_h = (((((self.v__x) + (self.v__y)) - (self.v_t20)) - (1.0)) / (20.0));
        self.v_v = (if ((((1.0) + (f64::floor(((1.0) + ((self.v__x) * (self.v_blocks))))))
            + (f64::floor(((1.0) + ((self.v__y) * (self.v_blocks))))))
            % (2.0))
            < (1.0)
        {
            1.0
        } else {
            0.0
        });
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, 1.0, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_render2D(&mut self, mut v_l1586_i: f64, mut v_l1586_x: f64, mut v_l1586_y: f64) -> f64 {
        self.v_skew = (if (self.pb.random(1.0)) < (wave((((self.v_pctIntoXfFade) - (0.5)) / (2.0))))
        {
            1.0
        } else {
            0.0
        });
        self.v_thisPixelMode =
            f64::floor((((self.v_modeTime) + (self.v_skew)) % (self.v_modeCount)));
        let _ = (match ((self.v_renderers.clone()).get(self.v_thisPixelMode)) as usize {
            0 => {
                ({
                    let arg_0: f64 = v_l1586_i;
                    let arg_1: f64 = v_l1586_x;
                    let arg_2: f64 = v_l1586_y;
                    self.f_callback_2368(arg_0, arg_1, arg_2)
                })
            }
            1 => {
                ({
                    let arg_0: f64 = v_l1586_i;
                    let arg_1: f64 = v_l1586_x;
                    let arg_2: f64 = v_l1586_y;
                    self.f_callback_2737(arg_0, arg_1, arg_2)
                })
            }
            2 => {
                ({
                    let arg_0: f64 = v_l1586_i;
                    let arg_1: f64 = v_l1586_x;
                    let arg_2: f64 = v_l1586_y;
                    self.f_callback_2966(arg_0, arg_1, arg_2)
                })
            }
            _ => f64::NAN,
        });
        f64::NAN
    }
}
