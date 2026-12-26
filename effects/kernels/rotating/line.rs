#[derive(Default)]
struct Kernel {
    angle: f64,
    reverse: bool,
    last: f64,
    deadline: f64,
    gradient: String,
}
impl Light for Kernel {
    fn init(&mut self, _: &mut Canvas, h: &Host) {
        self.angle = if CONTINUOUS { 0. } else { 4700. };
        let stops = glow_stops(
            h,
            &[
                (0., 0.),
                (0.06, 0.019),
                (0.08575, 0.037),
                (0.1225, 0.075),
                (0.175, 0.15),
                (0.25, 0.3),
                (0.5, 1.),
                (0.75, 0.3),
                (0.825, 0.15),
                (0.8775, 0.075),
                (0.91425, 0.037),
                (0.94, 0.019),
                (1., 0.),
            ],
        );
        let refs = stops
            .iter()
            .map(|(pos, color)| (*pos, color.as_str()))
            .collect::<Vec<_>>();
        let width = h.num("distance");
        let x = 160. - width / 2.;
        self.gradient = linear(x, 0., x + width, 0., &refs);
    }

    fn draw(&mut self, c: &mut Canvas, h: &Host) {
        let mut step = h.num("speed");
        if THROTTLED {
            let frame = 1000. / h.num("targetFPS");
            let elapsed = h.time - self.deadline;
            if elapsed < frame {
                return;
            }
            self.deadline = h.time - elapsed % frame;
            step = step * 60. * ((h.time - self.last) / 1000.).min(0.1);
            self.last = h.time;
        }
        let angle = if CONTINUOUS {
            self.angle = (self.angle + step * 0.001) % std::f64::consts::TAU;
            self.angle
        } else {
            let lo = if h.text("rotMode") == "360" {
                1580.
            } else {
                4700.
            };
            if self.angle < lo || self.angle > 7850. {
                if h.flag("reverseEnd") {
                    self.reverse = !self.reverse;
                } else {
                    self.reverse = false;
                    self.angle = lo;
                }
            }
            self.angle += if self.reverse { -step } else { step };
            0.001
                * if h.flag("manualRot") {
                    h.num("manualRotValue")
                } else {
                    self.angle
                }
        };
        // One revision intentionally retains its transform across frames.
        // In that revision the background rectangle rotates as well.
        if !ACCUMULATE {
            c.save();
        }
        c.fill_rect(0., 0., 320., 200., h.text("bg"));
        let width = h.num("distance");
        let x = 160. - width / 2.;
        let end = x + width;
        let center = x + (end - x) * 0.5;
        c.translate(center, 100.);
        c.rotate(angle);
        c.translate(-center, -100.);
        c.begin();
        c.move_to(x, 100.);
        c.line_to(end, 100.);
        c.line_to(end, 300.);
        c.line_to(x, 300.);
        c.close();
        c.fill(&self.gradient);
        if !ACCUMULATE {
            c.restore();
        }
    }
}
