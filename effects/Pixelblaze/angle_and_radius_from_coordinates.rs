// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/nRYA2Bxvuje4HAWsa
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: a2d406f81dfde20885767701c7902b3d4ea52eec0ec9aa8fd6eec185c6d12c59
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
    id: "pixelblaze:a2d406f81dfde20885767701c7902b3d4ea52eec0ec9aa8fd6eec185c6d12c59",
    name: "angle and radius from coordinates",
    source: "Pixelblaze",
    sha256: Some("a2d406f81dfde20885767701c7902b3d4ea52eec0ec9aa8fd6eec185c6d12c59"),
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
    v_HALF_PI: f64,
    v_h: f64,
    v_s: f64,
    v_t: f64,
    v_t1: f64,
    v_v: f64,
    v_x1: f64,
    v_y1: f64,
    v_z1: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_HALF_PI = f64::NAN;
        self.v_h = f64::NAN;
        self.v_s = f64::NAN;
        self.v_t = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_v = f64::NAN;
        self.v_x1 = f64::NAN;
        self.v_y1 = f64::NAN;
        self.v_z1 = f64::NAN;
        self.v_HALF_PI = ((PI) / (2.0));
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
    fn f_arctan2(&mut self, mut v_l106_y: f64, mut v_l106_x: f64) -> f64 {
        if pb::truth((if (v_l106_x) > (0.0) { 1.0 } else { 0.0 })) {
            return f64::atan(((v_l106_y) / (v_l106_x)));
        }
        if pb::truth((if (v_l106_y) > (0.0) { 1.0 } else { 0.0 })) {
            return ((self.v_HALF_PI) - (f64::atan(((v_l106_x) / (v_l106_y)))));
        }
        if pb::truth((if (v_l106_y) < (0.0) { 1.0 } else { 0.0 })) {
            return ((-(self.v_HALF_PI)) - (f64::atan(((v_l106_x) / (v_l106_y)))));
        }
        if pb::truth((if (v_l106_x) < (0.0) { 1.0 } else { 0.0 })) {
            return ((PI) + (f64::atan(((v_l106_y) / (v_l106_x)))));
        }
        return 1.0;
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l919_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(0.1);
        f64::NAN
    }
    fn f_getAngleInRads(&mut self, mut v_l340_x: f64, mut v_l340_y: f64) -> f64 {
        return ({
            let arg_0: f64 = ((v_l340_x) - (0.5));
            let arg_1: f64 = ((v_l340_y) - (0.5));
            self.f_arctan2(arg_0, arg_1)
        });
        f64::NAN
    }
    fn f_getRadius2D(&mut self, mut v_l695_x: f64, mut v_l695_y: f64) -> f64 {
        v_l695_x = ((v_l695_x) - (0.5));
        v_l695_y = ((v_l695_y) - (0.5));
        return f64::sqrt((((v_l695_x) * (v_l695_x)) + ((v_l695_y) * (v_l695_y))));
        f64::NAN
    }
    fn f_getRadius3D(&mut self, mut v_l797_x: f64, mut v_l797_y: f64, mut v_l797_z: f64) -> f64 {
        v_l797_x = ((v_l797_x) - (0.5));
        v_l797_y = ((v_l797_y) - (0.5));
        v_l797_z = ((v_l797_z) - (0.5));
        return f64::sqrt(
            ((((v_l797_x) * (v_l797_x)) + ((v_l797_y) * (v_l797_y))) + ((v_l797_z) * (v_l797_z))),
        );
        f64::NAN
    }
    fn f_getUnitAngle(&mut self, mut v_l617_x: f64, mut v_l617_y: f64) -> f64 {
        return (((PI)
            + ({
                let arg_0: f64 = ((v_l617_x) - (0.5));
                let arg_1: f64 = ((v_l617_y) - (0.5));
                self.f_arctan2(arg_0, arg_1)
            }))
            / (TAU));
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l1420_index: f64,
        mut v_l1420_x: f64,
        mut v_l1420_y: f64,
    ) -> f64 {
        let _ = ({
            let arg_0: f64 = v_l1420_index;
            let arg_1: f64 = v_l1420_x;
            let arg_2: f64 = v_l1420_y;
            self.f_render3D(arg_0, arg_1, arg_2, 0.5)
        });
        f64::NAN
    }
    fn f_render3D(
        &mut self,
        mut v_l987_index: f64,
        mut v_l987_x: f64,
        mut v_l987_y: f64,
        mut v_l987_z: f64,
    ) -> f64 {
        if pb::truth((if (v_l987_index) == (0.0) { 1.0 } else { 0.0 })) {
            self.v_t = ({
                let arg_0: f64 = v_l987_x;
                let arg_1: f64 = v_l987_y;
                let arg_2: f64 = v_l987_z;
                self.f_getRadius3D(arg_0, arg_1, arg_2)
            });
            self.v_x1 = v_l987_x;
            self.v_y1 = v_l987_y;
            self.v_z1 = v_l987_z;
        }
        self.v_v = pb::triangle(
            (({
                let arg_0: f64 = v_l987_x;
                let arg_1: f64 = v_l987_y;
                self.f_getUnitAngle(arg_0, arg_1)
            }) + (self.pb.time(((0.05) + ((v_l987_z) * (0.05)))))),
        );
        self.v_v = ({
            let (__x, __y): (f64, f64) = (self.v_v, 10.0);
            if __x.abs() == 1.0 && !__y.is_finite() {
                f64::NAN
            } else {
                pow(__x, __y)
            }
        });
        self.v_h = ({
            let arg_0: f64 = v_l987_x;
            let arg_1: f64 = v_l987_y;
            let arg_2: f64 = v_l987_z;
            self.f_getRadius3D(arg_0, arg_1, arg_2)
        });
        self.v_s = 1.0;
        let _ = ({
            let (__arg0, __arg1, __arg2) = (self.v_h, self.v_s, self.v_v);
            self.pb.hsv(__arg0, __arg1, __arg2);
            f64::NAN
        });
        f64::NAN
    }
}
