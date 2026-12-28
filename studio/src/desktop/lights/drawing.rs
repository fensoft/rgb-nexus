//! Same path encoding, transforms and pixel rounding as runtime/canvas.js.
//! Both backends share the rasterizer; native draws need no JS marshalling.
use super::canvas;
use std::f64::consts::TAU;
use tiny_skia::ColorU8;

pub(super) fn byte(x: f64) -> u8 {
    x.round_ties_even() as u8
}
pub(super) fn hex(s: &str) -> [f64; 3] {
    let [r, g, b, _] = s
        .parse::<csscolorparser::Color>()
        .unwrap_or_default()
        .to_rgba8();
    [r.into(), g.into(), b.into()]
}
pub(super) fn rgb(r: f64, g: f64, b: f64) -> String {
    format!("rgb({r},{g},{b})")
}
pub(super) fn rgba(r: f64, g: f64, b: f64, a: f64) -> String {
    format!("rgba({r},{g},{b},{a})")
}
pub(super) fn hsl(h: f64, s: f64, l: f64) -> String {
    format!("hsl({h},{s}%,{l}%)")
}
fn gradient(args: &[f64], stops: &[(f64, &str)]) -> String {
    let stops: Vec<_> = stops
        .iter()
        .filter(|(p, _)| p.is_finite())
        .map(|(p, s)| (p.clamp(0., 1.), s))
        .collect();
    serde_json::json!({"args":args,"stops":stops}).to_string()
}
pub(super) fn linear(x: f64, y: f64, u: f64, v: f64, stops: &[(f64, &str)]) -> String {
    gradient(&[x, y, u, v], stops)
}
pub(super) fn radial(
    x: f64,
    y: f64,
    r: f64,
    u: f64,
    v: f64,
    s: f64,
    stops: &[(f64, &str)],
) -> String {
    gradient(&[x, y, r, u, v, s], stops)
}

pub(super) struct Canvas {
    pub surface: canvas::Surface,
    pub alpha: f64,
    pub width: f64,
    pub op: String,
    matrix: [f64; 6],
    path: Vec<f32>,
    stack: Vec<(f64, f64, String, [f64; 6])>,
}
impl Default for Canvas {
    fn default() -> Self {
        Self {
            surface: canvas::surface(),
            alpha: 1.,
            width: 1.,
            op: "source-over".into(),
            matrix: [1., 0., 0., 1., 0., 0.],
            path: vec![],
            stack: vec![],
        }
    }
}
impl Canvas {
    // Like the compatibility host, offscreen canvas dimensions are logical:
    // storage and clipping are always 320 x 200.
    pub fn new(_: u32, _: u32) -> Self {
        Self::default()
    }
    pub fn put(&mut self, x: f64, y: f64, [r, g, b]: [u8; 3]) {
        if (0.0..320.).contains(&x) && (0.0..200.).contains(&y) {
            self.surface.borrow_mut()[0].pixels_mut()[y as usize * 320 + x as usize] =
                ColorU8::from_rgba(r, g, b, 255).premultiply();
        }
    }
    pub fn get(&self, x: f64, y: f64) -> [u8; 3] {
        if !(0.0..320.).contains(&x) || !(0.0..200.).contains(&y) {
            return [0; 3];
        }
        let p = self.surface.borrow()[0].pixels()[y as usize * 320 + x as usize].demultiply();
        [p.red(), p.green(), p.blue()]
    }
    pub fn save(&mut self) {
        self.stack
            .push((self.alpha, self.width, self.op.clone(), self.matrix));
    }
    pub fn restore(&mut self) {
        if let Some(state) = self.stack.pop() {
            (self.alpha, self.width, self.op, self.matrix) = state;
        }
    }
    pub fn translate(&mut self, x: f64, y: f64) {
        let [a, b, c, d, e, f] = self.matrix;
        self.matrix = [a, b, c, d, a * x + c * y + e, b * x + d * y + f];
    }
    pub fn rotate(&mut self, t: f64) {
        let [a, b, c, d, e, f] = self.matrix;
        let (s, k) = t.sin_cos();
        self.matrix = [
            a * k + c * s,
            b * k + d * s,
            c * k - a * s,
            d * k - b * s,
            e,
            f,
        ];
    }
    pub fn scale(&mut self, x: f64, y: f64) {
        let [a, b, c, d, e, f] = self.matrix;
        self.matrix = [a * x, b * x, c * y, d * y, e, f];
    }
    pub fn begin(&mut self) {
        self.path.clear();
    }
    pub fn move_to(&mut self, x: f64, y: f64) {
        self.path.extend([0., x as f32, y as f32]);
    }
    pub fn line_to(&mut self, x: f64, y: f64) {
        self.path.extend([1., x as f32, y as f32]);
    }
    pub fn close(&mut self) {
        self.path.push(4.);
    }
    pub fn arc(&mut self, x: f64, y: f64, r: f64, a: f64, b: f64) {
        self.ellipse(x, y, r, r, 0., a, b);
    }

