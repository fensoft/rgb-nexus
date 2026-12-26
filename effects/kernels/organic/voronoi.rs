#[derive(Default)]
struct Kernel {
    sites: Vec<Site>,
    first: bool,
}
#[derive(Default)]
struct Site {
    x: f64,
    y: f64,
    dx: f64,
    dy: f64,
    style: String,
}
impl Site {
    fn color(&self, h: &Host) -> String {
        let random = |n: f64| (h.random() * n).floor();
        match h.text("colorMode") {
            "Random" => hsl(random(360.), 100., 50.),
            "Rainbow" => hsl(self.x / 320. * 360., 100., 50.),
            mode @ ("3-Custom Colors" | "4-Custom Colors") => {
                let i = random(if mode.starts_with('3') { 3. } else { 4. }) as usize;
                h.text(["color1", "color2", "color3", "color4"][i])
                    .to_owned()
            }
            mode => {
                let [hue, s, l] = scheme(mode)[random(6.) as usize];
                hsl(hue.into(), s.into(), l.into())
            }
        }
    }
    fn reset(&mut self, h: &Host) {
        self.x = (h.random() * 321.).floor();
        self.y = (h.random() * 201.).floor();
        self.style = self.color(h);
    }
}
impl Kernel {
    fn reset(&mut self, h: &Host) {
        self.sites = (0..h.num("siteCount").ceil() as usize)
            .map(|_| {
                let mut s = Site::default();
                s.reset(h);
                s
            })
            .collect();
    }
    fn update(&mut self, c: &mut Canvas, h: &Host) {
        let speed = h.num("speed");
        for site in &mut self.sites {
            site.dx = (site.dx + h.random() - 0.5) % speed;
            site.dy = (site.dy + h.random() - 0.5) % speed;
            site.x += site.dx;
            site.y += site.dy;
            if h.text("colorMode") == "Rainbow" {
                site.style = site.color(h);
            }
            if !(0. ..=320.).contains(&site.x) || !(0. ..=200.).contains(&site.y) {
                site.reset(h);
            }
        }
        let scale = h.num("scale");
        let metric = h.text("distanceFormula");
        let mut y = 0.;
        while y < 200. {
            let mut x = 0.;
            let mut start = 0.;
            let mut last = None;
            while x < 320. {
                let mut best = f64::INFINITY;
                let mut color = "";
                for s in &self.sites {
                    let (dx, dy) = ((x - s.x).abs(), (y - s.y).abs());
                    let distance = match metric {
                        "Manhattan" => dx + dy,
                        "Chebyshev" => dx.max(dy),
                        _ => (dx * dx + dy * dy).sqrt(),
                    };
                    if distance < best {
                        best = distance;
                        color = &s.style;
                    }
                }
                if let Some(previous) = last {
                    if previous != color {
                        c.fill_rect(start, y, x - start, scale, previous);
                        start = x;
                    }
                }
                last = Some(color);
                x += scale;
            }
            if let Some(style) = last {
                c.fill_rect(start, y, 320. - start, scale, style);
            }
            y += scale;
        }
        if h.flag("drawSites") {
            for site in &self.sites {
                c.fill_rect(site.x, site.y, scale, scale, h.text("siteColor"));
            }
        }
    }
}
impl Light for Kernel {
    fn init(&mut self, _: &mut Canvas, h: &Host) {
        self.reset(h);
        self.first = true;
    }
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        // Ready runs both as a host hook and as a scheduled callback. Each
        // schedules an update loop, with the second starting one tick later.
        if self.first {
            self.reset(h);
            self.first = false;
        } else {
            self.update(c, h);
        }
        self.update(c, h);
    }
}
