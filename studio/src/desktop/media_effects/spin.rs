//! LedFx imagespin.py: ShrunkToFit, audio_data_updated and draw.
//! Band cutoffs and filter constants: ledfx/effects/audio.py.
//! steps_passed uses USUAL_FRAME_RATE in ledfx/effects/__init__.py.
use super::*;

pub(super) struct Spin {
    image: RgbaImage,
    album: bool,
    rotate: bool,
    expand: bool,
    filter: FilterType,
    min_size: f64,
    multiplier: f64,
    band: Option<usize>,
    power: [f64; 4],
    angle: f64,
    last: f64,
}

fn thumbnail(img: &RgbaImage, w: u32, h: u32, filter: FilterType) -> RgbaImage {
    let ratio = (f64::from(w) / f64::from(img.width()))
        .min(f64::from(h) / f64::from(img.height()))
        .min(1.);
    let side = |n: u32| (f64::from(n) * ratio).round().max(1.) as u32;
    imageops::resize(img, side(img.width()), side(img.height()), filter)
}

impl Spin {
    pub(super) fn new(mut image: RgbaImage, p: &Value) -> Self {
        // The image crate resamples RGBA channels independently. Store
        // premultiplied RGB throughout so transparent edge colors cannot
        // leak into the final paste onto the black matrix.
        for pixel in image.pixels_mut() {
            let [r, g, b] = on_black(pixel.0);
            pixel.0 = [r, g, b, pixel[3]];
        }
        Self {
            image: thumbnail(
                &image,
                WIDTH as u32 * 4,
                HEIGHT as u32 * 4,
                FilterType::CatmullRom,
            ),
            album: p["album_art"] == true,
            rotate: p["spin"] == true,
            expand: p["clip"] == true,
            filter: if p["bilinear"] == true {
                FilterType::Triangle
            } else {
                FilterType::Nearest
            },
            min_size: f64::from(number(p, "min_size", 30, 100)) / 100.,
            multiplier: f64::from(number(p, "multiplier", 50, 100)) / 100.,
            band: match p["frequency_range"].as_str() {
                Some("Beat") => Some(0),
                Some("Bass") => Some(1),
                Some("Mids") => Some(2),
                Some("High") => Some(3),
                _ => None,
            },
            power: [0.; 4],
            angle: 0.,
            last: 0.,
        }
    }

    pub(super) fn needs_audio(&self) -> bool {
        !self.album && self.multiplier > 0.
    }

    pub(super) fn set_audio(&mut self, audio: &Value) {
        if !self.needs_audio() {
            return;
        }
        let bins = audio["freq"].as_array().map_or(&[][..], Vec::as_slice);
        // Studio supplies 200 logarithmic FFT bands from 30 Hz to 18 kHz.
        // Cut at LedFx's 100, 250, 3000 and 10000 Hz boundaries.
        for (power, (a, b)) in self
            .power
            .iter_mut()
            .zip([(0, 38), (38, 66), (66, 144), (144, 182)])
        {
            let avg = bins
                .get(a..b.min(bins.len()))
                .unwrap_or_default()
                .iter()
                .filter_map(Value::as_f64)
                .sum::<f64>()
                / ((b - a) as f64 * 255.);
            let alpha = if avg > *power { 0.97 } else { 0.2 };
            *power += alpha * (avg.clamp(0., 1.) - *power);
        }
    }

    pub(super) fn draw(&mut self, elapsed: f64) -> Matrix {
        let power = self
            .band
            .map_or((self.power[0] + self.power[1]) * 0.5, |i| self.power[i]);
        let bar = power * self.multiplier * 2.;
        let (size, spin) = if self.album {
            (1., 1.)
        } else {
            (self.min_size + bar, bar)
        };
        let dt = (elapsed - self.last).max(0.);
        self.last = elapsed;
        let (w, h) = ((WIDTH as f64 * size) as u32, (HEIGHT as f64 * size) as u32);
        let mut matrix = [[0; 3]; WIDTH * HEIGHT];
        if w == 0 || h == 0 {
            return matrix;
        }
        let rotated;
        let source = if self.rotate {
            self.angle = (self.angle + spin * dt * 62. / 1000.) % 360.;
            rotated = rotate(&self.image, self.angle, self.expand);
            &rotated
        } else {
            &self.image
        };
        let scaled = thumbnail(source, w, h, self.filter);
        let dx = (WIDTH as i32 - scaled.width() as i32) / 2;
        let dy = (HEIGHT as i32 - scaled.height() as i32) / 2;
        for (x, y, pixel) in scaled.enumerate_pixels() {
            let col = (x as i32 + dx) as usize;
            let row = (y as i32 + dy) as usize;
            if col < WIDTH && row < HEIGHT {
                let [r, g, b, _] = pixel.0;
                matrix[row * WIDTH + col] = [r, g, b];
            }
        }
        matrix
    }
}

// Pillow rotates counterclockwise about the image center and defaults to
// nearest-neighbor sampling before the optional bilinear thumbnail stage.
fn rotate(src: &RgbaImage, degrees: f64, expand: bool) -> RgbaImage {
    if expand || src.width() == src.height() {
        match degrees {
            90. => return imageops::rotate270(src),
            180. => return imageops::rotate180(src),
            270. => return imageops::rotate90(src),
            _ => {}
        }
    }
    let (sin, cos) = degrees.to_radians().sin_cos();
    let (w, h) = (f64::from(src.width()), f64::from(src.height()));
    let extent = |side: f64, other: f64| {
        if !expand {
            return side as u32;
        }
        let size = side * cos.abs() + other * sin.abs();
        (((side + size) * 0.5).ceil() - ((side - size) * 0.5).floor()) as u32
    };
    let (ow, oh) = (extent(w, h), extent(h, w));
    image::RgbaImage::from_fn(ow, oh, |col, row| {
        let x = f64::from(col) + 0.5 - f64::from(ow) * 0.5;
        let y = f64::from(row) + 0.5 - f64::from(oh) * 0.5;
        let sx = cos * x - sin * y + w * 0.5;
        let sy = sin * x + cos * y + h * 0.5;
        if sx >= 0. && sy >= 0. && sx < w && sy < h {
            *src.get_pixel(sx as u32, sy as u32)
        } else {
            image::Rgba([0; 4])
        }
    })
}
