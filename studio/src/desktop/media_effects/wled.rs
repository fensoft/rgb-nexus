//! WLED wled00/image_loader.cpp: drawPixelCallback2D, updateScreenCallback
//! and renderImageToSegment, using Studio's virtual 22×6 segment.
use super::*;

pub(super) fn matrix(image: &RgbaImage, blur: u8) -> Matrix {
    let mut dst = [[0; 3]; WIDTH * HEIGHT];
    let (w, h) = (image.width() as usize, image.height() as usize);
    let mut last = None;
    // The WLED decoder walks a scanline right to left. The first pixel
    // reaching a repeated coordinate wins; later scanlines may overwrite it.
    for y in 0..h {
        for x in (0..w).rev() {
            let (col, row) = (x * WIDTH / w, y * HEIGHT / h);
            if last == Some((col, row)) {
                continue;
            }
            last = Some((col, row));
            let pixel = on_black(image.get_pixel(x as u32, y as u32).0);
            for j in row..(row + HEIGHT.div_ceil(h)).min(HEIGHT) {
                for i in col..(col + WIDTH.div_ceil(w)).min(WIDTH) {
                    dst[j * WIDTH + i] = pixel;
                }
            }
        }
    }
    if blur > 1 {
        blur_axis(&mut dst, blur, 1, WIDTH);
    }
    if blur >= 24 {
        blur_axis(&mut dst, blur, WIDTH, HEIGHT);
    }
    dst
}

// Segment::blur2D: keep, seep left and seep right are scaled separately
// with fast_color_scale (divide by 256), then summed.
fn blur_axis(dst: &mut Matrix, amount: u8, stride: usize, length: usize) {
    let src = *dst;
    let scale = |v: u8, s: u8| ((u16::from(v) * u16::from(s)) >> 8) as u8;
    for (i, pixel) in dst.iter_mut().enumerate() {
        let pos = (i / stride) % length;
        for (c, channel) in pixel.iter_mut().enumerate() {
            *channel = scale(src[i][c], 255 - amount);
            if pos > 0 {
                *channel += scale(src[i - stride][c], amount >> 1);
            }
            if pos + 1 < length {
                *channel += scale(src[i + stride][c], amount >> 1);
            }
        }
    }
}

pub(super) struct Player {
    frames: Vec<Matrix>,
    delays: Vec<u64>,
    speed: u64,
    index: usize,
    last: u64,
    delay: u64,
}
impl Player {
    pub(super) fn new(frames: Vec<Matrix>, delays: Vec<u64>, speed: u32) -> Self {
        Self {
            frames,
            delay: delays[0],
            delays,
            speed: speed.into(),
            index: 0,
            last: 0,
        }
    }
    pub(super) fn frame(&mut self, ms: u64) -> &Matrix {
        if ms < self.last {
            self.last = 0;
            self.index = 0;
            self.delay = self.delays[0];
        }
        let wait = self.delay * 2 - self.speed * self.delay / 128;
        let elapsed = ms - self.last;
        if elapsed >= wait && elapsed > 0 {
            self.index = (self.index + 1) % self.frames.len();
            self.delay = self.delays[self.index].saturating_sub(elapsed - wait);
            self.last = ms;
        }
        &self.frames[self.index]
    }
}
