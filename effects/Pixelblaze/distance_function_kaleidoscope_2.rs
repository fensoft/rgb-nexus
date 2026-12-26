// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/oH4GhmMnYuhJKTY2u
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: 573725780e7b5da096074b40480ef21c3586d759e437fcbc0389cc7f2bb67d73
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
    id: "pixelblaze:573725780e7b5da096074b40480ef21c3586d759e437fcbc0389cc7f2bb67d73",
    name: "distance function kaleidoscope 2",
    source: "Pixelblaze",
    sha256: Some("41b62035b09b3c63ffac89a9644a38bf8a615ed46959651867e20a4f8dbece40"),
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
    v_a: f64,
    v_c: f64,
    v_h: f64,
    v_livecount: f64,
    v_m: f64,
    v_pixels: Buffer,
    v_pixelsH: Buffer,
    v_secondcolor: f64,
    v_t1: f64,
    v_ta: f64,
    v_th: f64,
    v_timer: f64,
    v_ty: f64,
    v_tz: f64,
    v_v: f64,
    v_xo: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_a = f64::NAN;
        self.v_c = f64::NAN;
        self.v_h = f64::NAN;
        self.v_livecount = f64::NAN;
        self.v_m = f64::NAN;
        self.v_secondcolor = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_ta = f64::NAN;
        self.v_th = f64::NAN;
        self.v_timer = f64::NAN;
        self.v_ty = f64::NAN;
        self.v_tz = f64::NAN;
        self.v_v = f64::NAN;
        self.v_xo = f64::NAN;
        self.v_livecount = 0.;
        self.v_secondcolor = 0.;
        self.v_timer = 0.;
        self.v_pixels = Buffer::zeros(132.0);
        self.v_pixelsH = Buffer::zeros(132.0);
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
    fn f_beforeRender(&mut self, mut v_l833_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(3.0);
        self.v_ty = ((self.pb.time(40.0)) * (256.0));
        self.v_tz = ((self.pb.time(53.0)) * (256.0));
        self.v_ta = wave(
            ((3.0)
                * ({
                    let (__arg0, __arg1, __arg2, __arg3) =
                        (((self.pb.time(70.0)) * (256.0)), 0.0, 0.0, 0.0);
                    self.pb.perlin(__arg0, __arg1, __arg2)
                })),
        );
        self.v_th = self.pb.time(1.33);
        let _ = ({
            self.pb.reset_transform();
            f64::NAN
        });
        let _ = ({
            self.pb.translate((-(0.5)), (-(0.5)));
            f64::NAN
        });
        let _ = ({
            self.pb.scale(0.5214, 0.5214);
            f64::NAN
        });
        let _ = ({
            let (__arg0, __arg1) = (
                ((f64::sin(
                    ({
                        let (__arg0, __arg1, __arg2, __arg3) =
                            (((self.pb.time(41.0)) * (256.0)), 2.0, 5.0, 33.0);
                        self.pb.perlin(__arg0, __arg1, __arg2)
                    }),
                )) * (0.3)),
                ((f64::sin(
                    ({
                        let (__arg0, __arg1, __arg2, __arg3) =
                            (((self.pb.time(33.0)) * (256.0)), 12.0, 55.0, 22.0);
                        self.pb.perlin(__arg0, __arg1, __arg2)
                    }),
                )) * (0.3)),
            );
            self.pb.translate(__arg0, __arg1);
            f64::NAN
        });
        let _ = ({
            let (__arg0,) = (((TAU) * (wave(self.pb.time(3.0)))),);
            self.pb.rotate(__arg0);
            f64::NAN
        });
        f64::NAN
    }
    fn f_chebyshev(&mut self, mut v_l482_x: f64, mut v_l482_y: f64) -> f64 {
        return max(f64::abs(v_l482_x), f64::abs(v_l482_y));
        f64::NAN
    }
    fn f_deviation(&mut self, mut v_l655_x: f64, mut v_l655_y: f64) -> f64 {
        return f64::abs(((hypot(v_l655_x, v_l655_y)) - (0.52038)));
        f64::NAN
    }
    fn f_euclidean(&mut self, mut v_l143_x: f64, mut v_l143_y: f64) -> f64 {
        return hypot(v_l143_x, v_l143_y);
        f64::NAN
    }
    fn f_manhattan(&mut self, mut v_l776_x: f64, mut v_l776_y: f64) -> f64 {
        return ((f64::abs(v_l776_x)) + (f64::abs(v_l776_y)));
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l1256_index: f64,
        mut v_l1256_x: f64,
        mut v_l1256_y: f64,
    ) -> f64 {
        self.v_a = (((atan2(v_l1256_x, v_l1256_y)) + (PI)) / (TAU));
        self.v_m = (({
            let arg_0: f64 = v_l1256_x;
            let arg_1: f64 = v_l1256_y;
            self.f_manhattan(arg_0, arg_1)
        }) - (0.25));
        self.v_c = ({
            let arg_0: f64 = v_l1256_x;
            let arg_1: f64 = v_l1256_y;
            self.f_chebyshev(arg_0, arg_1)
        });
        self.v_xo = pb::triangle(f64::from(
            pb::int(((self.v_c) - ((self.v_t1) * (16.0))))
                ^ pb::int(((self.v_m) - ((self.v_t1) * (16.0)))),
        ));
        self.v_h = (((self.v_xo) * (0.5)) + (self.v_th));
        self.v_h = ({
            let buf = self.v_pixelsH.clone();
            let key = v_l1256_index;
            let val = pb::mix((self.v_pixelsH.clone()).get(v_l1256_index), self.v_h, 0.1);
            buf.set(key, val)
        });
        self.v_v = (({
            let (__arg0, __arg1, __arg2, __arg3, __arg4, __arg5, __arg6) = (
                ((self.v_xo) + ((pb::triangle((((self.v_a) * (3.0)) + (self.v_ta)))) * (0.5))),
                self.v_ty,
                self.v_tz,
                2.0,
                1.7,
                0.85,
                3.0,
            );
            self.pb
                .perlin_ridge(__arg0, __arg1, __arg2, __arg3, __arg4, __arg5, __arg6)
        }) - (0.2));
        self.v_v = ({
            let buf = self.v_pixels.clone();
            let key = v_l1256_index;
            let val = pb::mix((self.v_pixels.clone()).get(v_l1256_index), self.v_v, 0.3);
            buf.set(key, val)
        });
        self.v_v = pb::smoothstep(0.1, 0.8, self.v_v);
        let _ = ({
            let (__arg0, __arg1, __arg2) = (
                pb::triangle(self.v_h),
                1.0,
                ((((self.v_v) * (self.v_v)) * (self.v_v)) * (self.v_v)),
            );
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
    fn f_wavedistance(&mut self, mut v_l309_x: f64, mut v_l309_y: f64) -> f64 {
        return wave((((v_l309_x) * (v_l309_x)) + ((v_l309_y) * (v_l309_y))));
        f64::NAN
    }
}
