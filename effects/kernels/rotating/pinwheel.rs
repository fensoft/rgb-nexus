#[derive(Default)]
struct Kernel {
    previous: f64,
    rotation: f64,
    colors: Vec<String>,
}

impl Light for Kernel {
    fn init(&mut self, _: &mut Canvas, h: &Host) {
        let palette = ["color1", "color2", "color3", "color4"].map(|k| hex(h.text(k)));
        let density = h.num("pinwheelDensity");
        let count = h.num("colorCount") as usize;
        let width = (360. / h.num("colorCount") / density).round() as usize;
        let rainbow = h.flag("rainbow");
        for degree in 0..360 {
            let color = if rainbow {
                hsl(degree as f64 * density, 100., 50.)
            } else {
                let index = degree / width;
                let start = palette[index % count];
                let end = palette[(index + 1) % count];
                let t = (degree % width) as f64 / width as f64;
                let [r, g, b] =
                    std::array::from_fn(|i| (start[i] + (end[i] - start[i]) * t).round());
                rgb(r, g, b)
            };
            self.colors.push(color);
        }
    }

    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        const RAD: f64 = std::f64::consts::PI / 180.;
        let dt = h.time - self.previous;
        self.previous = h.time;
        let direction = if h.flag("reversed") { -1. } else { 1. };
        self.rotation += (h.num("speed") * dt / 500. * direction) % 360.;
        let (x, y) = (h.num("xPos"), h.num("yPos"));
        c.fill_rect(0., 0., 320., 200., "black");
        for (degree, color) in self.colors.iter().enumerate() {
            let start = (degree as f64 + self.rotation) * RAD;
            let end = (degree as f64 + 3. + self.rotation) * RAD;
            c.begin();
            c.arc(x, y, 400., start, end);
            c.line_to(x, y);
            c.close();
            c.fill(color);
        }
    }
}
