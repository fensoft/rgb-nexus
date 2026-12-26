#[derive(Default)]
struct Kernel {
    hue: f64,
    bubbles: Vec<Bubble>,
}
struct Bubble {
    x: f64,
    y: f64,
    radius: f64,
    angle: f64,
    spin: f64,
    rise: f64,
}
impl Bubble {
    fn spawn(h: &Host, first: bool) -> Self {
        let radius = h.random() * 25. + 10.;
        Self {
            x: h.random() * 320.,
            y: if first {
                h.random() * 200.
            } else {
                200. + radius
            },
            radius,
            rise: h.random() + 1.,
            angle: h.random() * 360.,
            spin: h.random() * 5. + 1.,
        }
    }
}
impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        use std::f64::consts::PI;
        c.fill_rect(0., 0., 320., 200., h.text("backgroundColor"));
        self.hue = (self.hue + h.num("colorCycleSpeed") / 40.) % 360.;
        self.bubbles
            .resize_with(h.num("bubbleCount").ceil() as usize, || {
                Bubble::spawn(h, true)
            });
        let v = 0.32 * h.num("speed") - 0.22;
        for b in &mut self.bubbles {
            b.angle += b.spin;
            b.x += (b.angle * PI / 360.).sin() * v;
            b.y -= b.rise * v;
            if b.y < -b.radius {
                *b = Bubble::spawn(h, false);
            }
            let hue = if h.flag("rainbow") {
                b.x / 320. * 360.
            } else {
                0.
            } + if h.flag("colorCycle") { self.hue } else { 0. };
            let fill = if h.flag("rainbow") || h.flag("colorCycle") {
                hsl(hue, 100., 50.)
            } else {
                h.text("bubbleFill").into()
            };
            let outline = if h.flag("outline") {
                h.text("bubbleOutline")
            } else {
                &fill
            };
            c.width = 2.;
            c.begin();
            c.arc(b.x, b.y, b.radius, 0., PI * 2.);
            c.fill(&fill);
            c.stroke(outline);
            c.begin();
            c.arc(b.x, b.y, b.radius - 5., PI, 1.5 * PI);
            c.stroke(outline);
        }
    }
}
