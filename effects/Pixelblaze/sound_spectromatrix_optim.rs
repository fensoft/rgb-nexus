// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/CtSeEcMSHMxAb6mgx
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 6151cd70149755ed565dada0e324e378b99460dbed9b337b4eedc78237bd5240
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
    id: "pixelblaze:6151cd70149755ed565dada0e324e378b99460dbed9b337b4eedc78237bd5240",
    name: "sound - spectromatrix optim",
    source: "Pixelblaze",
    sha256: Some("8b742f09a84a5d474caf3ad2cc2fa2e27dcffc9804fc4b8ac988c8d5b1bd60be"),
    audio: true,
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
    v_averageWindowMs: f64,
    v_averages: Buffer,
    v_brightnessFeedback: f64,
    v_dw: f64,
    v_energyAverage: f64,
    v_fade: f64,
    v_frequencyData: Buffer,
    v_i: f64,
    v_livecount: f64,
    v_maxFrequency: f64,
    v_maxFrequencyMagnitude: f64,
    v_pic: Buffer,
    v_pixels: Buffer,
    v_secondcolor: f64,
    v_sensitivity: f64,
    v_speed: f64,
    v_t1: f64,
    v_t2: f64,
    v_targetFill: f64,
    v_timer: f64,
    v_vals: Buffer,
    v_width: f64,
    v_wt1: f64,
    v_zigzag: f64,
    v_zoom: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_averageWindowMs = f64::NAN;
        self.v_brightnessFeedback = f64::NAN;
        self.v_dw = f64::NAN;
        self.v_energyAverage = f64::NAN;
        self.v_fade = f64::NAN;
        self.v_i = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_maxFrequency = f64::NAN;
        self.v_maxFrequencyMagnitude = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_sensitivity = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_t2 = f64::NAN;
        self.v_targetFill = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_width = f64::NAN;
        self.v_wt1 = f64::NAN;
        self.v_zigzag = f64::NAN;
        self.v_zoom = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_width = 14.0;
        self.v_zigzag = 1.0;
        self.v_averageWindowMs = 500.0;
        self.v_fade = 0.6;
        self.v_speed = 1.0;
        self.v_zoom = 0.3;
        self.v_targetFill = 0.15;
        self.v_pic = self.f_makePIController(1.0, 0.1, 300.0, 0.0, 300.0);
        self.v_sensitivity = 0.0;
        self.v_brightnessFeedback = 0.0;
        self.v_averages = Buffer::zeros(32.0);
        self.v_pixels = Buffer::zeros(132.0);
        self.v_vals = Buffer::zeros(32.0);
    }
    fn advance(&mut self, dt: f64, ctx: &Context, clock: [f64; 4]) {
        self.fuel = 1000000;
        self.clock = clock;
        (
            self.v_frequencyData,
            self.v_energyAverage,
            self.v_maxFrequencyMagnitude,
            self.v_maxFrequency,
        ) = patterns::spectrum(ctx);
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
    fn f_beforeRender(&mut self, mut v_l722_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(1.0);
        self.v_t2 = self.pb.time(0.6);
        self.v_wt1 = wave(((self.v_t1) * (self.v_speed)));
        self.v_sensitivity = ({
            let arg_0: Buffer = self.v_pic.clone();
            let arg_1: f64 = ((self.v_targetFill) - ((self.v_brightnessFeedback) / (132.0)));
            self.f_calcPIController(arg_0, arg_1)
        });
        self.v_brightnessFeedback = 0.0;
        self.v_dw = ((v_l722_delta) / (self.v_averageWindowMs));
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
                if !pb::truth((if (self.v_i) < (32.0) { 1.0 } else { 0.0 })) {
                    break;
                }
                let _ = ({
                    let buf = self.v_averages.clone();
                    let key = f64::trunc(self.v_i);
                    let val = max(
                        1e-5,
                        ((((self.v_averages.clone()).get(f64::trunc(self.v_i)))
                            * ((1.0) - (self.v_dw)))
                            + ((((self.v_frequencyData.clone()).get(f64::trunc(self.v_i)))
                                * (self.v_dw))
                                * (self.v_sensitivity))),
                    );
                    buf.set(key, val)
                });
                let _ = ({
                    let buf = self.v_vals.clone();
                    let key = f64::trunc(self.v_i);
                    let val = ((((((self.v_frequencyData.clone()).get(f64::trunc(self.v_i)))
                        * (self.v_sensitivity))
                        - (((self.v_averages.clone()).get(f64::trunc(self.v_i))) * (2.0)))
                        * (10.0))
                        * ((((self.v_averages.clone()).get(f64::trunc(self.v_i))) * (1000.0))
                            + (1.0)));
                    buf.set(key, val)
                });
            }
        }
        f64::NAN
    }
    fn f_calcPIController(&mut self, mut v_l578_pic: Buffer, mut v_l578_err: f64) -> f64 {
        let _ = ({
            let buf = v_l578_pic.clone();
            let key = 2.0;
            let val = pb::clamp(
                (((v_l578_pic.clone()).get(2.0)) + (v_l578_err)),
                (v_l578_pic.clone()).get(3.0),
                (v_l578_pic.clone()).get(4.0),
            );
            buf.set(key, val)
        });
        return max(
            0.5,
            max(
                ((((v_l578_pic.clone()).get(0.0)) * (v_l578_err))
                    + (((v_l578_pic.clone()).get(1.0)) * ((v_l578_pic.clone()).get(2.0)))),
                0.5,
            ),
        );
        f64::NAN
    }
    fn f_makePIController(
        &mut self,
        mut v_l413_kp: f64,
        mut v_l413_ki: f64,
        mut v_l413_start: f64,
        mut v_l413_min: f64,
        mut v_l413_max: f64,
    ) -> Buffer {
        let mut v_l413_pic: Buffer = Default::default();
        v_l413_pic = Buffer::zeros(5.0);
        let _ = ({
            let buf = v_l413_pic.clone();
            let key = 0.0;
            let val = v_l413_kp;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l413_pic.clone();
            let key = 1.0;
            let val = v_l413_ki;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l413_pic.clone();
            let key = 2.0;
            let val = v_l413_start;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l413_pic.clone();
            let key = 3.0;
            let val = v_l413_min;
            buf.set(key, val)
        });
        let _ = ({
            let buf = v_l413_pic.clone();
            let key = 4.0;
            let val = v_l413_max;
            buf.set(key, val)
        });
        return v_l413_pic.clone();
        Default::default()
    }
    fn f_render(&mut self, mut v_l1917_index: f64) -> f64 {
        let mut v_l1917_height: f64 = f64::NAN;
        let mut v_l1917_width: f64 = f64::NAN;
        let mut v_l1917_x: f64 = f64::NAN;
        let mut v_l1917_y: f64 = f64::NAN;
        v_l1917_width = 8.0;
        v_l1917_height = 8.0;
        v_l1917_y = f64::floor(((v_l1917_index) / (v_l1917_width)));
        v_l1917_x = ((v_l1917_index) % (v_l1917_width));
        v_l1917_x = (if pb::truth(
            (if ((v_l1917_y) % (2.0)) == (0.0) {
                1.0
            } else {
                0.0
            }),
        ) {
            v_l1917_x
        } else {
            (((v_l1917_width) - (1.0)) - (v_l1917_x))
        });
        v_l1917_x = ((v_l1917_x) / (v_l1917_width));
        v_l1917_y = ((v_l1917_y) / (v_l1917_height));
        let _ = ({
            let arg_0: f64 = v_l1917_index;
            let arg_1: f64 = v_l1917_x;
            let arg_2: f64 = v_l1917_y;
            self.f_render2D(arg_0, arg_1, arg_2)
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l1691_index: f64,
        mut v_l1691_x: f64,
        mut v_l1691_y: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l1691_index;
            let arg_1: f64 = v_l1691_x;
            let arg_2: f64 = v_l1691_y;
            self.f_render3D(arg_0, arg_1, arg_2, 0.0)
        });
        f64::NAN
    }
    fn f_render3D(
        &mut self,
        mut v_l1266_index: f64,
        mut v_l1266_x: f64,
        mut v_l1266_y: f64,
        mut v_l1266_z: f64,
    ) -> f64 {
        let mut v_l1266_h: f64 = f64::NAN;
        let mut v_l1266_i: f64 = f64::NAN;
        let mut v_l1266_s: f64 = f64::NAN;
        let mut v_l1266_v: f64 = f64::NAN;
        v_l1266_i = 0.0;
        v_l1266_h = 0.0;
        v_l1266_s = 0.0;
        v_l1266_v = 0.0;
        v_l1266_i = ((pb::triangle(
            ((((wave(((((v_l1266_x) + (v_l1266_z)) * (self.v_zoom)) + (self.v_wt1))))
                + (wave(((((v_l1266_y) + (v_l1266_z)) * (self.v_zoom)) - (self.v_wt1)))))
                * (0.5))
                + (self.v_t2)),
        )) * (31.0));
        v_l1266_v = (self.v_vals.clone()).get(f64::trunc(v_l1266_i));
        v_l1266_h = (((v_l1266_i) / (60.0)) + (self.v_t1));
        v_l1266_v = (if pb::truth((if (v_l1266_v) > (0.0) { 1.0 } else { 0.0 })) {
            ((v_l1266_v) * (v_l1266_v))
        } else {
            0.0
        });
        v_l1266_s = ((1.0) - (v_l1266_v));
        let _ = ({
            let buf = self.v_pixels.clone();
            let key = f64::trunc(v_l1266_index);
            let val = ((((self.v_pixels.clone()).get(f64::trunc(v_l1266_index))) * (self.v_fade))
                + (v_l1266_v));
            buf.set(key, val)
        });
        v_l1266_v = (self.v_pixels.clone()).get(f64::trunc(v_l1266_index));
        self.v_brightnessFeedback =
            ((self.v_brightnessFeedback) + (pb::clamp(v_l1266_v, 0.0, 2.0)));
        let _ = ({
            self.pb.hsv(v_l1266_h, v_l1266_s, v_l1266_v);
            f64::NAN
        });
        f64::NAN
    }
}
