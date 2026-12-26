#[derive(Default)]
struct Kernel {
    hue: f64,
    paused_at: Option<f64>,
    blocks: Vec<f64>,
    landed: bool,
}
impl Light for Kernel {
    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let size = h.num("blockSize").max(1.);
        let horizontal = h.flag("horizontalStack");
        let count = ((if horizontal { 320. } else { 200. }) / size).ceil() as usize;
        self.hue = (self.hue + h.num("colorCycleSpeed") / 40.) % 360.;
        c.fill_rect(0., 0., 320., 200., h.text("backgroundColor"));
        if let Some(start) = self.paused_at {
            if h.time > start + h.num("secondsBeforeClearing") * 1000. {
                self.paused_at = None;
                self.blocks.clear();
            }
        } else if self.blocks.len() == count && self.landed {
            self.paused_at = Some(h.time);
        } else if self.blocks.is_empty() || self.landed {
            self.blocks.push(if horizontal {
                320. + 2. * size
            } else {
                -2. * size
            });
        }
        let cycle = h.flag("colorCycleEnabled");
        let rainbow = h.flag("rainbowEnabled");
        for (i, p) in self.blocks.iter_mut().enumerate() {
            let hue = if rainbow {
                i as f64 / count as f64 * 360.
            } else {
                0.
            } + if cycle { self.hue } else { 0. };
            let style = if cycle || rainbow {
                hsl(hue, 100., 50.)
            } else {
                h.text("blockColor").into()
            };
            let target = if horizontal {
                i as f64 * size
            } else {
                200. - size - i as f64 * size
            };
            self.landed = if horizontal {
                *p <= target
            } else {
                *p >= target
            };
            if self.landed {
                *p = target;
            }
            if horizontal {
                c.fill_rect(*p, 0., size, 200., &style);
            } else {
                c.fill_rect(0., *p, 320., size, &style);
            }
            if !self.landed {
                *p += if horizontal { -1. } else { 1. } * h.num("fallingSpeed");
            }
        }
        let zone = h.text("safeZoneColor");
        let accent = if rainbow || cycle {
            hsl(self.hue, 100., 50.)
        } else {
            zone.to_owned()
        };
        c.fill_rect(0., 0., 20., h.num("safeZoneHeight"), zone);
        c.fill_rect(20., 0., 20., h.num("safeZoneHeight"), &accent);
    }
}
