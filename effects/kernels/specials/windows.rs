#[derive(Default)]
struct Kernel;
fn enhance(color: [f64; 3], strength: f64) -> [f64; 3] {
    if strength <= 0. {
        return color;
    }
    let [r, g, b] = color.map(|c| c / 255.);
    let value = r.max(g).max(b);
    let d = value - r.min(g).min(b);
    let hue = if d == 0. {
        0.
    } else if value == r {
        60. * ((g - b) / d % 6.)
    } else if value == g {
        60. * ((b - r) / d + 2.)
    } else {
        60. * ((r - g) / d + 4.)
    };
    let hue = if hue < 0. { hue + 360. } else { hue };
    let saturation = if value == 0. { 0. } else { d / value };
    let k = if hue <= 163. {
        (hue - 105.) / 58.
    } else {
        (205. - hue) / 42.
    }
    .clamp(0., 1.);
    let weight = k * k * (3. - 2. * k);
    let mix = |a: f64, b: f64| a + (b - a) * strength;
    let h = ((mix(hue, hue - 40. * weight) % 360. + 360.) % 360.) / 60.;
    let s = mix(
        saturation,
        (saturation * 1.08 + 0.035 + 0.015 * weight).min(1.),
    );
    let v = mix(value, (value * (1.1 + 0.3 * weight)).min(1.));
    let c = v * s;
    let x = c * (1. - (h % 2. - 1.).abs());
    let rgb = match h as usize {
        0 => [c, x, 0.],
        1 => [x, c, 0.],
        2 => [0., c, x],
        3 => [0., x, c],
        4 => [x, 0., c],
        _ => [c, 0., x],
    };
    rgb.map(|p| ((p + (v - c)) * 255.).round())
}
impl Light for Kernel {
    fn init(&mut self, c: &mut Canvas, h: &Host) {
        let color = hex(if h.flag("windowsSync") {
            ACCENT
        } else {
            h.text("fixedColor")
        });
        let strength = if h.flag("colorEnhancer") {
            h.num("enhancerStrength") / 100.
        } else {
            0.
        };
        let [r, g, b] =
            enhance(color, strength).map(|p| (p * (h.num("ledIntensity") / 100.)).round());
        c.fill_rect(0., 0., 320., 200., &rgb(r, g, b));
    }
    fn draw(&mut self, _: &mut Canvas, _: &Host) {}
}
