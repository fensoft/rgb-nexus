// Generated locally by RGB Nexus from a verified Pixelblaze revision.
// Pixelblaze pattern: https://patterns.electromage.com/pattern/JhAQ36GnEHxzEFcCb
// Git repository (catalog only): https://github.com/fensoft/rgb-nexus
// Git commit (catalog only): 4714e636ac8b9c3d18c8bdf736ec0a20b151bb4e
// Source SHA-256: a329461a42eb9c258e00ad2f9f2e575c2cc42db94c508b234adeb7901e29c117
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
    id: "pixelblaze:a329461a42eb9c258e00ad2f9f2e575c2cc42db94c508b234adeb7901e29c117",
    name: "Rainbow Smiley",
    source: "Pixelblaze",
    sha256: Some("a329461a42eb9c258e00ad2f9f2e575c2cc42db94c508b234adeb7901e29c117"),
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
    v__images: Tensor,
    v_col: f64,
    v_dimension: f64,
    v_elapsedTime: f64,
    v_loopTime: f64,
    v_pixval: f64,
    v_row: f64,
    v_t1: f64,
    v_viewportOffsetX: f64,
    v_viewportOffsetY: f64,
    v_viewportWrap: f64,
}
impl Program for Kernel {
    fn runtime(&self) -> &pb::Runtime {
        &self.pb
    }
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]) {
        self.clock = clock;
        self.fuel = 1000000;
        self.v_col = f64::NAN;
        self.v_dimension = f64::NAN;
        self.v_elapsedTime = f64::NAN;
        self.v_loopTime = f64::NAN;
        self.v_pixval = f64::NAN;
        self.v_row = f64::NAN;
        self.v_t1 = f64::NAN;
        self.v_viewportOffsetX = f64::NAN;
        self.v_viewportOffsetY = f64::NAN;
        self.v_viewportWrap = f64::NAN;
        self.v_viewportOffsetX = 0.0;
        self.v_viewportOffsetY = 0.0;
        self.v_viewportWrap = 1.0;
        self.v_elapsedTime = 0.0;
        self.v_loopTime = 50.0;
        self.v__images = Tensor::zeros(1.0);
        let _ = ({
            let buf = self.v__images.clone();
            let key = 0.0;
            let val = Volume::zeros(1.0);
            buf.set(key, val)
        });
        let _ = ({
            let buf = (self.v__images.clone()).row(0.0);
            let key = 0.0;
            let val = Grid::zeros(16.0);
            buf.set(key, val)
        });
        let _ = ({
            let buf = ((self.v__images.clone()).row(0.0)).row(0.0);
            let key = 0.0;
            let val = Buffer::zeros(16.0);
            buf.set(key, val)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 0.0, 0.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 0.0, 1.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 0.0, 2.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 0.0, 3.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 0.0, 4.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 0.0, 5.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 0.0, 6.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 0.0, 7.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 0.0, 8.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 0.0, 9.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 0.0, 10.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 0.0, 11.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 0.0, 12.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 0.0, 13.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 0.0, 14.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 0.0, 15.0, arg_4)
        });
        let _ = ({
            let buf = ((self.v__images.clone()).row(0.0)).row(0.0);
            let key = 1.0;
            let val = Buffer::zeros(16.0);
            buf.set(key, val)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 1.0, 0.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 1.0, 1.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 1.0, 2.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 1.0, 3.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 1.0, 4.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 1.0, 5.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 1.0, 6.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 1.0, 7.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 1.0, 8.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 1.0, 9.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 1.0, 10.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 1.0, 11.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 1.0, 12.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 1.0, 13.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 1.0, 14.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 1.0, 15.0, arg_4)
        });
        let _ = ({
            let buf = ((self.v__images.clone()).row(0.0)).row(0.0);
            let key = 2.0;
            let val = Buffer::zeros(16.0);
            buf.set(key, val)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 2.0, 0.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 2.0, 1.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 2.0, 2.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 2.0, 3.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 2.0, 4.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 2.0, 5.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 2.0, 6.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 2.0, 7.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 2.0, 8.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 2.0, 9.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 2.0, 10.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 2.0, 11.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 2.0, 12.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 2.0, 13.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 2.0, 14.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 2.0, 15.0, arg_4)
        });
        let _ = ({
            let buf = ((self.v__images.clone()).row(0.0)).row(0.0);
            let key = 3.0;
            let val = Buffer::zeros(16.0);
            buf.set(key, val)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 3.0, 0.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 3.0, 1.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 3.0, 2.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 3.0, 3.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 3.0, 4.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 3.0, 5.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 3.0, 6.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 3.0, 7.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 3.0, 8.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 3.0, 9.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 3.0, 10.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 3.0, 11.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 3.0, 12.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 3.0, 13.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 3.0, 14.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 3.0, 15.0, arg_4)
        });
        let _ = ({
            let buf = ((self.v__images.clone()).row(0.0)).row(0.0);
            let key = 4.0;
            let val = Buffer::zeros(16.0);
            buf.set(key, val)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 4.0, 0.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 4.0, 1.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 4.0, 2.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 4.0, 3.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 4.0, 4.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 4.0, 5.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 4.0, 6.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 4.0, 7.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 4.0, 8.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 4.0, 9.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 4.0, 10.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 4.0, 11.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 4.0, 12.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 4.0, 13.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 4.0, 14.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 4.0, 15.0, arg_4)
        });
        let _ = ({
            let buf = ((self.v__images.clone()).row(0.0)).row(0.0);
            let key = 5.0;
            let val = Buffer::zeros(16.0);
            buf.set(key, val)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 5.0, 0.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 5.0, 1.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 5.0, 2.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 5.0, 3.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 5.0, 4.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 5.0, 5.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 5.0, 6.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 5.0, 7.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 5.0, 8.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 5.0, 9.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 5.0, 10.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 5.0, 11.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 5.0, 12.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 5.0, 13.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 5.0, 14.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 5.0, 15.0, arg_4)
        });
        let _ = ({
            let buf = ((self.v__images.clone()).row(0.0)).row(0.0);
            let key = 6.0;
            let val = Buffer::zeros(16.0);
            buf.set(key, val)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 6.0, 0.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 6.0, 1.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 6.0, 2.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 6.0, 3.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 6.0, 4.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 6.0, 5.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 6.0, 6.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 6.0, 7.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 6.0, 8.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 6.0, 9.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 6.0, 10.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 6.0, 11.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 6.0, 12.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 6.0, 13.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 6.0, 14.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 6.0, 15.0, arg_4)
        });
        let _ = ({
            let buf = ((self.v__images.clone()).row(0.0)).row(0.0);
            let key = 7.0;
            let val = Buffer::zeros(16.0);
            buf.set(key, val)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 7.0, 0.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 7.0, 1.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 7.0, 2.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 7.0, 3.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 7.0, 4.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 7.0, 5.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 7.0, 6.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 7.0, 7.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 7.0, 8.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 7.0, 9.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 7.0, 10.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 7.0, 11.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 7.0, 12.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 7.0, 13.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 7.0, 14.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 7.0, 15.0, arg_4)
        });
        let _ = ({
            let buf = ((self.v__images.clone()).row(0.0)).row(0.0);
            let key = 8.0;
            let val = Buffer::zeros(16.0);
            buf.set(key, val)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 8.0, 0.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 8.0, 1.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 8.0, 2.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 8.0, 3.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 8.0, 4.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 8.0, 5.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 8.0, 6.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 8.0, 7.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 8.0, 8.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 8.0, 9.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 8.0, 10.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 8.0, 11.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 8.0, 12.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 8.0, 13.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 8.0, 14.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 8.0, 15.0, arg_4)
        });
        let _ = ({
            let buf = ((self.v__images.clone()).row(0.0)).row(0.0);
            let key = 9.0;
            let val = Buffer::zeros(16.0);
            buf.set(key, val)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 9.0, 0.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 9.0, 1.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 9.0, 2.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 9.0, 3.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 9.0, 4.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 9.0, 5.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 9.0, 6.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 9.0, 7.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 9.0, 8.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 9.0, 9.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 9.0, 10.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 9.0, 11.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 9.0, 12.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 9.0, 13.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 9.0, 14.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 9.0, 15.0, arg_4)
        });
        let _ = ({
            let buf = ((self.v__images.clone()).row(0.0)).row(0.0);
            let key = 10.0;
            let val = Buffer::zeros(16.0);
            buf.set(key, val)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 10.0, 0.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 10.0, 1.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 10.0, 2.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 10.0, 3.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 10.0, 4.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 10.0, 5.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(1.0, 1.0, 11.0, 0.0);
            self.f_putPixel(0.0, 0.0, 10.0, 6.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 10.0, 7.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 10.0, 8.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(8.0, 8.0, 10.0, 0.0);
            self.f_putPixel(0.0, 0.0, 10.0, 9.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 10.0, 10.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 10.0, 11.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 10.0, 12.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 10.0, 13.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 10.0, 14.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 10.0, 15.0, arg_4)
        });
        let _ = ({
            let buf = ((self.v__images.clone()).row(0.0)).row(0.0);
            let key = 11.0;
            let val = Buffer::zeros(16.0);
            buf.set(key, val)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 11.0, 0.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 11.0, 1.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 11.0, 2.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 11.0, 3.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 11.0, 4.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 11.0, 5.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 11.0, 6.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 11.0, 7.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 11.0, 8.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 11.0, 9.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 11.0, 10.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 11.0, 11.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 11.0, 12.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 11.0, 13.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 11.0, 14.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 11.0, 15.0, arg_4)
        });
        let _ = ({
            let buf = ((self.v__images.clone()).row(0.0)).row(0.0);
            let key = 12.0;
            let val = Buffer::zeros(16.0);
            buf.set(key, val)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 12.0, 0.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 12.0, 1.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 12.0, 2.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 12.0, 3.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 12.0, 4.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 12.0, 5.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 12.0, 6.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 12.0, 7.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 12.0, 8.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 12.0, 9.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 12.0, 10.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 12.0, 11.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 12.0, 12.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 12.0, 13.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 12.0, 14.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 12.0, 15.0, arg_4)
        });
        let _ = ({
            let buf = ((self.v__images.clone()).row(0.0)).row(0.0);
            let key = 13.0;
            let val = Buffer::zeros(16.0);
            buf.set(key, val)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 13.0, 0.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 13.0, 1.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 13.0, 2.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 13.0, 3.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 13.0, 4.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 13.0, 5.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 13.0, 6.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 13.0, 7.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 13.0, 8.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 13.0, 9.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(255.0, 255.0, 255.0, 0.0);
            self.f_putPixel(0.0, 0.0, 13.0, 10.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 13.0, 11.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 13.0, 12.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 13.0, 13.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 13.0, 14.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 13.0, 15.0, arg_4)
        });
        let _ = ({
            let buf = ((self.v__images.clone()).row(0.0)).row(0.0);
            let key = 14.0;
            let val = Buffer::zeros(16.0);
            buf.set(key, val)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 14.0, 0.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 14.0, 1.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 14.0, 2.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 14.0, 3.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 14.0, 4.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 14.0, 5.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 14.0, 6.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 14.0, 7.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 14.0, 8.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 14.0, 9.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 14.0, 10.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 14.0, 11.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 14.0, 12.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 14.0, 13.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 14.0, 14.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 14.0, 15.0, arg_4)
        });
        let _ = ({
            let buf = ((self.v__images.clone()).row(0.0)).row(0.0);
            let key = 15.0;
            let val = Buffer::zeros(16.0);
            buf.set(key, val)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 15.0, 0.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 15.0, 1.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 15.0, 2.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 15.0, 3.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 15.0, 4.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 15.0, 5.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 15.0, 6.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 15.0, 7.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 15.0, 8.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 15.0, 9.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 15.0, 10.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 15.0, 11.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 15.0, 12.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 15.0, 13.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 15.0, 14.0, arg_4)
        });
        let _ = ({
            let arg_4: f64 = self.f_packRGBA(0.0, 0.0, 0.0, 255.0);
            self.f_putPixel(0.0, 0.0, 15.0, 15.0, arg_4)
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
    fn f__a(&mut self, mut v_l873_pixval: f64) -> f64 {
        return f64::from(
            pb::int(f64::from(
                pb::int(v_l873_pixval).wrapping_shl(pb::int(16.0) as u32),
            )) & pb::int(255.0),
        );
        f64::NAN
    }
    fn f__b(&mut self, mut v_l820_pixval: f64) -> f64 {
        return f64::from(
            pb::int(f64::from(
                pb::int(v_l820_pixval).wrapping_shl(pb::int(8.0) as u32),
            )) & pb::int(255.0),
        );
        f64::NAN
    }
    fn f__g(&mut self, mut v_l774_pixval: f64) -> f64 {
        return f64::from(pb::int(v_l774_pixval) & pb::int(255.0));
        f64::NAN
    }
    fn f__r(&mut self, mut v_l721_pixval: f64) -> f64 {
        return f64::from(
            pb::int(f64::from(
                pb::int(v_l721_pixval).wrapping_shr(pb::int(8.0) as u32),
            )) & pb::int(255.0),
        );
        f64::NAN
    }
    fn f_beforeRender(&mut self, mut v_l1072_delta: f64) -> f64 {
        self.v_t1 = self.pb.time(0.03);
        self.v_elapsedTime = ((self.v_elapsedTime) + (v_l1072_delta));
        if pb::truth(
            (if (self.v_elapsedTime) > (self.v_loopTime) {
                1.0
            } else {
                0.0
            }),
        ) {
            self.v_elapsedTime = 0.0;
        }
        f64::NAN
    }
    fn f_getPixel(
        &mut self,
        mut v_l433_image: f64,
        mut v_l433_frame: f64,
        mut v_l433_row: f64,
        mut v_l433_column: f64,
        mut v_l433_wrap: f64,
    ) -> f64 {
        if pb::truth(
            (if (v_l433_column)
                >= ({
                    let arg_0: f64 = v_l433_image;
                    let arg_1: f64 = v_l433_frame;
                    self.f_numColumns(arg_0, arg_1)
                })
            {
                1.0
            } else {
                0.0
            }),
        ) {
            if pb::truth((if !pb::truth(v_l433_wrap) { 1.0 } else { 0.0 })) {
                return 0.0;
            } else {
                v_l433_column = ((v_l433_column)
                    % ({
                        let arg_0: f64 = v_l433_image;
                        let arg_1: f64 = v_l433_frame;
                        self.f_numColumns(arg_0, arg_1)
                    }));
            }
        }
        return ((((self.v__images.clone()).row(v_l433_image)).row(v_l433_frame)).row(v_l433_row))
            .get(v_l433_column);
        f64::NAN
    }
    fn f_numColumns(&mut self, mut v_l237_image: f64, mut v_l237_frame: f64) -> f64 {
        return ((((self.v__images.clone()).row(v_l237_image)).row(v_l237_frame)).row(0.0))
            .length();
        f64::NAN
    }
    fn f_numFrames(&mut self, mut v_l105_image: f64) -> f64 {
        return ((self.v__images.clone()).row(v_l105_image)).length();
        f64::NAN
    }
    fn f_numImages(&mut self) -> f64 {
        return (self.v__images.clone()).length();
        f64::NAN
    }
    fn f_numRows(&mut self, mut v_l165_image: f64, mut v_l165_frame: f64) -> f64 {
        return (((self.v__images.clone()).row(v_l165_image)).row(v_l165_frame)).length();
        f64::NAN
    }
    fn f_packRGBA(
        &mut self,
        mut v_l643_r: f64,
        mut v_l643_g: f64,
        mut v_l643_b: f64,
        mut v_l643_a: f64,
    ) -> f64 {
        return ((((f64::from(pb::int(v_l643_r).wrapping_shl(pb::int(8.0) as u32))) + (v_l643_g))
            + (f64::from(pb::int(v_l643_b).wrapping_shr(pb::int(8.0) as u32))))
            + (f64::from(pb::int(v_l643_a).wrapping_shr(pb::int(16.0) as u32))));
        f64::NAN
    }
    fn f_putPixel(
        &mut self,
        mut v_l333_image: f64,
        mut v_l333_frame: f64,
        mut v_l333_row: f64,
        mut v_l333_column: f64,
        mut v_l333_value: f64,
    ) -> f64 {
        let _ = ({
            let buf =
                (((self.v__images.clone()).row(v_l333_image)).row(v_l333_frame)).row(v_l333_row);
            let key = v_l333_column;
            let val = v_l333_value;
            buf.set(key, val)
        });
        f64::NAN
    }
    fn f_render2D(
        &mut self,
        mut v_l1376_index: f64,
        mut v_l1376_x: f64,
        mut v_l1376_y: f64,
    ) -> f64 {
        self.v_dimension = f64::sqrt(132.0);
        self.v_row = f64::trunc(((v_l1376_x) * (self.v_dimension)));
        self.v_col = f64::trunc(((v_l1376_y) * (self.v_dimension)));
        self.v_pixval = ({
            let arg_2: f64 = ((self.v_row) + (self.v_viewportOffsetY));
            let arg_3: f64 = ((self.v_col) + (self.v_viewportOffsetX));
            let arg_4: f64 = self.v_viewportWrap;
            self.f_getPixel(0.0, 0.0, arg_2, arg_3, arg_4)
        });
        if pb::truth(
            (if ({
                let arg_0: f64 = self.v_pixval;
                self.f__a(arg_0)
            }) > (0.0)
            {
                1.0
            } else {
                0.0
            }),
        ) {
            let _ = ({
                let (__arg0, __arg1, __arg2) =
                    (((self.v_t1) + ((v_l1376_index) / (132.0))), 1.0, 1.0);
                self.pb.hsv(__arg0, __arg1, __arg2);
                f64::NAN
            });
        } else {
            let _ = ({
                let (__arg0, __arg1, __arg2) = (
                    ({
                        let arg_0: f64 = self.v_pixval;
                        self.f__r(arg_0)
                    }),
                    ({
                        let arg_0: f64 = self.v_pixval;
                        self.f__g(arg_0)
                    }),
                    ({
                        let arg_0: f64 = self.v_pixval;
                        self.f__b(arg_0)
                    }),
                );
                self.pb.rgb(__arg0, __arg1, __arg2);
                f64::NAN
            });
        }
        f64::NAN
    }
}
