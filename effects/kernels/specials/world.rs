use std::f64::consts::PI;
use std::rc::Rc;
const DENSE: bool = true;

#[derive(Default, Clone)]
struct Kernel {
    start: f64,
    height: f64,
    original: Option<Rc<tiny_skia::Pixmap>>,
}

fn star(c: &mut Canvas, x: f64, y: f64, r: f64, rotation: f64, style: &str) {
    c.begin();
    for i in 0..5 {
        let a = PI / 2. + i as f64 * 4. * PI / 5. + rotation;
        let (u, v) = (x + r * a.cos(), y - r * a.sin());
        if i == 0 {
            c.move_to(u, v);
        } else {
            c.line_to(u, v);
        }
    }
    c.close();
    c.fill(style);
}

fn puerto_rico(c: &mut Canvas, flag: &str) -> f64 {
    let border = flag == "Puerto Rico (with border)";
    let blue = match flag {
        "Puerto Rico (Black)" => "#000",
        "Puerto Rico (Revolutionary)" => "#88CFFA",
        _ => "#0044ff",
    };
    let height = 320. / 1.5;
    let size = height / 5.;
    let span = 0.54 * 320.;
    c.width = 3.;
    c.fill_rect(0., 0., 320., height, "white");
    for i in [0., 2., 4.] {
        let y = i * size;
        c.fill_rect(
            0.,
            y,
            320.,
            size,
            if blue == "#000" { "#000" } else { "#ed0000" },
        );
        if border {
            c.begin();
            c.move_to(0., y);
            c.line_to(320., y);
            c.line_to(320., y + size);
            c.line_to(0., y + size);
            c.close();
            c.stroke("#000");
        }
    }
    c.begin();
    c.move_to(0., 0.);
    c.line_to(span, height / 2.);
    c.line_to(0., height);
    c.close();
    c.fill(blue);
    if border {
        c.stroke("#000");
    }
    c.begin();
    for i in 0..10 {
        let r = size * 0.8 * if i % 2 == 0 { 1. } else { 0.38197 };
        let angle = PI / 2. + i as f64 * PI / 5.;
        let (x, y) = (span * 0.35 + r * angle.cos(), height / 2. - r * angle.sin());
        if i == 0 {
            c.move_to(x, y);
        } else {
            c.line_to(x, y);
        }
    }
    c.close();
    c.fill("white");
    if border {
        c.stroke("#000");
    }
    height
}

fn base(c: &mut Canvas, flag: &str) -> f64 {
    match flag {
        "United States of America" => {
            let size = 160. / 13.;
            c.fill_rect(0., 0., 320., 160., "#fff");
            for i in (0..13).step_by(2) {
                c.fill_rect(0., i as f64 * size, 320., size, "#B31942");
            }
            c.fill_rect(0., 0., 128., 7. * size, "#0A3161");
            let dx = 128. / 12.;
            let dy = 7. * size / 10.;
            for i in 0..9 {
                for j in 0..(6 - i % 2) {
                    star(
                        c,
                        (1 + i % 2) as f64 * dx + j as f64 * dx * 2.,
                        dy + i as f64 * dy,
                        size * 0.3,
                        0.,
                        "#fff",
                    );
                }
            }
            160.
        }
        "Vietnam" | "China" => {
            let height = 320. / 1.5;
            if flag == "Vietnam" {
                c.fill_rect(0., 0., 320., height, "#da251d");
                star(c, 160., height / 2., height / 5., 0., "#ffff00");
            } else {
                c.fill_rect(0., 0., 320., height, "#de2910");
                star(
                    c,
                    5. * 320. / 30.,
                    5. * height / 20.,
                    3. * height / 20.,
                    0.,
                    "#ffde00",
                );
                for (u, v, a) in [
                    (10., 2., 55.),
                    (12., 4., 145.),
                    (12., 7., 0.),
                    (10., 9., 55.),
                ] {
                    star(
                        c,
                        u * 320. / 30.,
                        v * height / 20.,
                        height / 30.,
                        a,
                        "#ffde00",
                    );
                }
            }
            height
        }
        name if name.starts_with("Puerto Rico") => puerto_rico(c, name),
        _ => rectangles(c, flag),
    }
}
impl Light for Kernel {
    fn supports(&self, values: &Value) -> bool {
        // Image downloads and the custom URL are not geometric flags.
        let name = values["flag"].as_str().unwrap_or("");
        RECT_FLAGS.contains(&name)
            || matches!(
                name,
                "United States of America"
                    | "Vietnam"
                    | "China"
                    | "Puerto Rico"
                    | "Puerto Rico (Black)"
                    | "Puerto Rico (Revolutionary)"
                    | "Puerto Rico (with border)"
            )
    }
    fn init(&mut self, c: &mut Canvas, h: &Host) {
        self.start = h.now;
        self.height = base(c, h.text("flag"));
        self.original = Some(Rc::new(c.surface.borrow()[0].clone()));
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let Some(img) = self.original.as_ref() else {
            return;
        };
        let period = 100. / h.num("speed") * 100.;
        let phase = (h.now - self.start) / period;
        let wave = h.flag("enableAnimation");
        let boost = if wave && h.flag("soundResponsive") {
            (h.audio().level * h.num("soundResponsiveness") * 0.1).min(5.)
        } else {
            0.
        };
        let offset = |x: f64| {
            (x / 40. - phase).sin()
                * (15. + boost)
                * (1. - x / 320. * 0.4)
                * (1. + x / 320. * 0.8)
                * (x / 320.)
        };
        let mut maps = c.surface.borrow_mut();
        let pixels = maps[0].pixels_mut();
        for &[x, y] in h.points {
            let i = y as usize * 320 + x as usize;
            if !wave || i >= (320. * self.height).floor() as usize {
                pixels[i] = img.pixels()[i];
                continue;
            }
            let x = f64::from(x);
            let d = offset(x);
            let source = (y as f64 + d + 0.5).floor();
            if source < 0. || source >= self.height.floor().min(200.) {
                pixels[i] = tiny_skia::ColorU8::from_rgba(0, 0, 0, 255).premultiply();
                continue;
            }
            let shade =
                ((d - if x == 0. { 0. } else { offset(x - 1.) }) * 150. * 3.).clamp(-40., 40.);
            let p = img.pixels()[source as usize * 320 + x as usize].demultiply();
            let [r, g, b] =
                [p.red(), p.green(), p.blue()].map(|v| byte(v as f64 * (1. + shade / 255.)));
            pixels[i] = tiny_skia::ColorU8::from_rgba(r, g, b, p.alpha()).premultiply();
        }
    }
}
