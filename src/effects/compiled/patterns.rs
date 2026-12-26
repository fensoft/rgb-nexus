//! Pixelblaze programs are stateful even inside render(). Run all cells in
//! their original order once, then resample the current image for any layout.
pub use super::buffers::{Buffer, Grid, Tensor, Volume};
use super::{
    pixel::{truth, Runtime},
    Color, Context, Effect, Point,
};
use chrono::{Datelike, Local, Timelike};

pub trait Program: Default {
    fn runtime(&self) -> &Runtime;
    fn initialize(&mut self, controls: &[f64], clock: [f64; 4]);
    fn advance(&mut self, dt: f64, ctx: &Context, clock: [f64; 4]);
    fn draw(&mut self, index: f64, x: f64, y: f64, z: f64);
}

pub struct Pattern<P: Program> {
    program: P,
    tempo: f64,
    image: [Color; 132],
    calendar: Option<[u8; 2]>,
    clock: bool,
    controls: Option<Vec<f64>>,
}

impl<P: Program> Pattern<P> {
    pub fn new(clock: bool) -> Self {
        Self {
            program: P::default(),
            tempo: 100.,
            image: [[0; 3]; 132],
            calendar: None,
            clock,
            controls: None,
        }
    }
}
impl<P: Program> Effect for Pattern<P> {
    fn configure_pattern(&mut self, controls: &[f64], seed: Option<u32>) {
        if let Some(seed) = seed {
            self.program.runtime().seed(seed)
        }
        self.tempo = controls[0];
        self.controls = Some(controls[1..].to_vec());
    }
    fn tap(&mut self, now_ms: f64) {
        self.program.runtime().tap(now_ms);
    }
    fn set_calendar(&mut self, hour: u8, weekday: u8) {
        self.calendar = Some([hour, weekday]);
    }
    fn update(&mut self, ctx: &Context) {
        let [hour, day] = if self.clock {
            self.calendar.unwrap_or_else(|| {
                let now = Local::now();
                [now.hour() as u8, now.weekday().number_from_sunday() as u8]
            })
        } else {
            [0, 0]
        };
        let p = &mut self.program;
        let clock = [hour, ctx.clock[1], ctx.clock[0], day].map(f64::from);
        if let Some(controls) = self.controls.take() {
            p.initialize(&controls, clock);
        }
        let dt = p.runtime().begin(ctx, self.tempo);
        p.advance(dt, ctx, clock);
        for (i, pixel) in self.image.iter_mut().enumerate() {
            let [x, y, z] = p.runtime().position(i);
            p.runtime().reset_color();
            p.draw(i as f64, x, y, z);
            *pixel = p.runtime().color();
        }
    }
    fn render(&self, point: Point) -> Color {
        self.image[point.i as usize]
    }
}

pub fn spectrum(ctx: &Context) -> (Buffer, f64, f64, f64) {
    let bins = (0usize..32)
        .map(|i| ctx.audio["freq"][i * 6].as_f64().unwrap_or_default() / 255.)
        .collect::<Vec<_>>();
    let high = bins.iter().copied().fold(0., f64::max);
    let at = bins.iter().position(|v| *v == high).unwrap_or_default();
    let density = ctx.audio["density"]
        .as_f64()
        .filter(|v| truth(*v))
        .unwrap_or_default();
    (Buffer::from_vec(bins), density, high, at as f64 * 625.)
}

#[test]
fn arrays_alias_and_reject_unbounded_indices() {
    let a = Buffer::zeros(2.);
    let b = a.clone();
    b.set(1., 17.);
    b.set(1e20, 9.);
    assert_eq!(a.get(1.), 17.);
    assert!(a.get(-1.).is_nan());
    assert_eq!(a.length(), 2.);
}
