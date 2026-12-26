//! Sample the Pixelblaze adapter's overlapping 16 × 34 rectangles in draw order.

pub fn sample(colors: &[[u8; 3]; 132], point: [u16; 2]) -> [u8; 3] {
    let [x, y] = point.map(usize::from);
    let col = (((x + 1) * 22 - 1) / 320).min(21);
    let row = (((y + 1) * 6 - 1) / 200).min(5);
    let index = row * 22 + col;

    // Unlike the RGB Hub packs, Pixelblaze doesn't floor the Y origin.
    // tiny-skia rounds the fractional top to 8 bits, then uses its complement.
    let coverage = match y {
        33 | 133 => 171,
        66 | 166 => 85,
        _ => return colors[index],
    };
    let blend = |dst: [u8; 3], src: [u8; 3]| {
        std::array::from_fn(|i| {
            let sum = u16::from(dst[i]) * (255 - coverage) + u16::from(src[i]) * coverage;
            // tiny-skia's low-precision coverage interpolation rounds up /256.
            ((sum + 255) >> 8) as u8
        })
    };

    // The previous row already painted this pixel opaquely. Where two
    // columns overlap, both partial top edges are then drawn left to right.
    let mut dst = colors[index - 22];
    if col > 0 && x < (col - 1) * 320 / 22 + 16 {
        dst = blend(dst, colors[index - 1]);
    }
    blend(dst, colors[index])
}
