fn channels(color: &str) -> [f64; 3] {
    let [r, g, b] = hex(color).map(|v| v / 255.);
    let high = r.max(g).max(b);
    let low = r.min(g).min(b);
    let d = high - low;
    let sector = if d == 0. {
        0.
    } else if high == r {
        ((g - b) / d) % 6.
    } else if high == g {
        (b - r) / d + 2.
    } else {
        (r - g) / d + 4.
    };
    let lightness = (high + low) / 2.;
    let saturation = if d == 0. {
        0.
    } else {
        d / (1. - (2. * lightness - 1.).abs())
    };
    [sector * 60., saturation * 100., lightness * 100.]
}
