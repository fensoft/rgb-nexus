// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/q8oKvkD7R57DBkGKj
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 2f31952a1862d0921283860e27e778d7fdc77446ecc47614c0e5b3cc4be037b2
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
    id: "pixelblaze:2f31952a1862d0921283860e27e778d7fdc77446ecc47614c0e5b3cc4be037b2",
    name: "Scary Pumpkin",
    source: "Pixelblaze",
    sha256: Some("09aa121883002e44ee626321d118783a35207846ea7ac2285cc97aec58228c68"),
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
    v_dist: f64,
    v_eyel: f64,
    v_eyer: f64,
    v_flash: f64,
    v_h: f64,
    v_isFace: f64,
    v_livecount: f64,
    v_noiseTime: f64,
    v_noiseYTime: f64,
    v_nose: f64,
    v_outx: f64,
    v_outy: f64,
    v_r: f64,
    v_s: f64,
    v_secondcolor: f64,
    v_smile: f64,
    v_speed: f64,
    v_timebase: f64,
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
        self.v_dist = f64::NAN;
        self.v_eyel = f64::NAN;
        self.v_eyer = f64::NAN;
        self.v_flash = f64::NAN;
        self.v_h = f64::NAN;
        self.v_isFace = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_noiseTime = f64::NAN;
        self.v_noiseYTime = f64::NAN;
        self.v_nose = f64::NAN;
        self.v_outx = f64::NAN;
        self.v_outy = f64::NAN;
        self.v_r = f64::NAN;
        self.v_s = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_smile = f64::NAN;
        self.v_speed = f64::NAN;
        self.v_timebase = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_v = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        let _ = ({
            self.pb.translate((-(0.5)), (-(0.5)));
            f64::NAN
        });
        self.v_timebase = 0.0;
        self.v_speed = 0.15;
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
    fn f_beforeRender(&mut self, mut v_l1028_delta: f64) -> f64 {
        self.v_timebase = (((self.v_timebase) + ((v_l1028_delta) / (1000.0))) % (3600.0));
        self.v_noiseTime = ((self.v_timebase) * (self.v_speed));
        self.v_noiseYTime = (((self.v_timebase) * (self.v_speed)) / (2.0));
        self.v_flash = f64::tan(f64::cos(
            (((self.v_timebase) * (2.0)) + (f64::sin(((30.0) * (self.v_timebase))))),
        ));
        f64::NAN
    }
    fn f_moon(
        &mut self,
        mut v_l551_x: f64,
        mut v_l551_y: f64,
        mut v_l551_radius: f64,
        mut v_l551_cutoutRadius: f64,
        mut v_l551_cutoutPos: f64,
    ) -> f64 {
        let mut v_l551_a: f64 = f64::NAN;
        let mut v_l551_b: f64 = f64::NAN;
        let mut v_l551_c2: f64 = f64::NAN;
        v_l551_y = f64::abs(v_l551_y);
        v_l551_x = (-(v_l551_x));
        v_l551_c2 = ((v_l551_cutoutPos) * (v_l551_cutoutPos));
        v_l551_a = (((((v_l551_radius) * (v_l551_radius))
            - ((v_l551_cutoutRadius) * (v_l551_cutoutRadius)))
            + (v_l551_c2))
            / ((2.0) * (v_l551_cutoutPos)));
        v_l551_b = f64::sqrt(max(
            (((v_l551_radius) * (v_l551_radius)) - ((v_l551_a) * (v_l551_a))),
            0.0,
        ));
        if pb::truth(
            (if ((v_l551_cutoutPos) * (((v_l551_x) * (v_l551_b)) - ((v_l551_y) * (v_l551_a))))
                > ((v_l551_c2) * (max(((v_l551_b) - (v_l551_y)), 0.0)))
            {
                1.0
            } else {
                0.0
            }),
        ) {
            return hypot(((v_l551_x) - (v_l551_a)), ((v_l551_y) - (v_l551_b)));
        }
        return max(
            ((hypot(v_l551_x, v_l551_y)) - (v_l551_radius)),
            (-((hypot(((v_l551_x) - (v_l551_cutoutPos)), v_l551_y)) - (v_l551_cutoutRadius))),
        );
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l1324_index: f64,
        mut v_l1324_x: f64,
        mut v_l1324_y: f64,
    ) -> f64 {
        self.v_r = hypot(v_l1324_x, v_l1324_y);
        if pb::truth(
            (if (f64::abs(self.v_r)) > (0.55) {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                self.pb.rgb(0.0, 0.0, 0.0);
                f64::NAN
            });
            return f64::NAN;
        }
        self.v_eyel = ({
            let arg_0: f64 = ((v_l1324_x) - (0.24));
            let arg_1: f64 = ((v_l1324_y) + (0.25));
            self.f_triangle(arg_0, arg_1, 0.17)
        });
        self.v_eyer = ({
            let arg_0: f64 = ((v_l1324_x) + (0.24));
            let arg_1: f64 = ((v_l1324_y) + (0.25));
            self.f_triangle(arg_0, arg_1, 0.17)
        });
        self.v_nose = ({
            let arg_0: f64 = v_l1324_x;
            let arg_1: f64 = ((v_l1324_y) - (0.08));
            self.f_triangle(arg_0, arg_1, 0.172)
        });
        self.v_smile = ({
            let arg_0: f64 = v_l1324_y;
            let arg_1: f64 = v_l1324_x;
            self.f_moon(arg_0, arg_1, 0.4, 0.4, 0.1)
        });
        self.v_isFace = ({
            let __lhs = ({
                let __lhs = ({
                    let __lhs = (if (self.v_nose) < (0.0) { 1.0 } else { 0.0 });
                    if !pb::truth(__lhs) {
                        (if (self.v_eyel) < (0.0) { 1.0 } else { 0.0 })
                    } else {
                        __lhs
                    }
                });
                if !pb::truth(__lhs) {
                    (if (self.v_eyer) < (0.0) { 1.0 } else { 0.0 })
                } else {
                    __lhs
                }
            });
            if !pb::truth(__lhs) {
                (if (self.v_smile) < (0.0) { 1.0 } else { 0.0 })
            } else {
                __lhs
            }
        });
        if pb::truth(self.v_isFace) {
            self.v_h = 0.33333;
            self.v_v = self.v_flash;
            self.v_s = 1.0;
        } else {
            self.v_dist = ((2.0) / (self.v_r));
            let _ = ({
                let arg_0: f64 = v_l1324_x;
                let arg_1: f64 = v_l1324_y;
                let arg_2: f64 = self.v_dist;
                self.f_rotate2D(arg_0, arg_1, arg_2)
            });
            self.v_v = max(
                0.025,
                ((f64::abs(
                    ({
                        let (__arg0, __arg1, __arg2, __arg3, __arg4, __arg5) = (
                            ((self.v_outx) + (self.v_noiseTime)),
                            ((self.v_outy) + (self.v_noiseYTime)),
                            self.v_noiseTime,
                            1.0,
                            0.8,
                            3.0,
                        );
                        self.pb
                            .perlin_fbm(__arg0, __arg1, __arg2, __arg3, __arg4, __arg5)
                    }),
                )) / (3.5)),
            );
            self.v_h = (((0.02) * (self.v_v)) + ((self.v_v) * (0.25)));
            self.v_s = ((1.0) - ((self.v_v) * (0.15)));
        }
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_rotate2D(
        &mut self,
        mut v_l244_inx: f64,
        mut v_l244_iny: f64,
        mut v_l244_angle: f64,
    ) -> f64 {
        let mut v_l244_cosT: f64 = f64::NAN;
        let mut v_l244_sinT: f64 = f64::NAN;
        let mut v_l244_x: f64 = f64::NAN;
        let mut v_l244_y: f64 = f64::NAN;
        v_l244_cosT = f64::cos(v_l244_angle);
        v_l244_sinT = f64::sin(v_l244_angle);
        v_l244_x = ((v_l244_inx) - (0.5));
        v_l244_y = ((v_l244_iny) - (0.5));
        self.v_outx = ((((v_l244_cosT) * (v_l244_x)) - ((v_l244_sinT) * (v_l244_y))) + (0.5));
        self.v_outy = ((((v_l244_sinT) * (v_l244_x)) + ((v_l244_cosT) * (v_l244_y))) + (0.5));
        f64::NAN
    }
    fn f_triangle(&mut self, mut v_l941_x: f64, mut v_l941_y: f64, mut v_l941_r: f64) -> f64 {
        return ((max(
            (((f64::abs(v_l941_x)) * (0.866025)) - ((v_l941_y) * (0.5))),
            v_l941_y,
        )) - ((v_l941_r) / (2.0)));
        f64::NAN
    }
}
