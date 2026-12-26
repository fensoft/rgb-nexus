struct Ramp {
    colors: &'static [[f64; 3]],
    first: [f64; 3],
    last: [f64; 3],
    custom: bool,
}

impl Ramp {
    fn new(h: &Host, a: &str, b: &str) -> Self {
        let name = h.text("palette");
        Self {
            colors: palette(name),
            first: hex(h.text(a)),
            last: hex(h.text(b)),
            custom: name == "Custom",
        }
    }

    fn at(&self, value: f64) -> [f64; 3] {
        let (a, b, t) = if self.custom {
            (self.first, self.last, value)
        } else {
            let value = value.clamp(0.0, 1.0);
            let last = self.colors.len() - 1;
            let step = 1.0 / last as f64;
            let i = (value / step) as usize;
            (
                self.colors[i],
                self.colors[(i + 1).min(last)],
                (value - i as f64 * step) / step,
            )
        };
        std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
    }
}