    // Starfield draws independent, untransformed circles of radius 0.6..3.
    // Keep Canvas's exact polygon and blend order, including off-site trails
    // that may become visible after a remap. Reuse angles, paint and storage.
    pub fn star_discs(&mut self, style: &str, stars: impl Iterator<Item = (f64, f64, f64)>) {
        use tiny_skia::{FillRule, PathBuilder, Transform};
        static RINGS: std::sync::LazyLock<[Vec<(f64, f64)>; 12]> = std::sync::LazyLock::new(|| {
            std::array::from_fn(|n| {
                if n < 4 {
                    return vec![];
                }
                (0..=n)
                    .map(|j| {
                        let t = TAU * j as f64 / n as f64;
                        (t.cos(), t.sin())
                    })
                    .collect()
            })
        });
        let brush = canvas::paint(style, self.alpha as f32, &self.op);
        let mut images = self.surface.borrow_mut();
        let mut builder = PathBuilder::new();
        for (x, y, r) in stars {
            let n = (TAU * r.sqrt()).ceil().clamp(4., 11.) as usize;
            builder.move_to((x + r) as f32, y as f32);
            for &(u, v) in &RINGS[n][1..] {
                builder.line_to((x + r * u) as f32, (y + r * v) as f32);
            }
            if let Some(path) = builder.finish() {
                images[0].fill_path(
                    &path,
                    &brush,
                    FillRule::Winding,
                    Transform::identity(),
                    None,
                );
                builder = path.clear();
            } else {
                builder = PathBuilder::new();
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn ellipse(&mut self, x: f64, y: f64, rx: f64, ry: f64, angle: f64, a: f64, b: f64) {
        let mut d = b - a;
        if d.abs() >= TAU {
            d = TAU;
        } else if d < 0. {
            d += TAU;
        }
        let n = (d.abs() * rx.max(ry).sqrt()).ceil().clamp(4., 80.) as usize;
        let (s, k) = angle.sin_cos();
        for j in 0..=n {
            let t = a + d * j as f64 / n as f64;
            let (u, v) = (rx * t.cos(), ry * t.sin());
            let (px, py) = (x + u * k - v * s, y + u * s + v * k);
            if self.path.is_empty() {
                self.move_to(px, py);
            } else {
                self.line_to(px, py);
            }
        }
    }
    fn paint(&self, path: &[f32], style: &str, width: f64, op: &str) {
        canvas::draw(
            &self.surface,
            None,
            0,
            path,
            style,
            self.alpha as f32,
            width as f32,
            op,
            &self.matrix.map(|v| v as f32),
        );
    }
    pub fn fill(&self, s: &str) {
        self.paint(&self.path, s, 0., &self.op);
    }
    pub fn stroke(&self, s: &str) {
        self.paint(&self.path, s, self.width, &self.op);
    }
    pub fn fill_rect(&self, x: f64, y: f64, w: f64, h: f64, s: &str) {
        self.paint(
            &[5., x as f32, y as f32, w as f32, h as f32],
            s,
            0.,
            &self.op,
        );
    }
    pub fn clear_rect(&self, x: f64, y: f64, w: f64, h: f64) {
        self.paint(
            &[5., x as f32, y as f32, w as f32, h as f32],
            "black",
            0.,
            "clear",
        );
    }
    pub fn text(&self, text: &str, x: f64, y: f64, s: &str, font: &str, align: &str) {
        canvas::text(&self.surface, 0, text, x as f32, y as f32, s, font, align);
    }
}
impl Canvas {
    pub fn draw_image(&self, src: &Canvas, x: f64, y: f64, w: f64, h: f64) {
        let args = [x as f32, y as f32, w as f32, h as f32];
        canvas::copy(
            &mut self.surface.borrow_mut()[0],
            &src.surface.borrow()[0],
            &args,
            self.alpha as f32,
        );
    }
}

// An offscreen canvas can be part of a sparse kernel's simulation state.
// Never let a paused remap mutate the live offscreen surface through its Rc.
impl Clone for Canvas {
    fn clone(&self) -> Self {
        Self {
            surface: std::rc::Rc::new(std::cell::RefCell::new(self.surface.borrow().clone())),
            alpha: self.alpha,
            width: self.width,
            op: self.op.clone(),
            matrix: self.matrix,
            path: self.path.clone(),
            stack: self.stack.clone(),
        }
    }
}
